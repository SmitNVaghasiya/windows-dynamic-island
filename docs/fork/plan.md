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
| 5 | B. Permission and command log (JSONL per day) | done (Milo SP-748) |
| 6 | E. Answer questions and plan approvals | done (Milo SP-749) |
| 7 | C. Top-right notification stack (all notifications as cards) | done (tested 22 Dec, SP-799) |
| 8 | D. `cc` launcher + jump to the exact Windows Terminal tab | done 25 Dec: works from another virtual desktop since 0.8.2 (Milo SP-751) |
| 9 | Checks, reviewer pass, testing checklist | done (left: quiet hours sound, Milo SP-860; Codex alerts when Codex is in use, SP-859) |
| 11 | Merge upstream v0.7.0 + corner-card fixes (branch `merge-upstream-v0.7.0`) | done 22 Dec: all SP-799 tests passed, merged into main (Milo SP-799) |
| 12 | Upstream v0.8.0 (32 commits after v0.7.0, 4 conflicts) | done, merged 22 Dec (56d00b3) (Milo SP-845); see research.md |
| 13 | Deny sends the typed reply text too, when the reply box has text | done, tested 25 Dec (Milo SP-847) |
| 14 | Shorter permission shortcuts (Alt+Y/N/R, or plain Y/N/R only when the card is focused) | user set Ctrl+Y/N/R in Settings 22 Dec (defaults stay Ctrl+Alt); focused-card keys still an idea (Milo SP-846) |
| 15 | Final upstream v0.8.0 (version bump + 4 package updates) | done: released and installed 24 Dec as .msi (Milo SP-963) |
| 16 | Website for the fork (original site, shorter) + About page links and credit | done: site live 24 Dec, About page checked in 0.8.2 (Milo SP-967, SP-968) |
| 17 | 0.8.3: search finds desktop names, no lost settings or shelf files | done, to test by hand (Milo DI-34) |
| 18 | 0.9.0: screen time, saved for good | done, to test by hand (Milo DI-35) |
| 19 | 0.10.0: monitor shows which apps, X to end them, saved readings | done, to test by hand (Milo DI-36) |
| 20 | 0.11.0: launcher (Alt+Space) | done, to test by hand (Milo DI-37) |
| 21 | 0.12.0: clipboard pin, search, paste; notification count and sync | done, to test by hand (Milo DI-38) |
| 22 | 0.13.0: notes and Quick Controls | done, to test by hand (Milo DI-39) |

Order: A, B, E, C, D (safest first, most Windows-specific last).

## Decisions
- Fork is public. Logs and personal notes never go in git.
- Island stays centred (upstream code untouched); notifications go to a new top-right window.
- Corner cards stack; permission cards stay until answered; others close with x.
- Default shortcuts while a request shows: Ctrl+Alt+Y allow, Ctrl+Alt+N deny, Ctrl+Alt+R reply. All changeable.
- Upstream updates: only via `fork-reviewer` mode 2 + user OK.

## User to-dos (on the laptop)
- Updater (Milo SP-756): works; the installed app is on 0.8.2. A push to main with a new version releases by itself once Check passes. Left: back up the key file and its password.
- Optional: own Google OAuth "Desktop app" client for Calendar sign-in; add `GOOGLE_CLIENT_ID` / `GOOGLE_CLIENT_SECRET` as repo secrets. Without it, use the calendar's iCal link option.

## Later (v2)
- Tab jump without `cc` (auto-detect the tab), and project names with numbers for plain `claude` tabs too (Milo SP-754).
