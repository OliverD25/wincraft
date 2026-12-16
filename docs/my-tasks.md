# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 90
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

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

### 84. Try the bigger ClaudeDeck answer card, set its size, and see the new icon (0.20.176)

- **State:** Ready to test. 0.20.176 is released (checked 2026-12-16).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked for a bigger card (2026-12-15), then for settings for
  its size and text size (2026-12-16), and for the chat's own question
  form not to grey out while you are in the Claude app.
- **Agent can check:** WinCraft's log line "claude hold: ... (Claude in
  front)".

**Steps**

1. Update WinCraft (`Alt+Space`, "update", **Update WinCraft**, `Enter`).
2. In a Claude chat, send: "Ask me one question with the AskUserQuestion
   tool: which color, Red or Blue, with a short description for each."
   Stay in the Claude app. No card shows, and the question in the chat
   works at once.
3. Send it again and switch to another app at once (for example your
   browser). The card shows: about 720 px wide, with bigger text than
   before, each option with its description under it, and **Answer in
   the app** at the bottom.
4. Click back into the Claude app. The card closes, and the question in
   the chat works.
5. Open WinCraft Settings → **Plugins** → click the **ClaudeDeck** tile.
   Under **Settings**, set **Answer card width** to 900 and **Answer card
   text size** to 18.
6. Send the question again and switch away. The new card is wider and its
   text is bigger. Click an option: the click hits the option you meant.
7. Click **Answer in the app** on the card. The chat opens and its
   question works.
8. Tell this chat which width and text size suit you.
9. After the update, look at ClaudeDeck's new
   icon, three amber cards: on its tray icon (the red count still reads),
   its window title, the ClaudeDeck tile in Settings → **Plugins**, and
   the **ClaudeDeck chats** rows in the palette (`Alt+Space`, then type
   the name of one of your chats, for example "wincraft"; the group heading
   reads **ClaudeDeck chats**. Typing the words "claudedeck chats" finds
   only commands, which keep the blue tile). Tell this chat "done 84", or what looked wrong.

**Done when:** the card follows the two settings, clicks hit the right
option at the bigger size, the new icon shows in all four places, and the chat's form is never greyed while you
are in the Claude app.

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
2. Open Settings (tray icon → **Settings…**), pick **Bitwarden** on the
   left, set **Lock the vault** to **After a week**.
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
