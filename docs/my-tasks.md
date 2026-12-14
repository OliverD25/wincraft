# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 74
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

- **State:** Ready to test. 0.20.151 is released (checked 2026-12-14).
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

### 73. Try the ClaudeDeck "Waits for you" tab

- **State:** Ready to test. 0.20.158 is released (checked 2026-12-14).
- **Kind:** test · **Added:** 2026-12-14 (PC)
- **Why:** you asked for a tab with only the chats that wait for you.
  You chose (2026-12-14): chats that need your OK, ask you, or have a
  reply you have not opened; second, after **Chats**; server chats too.
  Built in commit 4631f7c, released in 0.20.158.
- **Agent can check:** the tests only; only you can see the tab.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's last line then shows
   v0.20.158.
2. Press `Win+Alt+X`. ClaudeDeck comes to the front.
3. Look at the tabs under the header: **Chats**, **Waits for you**,
   **News**, then **Servers** and **Stats**. **Waits for you** has an
   amber count when a chat waits.
4. Click **Waits for you**. You see one flat list, no group headers: the
   chats marked **Approve** first, then **Asks**, then **Done**; in each,
   the one that waits longest on top. Chats from folded groups are there too.
5. Click a **Done** chat. Its window opens. Come back: the chat is gone
   from the tab, and the count is one lower.
6. Press `Ctrl+Tab` a few times. The tabs go round in the order of step 3.
7. With no chat waiting, the tab says **Nothing waits for you.**
8. Tell this chat "done 73", or what looked wrong.

**Done when:** the tab lists exactly the chats that wait for you, in
that order, and a click opens the chat.

