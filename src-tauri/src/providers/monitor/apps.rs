//! Fork: what each running app uses, for the panel's list and the usage log.
//! One call reads every process; they're put together by app: a program and
//! what it started. By file name alone, every WebView2 app (the island too)
//! would be one entry, and so would unrelated `node.exe`s.
//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation};
use windows::Win32::Foundation::{HWND, LPARAM, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, IsWindowVisible};
use windows::core::{BOOL, w};

use crate::providers::process;

/// A process id is reused once its process ended; with the start time it's unique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProcId {
    pub pid: u32,
    pub started: u64,
}

impl ProcId {
    /// Text for the UI: a number this large loses digits in JavaScript.
    pub fn key(self) -> String {
        format!("{}:{}", self.pid, self.started)
    }
}

#[derive(Debug, Clone)]
pub struct Proc {
    pub id: ProcId,
    parent: u32,
    session: u32,
    /// File name (`chrome.exe`).
    image: String,
    /// Units of 100 ns since it started.
    cpu: u64,
    memory: u64,
    /// Bytes read and written since it started (files, network, devices).
    io: u64,
}

/// Start of `SYSTEM_PROCESS_INFORMATION`; `windows` hides most of these
/// fields in `Reserved…`.
#[repr(C)]
struct Entry {
    next: u32,
    threads: u32,
    private_working_set: i64,
    hard_faults: u32,
    threads_high: u32,
    cycles: u64,
    create_time: i64,
    user_time: i64,
    kernel_time: i64,
    image: UNICODE_STRING,
    priority: i32,
    pid: usize,
    parent: usize,
    handles: u32,
    session: u32,
    /// Page directory, virtual sizes, page faults, working sets, quotas, page file.
    memory: [usize; 13],
    read_ops: i64,
    write_ops: i64,
    other_ops: i64,
    read_bytes: i64,
    write_bytes: i64,
}
const _: () = assert!(std::mem::offset_of!(Entry, image) == 56);
const _: () = assert!(std::mem::offset_of!(Entry, pid) == 80);
const _: () = assert!(std::mem::offset_of!(Entry, session) == 100);
const _: () = assert!(std::mem::offset_of!(Entry, read_ops) == 208);
const _: () = assert!(std::mem::offset_of!(Entry, write_bytes) == 240);

/// Every process but the idle one.
fn processes(buf: &mut Vec<u64>) -> Vec<Proc> {
    if buf.is_empty() {
        buf.resize(64 * 1024, 0);
    }
    loop {
        let len = buf.len() * 8;
        let mut needed = 0u32;
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                buf.as_mut_ptr().cast(),
                len as u32,
                &mut needed,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            // More may start before the next try.
            buf.resize((needed as usize + 64 * 1024) / 8, 0);
            continue;
        }
        if status.is_err() {
            return Vec::new();
        }
        return unsafe { parse(buf.as_ptr().cast(), len) };
    }
}

unsafe fn parse(base: *const u8, len: usize) -> Vec<Proc> {
    let mut list = Vec::with_capacity(400);
    let mut at = 0usize;
    while at + size_of::<Entry>() <= len {
        let e = unsafe { &*(base.add(at) as *const Entry) };
        if e.pid != 0 {
            let image = if e.image.Buffer.is_null() {
                "System".to_string()
            } else {
                String::from_utf16_lossy(unsafe {
                    std::slice::from_raw_parts(e.image.Buffer.0, e.image.Length as usize / 2)
                })
            };
            list.push(Proc {
                id: ProcId {
                    pid: e.pid as u32,
                    started: e.create_time as u64,
                },
                parent: e.parent as u32,
                session: e.session,
                image,
                cpu: (e.kernel_time + e.user_time) as u64,
                memory: e.private_working_set.max(0) as u64,
                io: (e.read_bytes + e.write_bytes).max(0) as u64,
            });
        }
        if e.next == 0 {
            break;
        }
        at += e.next as usize;
    }
    list
}

/// Every visible window and the process it shows.
pub fn windows() -> Vec<(HWND, u32)> {
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        if unsafe { IsWindowVisible(hwnd) }.as_bool() {
            // A Store app's window belongs to Windows' frame; the app is inside.
            let inside =
                unsafe { FindWindowExW(Some(hwnd), None, w!("Windows.UI.Core.CoreWindow"), None) };
            if let Some(pid) = process::window_pid(inside.unwrap_or(hwnd)) {
                unsafe { &mut *(data.0 as *mut Vec<(HWND, u32)>) }.push((hwnd, pid));
            }
        }
        true.into()
    }
    let mut found: Vec<(HWND, u32)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&raw mut found as isize));
    }
    found
}

/// Which of these still run.
pub fn alive(procs: &[ProcId]) -> Vec<ProcId> {
    let now: HashSet<ProcId> = processes(&mut Vec::new()).iter().map(|p| p.id).collect();
    procs.iter().filter(|p| now.contains(p)).copied().collect()
}

/// Windows' own: never ended, and what they start is an app of its own.
const SYSTEM: &[&str] = &[
    "system",
    "registry",
    "memory compression",
    "memcompression",
    "secure system",
    "smss",
    "csrss",
    "wininit",
    "winlogon",
    "userinit",
    "services",
    "lsass",
    "svchost",
    "dwm",
    "fontdrvhost",
    "explorer",
    "sihost",
    "ctfmon",
    "taskhostw",
    "runtimebroker",
    "applicationframehost",
    "shellhost",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "searchhost",
    "textinputhost",
    "lockapp",
    "logonui",
    "audiodg",
];

fn stem(image: &str) -> String {
    process::exe_stem(Path::new(image))
}

fn is_system(p: &Proc) -> bool {
    p.session == 0 || SYSTEM.contains(&stem(&p.image).as_str())
}

/// The process each one belongs to: the program that started it, and so on
/// up. A program with a window of its own is an app, whoever started it.
fn roots(list: &[Proc], windows: &HashSet<u32>) -> HashMap<u32, u32> {
    let by_pid: HashMap<u32, &Proc> = list.iter().map(|p| (p.id.pid, p)).collect();
    let parent = |p: &Proc| {
        let parent = *by_pid.get(&p.parent)?;
        // Started later: the real parent ended and its id was reused.
        if parent.id.started > p.id.started || is_system(parent) || is_system(p) {
            return None;
        }
        let own = windows.contains(&p.id.pid)
            && p.image != parent.image
            && stem(&p.image) != "msedgewebview2";
        (!own).then_some(parent)
    };
    list.iter()
        .map(|p| {
            let mut root = p;
            // Start times only go back, so this ends; the limit is a safety net.
            for _ in 0..64 {
                match parent(root) {
                    Some(up) if up.id.pid != root.id.pid => root = up,
                    _ => break,
                }
            }
            (p.id.pid, root.id.pid)
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct App {
    /// The program itself; Windows' own processes of one name share an entry.
    pub root: ProcId,
    pub procs: Vec<ProcId>,
    pub image: String,
    pub exe: Option<PathBuf>,
    /// Percent of the whole machine.
    pub cpu: f64,
    pub gpu: f64,
    pub memory: u64,
    /// Bytes per second.
    pub io: f64,
    pub can_end: bool,
    /// Has a window that can be asked to close.
    pub window: bool,
}

impl App {
    pub fn name(&self) -> String {
        match &self.exe {
            Some(exe) => process::app_name(exe),
            None => Path::new(&self.image)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default(),
        }
    }
}

/// Each process's CPU time and bytes so far.
type Used = HashMap<ProcId, (u64, u64)>;

/// CPU and disk activity are what was used since the last `read`.
#[derive(Default)]
pub struct Reader {
    buf: Vec<u64>,
    last: Option<(Instant, Used)>,
}

impl Reader {
    /// `gpu`: percent by pid.
    pub fn read(&mut self, gpu: &HashMap<u32, f64>, cores: usize) -> Vec<App> {
        let list = processes(&mut self.buf);
        let now = Instant::now();
        let used = list.iter().map(|p| (p.id, (p.cpu, p.io))).collect();
        let before = self.last.replace((now, used));
        let seconds = before
            .as_ref()
            .map_or(0.0, |(at, _)| now.duration_since(*at).as_secs_f64());
        let before = before.map(|(_, used)| used).unwrap_or_default();

        let shown = windows().into_iter().map(|(_, pid)| pid).collect();
        let mut apps = group(&list, &shown, std::process::id());
        let by_id: HashMap<ProcId, &Proc> = list.iter().map(|p| (p.id, p)).collect();
        for app in &mut apps {
            for id in &app.procs {
                app.gpu += gpu.get(&id.pid).copied().unwrap_or(0.0);
                if let Some(p) = by_id.get(id)
                    && seconds > 0.0
                {
                    // Not there last time: all it used, it used since.
                    let (cpu, io) = before.get(id).copied().unwrap_or_default();
                    app.cpu += p.cpu.saturating_sub(cpu) as f64
                        / (seconds * 1e7 * cores.max(1) as f64)
                        * 100.0;
                    app.io += p.io.saturating_sub(io) as f64 / seconds;
                }
            }
            app.cpu = app.cpu.min(100.0);
            app.gpu = app.gpu.min(100.0);
        }
        apps
    }
}

fn group(list: &[Proc], windows: &HashSet<u32>, own_pid: u32) -> Vec<App> {
    let roots = roots(list, windows);
    let by_pid: HashMap<u32, &Proc> = list.iter().map(|p| (p.id.pid, p)).collect();
    let mut apps: HashMap<(u32, String), App> = HashMap::new();
    for p in list {
        let root = by_pid[&roots[&p.id.pid]];
        let system = is_system(root);
        let key = if system {
            (0, root.image.to_lowercase())
        } else {
            (root.id.pid, String::new())
        };
        let app = apps.entry(key).or_insert_with(|| {
            let exe = process::exe_path(root.id.pid);
            App {
                can_end: !system
                    && root.id.pid != own_pid
                    && !hidden_windows_part(exe.as_deref(), windows.contains(&root.id.pid)),
                root: root.id,
                procs: Vec::new(),
                image: root.image.clone(),
                exe,
                cpu: 0.0,
                gpu: 0.0,
                memory: 0,
                io: 0.0,
                window: false,
            }
        });
        app.procs.push(p.id);
        app.window |= windows.contains(&p.id.pid);
        app.memory += p.memory;
        // Whatever it's grouped under, the island never ends itself.
        app.can_end &= p.id.pid != own_pid;
    }
    apps.into_values().collect()
}

/// A program from Windows' folder without a window is part of Windows, not
/// an app like Notepad. One whose file can't be known isn't ended either.
fn hidden_windows_part(exe: Option<&Path>, has_window: bool) -> bool {
    let Some(exe) = exe else { return true };
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let inside = exe
        .to_string_lossy()
        .to_lowercase()
        .starts_with(&format!("{}\\", root.to_lowercase()));
    inside && !has_window
}

/// Each process's share of the GPU: its busiest engine.
pub fn gpu_by_pid(instances: &[(String, f64)]) -> HashMap<u32, f64> {
    let mut by_pid: HashMap<u32, f64> = HashMap::new();
    for (name, value) in instances {
        // `pid_1234_luid_0x…_eng_3_engtype_3D`
        if *value > 0.0
            && let Some(pid) = name
                .strip_prefix("pid_")
                .and_then(|rest| rest.split('_').next())
                .and_then(|pid| pid.parse().ok())
        {
            let top = by_pid.entry(pid).or_default();
            *top = top.max(*value);
        }
    }
    by_pid
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, parent: u32, started: u64, image: &str) -> Proc {
        Proc {
            id: ProcId { pid, started },
            parent,
            session: 1,
            image: image.into(),
            cpu: 0,
            memory: 10,
            io: 0,
        }
    }

    #[test]
    fn processes_go_with_the_app_that_started_them() {
        let list = [
            p(10, 1, 1, "explorer.exe"),
            p(20, 10, 2, "code.exe"),
            p(21, 20, 3, "code.exe"),
            p(22, 21, 4, "node.exe"),
            // Another node, from a terminal: not the same app.
            p(30, 10, 2, "WindowsTerminal.exe"),
            p(31, 30, 3, "node.exe"),
            // Its parent ended, and a newer process has that id.
            p(40, 22, 1, "old.exe"),
        ];
        let r = roots(&list, &HashSet::from([20, 30]));
        assert_eq!((r[&22], r[&31], r[&40], r[&10]), (20, 30, 40, 10));
    }

    #[test]
    fn an_app_the_island_opened_is_not_the_island() {
        let list = [
            p(50, 1, 1, "island.exe"),
            p(51, 50, 2, "msedgewebview2.exe"),
            p(52, 50, 3, "notepad.exe"),
        ];
        let windows = HashSet::from([50, 51, 52]);
        let r = roots(&list, &windows);
        assert_eq!((r[&51], r[&52]), (50, 52));
        let apps = group(&list, &windows, 50);
        let island = apps.iter().find(|a| a.root.pid == 50).unwrap();
        assert!(!island.can_end);
        assert_eq!((island.procs.len(), island.memory), (2, 20));
    }

    #[test]
    fn windows_itself_is_never_ended() {
        let mut service = p(3, 1, 1, "someservice.exe");
        service.session = 0;
        let list = [
            p(10, 1, 1, "explorer.exe"),
            p(11, 1, 1, "svchost.exe"),
            p(12, 1, 1, "svchost.exe"),
            service,
        ];
        let apps = group(&list, &HashSet::from([10]), 999);
        assert!(apps.iter().all(|a| !a.can_end));
        // The two svchost are one entry.
        assert_eq!(apps.len(), 3);
        let windows = std::env::var("SystemRoot").unwrap();
        let tool = Path::new(&windows).join("System32\\notepad.exe");
        assert!(hidden_windows_part(Some(&tool), false));
        assert!(!hidden_windows_part(Some(&tool), true));
        assert!(hidden_windows_part(None, true));
    }

    #[test]
    fn gpu_share_is_the_busiest_engine() {
        let engines = [
            ("pid_7_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 12.0),
            ("pid_7_luid_0x0_0x1_phys_0_eng_3_engtype_Copy".into(), 4.0),
            ("pid_8_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 0.0),
        ];
        assert_eq!(gpu_by_pid(&engines), HashMap::from([(7, 12.0)]));
    }

    #[test]
    #[ignore = "reads this PC's processes; prints counts and times only"]
    fn what_a_refresh_costs() {
        let mut reader = Reader::default();
        for round in 0..6 {
            let start = Instant::now();
            let apps = reader.read(&HashMap::new(), 16);
            let procs: usize = apps.iter().map(|a| a.procs.len()).sum();
            println!(
                "read {round}: {} apps, {procs} processes, {} with a window, {} endable, {:?}",
                apps.len(),
                apps.iter().filter(|a| a.window).count(),
                apps.iter().filter(|a| a.can_end).count(),
                start.elapsed()
            );
        }
    }

    #[test]
    fn this_process_is_in_the_list() {
        let mut buf = Vec::new();
        let list = processes(&mut buf);
        let me = list.iter().find(|p| p.id.pid == std::process::id());
        assert!(me.is_some_and(|p| p.memory > 0 && p.id.started > 0));
    }
}
