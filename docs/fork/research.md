# Research notes

- Claude Code `PermissionRequest` hook: return `{"behavior":"deny","message":...}` and Claude reads the message; `allow` on `ExitPlanMode` approves a plan. Upstream holds the hook's HTTP request until the island answers (`src-tauri/src/providers/claude/permissions.rs`).
- Upstream skips `AskUserQuestion` and `ExitPlanMode` in the island (`NOT_APPROVABLE`).
- Windows Terminal: `wt -w 0 focus-tab -t <index>` focuses by index only; there is no way to focus a tab by `WT_SESSION` (microsoft/terminal#19783). Plan: name tabs via a `cc` launcher (`--title` + `--suppressApplicationTitle`) and select the tab with UI Automation.
- Top-right position: monitor work area (screen minus taskbar) from Tauri's `Monitor::work_area()`, in physical pixels; convert with the scale factor. Recompute on display/DPI changes.
- Updater: upstream endpoint is the owner's releases; a newer owner release would replace fork builds. Now points at this fork.
- Google Calendar sign-in needs `GOOGLE_CLIENT_ID/SECRET` baked in at build time (`providers/calendar/google.rs`); the iCal-link option needs none.
- GitHub Actions: `check.yml` already runs lint, build, clippy and tests on Windows for every push to main.

## Upstream after v0.7.0 (checked 2026-12-21: upstream/main d5763da, tags v0.8.0-beta.0/.1)
32 commits, not merged. Merge only after v0.7.0 testing passes (plan task 12).
- New: Weather module + rain alerts (Open-Meteo); synced lyrics + new-track alert (LRCLIB); quick one-line alerts instead of the full panel; quiet hours; hydration glass count and daily goal; plugin SDK 1.3 one-line alerts.
- Improved: Ask Claude moved into the AI Agents tab; page dots instead of the tab bar; thin resting line (Windows style, clock off); per-sound volume sliders; GitHub badge stops pulsing; top bar fits as many tabs as fit.
- Fixed: flaky parallel file-drop tests; 'location is not defined' test error.
- Other: Tauri 2.13, chrono 0.4.46, motion 15.0.3, Astro update, Turkish translation, warning when tagging without What's new notes, README/website screenshots.
- Fork overlap: one-line alerts for permission requests/finished agents (5756fdf, 54fdcd6) and quiet hours (570379f) touch the same flow as corner cards. To decide: corner cards replace the permission alert when on; quiet hours should also mute corner cards.
- Trial merge (merge-tree with `merge-upstream-v0.7.0`) conflicts: `src/components/Island.tsx`, `src/modules/ai-agents/claude/ClaudeSettings.tsx`, `src/modules/ai-agents/common/components/PermissionPrompt.tsx`, `src/modules/ai-agents/index.tsx`.
