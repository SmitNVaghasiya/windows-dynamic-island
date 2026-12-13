# Fork features

For each feature: what it does, its settings, and every upstream file it touches (the reviewer checks against this list).

## Setup
- Upstream files touched: `CLAUDE.md` (one import line), `.gitignore` (appended block), `src-tauri/tauri.conf.json` (updater endpoint).
- New: `docs/fork/*`, `.claude/agents/fork-reviewer.md`, `.claude/skills/ponytail/*`, `.github/workflows/fork-build.yml`.

## A. Typed reply + keyboard shortcuts
- Reply button on a permission request opens a text box; Enter sends a Deny whose message is your text (Claude reads it), Esc cancels and gives the keyboard back.
- Global shortcuts, registered only while a request waits: Ctrl+Alt+Y allow, Ctrl+Alt+N deny, Ctrl+Alt+R reply (opens the box). Change them in Settings → Keyboard shortcuts.
- Upstream files touched: `src-tauri/src/providers/claude/permissions.rs` (`decide` gets `message`; `decide_oldest`, `update_keys`, `KEYS_EVENT`), `claude/mod.rs` (`permissions` made `pub(crate)`, `answer_oldest`, `permission` action passes `message`), `providers/shortcuts.rs` (`PERMISSION_ACTIONS`, `ShortcutTarget::Permission`, listener), `lib.rs` (dispatch arm), `src/core/shortcuts.ts`, `src/core/useIslandController.ts`, `src/components/Island.tsx`, `src/settings/pages/ShortcutsPage.tsx`, `ai-agents/common/types.ts`, `ai-agents/claude/index.tsx`, `ai-agents/common/components/PermissionPrompt.tsx`, `src/locales/en.json5` (+ generated `keys.gen.ts`).

## B. Command log
- One JSONL file per day in `%APPDATA%\<app>\claude-log\` (never in git). Lines: `request` (permission asked, full input), `decision` (island answer incl. typed reply), `ran` / `failed` (every tool call Claude Code made, full input).
- Settings → AI Agents: "Keep a command log" toggle (default on) and "Open folder".
- Answers given in the terminal show up as a `request` followed by `ran`.
- Upstream files touched: `claude/mod.rs` (`mod command_log`, `openCommandLog` action), `claude/hooks.rs` (one call in `serve`), `claude/permissions.rs` (`decide` writes a `decision` line), `ai-agents/settings.ts`, `ai-agents/claude/ClaudeSettings.tsx`, `src/locales/en.json5`. New: `claude/command_log.rs`.

## E. Questions and plan approvals
- Claude's multiple-choice questions (`AskUserQuestion`) show in the island with option buttons (multi-select where Claude allows); "Send answers" sends them. Deny / Reply still work.
- Plan approvals (`ExitPlanMode`) show the plan; "Approve plan" approves, Reply rejects with your instructions.
- How: the `PermissionRequest` answer is `allow` + `updatedInput` (the input echoed back, with `answers` for questions), as the Claude Code hooks docs require.
- Upstream files touched: `claude/permissions.rs` (removed `NOT_APPROVABLE`; `PermissionView.questions/plan`; `updated_input`; `decide` gets `answers`), `claude/mod.rs` (`permission` action passes `answers`), `ai-agents/common/types.ts`, `ai-agents/claude/useClaude.ts`, `ai-agents/claude/index.tsx`, `PermissionPrompt.tsx`, `en.json5`. New: `ai-agents/common/components/QuestionPicker.tsx`.
