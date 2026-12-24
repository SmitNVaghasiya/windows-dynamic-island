//! Fork: jump to the Windows Terminal tab a Claude Code session runs in.
//!
//! Sessions started with the `cc` launcher (`scripts/fork/cc.ps1`) run in a
//! tab with a fixed title, and a `SessionStart` hook in that tab writes
//! `%LOCALAPPDATA%\island-cc\tabs\<session id>.txt` holding the title. Windows
//! Terminal can't focus a tab by id, so the tab is found by its title with UI
//! Automation and selected, then its window is brought to the front.

use std::path::PathBuf;

fn tab_file(session_id: &str) -> Option<PathBuf> {
    // Session ids are UUIDs; anything else can't name a file of ours.
    if session_id.is_empty()
        || !session_id
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-')
    {
        return None;
    }
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(base)
            .join("island-cc")
            .join("tabs")
            .join(format!("{session_id}.txt")),
    )
}

/// The tab title the launcher gave this session, if it was started with `cc`.
pub fn title_of(session_id: &str) -> Option<String> {
    let text = std::fs::read_to_string(tab_file(session_id)?).ok()?;
    let title = text.trim_start_matches('\u{feff}').trim();
    Some(title.to_string()).filter(|t| !t.is_empty())
}

/// Every Windows Terminal window. UI Automation's own search from the desktop
/// leaves out windows on another virtual desktop; this doesn't.
#[cfg(windows)]
fn terminal_windows() -> Vec<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW};
    use windows::core::BOOL;

    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let found = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        let mut class = [0u16; 64];
        let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
        if String::from_utf16_lossy(&class[..len]) == "CASCADIA_HOSTING_WINDOW_CLASS" {
            found.push(hwnd);
        }
        true.into()
    }

    let mut found: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(&raw mut found as isize));
    }
    found
}

/// Selects the tab titled `title` and brings its window forward. `false`
/// when no Windows Terminal window has such a tab (closed, renamed…).
#[cfg(windows)]
pub fn select(title: &str) -> Result<bool, String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationSelectionItemPattern, TreeScope_Descendants,
        UIA_ControlTypePropertyId, UIA_NamePropertyId, UIA_SelectionItemPatternId,
        UIA_TabItemControlTypeId,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_MENU, keybd_event,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    use windows::core::BSTR;

    let e = |e: windows::core::Error| e.to_string();
    unsafe {
        // Already initialised on this thread is fine too.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let uia: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(e)?;
        let tab = uia
            .CreateAndCondition(
                &uia.CreatePropertyCondition(
                    UIA_ControlTypePropertyId,
                    &VARIANT::from(UIA_TabItemControlTypeId.0),
                )
                .map_err(e)?,
                &uia.CreatePropertyCondition(UIA_NamePropertyId, &VARIANT::from(BSTR::from(title)))
                    .map_err(e)?,
            )
            .map_err(e)?;
        for hwnd in terminal_windows() {
            let Ok(window) = uia.ElementFromHandle(hwnd) else {
                continue;
            };
            let Ok(found) = window.FindFirst(TreeScope_Descendants, &tab) else {
                continue;
            };
            let pattern: IUIAutomationSelectionItemPattern = found
                .GetCurrentPatternAs(UIA_SelectionItemPatternId)
                .map_err(e)?;
            pattern.Select().map_err(e)?;
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            // The island never holds the foreground; a tapped Alt lets Windows
            // hand it over instead of only flashing the taskbar button.
            keybd_event(VK_MENU.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
            keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
            let _ = SetForegroundWindow(hwnd);
            return Ok(true);
        }
        Ok(false)
    }
}

#[cfg(not(windows))]
pub fn select(_: &str) -> Result<bool, String> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_uuid_like_ids_name_files() {
        assert!(tab_file("../../evil").is_none());
        assert!(tab_file("").is_none());
        if std::env::var_os("LOCALAPPDATA").is_some() {
            let path = tab_file("550e8400-e29b-41d4-a716-446655440000").unwrap();
            assert!(path.ends_with("island-cc/tabs/550e8400-e29b-41d4-a716-446655440000.txt"));
        }
    }
}
