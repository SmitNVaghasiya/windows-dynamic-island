//! Fork: pinned entries are the only ones saved to disk (`pinned.json`, their
//! pictures beside it), so they survive a restart.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::os::{Clip, Copied};
use super::{Content, Entry, image, new_entry};

const FILE: &str = "pinned.json";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    id: u64,
    content: SavedContent,
    screenshot: bool,
    source: Option<String>,
    copied_at: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SavedContent {
    Text(String),
    /// The pixels are in `clip-{id}.png`.
    Picture,
    Files(Vec<std::path::PathBuf>),
}

fn picture_name(id: u64) -> String {
    format!("clip-{id}.png")
}

/// Writes the pinned entries. `unloaded` are pins whose picture couldn't be
/// read at start: they stay in the file.
pub(super) fn save(dir: &Path, entries: &[Entry], unloaded: &[Saved]) -> Result<(), String> {
    let pinned: Vec<Saved> = entries
        .iter()
        .filter(|e| e.view.pinned)
        .map(|e| Saved {
            id: e.view.id,
            content: match &e.content {
                Content::Text(text) => SavedContent::Text(text.clone()),
                Content::Picture { .. } => SavedContent::Picture,
                Content::Files(paths) => SavedContent::Files(paths.clone()),
            },
            screenshot: e.view.screenshot,
            source: e.view.source.clone(),
            copied_at: e.view.copied_at,
        })
        .collect();
    let all: Vec<&Saved> = pinned.iter().chain(unloaded).collect();
    let text = serde_json::to_string(&all).map_err(|e| e.to_string())?;
    crate::disk::save(&dir.join(FILE), &text).map_err(|e| e.to_string())
}

pub(super) struct Loaded {
    pub entries: Vec<Entry>,
    pub unloaded: Vec<Saved>,
    /// Above every id in use, so a new picture never overwrites an old one.
    pub next_id: u64,
}

/// Reads the pins and deletes what's left of the previous run's unpinned
/// entries. Nothing is deleted when the list exists but can't be read.
pub(super) fn load(dir: &Path) -> Loaded {
    let _ = std::fs::create_dir_all(dir);
    let file = dir.join(FILE);
    let saved: Option<Vec<Saved>> = crate::disk::load(&file);
    let readable = saved.is_some() || !file.exists();
    // Damaged, not just held by another program: the next save replaces it.
    let damaged = !readable && std::fs::read(&file).is_ok();
    let saved = saved.unwrap_or_default();

    let keep: Vec<String> = saved
        .iter()
        .filter(|s| matches!(s.content, SavedContent::Picture))
        .map(|s| picture_name(s.id))
        .collect();
    let mut next_id = saved.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    for found in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = found.file_name().to_string_lossy().to_string();
        let Some(id) = name
            .strip_prefix("clip-")
            .and_then(|n| n.strip_suffix(".png"))
            .and_then(|n| n.parse::<u64>().ok())
        else {
            continue;
        };
        if readable && !keep.contains(&name) {
            let _ = std::fs::remove_file(found.path());
        } else if damaged {
            let _ = std::fs::rename(found.path(), dir.join(format!("bad-{name}")));
        } else {
            next_id = next_id.max(id + 1);
        }
    }

    let mut entries = Vec::new();
    let mut unloaded = Vec::new();
    for s in saved {
        let clip = match &s.content {
            SavedContent::Text(text) => Some(Clip::Text(text.clone())),
            SavedContent::Files(paths) => Some(Clip::Files(paths.clone())),
            SavedContent::Picture => std::fs::read(dir.join(picture_name(s.id)))
                .ok()
                .and_then(|png| image::decode_png(&png))
                .map(Clip::Picture),
        };
        let entry = clip.and_then(|clip| {
            let copied = Copied {
                clip,
                source: s.source.clone(),
                screenshot: s.screenshot,
                own: false,
            };
            new_entry(dir, s.id, copied)
        });
        match entry {
            Some(mut entry) => {
                entry.view.pinned = true;
                entry.view.copied_at = s.copied_at;
                entry.view.quiet = true;
                entries.push(entry);
            }
            // A picture that's gone for good is dropped.
            None if dir.join(picture_name(s.id)).exists() => unloaded.push(s),
            None => {}
        }
    }
    Loaded {
        entries,
        unloaded,
        next_id,
    }
}
