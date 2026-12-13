# Sessions

## 2026-12-13 (cloud, Claude)
- Forked upstream v0.6.3. Agreed scope and plan (see plan.md).
- Setup: docs, rules, reviewer agent, Ponytail, fork build workflow, updater endpoint.
- Built A, B, E, C, D; frontend lint/build pass locally, Rust clippy/tests pass on GitHub's Windows runner.
- Reviewer (mode 1) findings fixed: stale reply flag, card/shortcut order, focus leak, question skip, log size + pruning, corner only when enabled, window raise, cc.ps1 switch names.
- Next: user tests on the laptop after 21 Dec using testing.md; Rust warnings, if any, from the next CI run.
