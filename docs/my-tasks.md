# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 91
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 90. Try the ClaudeDeck submenu window, the answer card for another chat, and the cc search (0.20.178)

- **State:** Ready to test. 0.20.178 is released (checked 2026-12-16).
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** three things you asked for on 2026-12-16: submenus that open
  to the side like Windows menus ("Own small window"), the answer card that
  did not show for a question from another chat, and a short command to
  search ClaudeDeck chats ("cc").
- **Agent can check:** nothing; only you can see the screen.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Submenu: in ClaudeDeck, right-click a chat and rest the mouse on
   **Give a Quick access number**. The list opens in its own small window
   to the right of the menu, past ClaudeDeck's edge if needed, with no
   white flash. Move ClaudeDeck to the right edge of the screen and do it
   again: now it opens to the left. It never opens under the row and
   never covers the menu.
3. Keys in the submenu: open the menu, move to the row with `↓`, press
   `→`. `↑` and `↓` move, `Enter` picks and both menus close; `Esc` or `←`
   closes only the submenu.
4. Answer card: open chat B in the Claude app. Let chat A ask you a
   question (AskUserQuestion). The answer card with the options appears,
   not only "needs you". Open chat A in the app: the card closes and the
   question waits in chat A.
5. cc search: press `Alt+Space`, type `cc` and a space. A "ClaudeDeck"
   chip shows, and the list shows your chats newest first. Type part of a
   chat name: the matching chats show, server chats too while the
   ClaudeDeck window is open. `Enter` opens a chat; `Backspace` on the
   empty box removes the chip.
6. Tell this chat "done 90", or which step looked wrong.

**Done when:** the submenu opens at the side in its own window, the card
shows for a question from another chat, and `cc` finds your chats.

### 89. Open Bitwarden's Show window with Ctrl+O (0.20.177)

- **State:** Ready to test. 0.20.177 is released (checked 2026-12-16).
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** when you closed task 80 you asked for a key for **Show**, so you
  do not have to press `→` and pick it (2026-12-16).
- **Agent can check:** nothing; only you can see the palette.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Press `Win+Alt+Q` and type the name of a secure note.
3. Look at the right panel: **Show** has a "Ctrl+O" keycap next to it,
   the way **Copy notes** has the Enter keycap.
4. Press `Ctrl+O`: the window **WinCraft · {item name}** opens.
5. Do the same on a card and on a login that has notes.
6. Tell this chat "done 89", or what looked wrong.

**Done when:** `Ctrl+O` opens the Show window on a note, a card and a
login with notes.

### 85. Set Bitwarden to lock after a week, and check it stays unlocked (0.20.169)

- **State:** Ready to test. 0.20.169 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked to unlock Bitwarden about once a week, not every two
  hours (2026-12-15). Before, the vault locked on every screen lock and
  every WinCraft restart.
- **Agent can check:** that `%LOCALAPPDATA%\WinCraft\plugins\bitwarden.session`
  exists after the unlock and that bitwarden.json says "After a week".

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Open Settings (tray icon → **Settings…**), click **Plugins** on the
   left, then click the **Bitwarden** tile. Under **Settings**, set
   **Lock the vault** to **After a week**.
3. Press `Win+Alt+Q` and unlock once.
4. Lock Windows with `Win+L`, sign in again, press `Win+Alt+Q`: the items
   show at once, with no unlock box.
5. Next WinCraft update (or Quit and start it again): `Win+Alt+Q` still
   shows the items with no unlock box.
6. Tell this chat "done 85", or what looked wrong.

**Done when:** the vault stays unlocked through a screen lock and a
WinCraft restart.

### 86. Watch an agent change WinCraft, and press Undo (0.20.171)

- **State:** Ready to test. 0.20.171 is released (checked 2026-12-16); skip 0.20.170.
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** stage A1 'Agent door' (docs/roadmap.md): agents and AI chats
  now change WinCraft with the `wincraft` command. Each change shows a
  WinCraft notice with Undo (Principle 1, Never surprise the user).
- **Agent can check:** the command's JSON answer and the line in
  `%LOCALAPPDATA%\WinCraft\agent-audit.jsonl`.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Tell this chat "updated". The agent then runs
   `wincraft setting set bitwarden.lock_after week` on your PC.
3. A notice above the taskbar says "An agent set Bitwarden: Lock the vault
   to After a week". Press **Undo** on it: it says "Undone".
4. Tell this chat what you saw; the agent sets "After a week" again.
5. Open Settings (tray icon → **Settings…**) → **General**, click
   **Add wincraft to PATH**. Open a new terminal and type
   `wincraft describe`: JSON text appears.

**Done when:** the notice showed, Undo put the old value back, and
`wincraft` works in a new terminal.
