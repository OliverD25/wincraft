# Stage D11: One chat app

Planned 2026-12-23 with the creator, who said: "generally I would strongly like that
claudedeck would be outdated but Fleet the only app that runs this kind of feature".

## Decided by the creator (2026-12-23, by click)

| Question | Answer |
|---|---|
| What stays in WinCraft about chats | only the links to Fleet: a command and a hotkey that open or install it, the chat states on WindowDeck's cards, the QuickJump numbers of chats |
| When the list goes | in two steps: off in the next version, with one switch to bring it back; the code goes after Fleet ran 14 days without being removed |
| Chat numbers | Fleet gives them, through WinCraft, before the list is switched off |
| Roadmap | stage D11, built before D6 'Fast' and D7 'Your own plugins' |

## Facts (2026-12-23)

- QuickJump and the list meet only in `src/core/quick_pins.rs`: QuickJump publishes
  what each place holds, the list sends asks (`Ask`). Inside one process this is a
  shared list and a posted message. Fleet is another process, so it sees nothing.
- WinCraft's list already steps back while Fleet runs (`src/core/host/step_back.rs`).
  Its switch, files and settings stay as they are.
- The states on WindowDeck's cards come from the Claude Code hook
  (`src/core/host/waits.rs`), not from the list's window.
- WinCraft 0.34.0 can open or install Fleet (`src/core/other_install.rs`).
- GitHub counts a few downloads per version, so there are nearly no other users yet.

## Step 1: Fleet gets the numbers, WinCraft's list is off

**Part A. Chat numbers in Fleet.** While WinCraft runs with QuickJump on, Fleet shows
the number or letter of a chat and its menu gives and takes one, as WinCraft's list
does. Fleet's favorites hold the first ten numbers, as before. Without WinCraft, or
with QuickJump off, Fleet shows nothing of it.

**Part B. The list is off in WinCraft.**
- WinCraft's list behaves as stepped back all the time: no window, tray icon or card.
- `Win+Alt+X` (the key the user set for the list) opens Fleet. When Fleet is not
  installed, a notice says so, and a click on it installs Fleet. Nothing is
  downloaded without a click.
- The palette and the tray menu open Fleet in place of the list.
- Settings has one switch, **Show the chat list in WinCraft**, off. On brings the
  list back at once, with all its groups and settings.
- After the update one notice says what changed (Principle 1, Never surprise the
  user).
- With no Fleet running, a question of Claude Code or Codex goes to its chat.

## Step 2: the list goes from WinCraft

Not before 14 days after the release of step 1, and only when nothing removed Fleet
from the creator's PC in that time. The switch, the list's settings page and its
texts go from WinCraft. The files of the list stay in WinCraft's folder, so Fleet can
still copy them. The code in `src/plugins/fleet` stays: it is Fleet.

## Not in this stage

Linux, macOS, a signed exe, and any change to Fleet's own look.
