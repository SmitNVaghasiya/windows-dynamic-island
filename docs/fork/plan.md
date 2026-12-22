# Plan

Base: upstream HeyyCzer/windows-dynamic-island v0.6.3 (commit 918a6ca).

## Tasks
| # | Task | Status |
|---|---|---|
| 1 | Setup: docs, rules, reviewer agent, Ponytail, gitignore | done |
| 10 | Own Google OAuth keys for Calendar sign-in (user, optional) | todo |
| 2 | Fork build workflow (installer on every push to main) | done |
| 3 | Auto-update points at this fork's releases | done (key: see user to-dos) |
| 4 | A. Typed reply + keyboard shortcuts for permission requests | done (tested 22 Dec, SP-799) |
| 5 | B. Permission and command log (JSONL per day) | built, awaiting test |
| 6 | E. Answer questions and plan approvals | built, awaiting test |
| 7 | C. Top-right notification stack (all notifications as cards) | done (tested 22 Dec, SP-799) |
| 8 | D. `cc` launcher + jump to the exact Windows Terminal tab | built, awaiting test |
| 9 | Checks, reviewer pass, testing checklist | done (CI green; manual tests pending) |
| 11 | Merge upstream v0.7.0 + corner-card fixes (branch `merge-upstream-v0.7.0`) | done 22 Dec: all SP-799 tests passed, merged into main (Milo SP-799) |
| 12 | Upstream v0.8.0 (32 commits after v0.7.0, 4 conflicts) | todo, after 11 (Milo SP-845); see research.md |
| 13 | Deny sends the typed reply text too, when the reply box has text | todo (Milo SP-847) |
| 14 | Shorter permission shortcuts (Alt+Y/N/R, or plain Y/N/R only when the card is focused) | idea (Milo SP-846) |

Order: A, B, E, C, D (safest first, most Windows-specific last).

## Decisions
- Fork is public. Logs and personal notes never go in git.
- Island stays centred (upstream code untouched); notifications go to a new top-right window.
- Corner cards stack; permission cards stay until answered; others close with x.
- Default shortcuts while a request shows: Ctrl+Alt+Y allow, Ctrl+Alt+N deny, Ctrl+Alt+R reply. All changeable.
- Upstream updates: only via `fork-reviewer` mode 2 + user OK.

## User to-dos (on the laptop)
- Updater signing key: run `bun tauri signer generate -w %USERPROFILE%\.tauri\island.key`, put the public key in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`), and add `TAURI_SIGNING_PRIVATE_KEY` (+ password) as GitHub repo secrets. Until then the app finds no updates (safe).
- Optional: own Google OAuth "Desktop app" client for Calendar sign-in; add `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` as repo secrets. Without it, use the calendar's iCal link option.

## Later (v2)
- Tab jump without `cc` (auto-detect the tab).
