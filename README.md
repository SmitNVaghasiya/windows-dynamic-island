<div align="center">

<img src="src-tauri/icons/128x128@2x.png" width="96" alt="Dynamic Island icon" />

# Dynamic Island for Windows

A Dynamic Island for your Windows desktop, with extra tools for people who run Claude Code all day.

[**Download for Windows**](https://github.com/SmitNVaghasiya/windows-dynamic-island/releases/latest) &nbsp;|&nbsp; [What this fork adds](#what-this-fork-adds) &nbsp;|&nbsp; [Original project](https://github.com/HeyyCzer/windows-island)

<img src="docs/demo.gif" width="760" alt="The island in use: a message arrives, the next song starts, Claude Code asks to run a command and the volume changes" />

</div>

This is a modified version of [Windows Island](https://github.com/HeyyCzer/windows-island) by [HeyyCzer](https://github.com/HeyyCzer). It has everything the original has, plus the features below.

## What this fork adds

<img src="docs/screenshots/fork-cards.png" width="380" align="right" alt="Cards in the top-right corner: a command to allow or deny, a WhatsApp message and a finished session" />

**Cards that wait for you.** Permission requests, finished sessions and app notifications stack up in the top-right corner. They stay until you deal with them and never take the keyboard from the app you're typing in.

**Typed replies.** Instead of a plain "no", tell Claude what to do instead, right on the card.

**Questions and plans.** Pick an answer to Claude's question, or approve its plan, without opening the terminal.

**Shortcuts for every answer.** `Ctrl+Alt+Y` allows, `Ctrl+Alt+N` denies and `Ctrl+Alt+R` replies. You can change all three.

**Jump to the right terminal tab.** Start Claude Code with [`cc`](#open-sessions-with-cc), then click its session or its finished card to go straight to that tab.

**A daily command log.** What Claude asked, what you answered and what ran, in one file per day on your PC. Files older than 60 days are deleted, and you can turn the log off.

<br clear="right" />

| Reply | Answer a question | Approve a plan |
| :---: | :---: | :---: |
| <img src="docs/screenshots/fork-reply.png" width="270" alt="A typed reply to a permission request" /> | <img src="docs/screenshots/fork-question.png" width="270" alt="A question from Claude with three answers to pick from" /> | <img src="docs/screenshots/fork-plan.png" width="270" alt="A plan from Claude with an Approve plan button" /> |

### Tools for the whole PC

- **Launcher:** `Alt+Space` opens apps, settings and files, searches words inside files and does sums
- **Screen time:** time per app today and over 7 days, saved only on your PC. Apps you choose are never recorded
- **System monitor:** what each app uses, a button to close it, and readings you can look back at
- **Clipboard:** search what you copied, pin what you want to keep, click to paste
- **Quick controls:** volume per app, sound output, microphone mute and screen brightness
- **Notes:** a scratchpad that saves as you type
- **Find on screen:** also reads the exact names of desktop icons and files in open folders

## Everything else in the island

- **AI agents:** live status, plan limits and token use for Claude Code, Codex and Antigravity
- **Ask Claude:** a chat from anywhere with `Ctrl+Alt+Space`, using your Claude Code login
- **Music:** controls, artwork and synced lyrics for Spotify, browsers and other players
- **Find on screen:** `Ctrl+Alt+F` finds text on any monitor, even inside pictures
- **Live activities:** volume, battery, Bluetooth headphones, and progress sent by your own scripts
- **Everyday tools:** weather, calendar, GitHub, notifications, a file shelf and a water reminder
- **Your style:** a notch or a floating pill, at the top of the screen or in the taskbar
- **Plugins:** add more modules, or [write your own](docs/plugins/README.md)

The [original README](https://github.com/HeyyCzer/windows-island#readme) covers these in detail.

## Install

You need Windows 10 or 11.

1. Download the installer from the [latest release](https://github.com/SmitNVaghasiya/windows-dynamic-island/releases/latest). `setup.exe` installs for your user only; the `.msi` installs for the whole PC and needs admin rights. Pick one and stay with it.
2. Run it. If Windows shows a SmartScreen warning, choose **More info**, then **Run anyway**.
3. Connect Claude Code: open **Settings → Modules → AI Agents → Claude Code integration** and choose **Enable**. Restart any Claude Code sessions that are already open.

Enabling adds hooks and a status line to `~/.claude/settings.json`, and saves a backup first.

### Open sessions with cc

Copy [`cc.ps1` and `cc.cmd`](scripts/fork) into a folder on your `PATH`, then run this in a project folder:

```powershell
cc research            # opens a tab named "<project> - research"
cc bugs --model opus   # anything after the name goes to claude
```

## Privacy

There is no account, analytics or telemetry. Modules that need an online service, such as weather or GitHub, talk to it directly. The command log, screen time, usage readings, notes, pinned clipboard entries and the launcher's recent list are kept on your PC. Read the [privacy policy](docs/privacy/index.md).

## Build it yourself

You need [Bun](https://bun.sh) and [Rust](https://rustup.rs).

```sh
bun install
bun run app:dev          # the app, with hot reload
bun run app:build:local  # installers, without a signing key
```

`bun run dev` opens the interface in a browser with sample data. Scripts can also show alerts in the island through the [local API](docs/local-api/README.md). Notes on this fork's changes are in [`docs/fork`](docs/fork/README.md).

## Credits and license

Original by [HeyyCzer](https://github.com/HeyyCzer), based on [Vorssaint](https://vorssaint.com). Modified by [SmitNVaghasiya](https://github.com/SmitNVaghasiya) since December 2026.

Some code is adapted from [PixelPerch](https://github.com/Rover1218/PixelPerch) by Rover1218 (screen time, system monitor, launcher, Quick Controls) and [RustyFiles](https://github.com/gelenmedya/rustyfiles) by gelenmedya (file search in the launcher), both under the MIT License. Thanks to both.

Licensed under the [GNU General Public License v3.0](LICENSE) or later, with an attribution term: see [NOTICE](NOTICE). For problems with this version, [open an issue here](https://github.com/SmitNVaghasiya/windows-dynamic-island/issues), not in the original project.
