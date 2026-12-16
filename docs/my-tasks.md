# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 89
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 70. Try "Always keep" and the moving status marks in ClaudeDeck

- **State:** Wait: until 2026-12-28. You are watching your kept chats
  for about two weeks (said 2026-12-14). 0.20.150 is installed, and
  "Animate status marks" is set to Always.
- **Kind:** test · **Added:** 2026-12-14 (PC)
- **Why:** you asked that some chats never go away from ClaudeDeck, and
  that busy and waiting chats have moving status marks. Both designs
  were approved on 2026-12-14 (design sections 21 and 22). Built in
  0.20.150.
- **Agent can check:** nothing; only you can see the window.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's bottom line should
   say v0.20.150 or later.
2. Press `Win+Alt+X` to bring ClaudeDeck to the front. Right-click a
   chat you want to keep and pick **Always keep** (or pick the chat and
   press `K`). A small grey bookmark shows right after its name; resting
   the mouse on it shows **Always kept**.
3. Over the next days, check that this chat never moves down into
   **Cold chats**.
4. Optional: archive that chat in the Claude app. It stays in
   ClaudeDeck with a small grey **archived** tag. Click it and tell this
   chat whether the Claude app opened the chat or an empty new one
   (nobody could check this yet).
5. Open the moving marks setting: click the WinCraft icon in the tray,
   pick **Settings…**, click **Plugins** in the left list, click the
   ClaudeDeck tile. Under **View**, set **Animate status marks** to
   **Always**. (The default, **Follow Windows**, keeps them still on
   this PC, because Windows animation effects are off.)
6. Look at ClaudeDeck while a chat works: its ring turns. A chat that
   asks you or needs approval: its mark grows and fades about once a
   second. Idle and done chats stay still.
7. Tell this chat "done 70", or what looked wrong.

**Done when:** a kept chat stays out of Cold chats, and the marks of
busy and waiting chats move.

### 71. See ClaudeDeck show all chats when no chat window is open

- **State:** Wait: put aside. You parked it on 2026-12-14: closing every chat window would stop important running jobs. 0.20.151 and later have the change.
- **Kind:** test · **Added:** 2026-12-14 (PC)
- **Why:** you saw ClaudeDeck go empty when all Claude chat windows
  closed at once, because **Only open windows** is on. Design section 23
  (approved 2026-12-14) shows all chats in that case. Built in 0.20.151.
- **Agent can check:** nothing; it needs all your chat windows closed.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's bottom line should
   say v0.20.151.
2. Wait for the next time all Claude chat windows are closed (or close
   them yourself when it suits you). Press `Win+Alt+X`.
3. ClaudeDeck shows all chats, under a slim blue line: "No chat windows
   are open. Showing all chats."
4. Open any chat in its own window. ClaudeDeck goes back to showing only
   chats with open windows by itself.
5. Tell this chat "done 71", or what looked wrong.

**Done when:** ClaudeDeck is never empty while chats exist.

### 76. Check that WinCraft rests while you are away (0.20.160)

- **State:** Ready to test. 0.20.160 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** the full code check of 2026-12-15 found WinCraft using about
  10% of one CPU core while nobody used the PC: ClaudeDeck redrew its moving
  status marks 20 times a second all night. 0.20.160 stops those frames after
  a minute with no key or mouse input, and reads chats, servers and usage
  less often while you are away.
- **Agent can check:** the tests, and the CPU use of each WinCraft thread
  after you update (ask this chat to measure it).

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.160.
2. Press `Win+Alt+X`. ClaudeDeck comes to the front. While a chat works,
   its mark still moves as before.
3. Leave the PC alone for two minutes, with ClaudeDeck open and a chat
   working. Then move the mouse. Within a few seconds the mark moves again.
4. Open a menu with a submenu under its row in ClaudeDeck, open the
   submenu, close the menu, and open it again. The submenu starts folded.
5. Tell this chat "done 76", or what looked wrong.

**Done when:** the marks move while you work, start again after you come
back, and the submenu starts folded.

### 78. Try kept chats without their own window in ClaudeDeck (0.20.161)

- **State:** Ready to test. 0.20.161 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked for a ClaudeDeck list that holds only the chats you
  need, without a separate window for each (Q&A 2026-12-15). With
  **Only open windows** on, chats marked **Always keep** and chats that ask
  you now show too, with a small "no window" sign, and a new line
  **Add a chat… ({n} not shown)** lets you add more.
- **Agent can check:** the tests; the release page.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.161.
2. Press `Win+Alt+X`. Click the gear at the top of ClaudeDeck. Make sure
   **Only open windows** has a check mark. Press `Esc`.
3. At the end of the Chats list, click **Add a chat… ({n} not shown)**.
   Dimmed chats show under it, newest first.
4. Click one of them. It moves up into its group, with the grey bookmark
   and a small grey crossed-out window after its name. Rest the mouse on
   that sign: the tooltip says "No window of its own. A click opens it in
   the main Claude window."
5. Click that chat's row. The main Claude window shows the chat.
6. Press `Alt+Space`, type part of another chat's name, pick it in
   **ClaudeDeck chats** and press `Shift+Enter`. Its row now says
   **Stop keeping**, and the chat shows in ClaudeDeck. Press `Esc`.
7. Tell this chat "done 78", or what looked wrong.

**Done when:** kept chats without a window show with the sign, the Add
line adds a chat, and Shift+Enter in the palette keeps a chat.

### 79. Try Recently handled in the Waits for you tab (0.20.162)

- **State:** Ready to test. 0.20.162 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** a chat you opened from **Waits for you** dropped out of the
  list at once, so after a switch to another app you could not find it
  again (Q&A 2026-12-15). The tab now keeps the last 10 such chats under
  **Recently handled**.
- **Agent can check:** the tests; the release page.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.162.
2. Press `Win+Alt+X`, then click the **Waits for you** tab.
3. Click a chat that waits there and answer it, or just read its reply.
   Come back to ClaudeDeck. The chat now sits under the heading
   **Recently handled** at the bottom of the tab, newest first.
4. Click that chat there. Its chat opens again.
5. Rest the mouse on a row under **Recently handled** and click the ×
   at its right (tooltip "Remove from Recently handled"). The row goes
   away; the chat itself does not change. Pick another row with `↓` and
   press `Delete`: it goes away too.
6. Tell this chat "done 79", or what looked wrong.

**Done when:** a handled chat shows under Recently handled, a click
opens it, and × and Delete remove rows.

### 80. Sign in to the Bitwarden CLI once, then try Bitwarden search (0.20.165)

- **State:** Ready to test. 0.20.165 is released (checked 2026-12-15). The hotkey is now Win+Alt+Q, because PowerToys Advanced Paste holds Win+Alt+V.
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked to search your Bitwarden passwords from WinCraft
  (Q&A 2026-12-15). The new Bitwarden plugin uses the official Bitwarden
  CLI (`bw`), which this chat installed on 2026-12-15 (version 2026.11.2).
  The CLI needs one sign-in, which only you can do, because it asks for
  your master password.
- **Agent can check:** that `bw status` says "locked" or "unlocked" after
  step 2 (it prints no secrets).

**Steps**

1. Open a new PowerShell window (Start menu, type "PowerShell", `Enter`).
   It must be PowerShell, not WSL: WinCraft uses the Windows `bw`.
2. Type the command below and press `Enter`. Type your Bitwarden email,
   your master password and, if asked, your two-step code. It ends with
   "You are logged in!". Close the window.

   ```powershell
   bw login
   ```

3. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.165.
4. Your WinCraft saved the old hotkey, so set the new one once: right-click
   the WinCraft tray icon, click **Settings…**, then **Hotkeys** in the
   left list. Type "Bitwarden" in **Search by name, plugin or keys**.
   Click the row **Bitwarden: Search** and click **Reset to default**. The
   row now shows `Win+Alt+Q`. Close Settings.
   Then press `Win+Alt+Q`. The palette opens with `bw ` typed and one row,
   **Unlock Bitwarden**. Press `Enter`. The box **WinCraft · Unlock
   Bitwarden** opens. Type your master password and press `Enter`.
5. The palette opens again on `bw `. Type part of a site name, for
   example "git". Your matching logins show.
6. Press `Enter` on one. A balloon says "Password copied. WinCraft clears
   it in 30 seconds." Paste it into Notepad to see it arrived, then wait
   30 seconds and paste again: nothing comes. Press `Win+V`: the password
   is not in the clipboard history.
7. On another login try `Shift+Enter` (copies the username), `Tab` (opens
   the site), and `Ctrl+Enter` on one with a 2FA code (copies the code;
   Bitwarden gives codes only with Premium).
8. Press `Win+L` and sign in to Windows again. Press `Win+Alt+Q`: the row
   is **Unlock Bitwarden** again.
9. Tell this chat "done 80", or what looked wrong.

**Done when:** search finds your logins, the copies work and clear, and
the vault locks with Windows.

### 83. Try Bitwarden word search, cards and notes (0.20.168)

- **State:** Ready to test. 0.20.168 is released (checked 2026-12-15); it adds card fields from notes and the Show window keys.
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked for fuzzy search and for your card data, which copied
  nothing (Q&A 2026-12-15). Search now takes several words in any order,
  small typos, folder names and notes. Cards and secure notes are listed,
  and **Show** opens the whole item.
- **Agent can check:** nothing; it needs your vault.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Press `Win+Alt+Q` and unlock if asked.
3. Type two words of an item's name in the other order, for example
   "card visa" for "Visa card". The item shows.
4. Type a word with one wrong letter, for example "gihtub". GitHub still
   shows, below exact matches.
5. Type a word that is only in an item's notes or its folder name. The
   item shows.
6. Find your card data. A card row's second line is "{brand} · •••• {last
   4}"; a note row says "Secure note". Press `Enter`: the card number (or
   the note text) is copied and cleared after 30 seconds.
7. Only on an item of the **Card** type in Bitwarden (a credit-card
   icon): press `→`, pick **Copy expiry**, then try **Copy security
   code** and **Copy cardholder name** the same way. A login or a note
   that keeps card data in its notes has only **Copy notes** and **Show**:
   Since 0.20.168, a login or note whose notes hold a card number shows
   "Card in notes · •••• {last 4}" on its second line: `Enter` copies the
   number, and `→` offers **Copy expiry**, **Copy security code** (and
   **Copy cardholder name** when the notes label it), **Copy notes** and
   **Show**. Try it on RDE_privat_7275.
8. Press `→`, pick **Show**, press `Enter`. A window
   "WinCraft · {item name}" shows the fields with **Copy** beside each and
   **Closes in 60 seconds**. Press `↓` or `Tab`: a ring moves to the next
   button. Press `Enter` on a **Copy**: that field is copied. Press `Esc`
   (or move to **Close** and press `Enter`).
9. Tell this chat "done 83", or what looked wrong.

**Done when:** word search, typos, notes and cards work, and Show opens
and closes.

### 84. Try the bigger ClaudeDeck answer card (0.20.167)

- **State:** Ready to test. 0.20.167 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked for a bigger card and for the chat's own question
  form not to grey out while you are in the Claude app (2026-12-15).
- **Agent can check:** WinCraft's log line "claude hold: ... (Claude in
  front)".

**Steps**

1. Update WinCraft to 0.20.167 (`Alt+Space`, "update",
   **Update WinCraft**, `Enter`).
2. In a Claude chat, send: "Ask me one question with the AskUserQuestion
   tool: which color, Red or Blue, with a short description for each."
   Stay in the Claude app. No card shows, and the question in the chat
   works at once.
3. Send it again and switch to another app at once (for example your
   browser). The card shows: about 560 px wide, each option with its
   description under it, and **Answer in the app** at the bottom.
4. Click back into the Claude app. The card closes, and the question in
   the chat works.
5. Send it again, switch away, and click **Answer in the app** on the card.
   The chat opens and its question works.
6. Tell this chat "done 84", or what looked wrong.

**Done when:** the card is bigger with descriptions, and the chat's form
is never greyed while you are in the Claude app.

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

### 88. Look at the new Tasks tab in ClaudeDeck (0.20.174)

- **State:** Ready to test. 0.20.174 is released (checked 2026-12-16).
- **Kind:** test · **Added:** 2026-12-16
- **Why:** stage T1 'My tasks in ClaudeDeck' is built; only you can see the tab on screen.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick **Update WinCraft**, press `Enter`.
2. Open ClaudeDeck and click the **Tasks** tab (next to Waits for you). It shows your ready count.
3. Check that each project shows "N ready · M waiting", and that the numbers look right.
4. Click a project, then a task: its steps unfold. Click **Open the file**: your editor opens at the task's heading.
5. Click **Open the project's chat**: the newest chat of that project opens.
6. At the bottom, click **Old and hidden projects**: `_unicomos` is there, and its tasks no longer count on the tab.
7. Unfold a project and click **Hide project**: it moves into that bottom group. Click **Show project** there: it comes back.
8. Unfold a task and click **Hide this task**: the project row now says "1 hidden". Click **Show hidden tasks**, then **Show this task**: it comes back.
9. In the **Chats** tab, right-click a chat near the right edge of the screen and rest the mouse on **Move to group** (or **Quick access number**): the list flies out to the left of the menu, with a `⏴` arrow.
10. In the same menu, rest the mouse on the grey **Fork in the Claude app**: a note says why it cannot work yet.
11. Back in the **Tasks** tab, look at the top right: it says **Sort:** **Latest chat**. Projects with the most recent chat are on top.
12. Click **Latest chat**: a menu lists five orders, each with a short grey explanation. Pick **Most ready tasks**: projects with the most ready tasks move to the top. Try the other orders too.
13. Close and open ClaudeDeck again: the order you picked is kept.

**Done when:** the tab shows the right counts, a task unfolds, the two Open buttons work, hiding and showing a project and a task work, the submenu opens to the left, and the Sort button changes and keeps the order. Tell me "done 88", or what was wrong.
