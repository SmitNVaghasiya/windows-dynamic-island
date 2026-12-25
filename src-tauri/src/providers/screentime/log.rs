//! The sessions of screen time: which app was in front from when to when, one
//! JSON line each in a file per day (`screen-time/2026-12-25.jsonl`). The day
//! files are never deleted: they're there to be read later.

use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Days, Local, NaiveDate};
use serde::{Deserialize, Serialize};

/// The session still going on, so a crash doesn't lose it.
const OPEN_FILE: &str = "open.json";

/// The app in front.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Front {
    pub app: String,
    /// File name only (`chrome.exe`), never its folder.
    pub exe: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub start: DateTime<Local>,
    pub end: DateTime<Local>,
    pub app: String,
    pub exe: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

impl Session {
    pub fn day(&self) -> NaiveDate {
        self.start.date_naive()
    }

    pub fn ms(&self) -> u64 {
        (self.end - self.start).num_milliseconds().max(0) as u64
    }

    fn is(&self, front: &Front) -> bool {
        self.app == front.app && self.exe == front.exe && self.title == front.title
    }
}

/// Turns looks at the app in front into sessions.
#[derive(Default)]
pub struct Tracker {
    pub open: Option<Session>,
}

impl Tracker {
    /// `front` is in use at `now`. Returns the sessions that ended by it.
    pub fn see(&mut self, now: DateTime<Local>, front: Front) -> Vec<Session> {
        let mut ended = Vec::new();
        if let Some(open) = &mut self.open {
            // The time since the last look belongs to the app seen then.
            open.end = now;
            while let Some(midnight) = midnight_after(open.start).filter(|m| *m < open.end) {
                let mut before = open.clone();
                before.end = midnight;
                open.start = midnight;
                ended.push(before);
            }
            if open.is(&front) {
                return ended;
            }
        }
        ended.extend(self.close(None));
        self.open = Some(Session {
            start: now,
            end: now,
            app: front.app,
            exe: front.exe,
            title: front.title,
        });
        ended
    }

    /// No app is in use any more, since `until` if that's known.
    pub fn close(&mut self, until: Option<DateTime<Local>>) -> Option<Session> {
        let mut open = self.open.take()?;
        if let Some(until) = until {
            open.end = open.end.min(until);
        }
        (open.end > open.start).then_some(open)
    }
}

fn midnight_after(t: DateTime<Local>) -> Option<DateTime<Local>> {
    t.date_naive()
        .checked_add_days(Days::new(1))?
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(Local)
        .earliest()
}

fn day_file(dir: &Path, day: NaiveDate) -> PathBuf {
    dir.join(format!("{}.jsonl", day.format("%Y-%m-%d")))
}

pub fn append(dir: &Path, session: &Session) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut line = serde_json::to_string(session)?;
    line.push('\n');
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(day_file(dir, session.day()))?
        .write_all(line.as_bytes())
}

/// A day's sessions; lines that can't be read are left out.
pub fn read(dir: &Path, day: NaiveDate) -> Vec<Session> {
    std::fs::read_to_string(day_file(dir, day))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

pub fn save_open(dir: &Path, open: Option<&Session>) {
    let path = dir.join(OPEN_FILE);
    let result = match open {
        Some(session) => serde_json::to_string(session)
            .map_err(Into::into)
            .and_then(|text| crate::disk::save(&path, &text)),
        None if path.exists() => std::fs::remove_file(&path),
        None => Ok(()),
    };
    if let Err(e) = result {
        log::warn!("screen time: {e}");
    }
}

/// Puts the session that was going on when the app last stopped in its day's
/// file, unless it got there already.
pub fn recover(dir: &Path) {
    if let Some(open) = crate::disk::load::<Session>(&dir.join(OPEN_FILE))
        && open.ms() > 0
        && !read(dir, open.day()).iter().any(|s| s.start == open.start)
        && let Err(e) = append(dir, &open)
    {
        // Kept for the next start.
        log::warn!("screen time: {e}");
        return;
    }
    save_open(dir, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    fn at(day: u32, h: u32, m: u32, s: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, day, h, m, s).unwrap()
    }

    fn front(app: &str) -> Front {
        Front {
            app: app.into(),
            exe: format!("{app}.exe"),
            title: None,
        }
    }

    #[test]
    fn a_session_lasts_until_another_app_is_in_front() {
        let mut t = Tracker::default();
        assert!(t.see(at(25, 14, 0, 0), front("chrome")).is_empty());
        assert!(t.see(at(25, 14, 0, 5), front("chrome")).is_empty());
        let ended = t.see(at(25, 14, 0, 10), front("code"));
        assert_eq!(ended.len(), 1);
        assert_eq!((ended[0].app.as_str(), ended[0].ms()), ("chrome", 10_000));
        // Seen once, then nothing: no time was measured.
        assert_eq!(t.close(None), None);
    }

    #[test]
    fn time_away_is_not_counted() {
        let mut t = Tracker::default();
        t.see(at(25, 14, 0, 0), front("code"));
        t.see(at(25, 14, 2, 0), front("code"));
        let s = t.close(Some(at(25, 14, 0, 30))).unwrap();
        assert_eq!(s.end, at(25, 14, 0, 30));
        t.see(at(25, 15, 0, 0), front("code"));
        assert_eq!(t.close(Some(at(25, 14, 0, 0))), None);
    }

    #[test]
    fn midnight_splits_a_session() {
        let mut t = Tracker::default();
        t.see(at(25, 23, 59, 58), front("code"));
        let ended = t.see(at(26, 0, 0, 3), front("code"));
        assert_eq!(ended.len(), 1);
        assert_eq!(
            (ended[0].day().to_string().as_str(), ended[0].ms()),
            ("2026-12-25", 2000)
        );
        let rest = t.close(None).unwrap();
        assert_eq!(
            (rest.day().to_string().as_str(), rest.ms()),
            ("2026-12-26", 3000)
        );
    }

    #[test]
    fn a_crash_keeps_the_open_session_once() {
        let dir = std::env::temp_dir().join(format!("island-time-{}", std::process::id()));
        let open = Session {
            start: at(25, 14, 0, 0),
            end: at(25, 14, 0, 0) + Duration::minutes(3),
            app: "Code".into(),
            exe: "Code.exe".into(),
            title: Some("island".into()),
        };
        save_open(&dir, Some(&open));
        recover(&dir);
        // Stopped again right after writing it, before `open.json` went.
        save_open(&dir, Some(&open));
        recover(&dir);
        assert_eq!(read(&dir, open.day()), [open]);
        assert!(!dir.join(OPEN_FILE).exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
