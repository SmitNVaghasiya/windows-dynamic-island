# Sessions

## 2026-12-13 (cloud, Claude)
- Forked upstream v0.6.3. Agreed scope and plan (see plan.md).
- Setup: docs, rules, reviewer agent, Ponytail, fork build workflow, updater endpoint.
- Built A, B, E, C, D; frontend lint/build pass locally, Rust clippy/tests pass on GitHub's Windows runner.
- Reviewer (mode 1) findings fixed: stale reply flag, card/shortcut order, focus leak, question skip, log size + pruning, corner only when enabled, window raise, cc.ps1 switch names.
- Next: user tests on the laptop after 21 Dec using testing.md; Rust warnings, if any, from the next CI run.

## 2026-12-20/21 (laptop, Claude)
- Merged upstream v0.7.0 on branch `merge-upstream-v0.7.0` (2d7ca80); fixed corner cards staying hidden (b39a59f) and enlarged their close button (548d35e).
- Why the main card still showed permission requests: Fork build only runs on `main`, still at a81e9fe (0.6.3, no fixes). Fix: run Fork build by hand on `merge-upstream-v0.7.0` (run #9 queued 21 Dec).
- 21 Dec: upstream is 32 commits past v0.7.0 (v0.8.0-beta.1, d5763da); GitHub shows main 8 ahead / 60 behind. Details in research.md.
- Next: install build #9 (About must show 0.7.0), run the SP-799 checklist, merge into main, then review v0.8 (plan task 12, SP-845).

## 2026-12-22 (laptop, Claude)
- Installed Fork build #9 (0.7.0) and ran the SP-799 checklist with the island docked in the taskbar. All pass: top-right card, Allow/Deny/Reply, Ctrl+Alt+Y/N/R, Esc returns the keyboard, corner setting off (main card) and on, two sessions = two cards (older on top), Finished card and its X, What's new opens once.
- Found: Deny drops text typed in the reply box (plan task 13, SP-847). Idea: shorter shortcuts (task 14, SP-846).
- Fast-forwarded `main` to `merge-upstream-v0.7.0` locally (not pushed). Branch `fix-corner-cards` is now superseded.
- Next: push main when ready (Fork build then builds main with the new Cargo cache); review upstream v0.8.0 when it is final (task 12).

## 2026-12-24 (laptop, Claude)
- Merged origin/main (v0.8.0-beta.1) into local main; put our own updater public key in the app (SP-756).
- Clicking a Finished card now opens the session, same as clicking it in the island (SP-961).
- Released v0.8.0-beta.1 on the fork, not installed: we stay on .msi. Merged the final v0.8.0 after a mode 2 review (safe) and set the updater to `passive` (SP-963).
- Added `auto-release.yml`: a push with a new version starts Release by itself after Check passes (SP-965).
- Released 0.8.0 and installed its .msi. Rewrote the README (SP-966); release notes now start with the download links.
- About page links to our repo and credits HeyyCzer (SP-968). Adapted the original website for the fork (SP-967): approved, published by the Website workflow on push.
- The website is live. Tested `cc` on 0.8.0: jumps work, except with two tabs of one title (fixed in cc.ps1) and, as a test window showed, terminals on another virtual desktop (fixed in tabs.rs, reaches the app with 0.8.1).
- Next: push, retest SP-751, then SP-761, 847, 859, 860 and the rest of 963; then release 0.8.1.

## 2026-12-25 (laptop, Claude)
- Tested on 0.8.0: Allow works, and Deny sends the typed text (SP-847 closed). A click from another virtual desktop opened VS Code, the bug already fixed in tabs.rs.
- Set the version to 0.8.1. Next: update the installed app through About (tests self-update, SP-756), then retest the jump from another desktop (SP-751).
- Released 0.8.1 and the installed app runs it. The jump from another desktop still failed: Windows lists that terminal but not its tabs. tabs.rs now brings the window forward first, and cc.ps1 keeps recorded names when a terminal can't be read. Reaches the app with 0.8.2.
- Released 0.8.2 and installed it. The jump from another desktop works; About shows our repo and the credit, links work. Closed SP-751, 963, 968.
- Not tested by hand yet: two `cc research` tabs, an app notification, the settings pages, start with Windows after a restart, quiet hours sound (SP-860).
- Next: back up the updater key (SP-756), then plan SP-865 (show what an edit changes in the permission card) with `/grill-me`.

## 2026-12-25, afternoon (laptop, Claude): paused, usage limit
- 0.8.3 is pushed (6c9fb3e). It releases itself once Check passes; not looked at yet.
- On main: screen time (0.9.0).
- Written, passed their own checks on their branch, not on main: 14b1d09 monitor (step-monitor), d0d175d launcher (step-launcher), 2400bb1 notifications and f8657d0 notes (step-screentime), 7d2892b volume events and f1197f4 Quick Controls (step-controls).
- Next: run the checks, commit 0.9.0. Then cherry-pick in this order, each with docs, what's-new note and version: monitor 0.10.0 (use `screentime::is_private` in monitor/tasks.rs), launcher 0.11.0, clipboard and notifications 0.12.0, notes and Quick Controls 0.13.0. Run fork-reviewer after each.
- Clipboard (pin, search, paste) was stopped early and left no code: start it from scratch.
- No new panel has been looked at yet, in the app or a browser. The hand tests are in the Milo tasks.

## 2026-12-25, evening (laptop, Claude): 0.9.0 to 0.13.0 finished
- 0.8.3 is released. On main: screen time (0.9.0), monitor app list and saved readings (0.10.0), launcher (0.11.0), clipboard and notifications (0.12.0), notes and Quick Controls (0.13.0). Pushed together, so only 0.13.0 gets a release; What's new shows the notes of all five.
- Privacy policy, website and README describe the new saved data; About, README and website credit PixelPerch and RustyFiles.
- fork-reviewer (mode 1) over all five: no data loss or wrong app closed in normal use; 7 smaller findings, 6 fixed, 1 already covered by its text.
- Every new panel and settings page was looked at in the browser preview with made-up data: no errors. Not tried in the real app: everything that needs Windows (Alt+Space, pasting, sound, brightness, closing apps, notifications). Steps are in testing.md, J to N.
- Open: turn on private vulnerability reporting on GitHub, or the link in SECURITY.md doesn't work. The Release workflow shows a failure each time because of its Microsoft Store (`msix`) job; the installers are fine.
- Next: install 0.13.0 and go through testing.md J to N.
- 0.13.0 is released (67e7f73). The first two checks on GitHub failed: a launcher test needs Windows Search, which is switched off there. The test now skips itself in that case, and the check lists failing tests on the run's page.
- New ideas are in Milo's backlog (DI-22, 23, 12, 65 to 68). The owner wants the test list done first, then DI-22 (test card), after `/grill-me`.
- Build folder `island-build` is cleaned (gone). Working copies left, all their work is in `main`, the owner decides later: controls, launcher, monitor, screentime (in `island-work`) and two `agent-*` ones in `.claude/worktrees`.
