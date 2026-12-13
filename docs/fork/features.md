# Fork features

For each feature: what it does, its settings, and every upstream file it touches (the reviewer checks against this list).

## Setup
- Upstream files touched: `CLAUDE.md` (one import line), `.gitignore` (appended block), `src-tauri/tauri.conf.json` (updater endpoint).
- New: `docs/fork/*`, `.claude/agents/fork-reviewer.md`, `.claude/skills/ponytail/*`, `.github/workflows/fork-build.yml`.

## A. Typed reply + keyboard shortcuts
- Reply button on a permission request opens a text box; Enter sends a Deny whose message is your text (Claude reads it), Esc cancels and gives the keyboard back.
- Global shortcuts, registered only while a request waits: Ctrl+Alt+Y allow, Ctrl+Alt+N deny, Ctrl+Alt+R reply (opens the box). Change them in Settings → Keyboard shortcuts.
- Upstream files touched: `src-tauri/src/providers/claude/permissions.rs` (`decide` gets `message`; `decide_oldest`, `update_keys`, `KEYS_EVENT`), `claude/mod.rs` (`permissions` made `pub(crate)`, `answer_oldest`, `permission` action passes `message`), `providers/shortcuts.rs` (`PERMISSION_ACTIONS`, `ShortcutTarget::Permission`, listener), `lib.rs` (dispatch arm), `src/core/shortcuts.ts`, `src/core/useIslandController.ts`, `src/components/Island.tsx`, `src/settings/pages/ShortcutsPage.tsx`, `ai-agents/common/types.ts`, `ai-agents/claude/index.tsx`, `ai-agents/common/components/PermissionPrompt.tsx`, `src/locales/en.json5` (+ generated `keys.gen.ts`).
