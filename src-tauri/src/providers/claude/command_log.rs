//! Fork: a local log of Claude Code permission requests, your answers and the
//! commands that ran, one JSONL file per day under the app's data folder
//! (`claude-log/2026-12-13.jsonl`). Never leaves the machine.

use std::io::Write;
use std::path::PathBuf;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::settings::Settings;

/// Read by the frontend too (`ai-agents/settings.ts`).
const ENABLED_KEY: &str = "agents.commandLog";
/// Longer inputs (a whole file in `Write`) are cut to this many characters.
const MAX_INPUT_CHARS: usize = 2000;
/// Day files older than this are deleted.
const KEEP_DAYS: u64 = 60;

pub fn dir(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join("claude-log"))
}

fn enabled(app: &AppHandle) -> bool {
    app.state::<Settings>()
        .get(ENABLED_KEY)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

/// The line for a hook event worth keeping, if any.
pub fn hook_entry(v: &Value) -> Option<Value> {
    let kind = match v["hook_event_name"].as_str()? {
        "PermissionRequest" => "request",
        "PostToolUse" => "ran",
        "PostToolUseFailure" => "failed",
        _ => return None,
    };
    Some(json!({
        "kind": kind,
        "session": v["session_id"],
        "cwd": v["cwd"],
        "tool": v["tool_name"],
        "input": short(&v["tool_input"]),
    }))
}

/// The input as is, or cut to a string when it's long.
pub fn short(input: &Value) -> Value {
    let text = input.to_string();
    if text.chars().count() <= MAX_INPUT_CHARS {
        return input.clone();
    }
    json!(format!(
        "{}…",
        text.chars().take(MAX_INPUT_CHARS).collect::<String>()
    ))
}

/// Deletes day files older than `KEEP_DAYS` (run when a new day starts).
fn prune(dir: &std::path::Path) {
    let max_age = std::time::Duration::from_secs(KEEP_DAYS * 86_400);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > max_age);
        if old && entry.path().extension().is_some_and(|e| e == "jsonl") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Appends `entry` with the local time; failures only reach the log file.
pub fn write(app: &AppHandle, mut entry: Value) {
    if !enabled(app) {
        return;
    }
    let Some(dir) = dir(app) else { return };
    let now = chrono::Local::now();
    entry["time"] = json!(now.to_rfc3339());
    let path = dir.join(format!("{}.jsonl", now.format("%Y-%m-%d")));
    if !path.exists() {
        prune(&dir);
    }
    let result = std::fs::create_dir_all(&dir).and_then(|_| {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        writeln!(file, "{entry}")
    });
    if let Err(e) = result {
        log::warn!("claude command log: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_entries() {
        let v = json!({
            "hook_event_name": "PostToolUse", "session_id": "s", "cwd": "C:/p",
            "tool_name": "Bash", "tool_input": { "command": "bun test" }
        });
        let e = hook_entry(&v).unwrap();
        assert_eq!(e["kind"], "ran");
        assert_eq!(e["input"]["command"], "bun test");
        assert_eq!(
            hook_entry(&json!({ "hook_event_name": "PermissionRequest" })).unwrap()["kind"],
            "request"
        );
        assert!(hook_entry(&json!({ "hook_event_name": "Stop" })).is_none());
        assert!(hook_entry(&Value::Null).is_none());
        let long = json!({ "content": "x".repeat(5000) });
        assert!(short(&long).as_str().unwrap().ends_with('…'));
        assert_eq!(
            short(&json!({ "command": "ls" })),
            json!({ "command": "ls" })
        );
    }
}
