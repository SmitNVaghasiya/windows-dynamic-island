//! Which app is in front, and whether anyone is there.
//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.

use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Power::{
    CallNtPowerInformation, ES_DISPLAY_REQUIRED, SystemExecutionState,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GA_ROOTOWNER, GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowTextW,
};
use windows::core::w;

use crate::providers::process;

/// Windows' own surfaces and the lock screen: no app is in use.
const NOT_APPS: &[&str] = &[
    "lockapp",
    "logonui",
    "searchhost",
    "searchapp",
    "startmenuexperiencehost",
    "shellexperiencehost",
    "textinputhost",
    "screenclippinghost",
];
/// Explorer's folders; its other windows are the desktop and the taskbar.
const FOLDERS: &[&str] = &["CabinetWClass", "ExploreWClass"];

pub struct Seen {
    pub exe: PathBuf,
    pub title: String,
}

pub fn in_front() -> Option<Seen> {
    // A dialog belongs to its app's window.
    let hwnd = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) };
    if hwnd.is_invalid() {
        return None;
    }
    let pid = process::window_pid(hwnd)?;
    if pid == std::process::id() {
        return None;
    }
    let exe = behind(process::exe_path(pid)?, || inside_frame(hwnd))?;
    is_app(&process::exe_stem(&exe), &class_of(hwnd)).then(|| Seen {
        exe,
        title: title_of(hwnd),
    })
}

/// The app behind a window's process: for a Store app (WhatsApp is one) the
/// window is a frame of Windows, and the app runs the window inside. Without it
/// (just starting, or closing) there's no telling which app it is.
fn behind(exe: PathBuf, inside: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
    if process::exe_stem(&exe) == "applicationframehost" {
        inside()
    } else {
        Some(exe)
    }
}

fn inside_frame(frame: HWND) -> Option<PathBuf> {
    let core =
        unsafe { FindWindowExW(Some(frame), None, w!("Windows.UI.Core.CoreWindow"), None) }.ok()?;
    process::exe_path(process::window_pid(core)?)
}

fn is_app(stem: &str, class: &str) -> bool {
    match stem {
        "" => false,
        "explorer" => FOLDERS.contains(&class),
        stem => !NOT_APPS.contains(&stem),
    }
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

fn title_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len])
}

/// Since the last key or mouse input.
pub fn idle_ms() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        unsafe { GetTickCount() }.wrapping_sub(info.dwTime)
    } else {
        0
    }
}

/// Something keeps the screen on: a video, a game, a call.
pub fn playing() -> bool {
    let mut state = 0u32;
    let read = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            None,
            0,
            Some((&raw mut state).cast()),
            size_of::<u32>() as u32,
        )
    };
    read.is_ok() && state & ES_DISPLAY_REQUIRED.0 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_app_is_the_one_inside_its_frame() {
        let frame = || PathBuf::from(r"C:\Windows\System32\ApplicationFrameHost.exe");
        let app = PathBuf::from(r"C:\Apps\WhatsApp.Root.exe");
        assert_eq!(behind(frame(), || Some(app.clone())), Some(app.clone()));
        // Never the frame itself, which no "never record" list would catch.
        assert_eq!(behind(frame(), || None), None);
        assert_eq!(behind(app.clone(), || None), Some(app));
    }

    #[test]
    #[ignore = "looks at this PC's open Store apps; prints counts only"]
    fn store_frames_on_this_pc() {
        let (mut frames, mut found) = (0, 0);
        let mut last = None;
        while let Ok(hwnd) =
            unsafe { FindWindowExW(None, last, w!("ApplicationFrameWindow"), None) }
        {
            frames += 1;
            found += usize::from(inside_frame(hwnd).is_some());
            last = Some(hwnd);
        }
        println!("{found} of {frames} Store app frames have their app inside");
    }

    #[test]
    fn windows_own_surfaces_are_no_apps() {
        assert!(is_app("chrome", "Chrome_WidgetWin_1"));
        assert!(is_app("explorer", "CabinetWClass"));
        assert!(!is_app("explorer", "Progman"));
        assert!(!is_app("lockapp", "Windows.UI.Core.CoreWindow"));
        assert!(!is_app("", ""));
    }
}
