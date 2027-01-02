# Fleet

Feature: fleet
Status: approved 2026-11-15
Updated: 2026-12-15
Relies on: `Win+Alt+X`, `Win+Alt+Z`, `Open Fleet`, `Inbox`, `Mini mode`, `Show in the Claude app`, `Rename the chat…`, `Fork in a terminal`, `Connect to Claude Code`, `Live in the tray (no taskbar button)`, `Show a count on Fleet's icons`, `Servers (ssh names)`, `Answer from the card`, `Answer in the app`, `Allow once`, `Win+Alt+U`

## The problem
You run five or ten Claude Code chats at once in the Claude desktop app.
One of them waits for your approval, and you only notice it ten minutes
later. A finished answer in another chat goes unread.

## What you gain
One small window shows every chat and what it is doing, so you see at a
glance which chat needs you, and you get there with one key.

## Benefits
- See at once which chat needs approval, asks you a question, works, or
  finished while you were away.
- Jump to the chat that waited longest with `Win+Alt+X` and `Enter`.
- Read every reply of the last 7 days on the tab Inbox, so no answer gets
  lost.
- See how full each chat's context is before it compacts.
- Keep your chats in your own groups, in the order you give them: only you
  move a chat there. All other chats are in All chats, with the newest
  message on top.
- Watch Claude chats on your own servers too, over ssh.
- Answer a chat's question or approval from a card above the taskbar,
  without opening the chat.

## Proof points
- Status marks: needs approval, asks you, done not seen, working, waits on
  a server, server job, background, idle, stopped, failed, unknown
  (source: src/plugins/fleet/README.md, "Status marks").
- `Win+Alt+X` brings it forward with the chat that waits longest selected;
  `Enter` opens it (source: docs/ui-map.md, Fleet "Keyboard").
- Inbox: the chats that ask you, then the new replies, newest first; the
  replies of the last 7 days stay there (source:
  src/plugins/fleet/README.md, "Inbox").
- Context ring: fills as the context grows; full is the point where Claude
  Code compacts (source: README, "The context ring").
- Rows rest while you press the mouse, a menu is open or you type (source:
  README, intro list).
- Mini mode: a 30 px column of status marks (source: docs/ui-map.md,
  Fleet "Mini mode").
- A number on the tray icon and the taskbar button: orange for the chats that
  ask you, else blue for new replies (source: docs/ui-map.md, "The number on
  WinCraft Chats' icons").
- Servers: lists Claude chats on the ssh names you enter; nothing on a
  server is changed (source: docs/ui-map.md, Fleet "Servers" tab).
- Answer from the card: a chat's question or approval waits on a card
  above the taskbar for up to 2 minutes; pick an option, tick boxes, type
  your own answer, or Allow once / Deny, without opening the chat; risky
  commands need a second click (source: README, "Answer from the card";
  docs/ui-map.md, "The answer card").
- Free and open source, MIT, no telemetry (source: CONSTITUTION.md,
  principles 2 and 5).
- QUESTION: how many chats do you run at once on a normal day? A real
  number ("I run 8") makes the post stronger, but it must be yours.

## Do not claim
- "It only reads": **Rename the chat…** renames the chat in the Claude
  app, **Show in the Claude app** switches the app's main window to that
  chat, **Fork in a terminal** starts a new chat, and **Connect to Claude
  Code** writes a hook into your Claude Code `settings.json`.
- "It never touches the Claude app": the rename presses the app's own
  menu, with guards before every step (source: README, "Privacy").
- "It works with no setup": **Needs approval** and **Asks you** show only
  after **Connect to Claude Code** (source: README, "How WinCraft tells
  each status").
- "It works with chats in any terminal": from 0.27.0 it lists Claude Code and
  Codex sessions in a terminal on this PC, after their hook is connected. Not
  covered: sessions in WSL; and `Enter` cannot show a terminal inside VS Code
  (source: README, "Sessions in a terminal").
- "Full Codex support": a real approval was not tried yet (my-task 107).
- "It makes a sound": it makes no sound. Its signals are the list, the
  tray badge, the tooltip and a card above the taskbar when a chat needs
  you (**Notify when a chat needs you**, source: README, "Notice"). Do not
  call the card a Windows notification: it is WinCraft's own card.
- "It answers for you" or "it approves by itself": nothing is answered
  without your click or key (source: README, "Answer from the card";
  CONSTITUTION.md, principle 1).
- "Answers chats on your servers": only chats on this PC can be answered
  from the card (source: README, "Answer from the card").
- "Works on Windows 10": WinCraft targets Windows 11 and is not tested on
  Windows 10.
- Any speed number: none is measured for Fleet yet.

## Shots needed
- media/fleet-1.png: the full window with 6-10 chats in two or three
  groups, at least one "Needs approval" and one "Working" mark, the header
  counts visible.
- media/fleet-2.gif: a chat turns to "Needs approval", then
  `Win+Alt+X` and `Enter` bring that chat to the front.

## Shots made
Made with invented chats (`tools/fleet-demo-shots.ps1`), light and dark,
in `marketing/media/fleet/`. They are drawn as the Fleet app at 150 %, with
no window and nothing copied from the screen:
- `parts-<mode>.png`: the window in two parts, tall (1463 x 1598 points): a
  chat that asks, its steps, the tasks with their times, its numbers.
- `half-<mode>.png`: the same at half a screen (800 x 700 points).
- `chats-<mode>.png`: the Chats tab, 12 chats in five projects, every status.
- `answer-<mode>.png`: the answer card with a question and three options.
- `menu-<mode>.png`: a chat's right-click menu.
- `mini-<mode>.png`: mini mode, the column of marks.
- `tasks-<mode>.png`: the Tasks tab with one task open.
