# Fork features

For each feature: what it does, its settings, and every upstream file it touches (the reviewer checks against this list).

## Setup
- Upstream files touched: `CLAUDE.md` (one import line), `.gitignore` (appended block), `src-tauri/tauri.conf.json` (updater endpoint, our own public key, and `installMode` `passive` so an .msi update can ask for admin rights), `src-tauri/src/updater.rs` (`RELEASES_API` points at the fork), `src/settings/pages/AboutPage.tsx` (no Stable/Beta choice; a beta version such as 0.8.0-beta.1 also looks at the fork's own pre-releases; Source code opens the fork; "Original by HeyyCzer" row, which NOTICE asks for), `src-tauri/src/settings.rs` (`REPO_URL`); `src/core/plugins/types.ts` and `src/modules/clock/types.ts` (formatting only, for Biome 2.6.11); `.github/workflows/release.yml` (release notes start with the download links, the change list is folded); `README.md` (rewritten for the fork: on a merge conflict, keep ours).
- New: `docs/fork/*`, `.claude/agents/fork-reviewer.md`, `.claude/skills/ponytail/*`, `.github/workflows/fork-build.yml`, `.github/workflows/auto-release.yml` (starts Release when Check passes on main and the version in package.json has no release yet).

## A. Typed reply + keyboard shortcuts
- Reply button on a permission request opens a text box; Enter sends a Deny whose message is your text (Claude reads it), Esc cancels and gives the keyboard back.
- Global shortcuts, registered only while a request waits: Ctrl+Alt+Y allow, Ctrl+Alt+N deny, Ctrl+Alt+R reply (opens the box). Change them in Settings → Keyboard shortcuts.
- Upstream files touched: `src-tauri/src/providers/claude/permissions.rs` (`decide` gets `message`; `decide_oldest`, `update_keys`, `KEYS_EVENT`), `claude/mod.rs` (`permissions` made `pub(crate)`, `answer_oldest`, `permission` action passes `message`), `providers/shortcuts.rs` (`PERMISSION_ACTIONS`, `ShortcutTarget::Permission`, listener), `lib.rs` (dispatch arm), `src/core/shortcuts.ts`, `src/core/useIslandController.ts`, `src/components/Island.tsx`, `src/settings/pages/ShortcutsPage.tsx`, `ai-agents/common/types.ts`, `ai-agents/claude/index.tsx`, `ai-agents/common/components/PermissionPrompt.tsx`, `src/locales/en.json5` (+ generated `keys.gen.ts`).

- Deny (button or Ctrl+Alt+N) also sends what's typed in an open reply box; with an empty or closed box it's a plain deny. While you type, Ctrl+Alt+N denies the request you're replying to, not the oldest. Files: `permissions.rs` (`DRAFT`, `set_draft`, `target`), `claude/mod.rs` (`draftReply` action), `common/types.ts` and `claude/index.tsx` (`draftReply`), `PermissionPrompt.tsx`.
- The permission sound is on by default (Settings → AI Agents to change the sound, volume or turn it off). Quiet hours mute Claude's sounds. Files: `ai-agents/settings.ts`, `claude/sounds.rs` (`QUIET`, default), `claude/mod.rs` (`quiet` action), `useIslandController.ts` (tells the backend).

## B. Command log
- One JSONL file per day in `%APPDATA%\<app>\claude-log\` (never in git). Lines: `request` (permission asked, full input), `decision` (island answer incl. typed reply), `ran` / `failed` (every tool call Claude Code made, full input).
- Inputs longer than 2,000 characters (e.g. a whole file in Write) are cut. Day files older than 60 days are deleted.
- Settings → AI Agents: "Keep a command log" toggle (default on) and "Open folder".
- Answers given in the terminal show up as a `request` followed by `ran`.
- Upstream files touched: `claude/mod.rs` (`mod command_log`, `openCommandLog` action), `claude/hooks.rs` (one call in `serve`), `claude/permissions.rs` (`decide` writes a `decision` line), `ai-agents/settings.ts`, `ai-agents/claude/ClaudeSettings.tsx`, `src/locales/en.json5`. New: `claude/command_log.rs`.

## E. Questions and plan approvals
- Claude's multiple-choice questions (`AskUserQuestion`) show in the island with option buttons (multi-select where Claude allows); "Send answers" sends them. Deny / Reply still work.
- Plan approvals (`ExitPlanMode`) show the plan; "Approve plan" approves, Reply rejects with your instructions.
- How: the `PermissionRequest` answer is `allow` + `updatedInput` (the input echoed back, with `answers` for questions), as the Claude Code hooks docs require.
- Upstream files touched: `claude/permissions.rs` (removed `NOT_APPROVABLE`; `PermissionView.questions/plan`; `updated_input`; `decide` gets `answers`), `claude/mod.rs` (`permission` action passes `answers`), `ai-agents/common/types.ts`, `ai-agents/claude/useClaude.ts`, `ai-agents/claude/index.tsx`, `PermissionPrompt.tsx`, `en.json5`. New: `ai-agents/common/components/QuestionPicker.tsx`.

## C. Top-right notification stack
- A separate window pinned to the top-right of the work area (screen minus taskbar) of the island's monitor, 380 px wide, as tall as its cards; hidden when empty. Position is recomputed on every change, in physical pixels from the monitor's scale factor.
- Cards: permission requests / questions / plans (stay until answered), "finished" alerts and app notifications (stay until x; clicking a notification opens its app, clicking a finished card opens the session: its cc tab, else VS Code). "Clear all" when 2+.
- It never steals focus; the Reply box makes it focusable for typing, then gives focus back.
- Setting: AI Agents → "Notifications in the top-right corner" (default on). While on, the island doesn't pop open for waiting/finished agents and the reply shortcut goes to the corner. While off, the corner window doesn't exist (no extra memory).
- Cards are ordered oldest first, matching the backend: Ctrl+Alt+Y/N/R act on the top card. Ctrl+Alt+Y skips questions (they need a picked answer) and allows the next card.
- With upstream's one-line alerts (v0.8): corner on, the card replaces the island's alert for permission requests, finished agents and app notifications, and a request doesn't take over an open Ask Claude chat. Corner off, the alerts work as upstream made them; a question or a plan gets an "Open" button instead of Allow / Deny.
- The island keeps the alerts the corner has no card for: Codex finishing, and Claude waiting while "Answer permission requests in the island" is off.
- More cards than fit the screen: the stack scrolls.
- Quiet hours (Settings, Behavior) hold finished and notification cards back until they end. Permission cards still show unless "Let permission requests through" is off.
- With several requests waiting, the island shows the oldest first too, so Ctrl+Alt+Y/N answer the one on screen. Corner off, Ctrl+Alt+Y does nothing on a question instead of allowing the next, unseen request.
- Upstream files touched: `src-tauri/src/lib.rs` (`mod corner`, create at startup, 2 commands), `src-tauri/capabilities/default.json` (window label), `src/main.tsx` (route), `src/core/useIslandController.ts`, `ai-agents/index.tsx` (no peek, alert or chat takeover with corner on; taller prompt for questions/plans; `compareSessions`; keyed `PermissionAlert`), `common/components/AgentAlert.tsx` (questions/plans), `activities/index.tsx` (no pop-up for notifications with corner on), `ai-agents/settings.ts`, `PermissionPrompt.tsx` (keyboard in corner), `en.json5`. New: `src-tauri/src/corner.rs`, `src/corner/CornerApp.tsx`, `ai-agents/common/order.ts` (+ test).

## D. `cc` launcher + jump to the terminal tab
- `cc [label] [claude args]` (script switches are named `-Island…` so they can't swallow claude's flags) opens a new Windows Terminal tab titled `<project> - <label>` (or `<project>-N`) and starts Claude Code there with a `SessionStart` hook that records `%LOCALAPPDATA%\island-cc\tabs\<session id>.txt` = tab title (covers /clear and resume too). A title that is already open gets a number (`research 2`), because two tabs with one title can't be told apart.
- Clicking a session in the island: if it has a recorded tab, UI Automation selects that tab in whichever Terminal window, on any virtual desktop, and brings it forward (a terminal on another desktop shows no tabs, so the island switches to it first, then looks); otherwise the project opens in VS Code as before.
- Install (once): copy `scripts/fork/cc.ps1` and `cc.cmd` into a folder on your PATH (e.g. `%USERPROFILE%\bin`). Rename both if `cc` clashes with another tool.
- Upstream files touched: `claude/mod.rs` (`mod tabs`, `openSession` action), `src-tauri/Cargo.toml` (`Win32_UI_Accessibility` feature), `ai-agents/claude/index.tsx` (`openSession`). New: `claude/tabs.rs`, `scripts/fork/cc.ps1`, `scripts/fork/cc.cmd`.
- v2 idea: find the tab without `cc`.

## F. Smoother and lighter
- `src/core/useHitRects.ts`: at rest the click area is measured every 100 ms instead of every few frames.
- `src/components/island/Surface.tsx`: content fades in 0.18 s with no blur and no delay.
- `ai-agents/common/components/StatusGlyph.tsx`: the "working" icons are spun by CSS instead of JavaScript.
- Measured in headless Chromium, main thread busy per second: at rest 13 ms before, 1.6 ms after; one agent working 28 ms before, 11 ms after.

## G. Frontend tests
- `bun test` runs in the Fork build. New: `bunfig.toml`, `scripts/fork/test-setup.ts` (stands in for Vite's `import.meta.glob`, which kept upstream's `islandMode.test.ts` from running).

## H. Website
- The original site's look with our links, base path and credit, cut to one short page: the first screen is a desktop (island at the top, text at the bottom left), then the corner card (its three points change while you scroll, set straight from the scroll position, or on click), then 2 pictures and a short list. No Microsoft Store button. Publishes to https://smitnvaghasiya.github.io/windows-dynamic-island/ once GitHub Pages is on.
- Upstream files touched: `website/astro.config.mjs`, `website/src/components/Landing.astro` (rewritten: on a merge conflict, keep ours), `website/src/components/Island.astro` (fills the first screen), `website/src/i18n/*`, `website/src/layouts/Base.astro` (their Google verification tag removed), `docs/privacy/*` (our repo links, the command log). New: `website/src/components/Corner.astro`.

## I. Search finds desktop names, files that don't get lost (0.8.3)
- Find on screen reads the exact names of desktop icons and of files in open Explorer windows from UI Automation, next to the OCR. An icon's match marks the whole icon.
- When nothing matches as typed, only letters and digits count (the OCR reads `package.json` as `packagejson`).
- Settings and the shelf are written to a temporary file and swapped in; a damaged file is kept as `.bad`. Shelf files on a disconnected drive are hidden, not forgotten.
- Upstream files touched: `src-tauri/src/lib.rs` (`mod disk`), `settings.rs` (`load`, `save`), `providers/shelf.rs` (`commit`, `is_gone`, `saved`), `providers/find/mod.rs` (`scan`), `find/ocr.rs` (`item` field), `find/text.rs` (`find`, `matches`, `Line.item`). New: `src-tauri/src/disk.rs`, `providers/find/names.rs`.

## J. Screen time (0.9.0)
- Every 5 s: which app is in front. Stops after 2 minutes without input unless something keeps the screen on, and on lock and sleep.
- One JSON line per session (start, end, app, exe, title) in `%APPDATA%/<app id>/screen-time/YYYY-MM-DD.jsonl`, never deleted. `open.json` holds the session going on, saved once a minute, so a crash loses at most a minute.
- Settings `screentime.never` (WhatsApp, Instagram: nothing is written) and `screentime.titles` (VS Code, Windows Terminal: window titles too). Never wins. Anything else that writes down app names asks `screentime::is_private`.
- A Store app's window belongs to a frame of Windows; the app inside is looked up, so WhatsApp is recognised.
- Upstream files touched: `src-tauri/Cargo.toml` (chrono `serde`), `providers/mod.rs`, `src/modules/index.ts`, `src/dev/mock/index.ts`, `src/locales/en.json5`. New: `providers/screentime/`, `src/modules/screentime/`, `src/dev/mock/screentime.ts`.

## K. Monitor: which apps use what (0.10.0)
- While the panel is open, every 2 s: each app's CPU, memory, GPU and disk activity, sortable. Grouped by the program that started them, not by exe name, so WebView2 and node.exe processes stay with their own app.
- X asks first, then closes the app's windows normally. "Force end" comes only if it still runs after 3 s, or when it has no window. Windows' own processes, Explorer and the island have no X, and the backend refuses them too. A process is checked by its start time, because Windows reuses process numbers.
- One line a minute in `%APPDATA%/<app id>/usage-log/YYYY-MM-DD.jsonl`: averages and the top apps by name. Settings `monitor.log` (on) and `monitor.logDays` (90, 0 keeps all). Apps screen time never records are left out.
- Not used: the `sysinfo` crate. It gives the whole working set, so an app's processes would count shared memory twice.
- Upstream files touched: `src-tauri/Cargo.toml` (Windows feature), `providers/monitor/mod.rs` (`Sample`, `Sampler`, `Ctx`, `run`, `action`), `src/modules/monitor/{index.tsx,settings.ts,types.ts,components/MonitorPanel.tsx}`, `src/dev/mock/monitor.ts`, `src/locales/en.json5`. New: `providers/monitor/{apps,endtask,tasks,usage_log}.rs`, `components/{AppList,LogSettings}.tsx`.

## L. Launcher (0.11.0)
- Alt+Space (changeable; released when the module is off) opens a search box: apps, Windows settings and tools, files by name, words inside files, a pasted path, sums and units, and the last 10 opened while the box is empty.
- Files come from the Windows Search index, so unindexed folders don't appear; the panel says so and links to Windows' indexing settings. Windows matches names from the start of a word ("port" doesn't find "report").
- Enter opens, Ctrl+Enter shows the folder, Esc goes back to the window before. Only listed apps, known settings pages and existing files are opened; typed text is never run.
- The last 10 are in `launcher-recent.json`; apps screen time never records are left out.
- New crate `fend-core` (MIT, no dependencies) for sums, with a 50 ms limit and no exchange rates. Not used: `nucleo-matcher` (no release since February 2024).
- The module's id is `search` in the UI (the island already calls its module grid "launcher"), the provider's is `launcher`.
- Upstream files touched: `src-tauri/Cargo.toml`, `providers/mod.rs`, `providers/shortcuts.rs` (`BUILTIN_ACTIONS`, `event_for`, `sync`), `src/components/Island.tsx`, `src/core/useIslandController.ts`, `src/core/shortcuts.ts`, `src/modules/index.ts`, `src/dev/mock/index.ts`, `src/locales/en.json5`. New: `providers/launcher/`, `src/modules/search/`, `src/dev/mock/search.ts`.

## M. Clipboard and notifications (0.12.0)
- Clipboard: a search box over the whole text (the UI holds only 300 characters of each entry), pins, and a click pastes into the window used before. Ctrl+V is sent only if that window really has the focus; otherwise the panel says it was only copied. In the box, Enter pastes, Ctrl+Enter copies, Esc goes back.
- Only pins are saved: `pinned.json` and their pictures in the clipboard folder. They survive a restart, Clear, the limits and switching the module off. If the list is damaged it is kept as `.bad` and the pictures as `bad-clip-*.png`.
- Notifications: the unread count stays on the closed island until they're opened or cleared. Opening or closing one also removes it from Windows' Notification Center (`RemoveNotification`), and a corner card closes when Windows drops its notification (event `island://notifications-gone`).
- Known limit: a window running as administrator ignores the paste, and Windows doesn't say so.
- Upstream files touched: `providers/clipboard/{mod,os}.rs`, `src/modules/clipboard/` (`index.tsx`, `types.ts`, `components/ClipboardPanel.tsx`), `providers/notifications/mod.rs` (`action`, `run`), `providers/activities/mod.rs` (`action`), `src/corner/CornerApp.tsx`, `src/modules/notifications/index.tsx`, `src/dev/mock/{clipboard,notifications}.ts`, `src/locales/*.json5` (`clipboard.privacy`). New: `providers/clipboard/{pins,paste}.rs`, `components/ClipboardSearch.tsx`.

## N. Notes and Quick Controls (0.13.0)
- Notes: one plain-text scratchpad in `notes.txt` in the app's data folder, saved half a second after typing starts, when the panel closes and when the app quits. If the file can't be read, the panel says so and can't be typed in.
- Quick Controls: main volume, volume per app, output device, microphone mute (the default one and the one for calls) and brightness of the laptop (WMI) and external monitors (DDC/CI). Everything is read only while the panel is open; what this PC can't do isn't shown.
- Switching the output uses a Windows object that isn't documented. If it's missing or fails, only that control goes.
- `monitors.json` remembers monitors that don't answer DDC/CI, because asking can blank the screen on some adapters. After two failed runs they aren't asked until the next update.
- The volume bar now follows Windows' change events instead of a check every 120 ms; a check every 3 s covers a restarted audio service.
- `providers/controls/{audio,display}.rs` are adapted from PixelPerch (MIT, see `NOTICE`). Not used: the `brightness` crate (last release over a year old).
- Upstream files touched: `src-tauri/Cargo.toml` (four `windows` features), `src-tauri/src/lib.rs` (`run`: saves notes on exit), `providers/mod.rs`, `providers/activities/volume.rs` (`watch`), `src/modules/index.ts`, `src/dev/mock/index.ts`, `src/locales/en.json5`. New: `providers/{notes,controls}/`, `src/modules/{notes,controls}/`, `src/dev/mock/{notes,controls}.ts`.

## O. Privacy page and credits (0.13.0)
- `.github/workflows/check.yml`: failing Rust tests are listed on the run's page (upstream file).
- `NOTICE` lists the code adapted from PixelPerch and RustyFiles with their MIT text (added with 0.9.0).
- The privacy policy, website and README list what the new features save on the PC. Settings → About credits PixelPerch and RustyFiles; HeyyCzer stays first as the original author.
- `SECURITY.md` now sends reports to this fork instead of HeyyCzer.
- Upstream files touched: `docs/privacy/{index,pt-BR}.md`, `README.md`, `SECURITY.md`, `website/src/i18n/{en,pt-br}.ts`, `website/src/components/Landing.astro`, `src/settings/pages/AboutPage.tsx`, `src/locales/{en,pt-BR}.json5`.
