//! Volume OSD: when the default output's volume or mute changes, the island
//! shows a level bar for a moment. Follows the user when they switch devices
//! (a device switch itself is not announced).
//!
//! Windows reports both as events. A slow check covers what it doesn't report:
//! a restart of the audio service, and having no output device.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator,
    IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eMultimedia, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::{PCWSTR, Result, implement};

use super::{Activities, Activity, Style};
use crate::i18n;

/// How often the slow check runs.
const CHECK_EVERY: Duration = Duration::from_secs(3);
const SHOW_FOR: Duration = Duration::from_millis(1600);

/// Level (0..=1) and mute.
type Level = (f32, bool);

enum Event {
    /// From the endpoint bound as number `.0`.
    Volume(u32, Level),
    DeviceChanged,
}

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback {
    events: Sender<Event>,
    binding: u32,
}

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        // The audio service passes a valid pointer for the call.
        if let Some(d) = unsafe { data.as_ref() } {
            let level = (d.fMasterVolume, d.bMuted.as_bool());
            let _ = self.events.send(Event::Volume(self.binding, level));
        }
        Ok(())
    }
}

/// Only messages the watcher thread: Core Audio must not be called, nor
/// anything registered, from inside these callbacks.
#[implement(IMMNotificationClient)]
struct DeviceCallback {
    events: Sender<Event>,
}

impl IMMNotificationClient_Impl for DeviceCallback_Impl {
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender && role == eMultimedia {
            let _ = self.events.send(Event::DeviceChanged);
        }
        Ok(())
    }
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// The default output being listened to; unregisters when dropped.
struct Bound {
    id: String,
    number: u32,
    volume: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
}

impl Drop for Bound {
    fn drop(&mut self) {
        unsafe {
            let _ = self.volume.UnregisterControlChangeNotify(&self.callback);
        }
    }
}

struct Watcher {
    enumerator: IMMDeviceEnumerator,
    client: IMMNotificationClient,
    events: Sender<Event>,
    bound: Option<Bound>,
}

impl Watcher {
    fn new(events: Sender<Event>) -> Result<Self> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let client: IMMNotificationClient = DeviceCallback {
                events: events.clone(),
            }
            .into();
            enumerator.RegisterEndpointNotificationCallback(&client)?;
            Ok(Watcher {
                enumerator,
                client,
                events,
                bound: None,
            })
        }
    }

    fn default_device(&self) -> Result<(String, IMMDevice)> {
        unsafe {
            let device = self
                .enumerator
                .GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let raw = device.GetId()?;
            let id = raw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(raw.0 as _));
            Ok((id, device))
        }
    }

    fn bind(&mut self, number: u32) -> Result<()> {
        self.bound = None;
        let (id, device) = self.default_device()?;
        unsafe {
            let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
            let callback: IAudioEndpointVolumeCallback = VolumeCallback {
                events: self.events.clone(),
                binding: number,
            }
            .into();
            volume.RegisterControlChangeNotify(&callback)?;
            self.bound = Some(Bound {
                id,
                number,
                volume,
                callback,
            });
        }
        Ok(())
    }

    /// Still listening to the default device, and it still answers.
    fn healthy(&self) -> bool {
        self.bound.as_ref().is_some_and(|b| {
            self.default_device().is_ok_and(|(id, _)| id == b.id) && read(&b.volume).is_ok()
        })
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.bound = None;
        unsafe {
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.client);
        }
    }
}

/// What was last heard from which device.
#[derive(Default)]
struct Heard {
    id: String,
    level: Option<Level>,
}

impl Heard {
    /// A device is bound: a new one's level is taken silently. Returns the
    /// level to announce when the same device changed while unheard.
    fn bound(&mut self, id: &str, level: Level) -> Option<Level> {
        if self.id != id {
            self.id = id.to_string();
            self.level = None;
        }
        self.changed(level)
    }

    /// The level to announce, if it differs enough from the last one.
    fn changed(&mut self, now: Level) -> Option<Level> {
        let before = self.level.replace(now)?;
        ((before.0 - now.0).abs() > 0.004 || before.1 != now.1).then_some(now)
    }

    /// No device: whatever comes next is taken silently.
    fn forget(&mut self) {
        *self = Heard::default();
    }
}

pub fn watch(activities: Activities) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let (events, inbox) = mpsc::channel();
    let mut watcher: Option<Watcher> = None;
    let mut heard = Heard::default();
    let mut number = 0u32;
    let mut rebind = true;
    let mut check_at = Instant::now();
    loop {
        if Instant::now() >= check_at {
            check_at = Instant::now() + CHECK_EVERY;
            if !watcher.as_ref().is_some_and(Watcher::healthy) {
                // From scratch: a restarted audio service forgets registrations.
                watcher = None;
                rebind = true;
            }
        }
        if rebind {
            rebind = false;
            if watcher.is_none() {
                watcher = Watcher::new(events.clone())
                    .inspect_err(|e| log::debug!("volume: no audio device enumerator: {e}"))
                    .ok();
            }
            number = number.wrapping_add(1);
            let bound = watcher.as_mut().and_then(|w| {
                w.bind(number).ok()?;
                let b = w.bound.as_ref()?;
                Some((b.id.clone(), read(&b.volume).ok()?))
            });
            match bound {
                Some((id, level)) => {
                    if let Some(level) = heard.bound(&id, level) {
                        show(&activities, level.0, level.1);
                    }
                }
                // No output device (e.g. headphones unplugged on a desktop).
                None => heard.forget(),
            }
        }
        match inbox.recv_timeout(check_at.saturating_duration_since(Instant::now())) {
            Ok(Event::Volume(from, level)) => {
                let current = watcher.as_ref().and_then(|w| w.bound.as_ref());
                if current.is_some_and(|b| b.number == from)
                    && let Some(level) = heard.changed(level)
                {
                    show(&activities, level.0, level.1);
                }
            }
            Ok(Event::DeviceChanged) => rebind = true,
            Err(RecvTimeoutError::Timeout) => {}
            // Unreachable: this thread keeps a sender.
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn read(volume: &IAudioEndpointVolume) -> Result<Level> {
    unsafe {
        Ok((
            volume.GetMasterVolumeLevelScalar()?,
            volume.GetMute()?.as_bool(),
        ))
    }
}

fn show(activities: &Activities, level: f32, muted: bool) {
    let app = activities.app();
    let mut alert = Activity::alert("system.volume", "volume", SHOW_FOR);
    alert.title = i18n::t(
        app,
        if muted {
            "system.volume.muted"
        } else {
            "system.volume.title"
        },
    );
    alert.icon = Some(
        if muted || level <= 0.001 {
            "mute"
        } else {
            "volume"
        }
        .into(),
    );
    alert.progress = Some(if muted { 0.0 } else { level as f64 });
    alert.priority = 100;
    alert.style = Style::Level;
    activities.upsert(alert);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_device_is_taken_silently_and_small_changes_are_ignored() {
        let mut heard = Heard::default();
        assert_eq!(heard.bound("speakers", (0.5, false)), None);
        assert_eq!(heard.changed((0.503, false)), None);
        assert_eq!(heard.changed((0.52, false)), Some((0.52, false)));
        assert_eq!(heard.changed((0.52, true)), Some((0.52, true)));
        assert_eq!(heard.bound("headset", (0.9, false)), None);
        // The same device bound again (audio service restart) still reports.
        assert_eq!(heard.bound("headset", (0.2, false)), Some((0.2, false)));
        heard.forget();
        assert_eq!(heard.bound("headset", (0.9, false)), None);
    }
}
