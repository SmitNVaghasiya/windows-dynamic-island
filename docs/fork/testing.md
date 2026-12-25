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
- [ ] Reply → type "use dir instead" → Deny button: Claude gets the text. Same with Ctrl+Alt+N. With an empty box, both are a plain deny.
- [ ] A request arrives: a sound plays (AI Agents settings: change, volume, off). During quiet hours: no sound.
- [ ] Two requests waiting: Ctrl+Alt+Y answers the oldest; the second then shows.
Error cases: answering in the terminal while the reply box is open → box's request disappears, no crash; Claude Code closed mid-request → request released after the turn ends.

## B. Command log
- [ ] Settings → AI Agents → Open folder: Explorer opens `claude-log`.
- [ ] After a Claude Code session: today's file has `request`, `decision` and `ran` lines with full commands.
- [ ] Reply with text: the `decision` line has your text as `message`.
- [ ] Answer in the terminal instead: `request` then `ran`, no `decision`.
- [ ] Turn the toggle off: no new lines are written.
- [ ] Claude writes a big file: its log line's input is cut with "…".
- [ ] Ask Claude Code: "read today's claude-log and list commands I allowed more than 3 times".
Error cases: folder deleted while running → recreated on next line; disk full / file locked → line skipped, app keeps working.

## E. Questions and plan approvals
- [ ] Ask Claude something that makes it ask you a multiple-choice question: options show in the island; pick one, Send answers; Claude continues with that answer.
- [ ] Multi-select question: pick two; Claude receives both.
- [ ] Send answers stays disabled until every question has an answer.
- [ ] In plan mode, Claude finishes a plan: the plan shows in the island; Approve plan → Claude leaves plan mode and starts.
- [ ] Reply on a plan with "add tests first": Claude stays in plan mode and revises.
- [ ] Ctrl+Alt+Y on a question does nothing (needs an answer); Ctrl+Alt+N skips it.
Error cases: answering in the terminal first → island card disappears; very long plan → scrolls, cut at 20,000 characters.

## C. Top-right notification stack
- [ ] A permission request appears as a card at the top-right, not over the taskbar; the island doesn't pop open.
- [ ] Two sessions ask at once: two cards stacked; answering one removes it.
- [ ] Claude finishes: a "Finished" card with the start of its reply; clicking it opens the session (cc tab, else VS Code); x only closes it.
- [ ] A WhatsApp/Teams notification (Notifications module enabled) shows as a card; clicking opens the app.
- [ ] Cards appearing never steal the keyboard from the app you're typing in.
- [ ] Reply in a card: typing works; Esc gives the keyboard back.
- [ ] Taskbar moved to the top / display scaling 125% or 150%: stack stays inside the screen at the top-right.
- [ ] Second monitor: stack follows the monitor the island is on.
- [ ] Setting off: no cards; the island behaves as before (pops open, reply shortcut opens the island).
- [ ] More cards than fit the screen: the mouse wheel scrolls to the last one.
- [ ] Open and close the island a few times: clicks land right away, on the card and beside it.
- [ ] Two requests: Ctrl+Alt+Y answers the top card; Ctrl+Alt+R opens the reply box on the top card only.
- [ ] Reply box open, then answer the request in the terminal: card disappears and the keyboard returns to your app.
Error cases: many cards → window caps at screen height (scroll inside cards); no notifications access → only Claude cards.

## D. `cc` launcher + jump to tab
Setup: copy `scripts/fork/cc.ps1` and `cc.cmd` to a folder on PATH; open a new terminal.
- [ ] In a project folder run `cc research`: a new tab "project - research" opens with Claude running.
- [ ] `cc` twice: tabs "project-1" and "project-2".
- [ ] Switch to another tab/app, click the "research" session in the island: that exact tab is selected and its window comes to the front.
- [ ] Session started with plain `claude`: click opens the project in VS Code (as before).
- [ ] In the cc tab run /clear, then click the session again: still jumps to the tab.
- [ ] Two Terminal windows (one per screen): click jumps to the right window and tab without moving it.
- [ ] Terminal minimised: click restores it on the right tab.
Error cases: tab closed → falls back to VS Code; renamed tab → falls back to VS Code; `wt.exe` missing → `cc` prints an error.

## I. Search, settings and shelf (0.8.3)
- [ ] Show the desktop, search an icon's name: that icon is marked. Also one whose name wraps onto two lines.
- [ ] Open a folder with `package.json`, search `package.json`: it's marked (search `package` if Explorer hides file extensions). Scroll it out of view and read again: not marked.
- [ ] Cover an icon with a window and read the screen again (↻): nothing is marked on that window for it.
- [ ] Search a word in a web page or a picture: found as before.
- [ ] Shelf: put a file from a USB stick on it, unplug, wait 20 s, plug in: the file is back. Delete a shelf file: it leaves the shelf.
- [ ] Change a setting, restart: it's kept.
Error cases: damaged `settings.json` → the app starts with defaults and keeps the old file as `settings.json.bad`.

## J. Screen time (0.9.0)
- [ ] Use three apps, then WhatsApp, lock, unlock. Settings → Screen time → Open folder: today's file has the three with the right times and nothing about WhatsApp. Only VS Code and Terminal have a title.
- [ ] Leave the PC alone for 3 minutes: that time isn't counted. The same with a video playing: it is.
- [ ] The panel shows today and the last 7 days. Switch the module off: no new lines.
- [ ] Known limit: Instagram or WhatsApp in a browser counts as time in the browser.

## K. Monitor (0.10.0)
- [ ] Open the monitor: the apps are listed, refresh about every 2 s, and each column sorts them.
- [ ] Explorer, the island and Windows' processes have no X.
- [ ] Notepad with unsaved text, X, Close: Notepad asks to save, and "Force end" shows after 3 s.
- [ ] Calculator, X, Close: it closes. An app run as administrator: a message says Windows didn't allow it.
- [ ] After 2 minutes, Settings → System monitor → Open folder: today's file has lines, none with WhatsApp or Instagram. Switch "Save readings" off: no new lines.

## L. Launcher (0.11.0)
- [ ] Alt+Space in Notepad: the box opens with the cursor in it. Esc: typing goes back to Notepad.
- [ ] Type an app's name, Enter: it opens, and is under "Opened lately" next time. WhatsApp isn't listed there.
- [ ] "display", "device manager", "15% of 200", "2 km to m": a settings page, a tool and two answers. Enter on an answer copies it.
- [ ] Part of a file name, then a word that's only inside a document: under "Files" and "Words inside files".
- [ ] Ctrl+Enter on a file: its folder opens with the file selected. Paste a full path: that file is offered.
- [ ] Settings → Shortcuts: change Alt+Space. With another app holding it, a message says it's taken. Module off: Alt+Space opens the window menu again.

## M. Clipboard and notifications (0.12.0)
- [ ] Click in Notepad, then click a text in the clipboard panel: it's pasted there. The same with a picture into Paint.
- [ ] Search a word near the end of a long copied text: it's found. Ctrl+Enter copies without pasting, Esc returns to Notepad.
- [ ] Minimise the window used before, click an entry: the panel says it was copied, not pasted.
- [ ] Pin a text and a picture, copy 25 more things, press Clear, restart the app: both pins are still there, the rest is gone.
- [ ] Copy a password from a password manager: it doesn't appear.
- [ ] Get a notification and wait 6 minutes: the count stays on the closed island, and goes when the tab is opened.
- [ ] Close a corner card: it's gone from Windows' Notification Center. Dismiss one there: its corner card closes.
- [ ] Let a popup disappear by itself: the notification is still in Windows' Notification Center.

## N. Notes and Quick Controls (0.13.0)
- [ ] Type in Notes, press Esc at once, open it again: the text is there. Type, quit from the tray, start again: still there.
- [ ] Volume keys: the bar shows as before. Switch the output in Windows' settings: no bar. Unplug the headphones and plug them in: the keys show the bar again within about 3 s.
- [ ] Play something in two apps: moving one app's slider changes only that app. At 0 it is muted.
- [ ] With two outputs, click the other one: the sound moves there.
- [ ] Mute the microphone during a call: the other side can't hear you.
- [ ] Laptop brightness follows the slider, and the slider follows the brightness keys. An external monitor shows as "Screen 1" if it supports DDC/CI.
- [ ] Settings → About: HeyyCzer first, then PixelPerch and RustyFiles; both links open.
