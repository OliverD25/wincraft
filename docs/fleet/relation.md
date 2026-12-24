# How Fleet and WinCraft relate

Decided by the creator on 2026-12-22: two products, one engine. Changed by the
creator on 2026-12-23: Fleet becomes the only app with the chat list, and WinCraft
only links to it. The way there is stage D11,
[../roadmap/stage-D11-one-chat-app.md](../roadmap/stage-D11-one-chat-app.md). Its
first step is built: WinCraft's list is off, and the switch **Show the chat list in
WinCraft** (Settings → Plugins → WinCraft Chats) brings it back.

| | Fleet | WinCraft |
|---|---|---|
| What it is | an app that shows all your coding agents and who needs you | a tray app with the Windows 11 tools Microsoft forgot |
| For whom | people who run coding agents | people who use Windows 11 with many windows |
| Systems | Windows, then Linux, then macOS | Windows 11 only, always |
| The deck | the whole app | one plugin, also called Fleet |
| Rules | [its own constitution](CONSTITUTION.md) | [CONSTITUTION.md](../../CONSTITUTION.md) |
| Page | fleet.intellekt.dev | intellekt.dev/wincraft |
| Releases | its own version, in its own download repository | as today |
| News of a new version | leaves its notice to WinCraft while one of 0.36.0 or newer runs; alone it shows its own | one notice for both apps; **Update all** updates Fleet first, then WinCraft |
| Code | this repository | this repository |

## The parts

```
adapters: Claude Code, Codex, ...
              |
         deck engine          no Windows code, no agent names
          /        \
   Fleet app     WinCraft     each has its own window, tray and hotkeys code
```

The engine never asks which app it runs in. What an app can do (open a window,
show a card, bring a terminal to the front) is handed to the engine as a list of
abilities.

## On one PC

| Installed | What happens |
|---|---|
| only WinCraft | no list. `Win+Alt+X` says that Fleet is not installed, and a click on that installs it. With the switch on, WinCraft shows the list |
| only Fleet | Fleet shows the deck; nothing speaks of WinCraft except one line in About |
| both | Fleet runs the deck. While Fleet does not run, `Win+Alt+X` in WinCraft starts it. With the switch on, WinCraft shows the list whenever Fleet does not run |

When both run:

- One Claude Code hook and one Codex hook serve both apps, so a question is held
  once.
- WinCraft's window tools (the status on WindowDeck's cards, QuickJump's chat
  numbers) go on working from the same data.
- When Fleet closes or crashes, WinCraft takes the open key back within about two
  seconds. With the switch on, its plugin takes the whole deck back.
- With the list off and Fleet not running, no card holds a question: it goes to its
  chat at once.
- Fleet's first start offers to copy groups, favorites, icons and settings from
  WinCraft. It copies and never deletes.

## On Linux and macOS

There is only Fleet. WinCraft is not ported, because its tools repair gaps of
Windows 11. What Fleet has through WinCraft on Windows (WindowDeck, QuickJump
numbers, saved window layouts) does not exist there.

| Ability | Windows | Linux | macOS |
|---|---|---|---|
| the list, statuses, search, statistics | yes | yes | yes |
| the card that shows a question | own card | system notification first | system notification first |
| tray | taskbar tray | where the desktop has one | menu bar |
| global hotkeys | yes | not on every desktop (Wayland limits them) | yes, after a permission |
| bring a terminal to the front | yes | not on every desktop | yes, after a permission |

The Linux and macOS columns are the plan for stage D5. Nothing of them is built
or tested yet.

## When this is looked at again

- Fleet has its own contributors, or its releases block WinCraft's: then two
  repositories.
- Fleet is removed from a PC again by Windows Defender: then the code of
  WinCraft's list stays longer (stage D11, step 2).
