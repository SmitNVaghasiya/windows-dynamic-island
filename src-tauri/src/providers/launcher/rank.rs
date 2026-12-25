//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.

/// How well `name` matches `query` (lower is better), or `None`.
pub fn score(name: &str, query: &str) -> Option<u32> {
    let (name, query) = (name.to_lowercase(), query.trim().to_lowercase());
    if query.is_empty() {
        return None;
    }
    if name == query {
        return Some(0);
    }
    if name.starts_with(&query) {
        return Some(10);
    }
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let asked: Vec<&str> = query.split_whitespace().collect();
    if asked.iter().all(|q| words.iter().any(|w| w.starts_with(q))) {
        return Some(20);
    }
    let initials: String = words.iter().filter_map(|w| w.chars().next()).collect();
    if query.chars().count() > 1 && initials.starts_with(&query) {
        return Some(30);
    }
    // One or two letters inside a word match nearly everything.
    (query.chars().count() > 2 && asked.iter().all(|q| name.contains(q))).then_some(50)
}

/// The path that was typed or pasted, as `C:\folder\name`, or `None` when it
/// is no path. Explorer's "Copy as path" puts quotes around it.
///
/// Only paths on a drive: just looking whether `\\server\file` is there would
/// sign in to that server.
pub fn typed_path(text: &str) -> Option<String> {
    let path = text.trim().trim_matches('"').trim().replace('/', "\\");
    let b = path.as_bytes();
    if !(b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
        return None;
    }
    let rest = path[3..].trim_end_matches('\\');
    // What no file's name can have.
    if rest.contains(|c: char| c.is_control() || "<>:\"|?*".contains(c)) {
        return None;
    }
    Some(format!("{}{rest}", &path[..3]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closer_the_name_the_better_the_score() {
        let s = |q| score("Visual Studio Code", q);
        assert_eq!(s("visual studio code"), Some(0));
        assert!(s("vis") < s("code") && s("code") < s("vsc") && s("vsc") < s("udio"));
        assert!(s("stu co").is_some());
        assert_eq!((s("xyz"), s(""), s("di")), (None, None, None));
    }

    #[test]
    fn paths_are_told_from_words_and_commands() {
        assert_eq!(typed_path("\"C:\\a\\b.txt\""), Some("C:\\a\\b.txt".into()));
        assert_eq!(typed_path(" d:/x/ "), Some("d:\\x".into()));
        assert_eq!(typed_path("C:\\"), Some("C:\\".into()));
        for no in [
            "notes",
            "cmd /c del",
            "\\\\server\\share",
            "C:",
            "C:\\a|b",
            "C:\\a\" -x",
        ] {
            assert_eq!(typed_path(no), None, "{no}");
        }
    }
}
