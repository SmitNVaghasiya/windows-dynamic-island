# Research notes

- Claude Code `PermissionRequest` hook: return `{"behavior":"deny","message":...}` and Claude reads the message; `allow` on `ExitPlanMode` approves a plan. Upstream holds the hook's HTTP request until the island answers (`src-tauri/src/providers/claude/permissions.rs`).
- Upstream skips `AskUserQuestion` and `ExitPlanMode` in the island (`NOT_APPROVABLE`).
- Windows Terminal: `wt -w 0 focus-tab -t <index>` focuses by index only; there is no way to focus a tab by `WT_SESSION` (microsoft/terminal#19783). Plan: name tabs via a `cc` launcher (`--title` + `--suppressApplicationTitle`) and select the tab with UI Automation.
- Top-right position: monitor work area (screen minus taskbar) from Tauri's `Monitor::work_area()`, in physical pixels; convert with the scale factor. Recompute on display/DPI changes.
- Updater: upstream endpoint is the owner's releases; a newer owner release would replace fork builds. Now points at this fork.
- Google Calendar sign-in needs `GOOGLE_CLIENT_ID/SECRET` baked in at build time (`providers/calendar/google.rs`); the iCal-link option needs none.
- GitHub Actions: `check.yml` already runs lint, build, clippy and tests on Windows for every push to main.
