# Fork rules (SmitNVaghasiya/windows-dynamic-island)

These rules apply to this fork and override AGENTS.md where they differ.

## How to work
- Use the `ponytail` skill (`.claude/skills/ponytail`) on every coding task: smallest complete change.
- Before planning a new feature, ask the user to run `/grill-me` (it can't start on its own).
- Read `docs/fork/README.md` first; it says where the plan, features and session notes are.
- Keep fork code separate: new files where possible, small hooks into upstream files. Record every upstream file/function touched in `docs/fork/features.md`.
- Every keybind must be changeable in Settings (upstream rule).
- After each feature, run the `fork-reviewer` agent (mode 1).

## Checks before committing (same as CI)
- `bun run lint` and `bun run build`
- In `src-tauri/`: `cargo clippy -- -D warnings` and `cargo test --lib`

## Clean up after building (laptop)
Rust never deletes old build output: `island-build` reached 12 GB in one day on 2026-12-25.
- Build only into `%LOCALAPPDATA%\island-build` (set `CARGO_TARGET_DIR`), never inside the repo: OneDrive would upload it.
- Before ending a session that ran `cargo`, and when no other session is building, run in PowerShell from the repo root: `$env:CARGO_TARGET_DIR="$env:LOCALAPPDATA\island-build"; cargo clean --manifest-path src-tauri/Cargo.toml`. It removes build output only; the next build is slow once.
- Working copies (`git worktree list`): when a copy's work is in `main` and the user agrees, run `git worktree remove <path>`, without `--force`. If its work is not in `main`, keep it and ask.
- In the session's `session.md` entry, write that the build folder was cleaned and which working copies are left.

## Git
- One-line commit messages, plain text: no emoji, no Co-authored-by.
- One commit per feature or group of tasks. Fold tiny cleanups into the next real commit.
- On the user's laptop: commit only, never push.
- Never merge upstream changes without a `fork-reviewer` mode 2 report and the user's OK.
