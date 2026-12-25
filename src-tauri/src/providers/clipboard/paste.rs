//! Fork: pasting an entry into the window that was in front before the island.

use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_CONTROL, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

/// How long the window has to come to the front.
const FOCUS_TRIES: u32 = 25;
const FOCUS_STEP: Duration = Duration::from_millis(20);
/// Then, to put the keyboard back in its text field.
const SETTLE: Duration = Duration::from_millis(60);

/// Sends Ctrl+V to the window used before the island. False if it didn't get
/// the focus: nothing is typed then.
pub fn into_last_window() -> bool {
    let Some(target) = crate::window::last_foreground() else {
        return false;
    };
    let _ = unsafe { SetForegroundWindow(target) };
    when_focused(
        target.0 as isize,
        || unsafe { GetForegroundWindow().0 as isize },
        std::thread::sleep,
        ctrl_v,
    )
}

/// Runs `send` only once `target` is the foreground window.
fn when_focused(
    target: isize,
    foreground: impl Fn() -> isize,
    wait: impl Fn(Duration),
    send: impl FnOnce() -> bool,
) -> bool {
    for _ in 0..FOCUS_TRIES {
        if foreground() == target {
            wait(SETTLE);
            return foreground() == target && send();
        }
        wait(FOCUS_STEP);
    }
    false
}

fn ctrl_v() -> bool {
    let key = |vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let down = KEYBD_EVENT_FLAGS(0);
    let keys = [
        key(VK_CONTROL, down),
        key(VK_V, down),
        key(VK_V, KEYEVENTF_KEYUP),
        key(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    let sent = unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    sent as usize == keys.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn nothing_is_typed_into_another_window() {
        let sent = Cell::new(false);
        let send = || {
            sent.set(true);
            true
        };
        assert!(!when_focused(1, || 2, |_| {}, send));
        assert!(!sent.get());

        // Focus taken away again while the window settles.
        let calls = Cell::new(0);
        let flicker = || {
            calls.set(calls.get() + 1);
            if calls.get() == 1 { 1 } else { 2 }
        };
        assert!(!when_focused(1, flicker, |_| {}, send));
        assert!(!sent.get());

        assert!(when_focused(1, || 1, |_| {}, send));
        assert!(sent.get());
    }
}
