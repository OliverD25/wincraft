# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 76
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

### 74. Check that the "Waits for you" tab keeps a chat whose window you closed

- **State:** Ready to test. 0.20.159 is released (checked 2026-12-14).
- **Kind:** test · **Added:** 2026-12-14 (PC)
- **Why:** you decided (2026-12-14) that the tab ignores **Only open
  windows**, so a waiting chat whose window is closed still shows. Built in
  commit 63cfa6f, released in 0.20.159.
- **Agent can check:** the tests only; only you can see the tab.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.159.
2. Press `Win+Alt+X`. ClaudeDeck comes to the front.
3. Click the gear in ClaudeDeck's header. Make sure **Only open windows**
   has a check mark; click it if it has none.
4. Pick one chat with its own window that is marked **Done** or **Asks**
   and has no job running. Close only that chat's window.
5. Click the **Waits for you** tab. The chat is still in the list, and the
   count on the tab did not drop.
6. Click the chat. The Claude app shows it again.
7. Tell this chat "done 74", or what looked wrong.

**Done when:** a waiting chat with a closed window stays on the tab, and a
click opens it.

### 75. Test how Alt+Shift switches the keyboard layout, with and without WinCraft

- **State:** Ready to test. 0.20.159 is installed (checked 2026-12-15).
- **Kind:** test · **Added:** 2026-12-15 (PC)
- **Why:** you said a quick Alt+Shift often does not switch the layout,
  and only a longer press works. Nothing in WinCraft's keyboard code changed
  since 2026-11-20, and its logs alone do not show the cause. WinCraft's
  detailed log records every key press with its timing, so a short test
  shows whether WinCraft, another program (PowerToys Keyboard Manager,
  Stream Deck) or Windows delays the keys.
- **Agent can check:** the detailed log, once you ran the steps.

**Steps**

1. Open Notepad: press `Win`, type "Notepad", press `Enter`. Look at the
   language mark at the right end of the taskbar (for example "ENG").
2. Press `Alt+Space`, type "detailed log", pick **Detailed log**, press
   `Enter`. The detailed log is now on.
3. Press `Alt+Space`, type "mark", pick **Detailed log: Mark this moment**,
   press `Enter`.
4. Click into Notepad. Tap `Alt+Shift` quickly 10 times, about one second
   apart, the way you usually do. Count how many times the language mark
   changed.
5. Press `Alt+Space`, type "detailed log", pick **Detailed log**, press
   `Enter`. The detailed log is off again.
6. Press `Alt+Space`, type "quit", pick **Quit WinCraft**, press `Enter`.
   The WinCraft tray icon disappears.
7. In Notepad, tap `Alt+Shift` quickly 10 times again, and count again.
8. Start WinCraft again: press `Win`, type "WinCraft", press `Enter`. The
   tray icon comes back.
9. Tell this chat the two counts, for example "75: 4 of 10 with WinCraft,
   10 of 10 without".

**Done when:** both counts are known and the detailed log of step 4 is
saved.
