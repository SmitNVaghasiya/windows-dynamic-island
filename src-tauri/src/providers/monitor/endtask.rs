//! Fork: ends an app. First it's asked to close, like its own X does, so it
//! can offer to save; only if that didn't work may it be ended by force.
//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.

use std::collections::HashSet;
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE, TerminateProcess,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use super::apps::{self, ProcId};

/// Asks every visible window of these processes to close; how many there
/// were. `Err` when Windows lets none be asked (they run as administrator).
pub fn ask_to_close(procs: &[ProcId]) -> Result<usize, &'static str> {
    let pids: HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    let windows: Vec<HWND> = apps::windows()
        .into_iter()
        .filter(|(_, pid)| pids.contains(pid))
        .map(|(hwnd, _)| hwnd)
        .collect();
    let asked = windows
        .iter()
        .filter(|&&hwnd| {
            unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
        })
        .count();
    if asked == 0 && !windows.is_empty() {
        return Err("needsAdmin");
    }
    Ok(windows.len())
}

/// Ends those that are still the processes that were listed. `Err` when some
/// are still running afterwards: Windows refused (`needsAdmin`) or they're slow.
pub fn force(procs: &[ProcId]) -> Result<(), &'static str> {
    for &id in procs {
        if let Some(process) = open(id, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) {
            unsafe {
                let _ = TerminateProcess(process, 1);
                let _ = CloseHandle(process);
            }
        }
    }
    // Ending takes a moment.
    std::thread::sleep(Duration::from_millis(500));
    let left = apps::alive(procs);
    let refused = left.iter().any(|&id| {
        match open(id, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) {
            Some(process) => {
                unsafe {
                    let _ = CloseHandle(process);
                }
                false
            }
            None => true,
        }
    });
    match (left.is_empty(), refused) {
        (true, _) => Ok(()),
        (false, true) => Err("needsAdmin"),
        (false, false) => Err("stillRunning"),
    }
}

fn open(id: ProcId, access: PROCESS_ACCESS_RIGHTS) -> Option<HANDLE> {
    unsafe {
        let process = OpenProcess(access, false, id.pid).ok()?;
        let mut started = FILETIME::default();
        let (mut exit, mut kernel, mut user) = Default::default();
        let same = GetProcessTimes(process, &mut started, &mut exit, &mut kernel, &mut user)
            .is_ok()
            && (u64::from(started.dwHighDateTime) << 32 | u64::from(started.dwLowDateTime))
                == id.started;
        if !same {
            let _ = CloseHandle(process);
            return None;
        }
        Some(process)
    }
}

#[cfg(test)]
mod tests {
    use super::super::apps::Reader;
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn ends_only_the_process_that_was_listed() {
        // Its own console child: nothing of the user's is touched.
        let mut child = std::process::Command::new("ping.exe")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let apps = Reader::default().read(&HashMap::new(), 1);
        let id = *apps
            .iter()
            .flat_map(|a| &a.procs)
            .find(|p| p.pid == child.id())
            .unwrap();

        // Same pid, other start time: left alone.
        let other = ProcId {
            started: id.started + 1,
            ..id
        };
        assert_eq!(force(&[other]), Ok(()));
        assert!(child.try_wait().unwrap().is_none());

        assert_eq!(force(&[id]), Ok(()));
        assert!(!child.wait().unwrap().success());
    }

    #[test]
    fn what_cannot_be_opened_is_not_reported_ended() {
        // Windows' kernel process (4): no one can end it.
        let apps = Reader::default().read(&HashMap::new(), 1);
        let system = *apps
            .iter()
            .flat_map(|a| &a.procs)
            .find(|p| p.pid == 4)
            .unwrap();
        // As administrator (GitHub's machines) it may open: never try to end it.
        if let Some(process) = open(
            system,
            PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
        ) {
            let _ = unsafe { CloseHandle(process) };
            return;
        }
        assert_eq!(force(&[system]), Err("needsAdmin"));
    }
}
