//! Fork: JSON files that survive a crash or a damaged file. Written to a
//! temporary file and swapped in; one that can't be read as JSON is kept
//! beside the new one as `<name>.bad`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::de::DeserializeOwned;

/// Files that exist but couldn't be read (another program held them): the
/// app runs without their content, so saving must not wipe it.
static UNREAD: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

/// The file's content, or `None` when there is none (or it's damaged).
pub fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    // A backup or antivirus tool may hold the file for a moment.
    let read = (0..5).find_map(|i| {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        match std::fs::read(path) {
            Ok(bytes) => Some(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(None),
            Err(_) => None,
        }
    });
    let Some(text) = read else {
        log::warn!("{} can't be read", path.display());
        UNREAD.lock().unwrap().push(path.to_path_buf());
        return None;
    };
    let text = text?;
    match serde_json::from_slice(&text) {
        Ok(value) => Some(value),
        Err(e) => {
            log::warn!("{} is damaged, kept as .bad: {e}", path.display());
            let _ = std::fs::copy(path, beside(path, ".bad"));
            None
        }
    }
}

/// Replaces the file in one go: it holds the old text or the new one, never half.
pub fn save(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut unread = UNREAD.lock().unwrap();
    if let Some(i) = unread.iter().position(|p| p == path) {
        std::fs::copy(path, beside(path, ".bad"))?;
        unread.remove(i);
    }
    drop(unread);
    let tmp = beside(path, ".tmp");
    let mut file = std::fs::File::create(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_is_kept_aside() {
        let dir = std::env::temp_dir().join(format!("island-disk-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(load::<Vec<u8>>(&path), None);

        save(&path, "[1,2]").unwrap();
        save(&path, "[1,2,3]").unwrap();
        assert_eq!(load(&path), Some(vec![1, 2, 3]));

        std::fs::write(&path, "[1,2").unwrap();
        assert_eq!(load::<Vec<u8>>(&path), None);
        save(&path, "[]").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("settings.json.bad")).unwrap(),
            "[1,2"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_locked_file_is_not_wiped() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("island-lock-{}", std::process::id()));
        let path = dir.join("shelf.json");
        save(&path, "[1]").unwrap();

        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert_eq!(load::<Vec<u8>>(&path), None);
        assert!(save(&path, "[]").is_err());
        drop(lock);

        save(&path, "[]").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[]");
        assert_eq!(
            std::fs::read_to_string(dir.join("shelf.json.bad")).unwrap(),
            "[1]"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
