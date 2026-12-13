# Testing checklist

Install the `setup.exe` from the latest "Fork build" run (GitHub, Actions tab). Mark each line pass/fail.

## Setup
- [ ] App installs and starts; island appears as before.
- [ ] Settings → About → check for updates: no update offered (it must not jump to the original owner's version).

## A. Typed reply + keyboard shortcuts
Setup: Settings → Modules → AI Agents → Claude Code integration → Enable; restart Claude Code.
- [ ] Ask Claude to run a command that needs permission. The island shows Allow / Always / Deny / Reply.
- [ ] Reply → type "use dir instead" → Enter. Claude Code shows the denial and follows your text.
- [ ] Reply → Esc: box closes, keyboard goes back to your previous app, request still waiting.
- [ ] Reply with only spaces + Enter: nothing is sent.
- [ ] Ctrl+Alt+Y while a request waits: allowed. Ctrl+Alt+N: denied.
- [ ] Ctrl+Alt+R while the island is closed: island opens on AI Agents with the reply box focused.
- [ ] With nothing waiting, Ctrl+Alt+Y/N/R reach other apps normally (not swallowed).
- [ ] Settings → Keyboard shortcuts: change Allow to another combo; the new one works, the old one doesn't.
- [ ] Two requests waiting: Ctrl+Alt+Y answers the oldest; the second then shows.
Error cases: answering in the terminal while the reply box is open → box's request disappears, no crash; Claude Code closed mid-request → request released after the turn ends.

## B. Command log
- [ ] Settings → AI Agents → Open folder: Explorer opens `claude-log`.
- [ ] After a Claude Code session: today's file has `request`, `decision` and `ran` lines with full commands.
- [ ] Reply with text: the `decision` line has your text as `message`.
- [ ] Answer in the terminal instead: `request` then `ran`, no `decision`.
- [ ] Turn the toggle off: no new lines are written.
- [ ] Ask Claude Code: "read today's claude-log and list commands I allowed more than 3 times".
Error cases: folder deleted while running → recreated on next line; disk full / file locked → line skipped, app keeps working.
