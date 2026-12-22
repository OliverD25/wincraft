# Fleet

**Fleet by intellekt** is a small Windows 11 app that lists your Claude Code
chats from the Claude desktop app and shows what each one is doing.

[Download](https://github.com/OliverD25/fleet/releases) ·
[Website](https://fleet.intellekt.dev/) ·
[Source code](https://github.com/OliverD25/wincraft) ·
[Report a problem](https://github.com/OliverD25/fleet/issues)

![The Fleet window: made-up chats in groups by project, each with a status mark, its model and the time since its last activity](https://raw.githubusercontent.com/OliverD25/wincraft/main/marketing/media/claudedeck/chats-dark.png)

*The chats in the picture are made up. The marks "Needs approval" and "Asks
you" in it need a connection to Claude Code, which this version does not have
yet.*

## What it shows

- **Chats**: every chat with a mark that says working, done and not seen yet,
  waiting for a background job, idle, stopped or failed. You put the chats into
  groups and order them yourself; rows do not move on their own.
- **News**: the replies your chats finished in the last 24 hours.
- **Tasks**: the open tasks in the `docs/my-tasks.md` files of your projects.
- **Stats**: how many tokens each chat used, today and in 7 days.
- **Servers**: the chats on your own servers, over ssh, when you enter their
  names. It is off until you do.
- **Mini mode**: a narrow column with only the marks.

A click on a chat brings it to the front. `Win+Alt+X` opens Fleet from
anywhere, and every hotkey can be changed.

## Not in this version

- Fleet does not know yet when a chat waits for your approval or asks you a
  question. **Connect to Claude Code** on its **Chats** settings page only says
  so and changes nothing.
- It lists the chats of the Claude desktop app, not sessions you started in a
  terminal yourself.
- Windows 11 only.

## Get it

1. Open the [releases page](https://github.com/OliverD25/fleet/releases) and
   download `fleet.exe` from the newest release. Versions below 1.0.0 are marked
   as pre-releases.
2. Start it. **Windows SmartScreen may warn: the exe is not signed yet.** Click
   **More info**, then **Run anyway**.
3. Fleet starts in the tray, next to the clock. Click its icon, or press
   `Win+Alt+X`.

That is enough to use it. To let it update itself and to have it in the Start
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

To remove it, run `& "$env:LOCALAPPDATA\Programs\Fleet\fleet.exe" --uninstall`.
It closes Fleet and removes the shortcut and the start at sign-in. Then delete
`%LOCALAPPDATA%\Programs\Fleet` and, for the settings, `%LOCALAPPDATA%\Fleet`.

## What it reads

On your PC, and only to read:

- the Claude desktop app's session files
  (`%APPDATA%\Claude\claude-code-sessions`);
- the transcripts of your chats (`%USERPROFILE%\.claude\projects`);
- your Claude Code settings (`%USERPROFILE%\.claude\settings.json`), for the
  point where a chat gets compacted and to see if a connection is there;
- `docs/my-tasks.md` in your chats' project folders;
- the titles of the Claude app's windows, to know which chat is in front.

With server names entered, it also reads those servers over ssh, with the keys
your own ssh uses, and changes nothing on them.

Its own settings and what it worked out are in `%LOCALAPPDATA%\Fleet`.

## What it never does

- It sends nothing about you or your chats anywhere. There is no account and no
  telemetry.
- It never sends a message to a chat, and never archives or closes one.
- It never installs an update by itself. It asks GitHub for a new version about
  every hour and downloads it ahead, except on a metered connection. Both can be
  switched off in **Settings → About**.
- It does not start with Windows until you switch that on.

Three things in a chat's menu do change something, and only when you pick them:
**Rename the chat…** renames it in the Claude app too, **Show in the Claude app**
makes the app show that chat, and **Fork in a terminal** starts a new chat.

## Source code and licence

This repository holds the downloads and the reported problems. The code is in
[OliverD25/wincraft](https://github.com/OliverD25/wincraft), together with
WinCraft, a tray app that has the same window as one of its tools. Each release
here is built from the tag `fleet-v<version>` there.

Free and open source under the [MIT licence](LICENSE).

Fleet works with Claude Code. It is not made or endorsed by Anthropic.
