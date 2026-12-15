# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 83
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

### 80. Sign in to the Bitwarden CLI once, then try Bitwarden search (0.20.163)

- **State:** Ready to test. 0.20.163 is released (checked 2026-12-15).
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
   v0.20.163.
4. Press `Win+Alt+V`. The palette opens with `bw ` typed and one row,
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
8. Press `Win+L` and sign in to Windows again. Press `Win+Alt+V`: the row
   is **Unlock Bitwarden** again.
9. Tell this chat "done 80", or what looked wrong.

**Done when:** search finds your logins, the copies work and clear, and
the vault locks with Windows.

### 81. Run the 2-minute hook test in the Claude app (step 0 of answer-from-the-card)

- **State:** Ready to test. The test folder is set up (2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** answering a chat's question from the ClaudeDeck card works
  through WinCraft's Claude Code hook, which must hold the question while
  you answer on the card. The docs do not say whether the Claude app shows
  the question while a hook holds it. Only the desktop app can show this:
  in command-line mode the question tool does not exist (checked
  2026-12-15). The plan is
  `C:\Users\Admin\.claude\plans\wincraft-claudedeck-answer-from-card.md`.
- **Agent can check:** the log `hook-log.txt` in the test folder (times
  when the test hook started and ended).

**Steps**

1. In the Claude desktop app, start a new Code session in the folder
   `E:\codespace\_claude_code\_rde\wincraft-hook-test`. It holds only a
   test hook that waits 30 seconds, then answers with the first option.
2. Send this message to that session:

   ```text
   Call the AskUserQuestion tool once: question "Which color?", header "Color", options Red and Blue, single choice. Then reply with ANSWER=<the answer you got>.
   ```

3. Watch for 30 seconds. Note: did the question card with Red and Blue
   appear in the chat during those 30 seconds, or not? Do not click it.
4. After about 30 seconds the chat should reply "ANSWER=Red" by itself.
   Note what it replied.
5. If your session asks before running commands, send this too:

   ```text
   Run this shell command: echo test > approval-test.txt
   ```

   When the approval prompt shows, click allow at once. Note whether the
   command ran right away or only after about 45 seconds.
6. Tell this chat "done 81" with what you saw in steps 3, 4 and 5. Then
   you can archive that test session.

**Done when:** we know whether the app shows a held question, whether the
hook's answer reaches Claude, and whether an approval waits for the hook.

### 82. Try answering a chat's question and approval from the ClaudeDeck card (0.20.164)

- **State:** Ready to test. 0.20.164 is released (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you asked to answer Claude's questions without opening the chat
  (Q&A 2026-12-15). WinCraft's hook now holds a question or approval for
  up to 2 minutes while you answer on the card. Task 81 (the hook test)
  decides whether the card keeps **Answer in the app**; this task tries
  the whole feature.
- **Agent can check:** the tests; whether `settings.json` has the new
  hook timeout after step 2.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.164.
2. Press `Win+Alt+X`, click the gear, then **All settings…**. Settings
   opens on ClaudeDeck's page. Under the heading **Claude Code**, the row
   **Claude Code hook** says "Connected, but the hook needs an update".
   Click **Connect to Claude Code**. The help line now says "Connected to
   Claude Code". Close Settings.
3. In any Claude Code chat, send: "Ask me one question with the
   AskUserQuestion tool: which color, Red or Blue." Then switch at once
   to another window (so the chat's window is not in front).
4. A card shows above the taskbar: "WinCraft · ClaudeDeck", "{chat name}
   asks you", Red and Blue, and "Goes to the app in 1:5x". Click **Blue**.
   Open the chat: Claude got "Blue".
5. Repeat step 3, but this time press `Win+Alt+U`, then `1`, then
   `Enter`. Claude gets "Red".
6. Repeat step 3 and do nothing for 2 minutes. The card closes and the
   question shows in the chat as before.
7. Repeat step 3, then open ClaudeDeck's **Waits for you** tab: the chat's
   row shows the same answer buttons under it. Answer there.
8. If your chats ask before running commands: ask a chat to run
   `Remove-Item approval-test.txt`, and switch away. The card shows the
   command in red with **Deny** and **Allow once**. Click **Deny**.
9. Tell this chat "done 82", or what looked wrong.

**Done when:** a question and an approval can be answered from the card,
with the keyboard and from the Waits for you tab, and an unanswered
question reaches the chat after 2 minutes.
