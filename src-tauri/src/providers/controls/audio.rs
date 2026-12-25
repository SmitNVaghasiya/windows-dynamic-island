//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.
//!
//! Speaker volume, per-app volume, output device and microphone mute (Core
//! Audio). [`Watch`] reports changes while the panel is open.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

use serde::Serialize;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{PROPERTYKEY, S_OK};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, AudioSessionDisconnectReason, AudioSessionState,
    AudioSessionStateActive, AudioSessionStateExpired, DEVICE_STATE, DEVICE_STATE_ACTIVE,
    EDataFlow, ERole, IAudioSessionControl, IAudioSessionControl2, IAudioSessionEvents,
    IAudioSessionEvents_Impl, IAudioSessionManager2, IAudioSessionNotification,
    IAudioSessionNotification_Impl, IMMDevice, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, ISimpleAudioVolume, MMDeviceEnumerator, eCapture, eCommunications,
    eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::{BOOL, GUID, Interface, PCWSTR, Ref, Result, implement};

use crate::providers::process;

/// An output device.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Output {
    pub id: String,
    pub name: String,
    pub default: bool,
}

/// An app playing through the default output, with its own level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AppVolume {
    /// Its exe path: what a change is addressed to.
    pub key: String,
    pub name: String,
    pub icon: Option<String>,
    /// 0..=1
    pub level: f32,
    pub muted: bool,
    /// A stream of it is running, so it can be heard.
    pub active: bool,
}

/// One audio session; an app can have several.
struct Session {
    path: PathBuf,
    level: f32,
    muted: bool,
    active: bool,
}

/// One row per program: its loudest session gives level and mute, and it is
/// active if any session is.
fn group(sessions: Vec<Session>) -> Vec<Session> {
    let mut rows: Vec<Session> = Vec::new();
    for s in sessions {
        match rows.iter_mut().find(|r| same_path(r, &s)) {
            Some(r) => {
                r.active |= s.active;
                if s.level > r.level {
                    (r.level, r.muted) = (s.level, s.muted);
                }
            }
            None => rows.push(s),
        }
    }
    rows
}

fn same_path(a: &Session, b: &Session) -> bool {
    a.path.as_os_str().to_string_lossy().to_lowercase()
        == b.path.as_os_str().to_string_lossy().to_lowercase()
}

/// The mute a level asks for, if it isn't so already: 0 mutes, as Windows'
/// own slider does (a level of 0 alone lets a faint sound through on some
/// devices); anything above unmutes.
fn mute_for_level(level: f32, muted: bool) -> Option<bool> {
    let silent = level <= 0.0;
    (silent != muted).then_some(silent)
}

pub struct Audio {
    enumerator: IMMDeviceEnumerator,
}

impl Audio {
    pub fn new() -> Result<Audio> {
        let enumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
        Ok(Audio { enumerator })
    }

    fn device(&self, flow: EDataFlow, role: ERole) -> Result<IMMDevice> {
        unsafe { self.enumerator.GetDefaultAudioEndpoint(flow, role) }
    }

    fn endpoint(&self, flow: EDataFlow, role: ERole) -> Result<IAudioEndpointVolume> {
        unsafe { self.device(flow, role)?.Activate(CLSCTX_ALL, None) }
    }

    /// Speaker level (0..=1) and mute; `None` without an output device.
    pub fn volume(&self) -> Option<(f32, bool)> {
        let e = self.endpoint(eRender, eConsole).ok()?;
        unsafe {
            Some((
                e.GetMasterVolumeLevelScalar().ok()?,
                e.GetMute().ok()?.as_bool(),
            ))
        }
    }

    pub fn set_volume(&self, level: Option<f32>, muted: Option<bool>) -> Result<()> {
        let e = self.endpoint(eRender, eConsole)?;
        unsafe {
            let mut muted = muted;
            if let Some(level) = level {
                e.SetMasterVolumeLevelScalar(level, std::ptr::null())?;
                muted = muted.or(mute_for_level(level, e.GetMute()?.as_bool()));
            }
            if let Some(muted) = muted {
                e.SetMute(muted, std::ptr::null())?;
            }
        }
        Ok(())
    }

    pub fn mic_muted(&self) -> Option<bool> {
        let e = self.endpoint(eCapture, eConsole).ok()?;
        unsafe { e.GetMute().ok().map(BOOL::as_bool) }
    }

    /// Mutes the default microphone and the one Windows gives calls: with a
    /// headset they can differ, and muting one lets the call still hear.
    pub fn set_mic_mute(&self, muted: bool) -> Result<()> {
        unsafe {
            self.endpoint(eCapture, eConsole)?
                .SetMute(muted, std::ptr::null())?;
            // Muting the same device twice does no harm.
            if let Ok(calls) = self.endpoint(eCapture, eCommunications) {
                calls.SetMute(muted, std::ptr::null())?;
            }
        }
        Ok(())
    }

    fn session_manager(&self) -> Result<IAudioSessionManager2> {
        unsafe { self.device(eRender, eConsole)?.Activate(CLSCTX_ALL, None) }
    }

    /// The default output's live app sessions, without Windows' own sounds.
    fn sessions(&self) -> Vec<(Session, ISimpleAudioVolume)> {
        self.session_manager()
            .map(|m| controls(&m).iter().filter_map(session).collect())
            .unwrap_or_default()
    }

    /// The apps in name order, so rows keep their places between reads.
    pub fn apps(&self) -> Vec<AppVolume> {
        let mut apps: Vec<AppVolume> = group(self.sessions().into_iter().map(|(s, _)| s).collect())
            .into_iter()
            .map(|s| AppVolume {
                key: s.path.to_string_lossy().into_owned(),
                name: process::app_name(&s.path),
                icon: process::app_icon(&s.path),
                level: s.level,
                muted: s.muted,
                active: s.active,
            })
            .collect();
        apps.sort_by_key(|a| a.name.to_lowercase());
        apps
    }

    /// Changes every session of the program `key`.
    pub fn set_app(&self, key: &str, level: Option<f32>, muted: Option<bool>) -> Result<()> {
        let key = key.to_lowercase();
        for (s, volume) in self.sessions() {
            if s.path.to_string_lossy().to_lowercase() != key {
                continue;
            }
            unsafe {
                let mut muted = muted;
                if let Some(level) = level {
                    volume.SetMasterVolume(level, std::ptr::null())?;
                    muted = muted.or(mute_for_level(level, s.muted));
                }
                if let Some(muted) = muted {
                    volume.SetMute(muted, std::ptr::null())?;
                }
            }
        }
        Ok(())
    }

    pub fn outputs(&self) -> Vec<Output> {
        let default = self
            .device(eRender, eConsole)
            .ok()
            .and_then(|d| device_id(&d));
        let Ok(all) = (unsafe {
            self.enumerator
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
        }) else {
            return Vec::new();
        };
        (0..unsafe { all.GetCount() }.unwrap_or(0))
            .filter_map(|i| {
                let device = unsafe { all.Item(i) }.ok()?;
                let id = device_id(&device)?;
                Some(Output {
                    default: default.as_deref() == Some(id.as_str()),
                    name: friendly_name(&device)?,
                    id,
                })
            })
            .collect()
    }
}

fn controls(manager: &IAudioSessionManager2) -> Vec<IAudioSessionControl> {
    unsafe {
        let Ok(list) = manager.GetSessionEnumerator() else {
            return Vec::new();
        };
        (0..list.GetCount().unwrap_or(0))
            .filter_map(|i| list.GetSession(i).ok())
            .collect()
    }
}

/// A session with its program and level; `None` for Windows' own sounds, a
/// session that has ended, or one whose program can't be read.
fn session(control: &IAudioSessionControl) -> Option<(Session, ISimpleAudioVolume)> {
    let c: IAudioSessionControl2 = control.cast().ok()?;
    unsafe {
        let state: AudioSessionState = c.GetState().ok()?;
        if c.IsSystemSoundsSession() == S_OK || state == AudioSessionStateExpired {
            return None;
        }
        let pid = c.GetProcessId().ok().filter(|&pid| pid != 0)?;
        let path = process::exe_path(pid)?;
        let volume: ISimpleAudioVolume = c.cast().ok()?;
        let session = Session {
            path,
            level: volume.GetMasterVolume().ok()?,
            muted: volume.GetMute().ok()?.as_bool(),
            active: state == AudioSessionStateActive,
        };
        Some((session, volume))
    }
}

fn device_id(device: &IMMDevice) -> Option<String> {
    unsafe {
        let raw = device.GetId().ok()?;
        let id = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const c_void));
        id
    }
}

fn friendly_name(device: &IMMDevice) -> Option<String> {
    unsafe {
        let store = device.OpenPropertyStore(STGM_READ).ok()?;
        let value = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
        Some(value.to_string()).filter(|s| !s.is_empty())
    }
}

/// Every Core Audio callback only says "something changed": the thread that
/// registered it reads again. Nothing is called from inside a callback.
#[implement(
    IAudioEndpointVolumeCallback,
    IMMNotificationClient,
    IAudioSessionNotification,
    IAudioSessionEvents
)]
struct Changed<T: Clone + Send + Sync + 'static> {
    tx: Sender<T>,
    message: T,
}

impl<T: Clone + Send + Sync + 'static> Changed_Impl<T> {
    fn send(&self) -> Result<()> {
        let _ = self.tx.send(self.message.clone());
        Ok(())
    }
}

impl<T: Clone + Send + Sync + 'static> IAudioEndpointVolumeCallback_Impl for Changed_Impl<T> {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        self.send()
    }
}

impl<T: Clone + Send + Sync + 'static> IMMNotificationClient_Impl for Changed_Impl<T> {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.send()
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.send()
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.send()
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        self.send()
    }
    /// Fires far too often, for things the panel doesn't show.
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

impl<T: Clone + Send + Sync + 'static> IAudioSessionNotification_Impl for Changed_Impl<T> {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> Result<()> {
        self.send()
    }
}

impl<T: Clone + Send + Sync + 'static> IAudioSessionEvents_Impl for Changed_Impl<T> {
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        self.send()
    }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnStateChanged(&self, _: AudioSessionState) -> Result<()> {
        self.send()
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> Result<()> {
        self.send()
    }
}

/// Registrations on the current devices and sessions; dropped (and so
/// unregistered) when they are read again or the panel closes.
pub struct Watch {
    enumerator: IMMDeviceEnumerator,
    devices: IMMNotificationClient,
    endpoints: Vec<(IAudioEndpointVolume, IAudioEndpointVolumeCallback)>,
    manager: Option<(IAudioSessionManager2, IAudioSessionNotification)>,
    sessions: Vec<(IAudioSessionControl, IAudioSessionEvents)>,
}

impl Watch {
    pub fn new<T: Clone + Send + Sync + 'static>(
        audio: &Audio,
        tx: Sender<T>,
        message: T,
    ) -> Result<Watch> {
        let changed = || Changed {
            tx: tx.clone(),
            message: message.clone(),
        };
        let devices: IMMNotificationClient = changed().into();
        unsafe {
            audio
                .enumerator
                .RegisterEndpointNotificationCallback(&devices)?;
        }
        let mut watch = Watch {
            enumerator: audio.enumerator.clone(),
            devices,
            endpoints: Vec::new(),
            manager: None,
            sessions: Vec::new(),
        };
        for (flow, role) in [
            (eRender, eConsole),
            (eCapture, eConsole),
            (eCapture, eCommunications),
        ] {
            let Ok(endpoint) = audio.endpoint(flow, role) else {
                continue;
            };
            let callback: IAudioEndpointVolumeCallback = changed().into();
            if unsafe { endpoint.RegisterControlChangeNotify(&callback) }.is_ok() {
                watch.endpoints.push((endpoint, callback));
            }
        }
        if let Ok(manager) = audio.session_manager() {
            let created: IAudioSessionNotification = changed().into();
            if unsafe { manager.RegisterSessionNotification(&created) }.is_ok() {
                // Windows reports new sessions only once they've been listed.
                for control in controls(&manager) {
                    let events: IAudioSessionEvents = changed().into();
                    if unsafe { control.RegisterAudioSessionNotification(&events) }.is_ok() {
                        watch.sessions.push((control, events));
                    }
                }
                watch.manager = Some((manager, created));
            }
        }
        Ok(watch)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            for (control, events) in &self.sessions {
                let _ = control.UnregisterAudioSessionNotification(events);
            }
            if let Some((manager, created)) = &self.manager {
                let _ = manager.UnregisterSessionNotification(created);
            }
            for (endpoint, callback) in &self.endpoints {
                let _ = endpoint.UnregisterControlChangeNotify(callback);
            }
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.devices);
        }
    }
}

/// Makes `id` the default output for every role. Windows has no public API
/// for this; the policy-config object its own sound settings use does it, and
/// may be missing on some builds.
pub fn set_default_output(id: &str) -> Result<()> {
    let wide: Vec<u16> = id.encode_utf16().chain([0]).collect();
    policy::set_default(PCWSTR(wide.as_ptr()))
}

/// Whether this Windows has the object switching needs.
pub fn can_switch_output() -> bool {
    policy::open().is_ok()
}

#[allow(non_snake_case)] // The method names are the COM interface's.
mod policy {
    use windows::Win32::Media::Audio::{ERole, eCommunications, eConsole, eMultimedia};
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    use windows::core::{GUID, HRESULT, IUnknown, PCWSTR, Result, interface};

    const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

    pub fn open() -> Result<IPolicyConfig> {
        unsafe { CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL) }
    }

    /// `id` (NUL-terminated) becomes the default for every role.
    pub fn set_default(id: PCWSTR) -> Result<()> {
        let policy = open()?;
        for role in [eConsole, eMultimedia, eCommunications] {
            unsafe { policy.SetDefaultEndpoint(id, role) }.ok()?;
        }
        Ok(())
    }

    /// Undocumented; only `SetDefaultEndpoint` is called. The ten slots
    /// before it keep the vtable layout and are never used.
    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    pub unsafe trait IPolicyConfig: IUnknown {
        fn GetMixFormat(&self) -> HRESULT;
        fn GetDeviceFormat(&self) -> HRESULT;
        fn ResetDeviceFormat(&self) -> HRESULT;
        fn SetDeviceFormat(&self) -> HRESULT;
        fn GetProcessingPeriod(&self) -> HRESULT;
        fn SetProcessingPeriod(&self) -> HRESULT;
        fn GetShareMode(&self) -> HRESULT;
        fn SetShareMode(&self) -> HRESULT;
        fn GetPropertyValue(&self) -> HRESULT;
        fn SetPropertyValue(&self) -> HRESULT;
        fn SetDefaultEndpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(path: &str, level: f32, muted: bool, active: bool) -> Session {
        Session {
            path: path.into(),
            level,
            muted,
            active,
        }
    }

    #[test]
    fn an_apps_sessions_share_one_row() {
        let rows = group(vec![
            session(r"C:\A.EXE", 0.2, false, true),
            session(r"c:\b.exe", 0.5, false, false),
            session(r"c:\a.exe", 0.9, true, false),
        ]);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].level, rows[0].muted), (0.9, true), "the loudest");
        assert!(rows[0].active, "heard when any session is");
        assert!(!rows[1].active);
    }

    #[test]
    fn zero_mutes_and_above_zero_unmutes() {
        assert_eq!(mute_for_level(0.0, false), Some(true));
        assert_eq!(mute_for_level(0.0, true), None);
        assert_eq!(mute_for_level(0.3, true), Some(false));
        assert_eq!(mute_for_level(0.3, false), None);
    }

    /// Reads this PC and changes nothing; prints counts only.
    #[test]
    #[ignore]
    fn live_audio_is_read() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            );
        }
        let audio = Audio::new().expect("audio");
        let (tx, _rx) = std::sync::mpsc::channel();
        let watch = Watch::new(&audio, tx, ()).expect("watch");
        println!(
            "outputs: {}, apps: {}, volume: {}, mic: {}, switching: {}, endpoints watched: {}, sessions watched: {}",
            audio.outputs().len(),
            audio.apps().len(),
            audio.volume().is_some(),
            audio.mic_muted().is_some(),
            can_switch_output(),
            watch.endpoints.len(),
            watch.sessions.len(),
        );
    }
}
