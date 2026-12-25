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

## PixelPerch review (checked 2026-12-25: Rover1218/PixelPerch eeed1f1)
Rust island + dock for Windows, MIT. Seven Sonnet agents read it; some drawing, settings-window and dock files were only skimmed, nothing was run.

- **Licence:** its MIT code may go into our GPL-3.0 app. Keep "Copyright (c) 2026 Rover1218" and the MIT text in `NOTICE`, and one header line in each ported file. Don't take its name, icon, pictures or brand logos.
- **Taken:** screen time, the app list and safe ending of apps (taskmgr), the launcher (search), volume per app / output device / mic / brightness (controls). Only backend logic: its screens are Direct2D, ours are React.
- **Not taken:** dock (about 13,700 lines, undocumented Windows parts, a crash can leave no taskbar), wallpapers, AI links, file preview, screenshot tool, Wi-Fi / Bluetooth / night light (Win+A has them).
- **Its weak points, not to copy:** apps grouped by exe name (all WebView2 apps end together, ours too), Explorer can be ended, a locked data file loads as empty, screen time kept 14 days as totals only.
- **Speed:** nothing in its code shows Quick Controls are faster than Windows' own. Its published 15 to 43 MB of memory is for the closed island of early builds, not checked by us.
- **Task managers looked at:** no app called "Rustify Pace" was found. RustWTM (history up to 7 days through a system service), Rust Task Manager (rtm, tested mostly under Wine) and RustyFytmg (never run on real Windows, says its README) are the closest.
- **Why search missed desktop names:** the OCR drops dots, underscores and spaces in small text. With drawn 15 px labels it missed 5 of 20 on a plain background and 12 of 20 on a busy one; at 2x size 8 of 20 on the busy one. Labels on two lines never match.
- **Milo:** steps are DI-34 to DI-39, their parts DI-45 to DI-62, later ideas DI-41 to DI-43.

## RustyFiles for the launcher (checked 2026-12-25, main at b8adaec for wsearch.rs)
- [RustyFiles](https://github.com/gelenmedya/rustyfiles) is a file manager (MIT, very active) with its own Alt+Space search. Only its README and search files were read; it was not installed.
- **Taken:** `crates/rf-win/src/wsearch.rs`, which asks the Windows index for names and words inside files and lets Windows build the query. Better than PixelPerch's, which finds names only.
- **Not taken:** its own name index (about 150 KB of source; 61 MB of memory for 4.8 million files, says its README).
- **Not connected:** its search pipe is internal. Answers go only to its own dock, so the island would have to pose as that dock.
- **If installed next to the island:** both want Alt+Space, so one needs another shortcut. Its README warns that Defender may flag it, because it isn't signed yet.

## Taking updates from the projects we copied from
Neither project is forked or a dependency: 9 Rust files hold adapted code (about 2,500 lines with our own changes and tests), so nothing updates by itself. Compare a source file with the commit we copied, and carry over by hand only what fixes something we use.

| Our file (`src-tauri/src/providers/`) | Their file |
|---|---|
| `controls/audio.rs`, `controls/display.rs` | PixelPerch `src/controls/`, same names |
| `launcher/pages.rs`, `launcher/shell.rs` | PixelPerch `src/search/`, same names |
| `launcher/rank.rs` | PixelPerch `src/search/mod.rs` (`score`) |
| `monitor/apps.rs` | PixelPerch `src/taskmgr/sys.rs`, `calc.rs` |
| `monitor/endtask.rs`, `screentime/watch.rs` | PixelPerch `src/taskmgr/endtask.rs`, `src/screentime/watch.rs` |
| `launcher/index.rs` | RustyFiles `crates/rf-win/src/wsearch.rs` |

- PixelPerch: https://github.com/Rover1218/PixelPerch/compare/eeed1f1...HEAD
- RustyFiles: https://github.com/gelenmedya/rustyfiles/commits/HEAD/crates/rf-win/src/wsearch.rs (copied at b8adaec)
- After taking something, write the new commit here.
- HeyyCzer's project is different: it is our real upstream and is merged with git, after a `fork-reviewer` mode 2 report and the owner's OK.
- Crates and npm packages: `.github/dependabot.yml` asks for weekly updates, but Dependabot is off on forks until the owner turns it on (no update pull request here up to 2026-12-25).

Checked 2026-12-25: PixelPerch is 23 commits ahead. In the parts we use, only Turkish letters in name matching changed; not taken. RustyFiles hasn't changed `wsearch.rs`. HeyyCzer has nothing newer than v0.8.0, which is merged.

Known security problems, same day (osv.dev, 607 crates and 152 npm packages): none. Marked unmaintained: `chrono`, `chrono-tz`, `zbus_names`, `zvariant`, `zvariant_derive`.

## Building on the laptop (since 2026-12-25)
- Rust 1.98 (rustup) and bun are installed for the user; the C++ compiler and Windows SDK come with Visual Studio 2022 on drive F.
- Set `CARGO_TARGET_DIR` to a folder outside OneDrive (`%LOCALAPPDATA%\island-build`), or OneDrive uploads the build output. Run `bun run build` before `cargo`: it needs `dist/`.
