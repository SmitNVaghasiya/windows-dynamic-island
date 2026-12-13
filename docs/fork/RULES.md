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

## Git
- One-line commit messages, plain text: no emoji, no Co-authored-by.
- One commit per feature or group of tasks. Fold tiny cleanups into the next real commit.
- On the user's laptop: commit only, never push.
- Never merge upstream changes without a `fork-reviewer` mode 2 report and the user's OK.
