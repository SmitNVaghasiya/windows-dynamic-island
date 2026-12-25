//! Fork: screen time. Looks every few seconds which app is in front, and
//! keeps every session on this PC for good (`log.rs`), so the history can be
//! used later. Private apps are never written; window titles only for the
//! apps picked in the settings.

mod log;
mod watch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Days, Local, NaiveDate};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Manager};

use self::log::{Front, Session, Tracker};
use super::{Provider, process};
use crate::hub::Hub;
use crate::settings::Settings;

pub const ID: &str = "screentime";
const ENABLED_KEY: &str = "module.screentime.enabled";
/// Both also in `src/modules/screentime/settings.ts`, with the same defaults.
const NEVER_KEY: &str = "screentime.never";
const NEVER_DEFAULT: &str = "WhatsApp, Instagram";
const TITLES_KEY: &str = "screentime.titles";
const TITLES_DEFAULT: &str = "Visual Studio Code, Windows Terminal";

const EVERY: Duration = Duration::from_secs(5);
/// A longer gap between two looks was sleep, not use.
const GAP_MS: i64 = 15_000;
/// Nobody is there after this long without input, unless something plays.
const AWAY_MS: u32 = 2 * 60_000;
/// How often the session going on is saved (looks).
const SAVE_EVERY: u32 = 12;
const WEEK: u64 = 7;

#[derive(Debug, Clone, PartialEq, Serialize)]
struct AppTime {
    name: String,
    exe: String,
    icon: Option<String>,
    ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct DayTime {
    date: String,
    ms: u64,
}

/// Mirrors `ScreenTimeState` in `src/modules/screentime/types.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
struct ScreenTimeState {
    /// Longest first.
    today: Vec<AppTime>,
    week: Vec<AppTime>,
    /// The last 7 days, oldest first.
    days: Vec<DayTime>,
}

/// Time per app (its name and exe) and day.
#[derive(Default)]
struct Totals(HashMap<NaiveDate, HashMap<(String, String), u64>>);

impl Totals {
    fn add(&mut self, s: &Session) {
        *self
            .0
            .entry(s.day())
            .or_default()
            .entry((s.app.clone(), s.exe.clone()))
            .or_default() += s.ms();
    }
}

struct Ctx {
    hub: Arc<Hub>,
    dir: PathBuf,
    watching: AtomicBool,
    totals: Mutex<Totals>,
    open: Mutex<Option<Session>>,
    /// Where the exes seen are, for their icons (not written to disk).
    exes: Mutex<HashMap<String, PathBuf>>,
}

impl Ctx {
    fn setting(&self, key: &str) -> Option<Value> {
        self.hub.app().state::<Settings>().get(key)
    }

    fn enabled(&self) -> bool {
        self.setting(ENABLED_KEY)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    /// The app in front, as it may be written; `None` for one never recorded.
    fn front(&self) -> Option<Front> {
        let seen = watch::in_front()?;
        let app = process::app_name(&seen.exe);
        let exe = seen.exe.file_name()?.to_string_lossy().to_string();
        let front = allowed(
            app,
            exe,
            &seen.title,
            &list(self.hub.app(), NEVER_KEY, NEVER_DEFAULT),
            &list(self.hub.app(), TITLES_KEY, TITLES_DEFAULT),
        )?;
        self.exes
            .lock()
            .unwrap()
            .insert(front.exe.clone(), seen.exe);
        Some(front)
    }

    fn icon(&self, exe: &str) -> Option<String> {
        let known = self.exes.lock().unwrap().get(exe).cloned();
        let path = known.or_else(|| {
            // From before this start: found if it runs now, looked for again if not.
            let path = process::find_exe(&process::exe_stem(Path::new(exe)))?;
            self.exes
                .lock()
                .unwrap()
                .insert(exe.to_string(), path.clone());
            Some(path)
        })?;
        process::app_icon(&path)
    }

    fn keep(&self, ended: impl IntoIterator<Item = Session>) {
        for session in ended {
            self.totals.lock().unwrap().add(&session);
            if let Err(e) = log::append(&self.dir, &session) {
                ::log::warn!("screen time: {e}");
            }
        }
    }

    fn publish(&self) {
        let today = Local::now().date_naive();
        let days: Vec<NaiveDate> = (0..WEEK)
            .rev()
            .filter_map(|i| today.checked_sub_days(Days::new(i)))
            .collect();
        let mut shown = Totals::default();
        {
            let totals = self.totals.lock().unwrap();
            for day in &days {
                if let Some(apps) = totals.0.get(day) {
                    shown.0.insert(*day, apps.clone());
                }
            }
        }
        if let Some(open) = self.open.lock().unwrap().as_ref() {
            shown.add(open);
        }
        let mut week: HashMap<(String, String), u64> = HashMap::new();
        for (app, ms) in shown.0.values().flatten() {
            *week.entry(app.clone()).or_default() += ms;
        }
        let apps = |times: HashMap<(String, String), u64>| {
            let mut apps: Vec<AppTime> = times
                .into_iter()
                .map(|((name, exe), ms)| AppTime {
                    icon: self.icon(&exe),
                    name,
                    exe,
                    ms,
                })
                .collect();
            apps.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.name.cmp(&b.name)));
            apps
        };
        let state = ScreenTimeState {
            days: days
                .iter()
                .map(|day| DayTime {
                    date: day.to_string(),
                    ms: shown.0.get(day).map_or(0, |apps| apps.values().sum()),
                })
                .collect(),
            today: apps(shown.0.remove(&today).unwrap_or_default()),
            week: apps(week),
        };
        self.hub.publish(ID, &state);
    }
}

/// "WhatsApp, Instagram" → lowercase words to look for.
fn words(list: &str) -> Vec<String> {
    list.split([',', ';', '\n'])
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn list(app: &AppHandle, key: &str, default: &str) -> Vec<String> {
    let value = app.state::<Settings>().get(key);
    words(value.as_ref().and_then(Value::as_str).unwrap_or(default))
}

/// Whether the app's name or exe has one of `words` in it.
fn is_one(words: &[String], exe: &str, name: &str) -> bool {
    let (exe, name) = (exe.to_lowercase(), name.to_lowercase());
    words.iter().any(|w| name.contains(w) || exe.contains(w))
}

/// An app of the "never record" list, by exe file name and display name.
/// Anything that writes down which apps were used asks this first, and leaves
/// no trace of a private one.
#[allow(dead_code)] // for the monitor's saved readings, on another branch
pub fn is_private(app: &AppHandle, exe: &str, name: &str) -> bool {
    is_one(&list(app, NEVER_KEY, NEVER_DEFAULT), exe, name)
}

/// What may be written about an app: nothing when it's one of `never`, its
/// title only when it's one of `titles`.
fn allowed(
    app: String,
    exe: String,
    title: &str,
    never: &[String],
    titles: &[String],
) -> Option<Front> {
    if is_one(never, &exe, &app) {
        return None;
    }
    // Claude Code and other tools put a moving sign in front of the title.
    let shown = title
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim_end();
    let lower = shown.to_lowercase();
    let title = (is_one(titles, &exe, &app)
        && !shown.is_empty()
        && !never.iter().any(|w| lower.contains(w)))
    .then(|| shown.to_string());
    Some(Front { app, exe, title })
}

/// When the person was last there, if they're away at `now`: no input for a
/// while and nothing playing. `played` is the last look at which something was.
fn away_since(
    now: DateTime<Local>,
    idle_ms: u32,
    played: Option<DateTime<Local>>,
) -> Option<DateTime<Local>> {
    if idle_ms < AWAY_MS || played == Some(now) {
        return None;
    }
    let input = now - chrono::Duration::milliseconds(idle_ms.into());
    Some(played.map_or(input, |p| p.max(input)))
}

fn run(ctx: Arc<Ctx>) {
    log::recover(&ctx.dir);
    let today = Local::now().date_naive();
    for day in (0..WEEK).filter_map(|i| today.checked_sub_days(Days::new(i))) {
        for session in log::read(&ctx.dir, day) {
            ctx.totals.lock().unwrap().add(&session);
        }
    }

    let mut tracker = Tracker::default();
    let mut last = Local::now();
    // Someone was there without touching anything: a video played.
    let mut played: Option<DateTime<Local>> = None;
    let mut looks = 0u32;
    loop {
        std::thread::sleep(EVERY);
        let now = Local::now();
        let gap = (now - std::mem::replace(&mut last, now)).num_milliseconds();
        if !(0..=GAP_MS).contains(&gap) {
            ctx.keep(tracker.close(None));
        }

        if !ctx.enabled() {
            ctx.keep(tracker.close(None));
        } else {
            let idle = watch::idle_ms();
            if idle >= AWAY_MS && watch::playing() {
                played = Some(now);
            }
            if let Some(since) = away_since(now, idle, played) {
                ctx.keep(tracker.close(Some(since)));
            } else if let Some(front) = ctx.front() {
                ctx.keep(tracker.see(now, front));
            } else {
                ctx.keep(tracker.close(None));
            }
        }

        // Written once a minute, and as soon as nothing is going on.
        if looks.is_multiple_of(SAVE_EVERY) || tracker.open.is_none() {
            log::save_open(&ctx.dir, tracker.open.as_ref());
        }
        looks = looks.wrapping_add(1);
        *ctx.open.lock().unwrap() = tracker.open.clone();
        if ctx.watching.load(Ordering::Relaxed) {
            ctx.publish();
        }
    }
}

#[derive(Default)]
pub struct ScreenTimeProvider {
    ctx: Mutex<Option<Arc<Ctx>>>,
}

impl Provider for ScreenTimeProvider {
    fn id(&self) -> &'static str {
        ID
    }

    fn start(self: Arc<Self>, hub: Arc<Hub>) {
        let dir = hub
            .app()
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("screen-time");
        let ctx = Arc::new(Ctx {
            hub,
            dir,
            watching: AtomicBool::new(false),
            totals: Mutex::default(),
            open: Mutex::default(),
            exes: Mutex::default(),
        });
        *self.ctx.lock().unwrap() = Some(ctx.clone());
        std::thread::spawn(move || run(ctx));
    }

    fn action(&self, action: &str, payload: Value) -> Result<Value, String> {
        let ctx = self
            .ctx
            .lock()
            .unwrap()
            .clone()
            .ok_or("screen time not started")?;
        match action {
            // The panel is on screen: keep it up to date.
            "watch" => {
                let on = payload.as_bool().unwrap_or(false);
                ctx.watching.store(on, Ordering::Relaxed);
                if on {
                    ctx.publish();
                }
            }
            "openFolder" => {
                std::fs::create_dir_all(&ctx.dir).map_err(|e| e.to_string())?;
                crate::settings::open_url(&ctx.dir.to_string_lossy());
            }
            _ => return Err(format!("{ID}: unknown action '{action}'")),
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn see(app: &str, exe: &str, title: &str) -> Option<Front> {
        allowed(
            app.into(),
            exe.into(),
            title,
            &words(NEVER_DEFAULT),
            &words(TITLES_DEFAULT),
        )
    }

    #[test]
    fn private_apps_are_never_recorded() {
        assert_eq!(see("WhatsApp", "WhatsApp.Root.exe", "Chats"), None);
        assert_eq!(see("Beta", "whatsapp.exe", ""), None);
        assert_eq!(see("Instagram", "Instagram.exe", ""), None);
    }

    #[test]
    fn titles_only_for_the_picked_apps() {
        let chrome = see("Google Chrome", "chrome.exe", "My bank").unwrap();
        assert_eq!(chrome.title, None);
        let code = see("Visual Studio Code", "Code.exe", "island - main.rs").unwrap();
        assert_eq!(code.title.as_deref(), Some("island - main.rs"));
        let terminal = "Windows Terminal Host";
        // The moving sign isn't a new title each time.
        assert_eq!(
            see(terminal, "WindowsTerminal.exe", "✳ island - fix"),
            see(terminal, "WindowsTerminal.exe", "⠂ island - fix")
        );
        let private = see(terminal, "WindowsTerminal.exe", "whatsapp export").unwrap();
        assert_eq!(private.title, None);
    }

    #[test]
    fn idle_stops_the_count_unless_something_plays() {
        let now = Local::now();
        let ago = |ms: u32| now - chrono::Duration::milliseconds(ms.into());
        assert_eq!(away_since(now, AWAY_MS - 1, None), None);
        assert_eq!(away_since(now, AWAY_MS, None), Some(ago(AWAY_MS)));
        assert_eq!(away_since(now, 600_000, Some(now)), None);
        // The video ended after the last input: there until then.
        assert_eq!(away_since(now, 600_000, Some(ago(5000))), Some(ago(5000)));
    }

    #[test]
    fn an_empty_list_matches_nothing() {
        assert!(words(" , ;").is_empty());
        assert!(allowed("WhatsApp".into(), "w.exe".into(), "", &[], &[]).is_some());
    }
}
