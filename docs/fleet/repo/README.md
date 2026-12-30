# Fleet

**Fleet by intellekt** is a small Windows 11 app that lists your coding agents'
chats, shows what each one is doing and which one needs you. It works with
Claude Code (in the Claude desktop app and in a terminal) and, new and little
tested, with Codex in a terminal.

[Download fleet.exe](https://fleet.intellekt.dev/download) ·
[All versions](https://github.com/OliverD25/fleet/releases) ·
[Website](https://fleet.intellekt.dev/) ·
[Source code](https://github.com/OliverD25/wincraft) ·
[Report a problem](https://github.com/OliverD25/fleet/issues)

![The Fleet window: made-up chats in groups by project, each with a status mark, its model and the time since its last activity](https://raw.githubusercontent.com/OliverD25/wincraft/main/marketing/media/fleet/chats-dark.png)

*The chats in the picture are made up. The marks "Needs approval" and "Asks
you" in it need the connection to Claude Code, which you switch on in the
settings.*

## What it shows

- **Chats**: every chat with a mark that says working, done and not seen yet,
  waiting for a background job, idle, stopped or failed. The newest message is
  on top. You can put chats into groups of your own, and a sub-session shows
  while it works, asks or has a new reply.
- **Who needs you**: after **Connect to Claude Code**, a chat that asks you
  something or needs your approval says so, and a card above the taskbar shows
  the question. You can answer it there.
- **Terminals**: a session you started in a terminal yourself is in the list
  too, after **Connect to Claude Code** or **Connect to Codex**. `Enter` on it
  brings its terminal to the front.
- **Inbox**: the chats that ask you, then the new replies, each chat once.
  You read a reply there without opening the chat.
- **Tasks**: the open tasks in the `docs/my-tasks.md` files of your projects.
- **Projects**: the projects of the Claude app with their active threads (beta).
  It is off until you turn it on.
- **Stats**: how many tokens each chat used, today and in 7 days.
- **The picked chat**: a wide window shows one chat at the right: its question,
  its plan, your tasks, its context, and an estimate of what it cost.
- **Servers**: the chats on your own servers, over ssh, when you enter their
  names. It is off until you do.
- **Mini mode**: a narrow column with only the marks.

A click on a chat brings it to the front. `Win+Alt+X` opens Fleet from
anywhere, and every hotkey can be changed.

## Not in this version

- Windows 11 only.
- Codex: an approval was tested only with made-up events, not yet with a real
  one. Codex sessions in its desktop app were not tested.
- For chats on your own servers it shows no questions and no approvals.

## Get it

1. Download [fleet.exe](https://fleet.intellekt.dev/download),
   the newest version. Its checksum and the older versions are on the
   [releases page](https://github.com/OliverD25/fleet/releases). Versions below
   1.0.0 are marked as pre-releases there.
2. Start it. **Windows SmartScreen may warn: the exe is not signed yet.** Click
   **More info**, then **Run anyway**.
3. Fleet starts in the tray, next to the clock. Click its icon, or press
   `Win+Alt+X`.

That is enough to use it. To let Fleet tell you that a chat asks something,
connect it once: right-click its tray icon, **Settings…**, **Chats**, **Connect
to Claude Code**. It adds one entry to your Claude Code settings and keeps a
copy of the file from before. **Disconnect from Claude Code** takes the entry
out again. Chats you start after that are covered.

For Codex, click **Connect to Codex** on the same page. Then type `/hooks` in
Codex and trust the new entries: Codex asks for this once.

To let it update itself and to have it in the Start
menu, install it once. Open Windows Terminal from the Start menu and run:

```powershell
& "$env:USERPROFILE\Downloads\fleet.exe" --install
```

It copies the exe to `%LOCALAPPDATA%\Programs\Fleet`, adds a Start menu shortcut
and starts the copy. No administrator rights are needed.

To check a download, compare this with the line in the release's
`SHA256SUMS.txt`:

```powershell
(Get-FileHash "$env:USERPROFILE\Downloads\fleet.exe").Hash.ToLower()
```

To remove it, first click **Disconnect from Claude Code** on the **Chats**
settings page, if you connected it. Then run `& "$env:LOCALAPPDATA\Programs\Fleet\fleet.exe" --uninstall`.
It closes Fleet and removes the shortcut and the start at sign-in. Then delete
`%LOCALAPPDATA%\Programs\Fleet` and, for the settings, `%LOCALAPPDATA%\Fleet`.

## What it reads

On your PC, and only to read:

- the Claude desktop app's session files
  (`%APPDATA%\Claude\claude-code-sessions`);
- the transcripts of your chats (`%USERPROFILE%\.claude\projects`);
- your Claude Code settings (`%USERPROFILE%\.claude\settings.json`), for the
  point where a chat gets compacted and to see if a connection is there. Only
  **Connect to Claude Code** and **Disconnect from Claude Code** write to it;
- once connected: what Claude Code tells the entry, that is the question or the
  command that waits and the chat's name;
- when Codex is on the PC: its session files (`%USERPROFILE%\.codex\sessions`)
  and its settings (`%USERPROFILE%\.codex\config.toml`). Only **Connect to
  Codex** and **Disconnect from Codex** write to the settings;
- `docs/my-tasks.md` in your chats' project folders;
- the titles of the Claude app's windows, to know which chat is in front.

With server names entered, it also reads those servers over ssh, with the keys
your own ssh uses, and changes nothing on them.

Its own settings and what it worked out are in `%LOCALAPPDATA%\Fleet`.

## What it never does

- It sends nothing about you or your chats anywhere. There is no account and no
  telemetry.
- It never sends a message to a chat, and never archives or closes one. The one
  thing it passes on is your own answer on the card, when you click it.
- It never installs an update by itself. It asks GitHub for a new version about
  every hour and downloads it ahead, except on a metered connection. Both can be
  switched off in **Settings → About**.
- It does not start with Windows until you switch that on.

Three things in a chat's menu do change something, and only when you pick them:
**Rename the chat…** renames it in the Claude app too, **Show in the Claude app**
makes the app show that chat, and **Fork in a terminal** starts a new chat.

## With WinCraft on the same PC

WinCraft, a tray app by the same maker, had the same list as one of its tools.
From WinCraft 0.35.0 the list there is off, and `Win+Alt+X` in WinCraft opens
Fleet. While both run, a chat in Fleet can get a number or a letter, and
`` Win+` `` with that key opens it. At its first start Fleet offers
**Copy from WinCraft**:
your groups, favorites, icons, notes, hidden chats, settings, hotkeys and theme.
WinCraft's files are only read. One connection to Claude Code serves both apps,
so **Disconnect from Claude Code** stops it for both.

## Source code and licence

This repository holds the downloads and the reported problems. The code is in
[OliverD25/wincraft](https://github.com/OliverD25/wincraft), together with
WinCraft, a tray app with tools for Windows 11. Each release
here is built from the tag `fleet-v<version>` there.

Free and open source under the [MIT licence](LICENSE).

Fleet works with Claude Code and Codex. It is not made or endorsed by Anthropic
or OpenAI.
