//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.
//!
//! Screen brightness: the laptop's own panel through WMI, external monitors
//! through DDC/CI. A screen that answers neither has no slider. Every call
//! here can be slow, so it runs on its own thread.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, PHYSICAL_MONITOR, SetMonitorBrightness,
};
use windows::Win32::Foundation::{E_FAIL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
    MONITORINFOEXW,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IEnumWbemClassObject, IWbemClassObject, IWbemLocator, IWbemServices,
    WBEM_FLAG_CONNECT_USE_MAX_WAIT, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WbemLocator,
};
use windows::core::{BOOL, BSTR, Error, PCWSTR, Result, w};

/// Longest wait for an answer from WMI.
const WMI_WAIT_MS: i32 = 3000;
/// A monitor that was just asked gets this long before it is asked again.
const DDC_PAUSE: Duration = Duration::from_millis(60);
/// The least time between two new searches for a screen that stopped answering.
const PROBE_AGAIN: Duration = Duration::from_secs(30);
const BUILT_IN: &str = "internal";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    pub id: String,
    pub built_in: bool,
    /// 0..=1
    pub level: f32,
}

#[derive(Default)]
pub struct Display {
    wmi: Option<IWbemServices>,
    /// Brightness changes made elsewhere (keyboard keys, Windows settings).
    events: Option<IEnumWbemClassObject>,
    built_in: Option<f32>,
    external: Vec<Ddc>,
    /// The monitors there were at the last search.
    monitors: Vec<MonitorKey>,
    memory: Option<Memory>,
    searched_again: Option<Instant>,
}

impl Display {
    /// Reads the laptop panel, and looks for external monitors when they
    /// changed since the last time. `publish` gets the panel's level before
    /// the slow monitor search starts.
    pub fn open(&mut self, path: PathBuf, mut publish: impl FnMut(Vec<Screen>)) {
        if self.wmi.is_none() {
            self.wmi = connect()
                .inspect_err(|e| log::debug!("brightness: no WMI: {e}"))
                .ok();
        }
        self.built_in = self.wmi.as_ref().and_then(|s| wmi_brightness(s).ok());
        self.events = match (&self.wmi, self.built_in) {
            (Some(wmi), Some(_)) => notifications(wmi).ok(),
            _ => None,
        };
        publish(self.screens());
        let now = connected_monitors();
        let keys: Vec<MonitorKey> = now.iter().map(|(_, k)| k.clone()).collect();
        if keys != self.monitors {
            self.memory.get_or_insert_with(|| Memory::load(path));
            self.search(now);
            publish(self.screens());
        }
    }

    /// Stops listening; monitors found stay known.
    pub fn close(&mut self) {
        self.events = None;
    }

    pub fn listening(&self) -> bool {
        self.events.is_some()
    }

    /// Takes in brightness changes made elsewhere; true when there were any.
    pub fn changed(&mut self) -> bool {
        let Some(events) = &self.events else {
            return false;
        };
        let before = self.built_in;
        while let Ok(event) = next(events, 0) {
            if let Ok(level) = property(&event, w!("Brightness")) {
                self.built_in = Some(level);
            }
        }
        before != self.built_in
    }

    pub fn screens(&self) -> Vec<Screen> {
        let built_in = self.built_in.map(|level| Screen {
            id: BUILT_IN.into(),
            built_in: true,
            level,
        });
        let external = self.external.iter().enumerate().map(|(i, m)| Screen {
            id: format!("ddc-{i}"),
            built_in: false,
            level: m.level,
        });
        built_in.into_iter().chain(external).collect()
    }

    pub fn set(&mut self, id: &str, level: f32) {
        if id == BUILT_IN {
            match self.wmi.as_ref().map(|s| wmi_set(s, level)) {
                Some(Ok(())) => self.built_in = Some(level),
                Some(Err(e)) => log::debug!("brightness: {e}"),
                None => {}
            }
            return;
        }
        let Some(index) = id
            .strip_prefix("ddc-")
            .and_then(|n| n.parse::<usize>().ok())
        else {
            return;
        };
        if self.external.get_mut(index).is_some_and(|m| m.set(level)) {
            return;
        }
        // A monitor's handle can go stale over sleep.
        if self
            .searched_again
            .is_none_or(|t| t.elapsed() >= PROBE_AGAIN)
        {
            self.searched_again = Some(Instant::now());
            self.search(connected_monitors());
            if let Some(m) = self.external.get_mut(index) {
                m.set(level);
            }
        }
    }

    fn search(&mut self, monitors: Vec<(HMONITOR, MonitorKey)>) {
        let Some(memory) = &mut self.memory else {
            return;
        };
        self.external.clear();
        for (handle, key) in &monitors {
            if memory.skip(&key.device) {
                continue;
            }
            if let Some((found, answered)) = probe(*handle) {
                memory.remember(&key.device, answered);
                self.external.extend(found);
            }
        }
        self.monitors = monitors.into_iter().map(|(_, k)| k).collect();
        memory.save();
    }
}

/// Which monitors answer DDC/CI. Some adapters blank the screen on every
/// question, so one that failed isn't asked again while the app runs, and
/// after two failed runs not at all (until an update gives it one more try).
#[derive(Default, Serialize, Deserialize)]
struct Memory {
    version: String,
    failures: BTreeMap<String, u8>,
    #[serde(skip)]
    asked: HashSet<String>,
    #[serde(skip)]
    path: PathBuf,
}

impl Memory {
    fn load(path: PathBuf) -> Memory {
        let mut memory: Memory = crate::disk::load(&path).unwrap_or_default();
        memory.updated(env!("CARGO_PKG_VERSION"));
        memory.path = path;
        memory
    }

    fn updated(&mut self, version: &str) {
        if self.version != version {
            self.version = version.into();
            self.failures.values_mut().for_each(|n| *n = 1);
        }
    }

    fn skip(&self, device: &str) -> bool {
        let failures = self.failures.get(device).copied().unwrap_or(0);
        if self.asked.contains(device) {
            failures > 0
        } else {
            failures >= 2
        }
    }

    fn remember(&mut self, device: &str, answered: bool) {
        if device.is_empty() {
            return;
        }
        let first = self.asked.insert(device.into());
        if answered {
            self.failures.remove(device);
        } else if first {
            let n = self.failures.entry(device.into()).or_default();
            *n = (*n + 1).min(2);
        }
    }

    fn save(&self) {
        if let Ok(text) = serde_json::to_string(self)
            && let Err(e) = crate::disk::save(&self.path, &text)
        {
            log::warn!("brightness: couldn't save {}: {e}", self.path.display());
        }
    }
}

fn connect() -> Result<IWbemServices> {
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let services = locator.ConnectServer(
            &BSTR::from(r"root\wmi"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            WBEM_FLAG_CONNECT_USE_MAX_WAIT.0,
            &BSTR::new(),
            None,
        )?;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
        Ok(services)
    }
}

fn next(rows: &IEnumWbemClassObject, wait_ms: i32) -> Result<IWbemClassObject> {
    let mut row = [None];
    let mut got = 0u32;
    unsafe { rows.Next(wait_ms, &mut row, &mut got) }.ok()?;
    // A timeout is a success code with no row.
    row[0].take().ok_or_else(|| Error::from_hresult(E_FAIL))
}

fn first(services: &IWbemServices, query: &str) -> Result<IWbemClassObject> {
    let rows = unsafe {
        services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from(query),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )?
    };
    next(&rows, WMI_WAIT_MS)
}

fn notifications(services: &IWbemServices) -> Result<IEnumWbemClassObject> {
    unsafe {
        services.ExecNotificationQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT * FROM WmiMonitorBrightnessEvent"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )
    }
}

/// A percentage property as 0..=1.
fn property(object: &IWbemClassObject, name: PCWSTR) -> Result<f32> {
    let mut value = VARIANT::default();
    unsafe { object.Get(name, 0, &mut value, None, None)? };
    u32::try_from(&value).map(|v| v.min(100) as f32 / 100.0)
}

fn wmi_brightness(services: &IWbemServices) -> Result<f32> {
    let row = first(
        services,
        "SELECT CurrentBrightness FROM WmiMonitorBrightness WHERE Active=TRUE",
    )?;
    property(&row, w!("CurrentBrightness"))
}

fn wmi_set(services: &IWbemServices, level: f32) -> Result<()> {
    let missing = || Error::from_hresult(E_FAIL);
    unsafe {
        let instance = first(
            services,
            "SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE",
        )?;
        let mut path = VARIANT::default();
        instance.Get(w!("__PATH"), 0, &mut path, None, None)?;
        let path = BSTR::try_from(&path)?;

        // Semisynchronous calls, so a stuck WMI can't hold the thread for good.
        let mut pending = None;
        services.GetObject(
            &BSTR::from("WmiMonitorBrightnessMethods"),
            WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
            None,
            Some(&mut pending),
        )?;
        let class = pending.ok_or_else(missing)?.GetResultObject(WMI_WAIT_MS)?;
        let mut definition = None;
        class.GetMethod(
            w!("WmiSetBrightness"),
            0,
            &mut definition,
            std::ptr::null_mut(),
        )?;
        let args = definition.ok_or_else(missing)?.SpawnInstance(0)?;
        // WMI converts the integers to the properties' own types.
        args.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0)?;
        let percent = (level * 100.0).round() as i32;
        args.Put(w!("Brightness"), 0, &VARIANT::from(percent), 0)?;
        let mut pending = None;
        services.ExecMethod(
            &path,
            &BSTR::from("WmiSetBrightness"),
            WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
            &args,
            None,
            Some(&mut pending),
        )?;
        pending.ok_or_else(missing)?.GetCallStatus(WMI_WAIT_MS)?;
        Ok(())
    }
}

/// One external monitor that speaks DDC/CI.
struct Ddc {
    monitor: PHYSICAL_MONITOR,
    min: u32,
    max: u32,
    /// Read once, then what was last set: asking again is slow and can blink.
    level: f32,
}

/// Where `current` lies in the range a monitor reported, 0..=1.
fn level_in(min: u32, current: u32, max: u32) -> Option<f32> {
    (max > min).then(|| (current.clamp(min, max) - min) as f32 / (max - min) as f32)
}

impl Ddc {
    fn set(&mut self, level: f32) -> bool {
        let target = self.min + ((self.max - self.min) as f32 * level).round() as u32;
        let ask = || unsafe { SetMonitorBrightness(self.monitor.hPhysicalMonitor, target) != 0 };
        let done = ask() || {
            std::thread::sleep(DDC_PAUSE);
            ask()
        };
        if done {
            self.level = level;
        }
        done
    }
}

impl Drop for Ddc {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyPhysicalMonitors(&[self.monitor]);
        }
    }
}

/// The monitors behind `handle` that answer, and whether any did; `None` when
/// Windows has none to ask.
fn probe(handle: HMONITOR) -> Option<(Vec<Ddc>, bool)> {
    let mut count = 0u32;
    unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(handle, &mut count) }.ok()?;
    let mut list = vec![PHYSICAL_MONITOR::default(); count as usize];
    unsafe { GetPhysicalMonitorsFromHMONITOR(handle, &mut list) }.ok()?;
    let mut found = Vec::new();
    let mut answered = false;
    for monitor in list {
        let (mut min, mut current, mut max) = (0u32, 0u32, 0u32);
        let ok = unsafe {
            GetMonitorBrightness(monitor.hPhysicalMonitor, &mut min, &mut current, &mut max)
        } != 0;
        answered |= ok;
        match level_in(min, current, max).filter(|_| ok) {
            Some(level) => found.push(Ddc {
                monitor,
                min,
                max,
                level,
            }),
            None => unsafe {
                let _ = DestroyPhysicalMonitors(&[monitor]);
            },
        }
    }
    (count > 0).then_some((found, answered))
}

/// Handle plus device ID, so a swapped monitor is asked afresh even when
/// Windows reuses the handle.
#[derive(Debug, Clone, PartialEq)]
struct MonitorKey {
    handle: isize,
    device: String,
}

fn connected_monitors() -> Vec<(HMONITOR, MonitorKey)> {
    unsafe extern "system" fn each(h: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        let list = unsafe { &mut *(out.0 as *mut Vec<HMONITOR>) };
        list.push(h);
        BOOL(1)
    }
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(each),
            LPARAM(&mut handles as *mut _ as isize),
        );
    }
    handles
        .into_iter()
        .map(|h| {
            let key = MonitorKey {
                handle: h.0 as isize,
                device: device_id(h),
            };
            (h, key)
        })
        .collect()
}

fn device_id(handle: HMONITOR) -> String {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut device = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    unsafe {
        if !GetMonitorInfoW(handle, &mut info as *mut _ as *mut _).as_bool()
            || !EnumDisplayDevicesW(PCWSTR(info.szDevice.as_ptr()), 0, &mut device, 0).as_bool()
        {
            return String::new();
        }
    }
    let len = device.DeviceID.iter().position(|&c| c == 0);
    String::from_utf16_lossy(&device.DeviceID[..len.unwrap_or(device.DeviceID.len())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_placed_in_the_monitors_range() {
        assert_eq!(level_in(0, 50, 100), Some(0.5));
        assert_eq!(level_in(20, 10, 120), Some(0.0));
        assert_eq!(level_in(0, 0, 0), None);
    }

    #[test]
    fn a_failing_monitor_is_left_alone() {
        let mut memory = Memory::default();
        memory.updated("1");
        assert!(!memory.skip("vga"));
        memory.remember("vga", false);
        assert!(memory.skip("vga"), "not again while the app runs");
        // The next run tries once more, then gives up.
        memory.asked.clear();
        assert!(!memory.skip("vga"));
        memory.remember("vga", false);
        memory.asked.clear();
        assert!(memory.skip("vga"));
        // An update allows one more try.
        memory.updated("2");
        assert!(!memory.skip("vga"));
        // One that answered before is asked again after a miss.
        memory.remember("hdmi", true);
        memory.remember("hdmi", false);
        assert!(!memory.skip("hdmi"));
    }

    /// Reads the laptop panel through WMI (no DDC/CI, nothing changed).
    #[test]
    #[ignore]
    fn live_built_in_brightness_is_read() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            );
        }
        let wmi = connect().expect("WMI");
        println!(
            "panel read: {:?}, events: {}",
            wmi_brightness(&wmi).map(|_| "yes"),
            notifications(&wmi).is_ok()
        );
    }
}
