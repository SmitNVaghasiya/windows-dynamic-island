//! Fork: notes. One plain-text scratchpad in `notes.txt` in the app data
//! folder, saved shortly after typing stops, when the panel closes and when
//! the app quits.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::Manager;

use super::Provider;
use crate::hub::Hub;

pub const ID: &str = "notes";
const SAVE_AFTER: Duration = Duration::from_millis(500);

/// Writes happen under this lock, so there's never more than one at a time.
static PAD: Mutex<Pad> = Mutex::new(Pad {
    path: None,
    text: String::new(),
    seq: 0,
    unsaved: false,
});

struct Pad {
    path: Option<PathBuf>,
    /// What was typed last; only the file's content when `unsaved`.
    text: String,
    /// Number of the last change taken: actions may run out of order.
    seq: u64,
    unsaved: bool,
}

impl Pad {
    /// An error (never an empty text) when the file is there but can't be
    /// read, so that it isn't typed over.
    fn load(&self) -> Result<String, String> {
        if self.unsaved {
            return Ok(self.text.clone());
        }
        let path = self.path.as_deref().ok_or("notes not started")?;
        match std::fs::read_to_string(path) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(format!("{ID}: {e}")),
        }
    }

    /// Takes a change; `true` when a save has to be planned for it.
    fn set(&mut self, text: String, seq: u64) -> bool {
        if seq <= self.seq {
            return false;
        }
        self.seq = seq;
        self.text = text;
        !std::mem::replace(&mut self.unsaved, true)
    }

    fn flush(&mut self) {
        let Some(path) = self.path.as_deref().filter(|_| self.unsaved) else {
            return;
        };
        match crate::disk::save(path, &self.text) {
            Ok(()) => self.unsaved = false,
            // Tried again at the next change, panel close or quit.
            Err(e) => log::warn!("notes: {e}"),
        }
    }
}

/// Saves what isn't yet.
pub fn flush() {
    PAD.lock().unwrap().flush();
}

fn file_in(dir: &Path) -> PathBuf {
    dir.join("notes.txt")
}

#[derive(Default)]
pub struct NotesProvider;

impl Provider for NotesProvider {
    fn id(&self) -> &'static str {
        ID
    }

    fn start(self: Arc<Self>, hub: Arc<Hub>) {
        match hub.app().path().app_data_dir() {
            Ok(dir) => PAD.lock().unwrap().path = Some(file_in(&dir)),
            Err(e) => log::warn!("notes: {e}"),
        }
    }

    fn action(&self, action: &str, payload: Value) -> Result<Value, String> {
        match action {
            "load" => PAD.lock().unwrap().load().map(Value::String),
            // `{ text, seq }`, at every change.
            "set" => {
                let text = payload["text"].as_str().ok_or("notes: no text")?;
                let seq = payload["seq"].as_u64().ok_or("notes: no seq")?;
                if PAD.lock().unwrap().set(text.to_string(), seq) {
                    std::thread::spawn(|| {
                        std::thread::sleep(SAVE_AFTER);
                        flush();
                    });
                }
                Ok(Value::Null)
            }
            "flush" => {
                flush();
                Ok(Value::Null)
            }
            _ => Err(format!("{ID}: unknown action '{action}'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(dir: &Path) -> Pad {
        Pad {
            path: Some(file_in(dir)),
            text: String::new(),
            seq: 0,
            unsaved: false,
        }
    }

    #[test]
    fn the_last_change_is_saved_and_read_back() {
        let dir = std::env::temp_dir().join(format!("island-notes-{}", std::process::id()));
        let mut p = pad(&dir);
        assert_eq!(p.load().unwrap(), "");
        assert!(p.set("mil".into(), 1));
        // A save is planned already.
        assert!(!p.set("milk".into(), 3));
        // Older than what's there: ran late.
        assert!(!p.set("mi".into(), 2));
        assert_eq!(p.load().unwrap(), "milk");
        p.flush();
        assert_eq!(pad(&dir).load().unwrap(), "milk");
        assert!(p.set(String::new(), 4));
        p.flush();
        assert_eq!(pad(&dir).load().unwrap(), "");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_cant_be_read_is_no_empty_note() {
        let dir = std::env::temp_dir().join(format!("island-notes-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(file_in(&dir), [0xff, 0xfe, 0x00]).unwrap();
        assert!(pad(&dir).load().is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
