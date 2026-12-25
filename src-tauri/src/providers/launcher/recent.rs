//! What was opened from the launcher, the last first: shown while the box is
//! empty. Kept in `launcher-recent.json`.

use std::path::Path;

use super::Item;

pub const MOST: usize = 10;

pub fn load(path: &Path) -> Vec<Item> {
    crate::disk::load(path).unwrap_or_default()
}

/// Puts `item` first (once) and saves the list.
pub fn add(list: &mut Vec<Item>, item: Item, path: &Path) {
    list.retain(|other| !(other.kind == item.kind && other.target == item.target));
    list.insert(0, item);
    list.truncate(MOST);
    if let Ok(text) = serde_json::to_string(list)
        && let Err(e) = crate::disk::save(path, &text)
    {
        log::warn!("recent launches not saved: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::super::Kind;
    use super::*;

    #[test]
    fn the_last_opened_is_first_once_and_ten_are_kept() {
        let dir = std::env::temp_dir().join(format!("island-recent-{}", std::process::id()));
        let path = dir.join("recent.json");
        let app = |n: usize| Item::new(Kind::App, format!("App {n}"), "", format!("id{n}"));
        let mut list = Vec::new();
        for n in (0..14).chain([9]) {
            add(&mut list, app(n), &path);
        }
        assert_eq!(list.len(), MOST);
        assert_eq!(list[..3], [app(9), app(13), app(12)]);
        assert_eq!(load(&path), list);
        let _ = std::fs::remove_dir_all(dir);
    }
}
