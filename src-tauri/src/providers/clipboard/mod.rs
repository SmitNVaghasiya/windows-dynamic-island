//! Clipboard history: whatever you copy (text, pictures, files) shows up in
//! the island for a moment, and the latest ones stay in a list to copy again,
//! drag into another app, keep on the shelf or ask Claude about. Screenshots
//! (Win+Shift+S, Print Screen, ShareX…) open the island with the picture.
//!
//! Privacy: only pinned entries are saved for good (see `pins.rs`). Other text
//! only lives in memory, and other pictures are files that are deleted at the
//! next start (dragging and attaching need a file). What password managers
//! mark as private is never read, and nothing is read while the module is off.

pub mod image;
mod os;
mod paste;
mod pins;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use base64::Engine;
use serde::Serialize;
use serde_json::Value;
use tauri::Manager;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

use self::image::Picture;
use self::os::{Clip, Copied, Payload};
use super::{Provider, now_ms, screentime};
use crate::hub::Hub;
use crate::i18n;
use crate::settings::Settings;

pub const ID: &str = "clipboard";
const ENABLED_KEY: &str = "module.clipboard.enabled";
const MAX_ITEMS: usize = 20;
const MAX_PICTURES: usize = 8;
const PREVIEW_CHARS: usize = 300;
const THUMB_SIDE: u32 = 240;
const POLL: Duration = Duration::from_millis(250);
/// Apps put several formats on the clipboard one after the other.
const SETTLE: Duration = Duration::from_millis(120);
/// A busy clipboard is retried this many times before the copy is skipped.
const READ_ATTEMPTS: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Text,
    Image,
    Files,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemView {
    id: u64,
    kind: Kind,
    /// Text: its start, on one line.
    preview: Option<String>,
    chars: Option<usize>,
    /// Pictures: a small PNG (data URL), the full size and the file.
    thumb: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    path: Option<String>,
    /// Files: their names.
    names: Vec<String>,
    screenshot: bool,
    /// App that copied it.
    source: Option<String>,
    copied_at: u64,
    /// Copied again from the island itself: no "copied" pill for it.
    quiet: bool,
    /// Saved to disk and never pruned.
    pinned: bool,
}

enum Content {
    Text(String),
    Picture { path: PathBuf, fingerprint: u64 },
    Files(Vec<PathBuf>),
}

struct Entry {
    view: ItemView,
    content: Content,
}

#[derive(Serialize)]
struct State {
    items: Vec<ItemView>,
}

struct Ctx {
    hub: Arc<Hub>,
    dir: PathBuf,
    entries: Mutex<Vec<Entry>>,
    next_id: AtomicU64,
    /// Pins that couldn't be loaded, kept in the file.
    unloaded: Vec<pins::Saved>,
}

impl Ctx {
    fn publish(&self) {
        let items = self
            .entries
            .lock()
            .unwrap()
            .iter()
            .map(|e| e.view.clone())
            .collect();
        self.hub.publish(ID, &State { items });
    }

    fn enabled(&self) -> bool {
        self.hub
            .app()
            .state::<Settings>()
            .get(ENABLED_KEY)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    /// Forgets everything but the pins. True if there was something.
    fn clear(&self) -> bool {
        forget_unpinned(&mut self.entries.lock().unwrap())
    }

    /// Call with `entries` locked, so two saves never run at once.
    fn save_pins(&self, entries: &[Entry]) -> Result<(), String> {
        pins::save(&self.dir, entries, &self.unloaded)
            .inspect_err(|e| log::warn!("clipboard: can't save pins: {e}"))
    }

    fn pin(&self, id: u64) -> Result<(), String> {
        let mut entries = self.entries.lock().unwrap();
        let i = entries
            .iter()
            .position(|e| e.view.id == id)
            .ok_or("no such item")?;
        // A pin is written to disk: not the name of an app that's never recorded.
        let source = &mut entries[i].view.source;
        if source
            .as_deref()
            .is_some_and(|s| screentime::is_private(self.hub.app(), "", s))
        {
            *source = None;
        }
        entries[i].view.pinned ^= true;
        if let Err(e) = self.save_pins(&entries) {
            entries[i].view.pinned ^= true;
            return Err(e);
        }
        drop(entries);
        self.publish();
        Ok(())
    }

    fn search(&self, query: &str) -> Vec<u64> {
        search(&self.entries.lock().unwrap(), query)
    }

    fn add(&self, copied: Copied, quiet: bool) {
        // Copying something already in the list moves it to the top (same id,
        // so the UI keeps its row).
        let same = |e: &Entry| match (&e.content, &copied.clip) {
            (Content::Text(a), Clip::Text(b)) => a == b,
            (Content::Files(a), Clip::Files(b)) => a == b,
            (Content::Picture { fingerprint, .. }, Clip::Picture(p)) => {
                *fingerprint == image::fingerprint(p)
            }
            _ => false,
        };
        let existing = {
            let mut entries = self.entries.lock().unwrap();
            entries.iter().position(same).map(|i| entries.remove(i))
        };
        let mut entry = match existing {
            Some(mut entry) => {
                entry.view.screenshot |= copied.screenshot;
                // Copied again from the island: it still comes from the original app.
                if !copied.own {
                    entry.view.source = copied.source.or(entry.view.source);
                }
                entry
            }
            None => {
                let id = self.next_id.fetch_add(1, Ordering::Relaxed);
                match new_entry(&self.dir, id, copied) {
                    Some(entry) => entry,
                    None => return,
                }
            }
        };
        entry.view.copied_at = now_ms();
        entry.view.quiet = quiet;

        let pinned = entry.view.pinned;
        let mut entries = self.entries.lock().unwrap();
        entries.insert(0, entry);
        prune(&mut entries);
        if pinned {
            let _ = self.save_pins(&entries);
        }
        drop(entries);
        self.publish();
    }

    fn find<T>(&self, id: u64, f: impl FnOnce(&Entry) -> T) -> Result<T, String> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .find(|e| e.view.id == id)
            .map(f)
            .ok_or_else(|| "no such item".into())
    }

    /// Puts an item back on the clipboard.
    fn copy(&self, id: u64) -> Result<(), String> {
        enum Owned {
            Text(String),
            Picture(PathBuf),
            Files(Vec<PathBuf>),
        }
        let content = self.find(id, |e| match &e.content {
            Content::Text(t) => Owned::Text(t.clone()),
            Content::Picture { path, .. } => Owned::Picture(path.clone()),
            Content::Files(p) => Owned::Files(p.clone()),
        })?;
        let win = self
            .hub
            .app()
            .get_webview_window(crate::window::ISLAND_LABEL)
            .ok_or("no island window")?;
        let owner = HWND(win.hwnd().map_err(|e| e.to_string())?.0);
        match content {
            Owned::Text(text) => os::write(owner, Payload::Text(&text)),
            Owned::Files(paths) => os::write(owner, Payload::Files(&paths)),
            Owned::Picture(path) => {
                let png = std::fs::read(&path).map_err(|e| e.to_string())?;
                let picture = image::decode_png(&png).ok_or("unreadable picture")?;
                os::write(
                    owner,
                    Payload::Picture {
                        picture: &picture,
                        png: &png,
                    },
                )
            }
        }
    }

    fn remove(&self, id: u64) {
        let removed = {
            let mut entries = self.entries.lock().unwrap();
            let removed = entries
                .iter()
                .position(|e| e.view.id == id)
                .map(|i| entries.remove(i));
            if removed.as_ref().is_some_and(|e| e.view.pinned) {
                let _ = self.save_pins(&entries);
            }
            removed
        };
        if let Some(entry) = removed {
            delete_file(entry);
            self.publish();
        }
    }

    /// Files to drag out of the island.
    fn paths(&self, id: u64) -> Result<Vec<PathBuf>, String> {
        self.find(id, |e| match &e.content {
            Content::Picture { path, .. } => Ok(vec![path.clone()]),
            Content::Files(paths) => Ok(paths.clone()),
            Content::Text(_) => Err("text can't be dragged".to_string()),
        })?
    }

    /// Lasting files for the shelf: the files themselves, or the picture saved
    /// to the Screenshots folder (reusing the copy Snipping Tool saved, if any).
    fn keep(&self, id: u64) -> Result<Vec<String>, String> {
        let (content, view) = self.find(id, |e| {
            let content = match &e.content {
                Content::Picture { path, .. } => Ok(path.clone()),
                Content::Files(paths) => Err(paths.clone()),
                Content::Text(_) => Ok(PathBuf::new()),
            };
            (content, e.view.clone())
        })?;
        let picture = match content {
            Err(files) => {
                return Ok(files
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect());
            }
            Ok(p) if p.as_os_str().is_empty() => return Err("text can't go on the shelf".into()),
            Ok(p) => p,
        };
        let folder = screenshots_folder().ok_or("no Pictures folder")?;
        let copied = UNIX_EPOCH + Duration::from_millis(view.copied_at);
        let size = view.width.zip(view.height).unwrap_or_default();
        if view.screenshot
            && let Some(saved) = os::saved_screenshot(&folder, copied, size)
        {
            return Ok(vec![saved.to_string_lossy().to_string()]);
        }
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let name = format!(
            "{} {}.png",
            i18n::t(self.hub.app(), "clipboard.fileName"),
            chrono::Local::now().format("%Y-%m-%d %H.%M.%S")
        );
        let target = folder.join(name);
        std::fs::copy(&picture, &target).map_err(|e| e.to_string())?;
        Ok(vec![target.to_string_lossy().to_string()])
    }

    fn text(&self, id: u64) -> Result<String, String> {
        self.find(id, |e| match &e.content {
            Content::Text(t) => Ok(t.clone()),
            _ => Err("not text".to_string()),
        })?
    }
}

fn new_entry(dir: &Path, id: u64, copied: Copied) -> Option<Entry> {
    let mut view = ItemView {
        id,
        kind: Kind::Text,
        preview: None,
        chars: None,
        thumb: None,
        width: None,
        height: None,
        path: None,
        names: Vec::new(),
        screenshot: copied.screenshot,
        source: copied.source,
        copied_at: 0,
        quiet: false,
        pinned: false,
    };
    let content = match copied.clip {
        Clip::Text(text) => {
            view.preview = Some(preview(&text));
            view.chars = Some(text.chars().count());
            Content::Text(text)
        }
        Clip::Files(paths) => {
            view.kind = Kind::Files;
            view.names = paths
                .iter()
                .map(|p| {
                    p.file_name()
                        .map_or_else(|| p.to_string_lossy(), |n| n.to_string_lossy())
                        .to_string()
                })
                .collect();
            Content::Files(paths)
        }
        Clip::Picture(picture) => {
            view.kind = Kind::Image;
            let path = dir.join(format!("clip-{id}.png"));
            // A pinned picture being reloaded is already on disk.
            let saved = if path.exists() {
                Ok(())
            } else {
                image::encode_png(&picture)
                    .and_then(|png| std::fs::write(&path, png).map_err(|e| e.to_string()))
            };
            if let Err(e) = saved {
                log::warn!("clipboard: can't save picture: {e}");
                return None;
            }
            view.thumb = thumb_url(&picture);
            view.width = Some(picture.width);
            view.height = Some(picture.height);
            view.path = Some(path.to_string_lossy().to_string());
            Content::Picture {
                path,
                fingerprint: image::fingerprint(&picture),
            }
        }
    };
    Some(Entry { view, content })
}

/// Drops the oldest unpinned entries over the limits. Pins don't count.
fn prune(entries: &mut Vec<Entry>) {
    let (mut items, mut pictures) = (0, 0);
    let mut kept = Vec::with_capacity(entries.len());
    for e in entries.drain(..) {
        let is_picture = matches!(e.content, Content::Picture { .. });
        let fits = items < MAX_ITEMS && (!is_picture || pictures < MAX_PICTURES);
        if !e.view.pinned && fits {
            items += 1;
            pictures += is_picture as usize;
        }
        if e.view.pinned || fits {
            kept.push(e);
        } else {
            delete_file(e);
        }
    }
    *entries = kept;
}

fn forget_unpinned(entries: &mut Vec<Entry>) -> bool {
    let before = entries.len();
    let (kept, dropped): (Vec<_>, Vec<_>) = entries.drain(..).partition(|e| e.view.pinned);
    dropped.into_iter().for_each(delete_file);
    *entries = kept;
    entries.len() != before
}

/// Ids of the entries holding `query` (any case) in their whole text, file
/// paths or source app.
fn search(entries: &[Entry], query: &str) -> Vec<u64> {
    let query = query.to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&query);
    entries
        .iter()
        .filter(|e| {
            e.view.source.as_deref().is_some_and(has)
                || match &e.content {
                    Content::Text(text) => has(text),
                    Content::Files(paths) => paths.iter().any(|p| has(&p.to_string_lossy())),
                    Content::Picture { .. } => false,
                }
        })
        .map(|e| e.view.id)
        .collect()
}

fn delete_file(entry: Entry) {
    if let Content::Picture { path, .. } = entry.content {
        let _ = std::fs::remove_file(path);
    }
}

/// One line: whitespace runs collapsed, at most `PREVIEW_CHARS` characters.
fn preview(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
        if out.chars().count() >= PREVIEW_CHARS {
            return out.chars().take(PREVIEW_CHARS).collect();
        }
    }
    out
}

fn thumb_url(picture: &Picture) -> Option<String> {
    let png = image::encode_png(&image::thumbnail(picture, THUMB_SIDE)).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

/// `Pictures\Screenshots` (where Windows saves screenshots).
fn screenshots_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_Pictures, FOLDERID_Screenshots, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };
    let known = |id| unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let out = path.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(path.0 as *const _));
        out
    };
    known(&FOLDERID_Screenshots)
        .or_else(|| known(&FOLDERID_Pictures).map(|p| p.join("Screenshots")))
}

/// The clipboard's text, if it holds text (plugins' `clipboard.readText`).
/// What password managers mark as private reads as nothing.
pub fn read_text() -> Result<Option<String>, String> {
    Ok(match os::read()? {
        Some(Copied {
            clip: Clip::Text(text),
            ..
        }) => Some(text),
        _ => None,
    })
}

/// Puts text on the clipboard (plugins' `clipboard.writeText`).
pub fn write_text(app: &tauri::AppHandle, text: &str) -> Result<(), String> {
    let win = app
        .get_webview_window(crate::window::ISLAND_LABEL)
        .ok_or("no island window")?;
    let owner = HWND(win.hwnd().map_err(|e| e.to_string())?.0);
    os::write(owner, Payload::Text(text))
}

fn watch(ctx: Arc<Ctx>) {
    // `None`: nothing read since start (or since the module was turned on);
    // what's on the clipboard then is listed without the "copied" pill.
    let mut seen: Option<u32> = None;
    let mut failures = 0;
    loop {
        std::thread::sleep(POLL);
        if !ctx.enabled() {
            if ctx.clear() {
                ctx.publish();
            }
            seen = None;
            continue;
        }
        let seq = unsafe { GetClipboardSequenceNumber() };
        if seen == Some(seq) {
            continue;
        }
        std::thread::sleep(SETTLE);
        if unsafe { GetClipboardSequenceNumber() } != seq {
            continue;
        }
        let first = seen.is_none();
        match os::read() {
            Ok(copied) => {
                seen = Some(seq);
                failures = 0;
                if let Some(copied) = copied {
                    let quiet = first || copied.own;
                    ctx.add(copied, quiet);
                }
            }
            Err(e) => {
                failures += 1;
                if failures >= READ_ATTEMPTS {
                    log::debug!("clipboard: {e}");
                    seen = Some(seq);
                    failures = 0;
                }
            }
        }
    }
}

#[derive(Default)]
pub struct ClipboardProvider {
    ctx: Mutex<Option<Arc<Ctx>>>,
}

impl Provider for ClipboardProvider {
    fn id(&self) -> &'static str {
        ID
    }

    fn start(self: Arc<Self>, hub: Arc<Hub>) {
        let dir = hub
            .app()
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir())
            .join("clipboard");
        // Keeps the pins and removes the rest of the previous run.
        let loaded = pins::load(&dir);
        let ctx = Arc::new(Ctx {
            hub,
            dir,
            entries: Mutex::new(loaded.entries),
            next_id: AtomicU64::new(loaded.next_id),
            unloaded: loaded.unloaded,
        });
        *self.ctx.lock().unwrap() = Some(ctx.clone());
        ctx.publish();
        std::thread::spawn(move || watch(ctx));
    }

    fn action(&self, action: &str, payload: Value) -> Result<Value, String> {
        let ctx = self
            .ctx
            .lock()
            .unwrap()
            .clone()
            .ok_or("clipboard not started")?;
        let id = || {
            payload
                .as_u64()
                .ok_or_else(|| "missing item id".to_string())
        };
        match action {
            "copy" => ctx.copy(id()?)?,
            // False: it's on the clipboard, but the window didn't take the focus.
            "paste" => {
                ctx.copy(id()?)?;
                return Ok(Value::Bool(paste::into_last_window()));
            }
            "pin" => ctx.pin(id()?)?,
            "search" => {
                let query = payload["query"].as_str().unwrap_or_default();
                return Ok(ctx.search(query).into());
            }
            "remove" => ctx.remove(id()?),
            "clear" => {
                ctx.clear();
                ctx.publish();
            }
            // Drag a picture or files out to any app.
            "drag" => crate::providers::shelf::start_drag(ctx.hub.app(), ctx.paths(id()?)?, || {}),
            "open" => {
                if let Some(path) = ctx.paths(id()?)?.first() {
                    crate::settings::open_url(&path.to_string_lossy());
                }
            }
            "keep" => return serde_json::to_value(ctx.keep(id()?)?).map_err(|e| e.to_string()),
            // The whole text (the list only carries a preview).
            "text" => return Ok(Value::String(ctx.text(id()?)?)),
            _ => return Err(format!("{ID}: unknown action '{action}'")),
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews() {
        assert_eq!(preview("  hello \n\n  world\t!  "), "hello world !");
        let long = "word ".repeat(200);
        assert_eq!(preview(&long).chars().count(), PREVIEW_CHARS);
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("island-clip-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entry(dir: &Path, id: u64, clip: Clip, pinned: bool) -> Entry {
        let copied = Copied {
            clip,
            source: None,
            screenshot: false,
            own: false,
        };
        let mut entry = new_entry(dir, id, copied).unwrap();
        entry.view.pinned = pinned;
        entry
    }

    fn picture(shade: u8) -> Clip {
        Clip::Picture(Picture {
            width: 2,
            height: 2,
            rgba: [shade, shade, shade, 255].repeat(4),
        })
    }

    fn ids(entries: &[Entry]) -> Vec<u64> {
        entries.iter().map(|e| e.view.id).collect()
    }

    #[test]
    fn pins_are_never_pruned_or_cleared() {
        let dir = temp("prune");
        // Newest first: more than the limits, then two old pins.
        let mut entries: Vec<Entry> = (0..MAX_PICTURES as u64 + 2)
            .map(|i| entry(&dir, i, picture(i as u8), false))
            .chain((100..130).map(|i| entry(&dir, i, Clip::Text(i.to_string()), false)))
            .chain([
                entry(&dir, 200, Clip::Text("pinned".into()), true),
                entry(&dir, 201, picture(201), true),
            ])
            .collect();
        prune(&mut entries);
        assert_eq!(entries.len(), MAX_ITEMS + 2);
        let pictures = entries.iter().filter(|e| e.view.kind == Kind::Image);
        assert_eq!(pictures.count(), MAX_PICTURES + 1);
        assert!(!dir.join(format!("clip-{MAX_PICTURES}.png")).exists());

        assert!(forget_unpinned(&mut entries));
        assert_eq!(ids(&entries), [200, 201]);
        assert!(dir.join("clip-201.png").exists() && !dir.join("clip-0.png").exists());
        assert!(!forget_unpinned(&mut entries));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pins_survive_a_restart() {
        let dir = temp("reload");
        let entries = [
            entry(&dir, 1, Clip::Text("secret draft".into()), false),
            entry(&dir, 2, picture(2), false),
            entry(&dir, 3, Clip::Text("kept".into()), true),
            entry(&dir, 4, picture(4), true),
            entry(&dir, 5, Clip::Files(vec!["a.txt".into()]), true),
        ];
        pins::save(&dir, &entries, &[]).unwrap();
        let json = std::fs::read_to_string(dir.join("pinned.json")).unwrap();
        assert!(!json.contains("secret draft"));

        let loaded = pins::load(&dir);
        assert_eq!(ids(&loaded.entries), [3, 4, 5]);
        assert!(loaded.entries.iter().all(|e| e.view.pinned && e.view.quiet));
        assert_eq!(loaded.next_id, 6);
        assert!(dir.join("clip-4.png").exists() && !dir.join("clip-2.png").exists());
        assert!(loaded.entries[1].view.thumb.is_some());

        // A damaged list deletes no picture, not even after the next pin.
        std::fs::write(dir.join("pinned.json"), "[").unwrap();
        assert!(pins::load(&dir).entries.is_empty());
        pins::save(&dir, &[], &[]).unwrap();
        pins::load(&dir);
        assert!(dir.join("bad-clip-4.png").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn searches_the_whole_text() {
        let dir = temp("search");
        let long = format!("{}Needle at the end", "word ".repeat(200));
        let entries = [
            entry(&dir, 1, Clip::Text(long), false),
            entry(&dir, 2, Clip::Files(vec![r"C:\x\Report.pdf".into()]), false),
        ];
        assert!(!entries[0].view.preview.as_ref().unwrap().contains("Needle"));
        assert_eq!(search(&entries, "needle"), [1]);
        assert_eq!(search(&entries, "REPORT"), [2]);
        assert!(search(&entries, "absent").is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
