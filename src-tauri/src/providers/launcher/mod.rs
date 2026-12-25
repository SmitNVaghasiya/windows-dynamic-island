//! Fork: the launcher. Apps, Windows' settings and tools, files (through the
//! Windows Search index), typed paths and sums. Nothing runs until the panel
//! asks: apps and settings are answered from memory, files by the index.

mod calc;
#[cfg(windows)]
mod index;
mod pages;
mod rank;
mod recent;
#[cfg(windows)]
mod shell;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Manager;

use super::{Provider, screentime};
use crate::hub::Hub;
use pages::{PAGES, TOOLS};
use rank::{score, typed_path};

pub const ID: &str = "launcher";

/// An app list older than this is read again when the panel opens.
const APPS_MAX_AGE: Duration = Duration::from_secs(5 * 60);
/// Apps, pages and tools shown for one query.
const MOST_QUICK: usize = 8;
const MOST_NAMES: usize = 8;
const MOST_CONTENTS: usize = 6;
/// Asked of the index, newest first; the best names among them are shown.
#[cfg(windows)]
const ASKED_NAMES: usize = 60;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    App,
    Setting,
    Tool,
    File,
    Folder,
    Answer,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    /// The folder of a file.
    pub detail: String,
    /// App id, page address, tool file, path or answer.
    pub target: String,
}

impl Item {
    fn new(
        kind: Kind,
        name: impl Into<String>,
        detail: impl Into<String>,
        target: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            name: name.into(),
            detail: detail.into(),
            target: target.into(),
        }
    }

    fn file(path: &str) -> Self {
        let (dir, name) = match path.rsplit_once('\\') {
            Some((dir, name)) if !name.is_empty() => (dir, name),
            // A whole drive.
            _ => ("", path),
        };
        let kind = if Path::new(path).is_dir() {
            Kind::Folder
        } else {
            Kind::File
        };
        Self::new(kind, name, dir, path)
    }
}

/// The number of the newest question, so an answer for older text is dropped.
#[derive(Default)]
struct Latest(AtomicU64);

impl Latest {
    /// `false` when a newer question has already come in.
    fn claim(&self, seq: u64) -> bool {
        self.0.fetch_max(seq, Ordering::SeqCst) <= seq
    }

    fn is_stale(&self, seq: u64) -> bool {
        self.0.load(Ordering::SeqCst) > seq
    }
}

#[derive(Default)]
struct Data {
    apps: Vec<(String, String)>,
    apps_read: Option<Instant>,
    recent: Vec<Item>,
    file: PathBuf,
}

#[derive(Default)]
pub struct LauncherProvider {
    data: Mutex<Data>,
    latest: Latest,
    hub: OnceLock<Arc<Hub>>,
}

/// What is answered at once: a path, a sum, apps, settings and tools.
fn quick(apps: &[(String, String)], query: &str) -> Vec<Item> {
    if let Some(path) = typed_path(query) {
        // A path is that file or nothing.
        return Path::new(&path)
            .exists()
            .then(|| Item::file(&path))
            .into_iter()
            .collect();
    }
    let of_apps = apps.iter().filter_map(|(name, id)| {
        // Also by the program's file name ("regedit").
        let program = id
            .rsplit_once('\\')
            .and_then(|(_, file)| score(file, query).filter(|s| *s <= 10).map(|s| s + 5));
        let s = score(name, query).into_iter().chain(program).min()?;
        Some((s, Item::new(Kind::App, name, "", id)))
    });
    let listed = |pages: &'static [pages::Page], kind| {
        pages.iter().filter_map(move |p| {
            let s = score(p.name, query).or_else(|| {
                let also = p.also.split(',').filter_map(|w| score(w, query)).min();
                also.map(|s| s + 5)
            })?;
            // An app of the same closeness stands first.
            Some((s + 1, Item::new(kind, p.name, "", p.address)))
        })
    };
    let mut all: Vec<(u32, Item)> = of_apps
        .chain(listed(PAGES, Kind::Setting))
        .chain(listed(TOOLS, Kind::Tool))
        .collect();
    all.sort_by_key(|(s, _)| *s);
    let answer = calc::eval(query).map(|v| Item::new(Kind::Answer, format!("= {v}"), "", v));
    answer
        .into_iter()
        .chain(all.into_iter().map(|(_, item)| item).take(MOST_QUICK))
        .collect()
}

/// Best names first; equals keep the index's order (newest first).
fn best_names(mut paths: Vec<String>, query: &str) -> Vec<String> {
    paths.sort_by_cached_key(|p| {
        let name = p.rsplit('\\').next().unwrap_or(p);
        score(name, query).unwrap_or(40)
    });
    paths.truncate(MOST_NAMES);
    paths
}

impl LauncherProvider {
    fn search(&self, query: &str) -> Vec<Item> {
        let data = self.data.lock().unwrap();
        if query.is_empty() {
            return data.recent.clone();
        }
        quick(&data.apps, query)
    }

    /// Files by name and, apart from them, by the words inside.
    fn files(&self, query: &str, seq: u64) -> Result<Value, String> {
        if !self.latest.claim(seq) || query.chars().count() < 2 || typed_path(query).is_some() {
            return Ok(Value::Null);
        }
        #[cfg(windows)]
        {
            let stale = || self.latest.is_stale(seq);
            let names = best_names(
                index::search(query, index::Within::Name, ASKED_NAMES, &stale)?,
                query,
            );
            if stale() {
                return Ok(Value::Null);
            }
            let inside = index::search(
                query,
                index::Within::Contents,
                MOST_CONTENTS + names.len(),
                &stale,
            )?;
            if stale() {
                return Ok(Value::Null);
            }
            let contents: Vec<Item> = inside
                .iter()
                .filter(|p| !names.contains(p))
                .take(MOST_CONTENTS)
                .map(|p| Item::file(p))
                .collect();
            let names: Vec<Item> = names.iter().map(|p| Item::file(p)).collect();
            Ok(json!({ "names": names, "contents": contents }))
        }
        #[cfg(not(windows))]
        Ok(Value::Null)
    }

    /// Reads the app list again when it is old.
    fn refresh(&self) {
        {
            let mut data = self.data.lock().unwrap();
            if data.apps_read.is_some_and(|t| t.elapsed() < APPS_MAX_AGE) {
                return;
            }
            // Claimed now, so a second opening doesn't read them too.
            data.apps_read = Some(Instant::now());
        }
        #[cfg(windows)]
        match shell::with_com(shell::apps) {
            Some(Ok(apps)) => self.data.lock().unwrap().apps = apps,
            other => {
                log::warn!("launcher: apps not listed: {:?}", other.map(|r| r.err()));
                self.data.lock().unwrap().apps_read = None;
            }
        }
    }

    /// Opens a result, or shows it in its folder. Only listed apps and pages
    /// and existing paths: text is never run as a command.
    fn open(&self, item: Item, reveal: bool) -> Result<(), String> {
        let target = item.target.as_str();
        let path = match item.kind {
            Kind::File | Kind::Folder => {
                let exists = Path::new(target).is_absolute() && Path::new(target).exists();
                exists.then(|| target.to_string())
            }
            Kind::App => {
                let data = self.data.lock().unwrap();
                let known =
                    data.apps.iter().any(|(_, id)| id == target) || data.recent.contains(&item);
                known.then(|| format!("shell:AppsFolder\\{target}"))
            }
            Kind::Setting => PAGES
                .iter()
                .any(|p| p.address == target)
                .then(|| target.to_string()),
            #[cfg(windows)]
            Kind::Tool => TOOLS
                .iter()
                .any(|p| p.address == target)
                .then(|| shell::system32(target)),
            _ => None,
        }
        .ok_or("It isn't there any more")?;
        #[cfg(windows)]
        if reveal {
            return match item.kind {
                Kind::File | Kind::Folder => shell::reveal(&path),
                _ => Err("Only files have a folder".into()),
            };
        } else {
            shell::open(&path)?;
        }
        #[cfg(not(windows))]
        let _ = (path, reveal);
        // An app screen time never records isn't listed here either.
        if item.kind == Kind::App
            && let Some(hub) = self.hub.get()
            && screentime::is_private(hub.app(), &item.target, &item.name)
        {
            return Ok(());
        }
        let mut data = self.data.lock().unwrap();
        let file = data.file.clone();
        recent::add(&mut data.recent, item, &file);
        Ok(())
    }
}

impl Provider for LauncherProvider {
    fn id(&self) -> &'static str {
        ID
    }

    fn start(self: Arc<Self>, hub: Arc<Hub>) {
        let dir = hub.app().path().app_data_dir();
        let mut data = self.data.lock().unwrap();
        data.file = dir
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("launcher-recent.json");
        data.recent = recent::load(&data.file);
        let _ = self.hub.set(hub.clone());
    }

    fn action(&self, action: &str, payload: Value) -> Result<Value, String> {
        let query = payload["query"].as_str().unwrap_or("").trim();
        match action {
            // The panel opened.
            "refresh" => self.refresh(),
            "search" => return Ok(json!(self.search(query))),
            "files" => return self.files(query, payload["seq"].as_u64().unwrap_or(0)),
            "open" | "reveal" => {
                let item: Item =
                    serde_json::from_value(payload["item"].clone()).map_err(|e| e.to_string())?;
                self.open(item, action == "reveal")?;
            }
            #[cfg(windows)]
            "indexing" => crate::settings::open_url("ms-settings:cortana-windowssearch"),
            _ => return Err(format!("launcher: unknown action '{action}'")),
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str) -> (String, String) {
        (name.into(), format!("id-{name}"))
    }

    #[test]
    fn a_sum_comes_first_then_apps_before_settings() {
        let found = quick(&[app("Sound Recorder"), app("Calculator")], "soun");
        assert_eq!(found[0].name, "Sound Recorder");
        assert!(
            found
                .iter()
                .any(|i| i.kind == Kind::Setting && i.name == "Sound")
        );
        assert_eq!(quick(&[], "6*7")[0].target, "42");
    }

    #[test]
    fn a_path_is_that_file_or_nothing() {
        let here = env!("CARGO_MANIFEST_DIR");
        assert_eq!(
            quick(&[app("x")], &format!("\"{here}\""))[0].kind,
            Kind::Folder
        );
        assert!(quick(&[app("x")], "C:\\no\\such\\thing").is_empty());
    }

    #[test]
    fn closer_names_come_before_newer_ones() {
        let paths = vec!["C:\\old report.txt".into(), "C:\\report.txt".into()];
        assert_eq!(best_names(paths, "report")[0], "C:\\report.txt");
    }

    #[test]
    fn an_answer_for_older_text_is_dropped() {
        let latest = Latest::default();
        assert!(latest.claim(5));
        assert!(!latest.is_stale(5));
        assert!(latest.claim(7));
        assert!(latest.is_stale(5));
        assert!(!latest.claim(6));
    }

    #[test]
    fn only_known_things_are_opened() {
        let provider = LauncherProvider::default();
        for item in [
            Item::new(Kind::App, "x", "", "not-listed"),
            Item::new(Kind::Setting, "x", "", "cmd.exe"),
            Item::new(Kind::File, "x", "", "calc.exe"),
            Item::new(Kind::Answer, "x", "", "42"),
        ] {
            assert!(provider.open(item, false).is_err());
        }
    }
}
