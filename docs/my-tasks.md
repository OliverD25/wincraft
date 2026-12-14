# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 73
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 69. Try the ClaudeDeck card when a chat needs you

- **State:** Ready to test. 0.20.148 is released (checked 2026-12-02).
- **Kind:** test · **Added:** 2026-12-02 (PC)
- **Why:** you asked that a click on a Claude notification opens the
  chat's own window. The Claude app's notification cannot do that, so
  ClaudeDeck now shows its own card (design section 20, approved
  2026-12-02). Built in 0.20.148.
- **Agent can check:** nothing; only you can see the card and click it.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's bottom line should
   say v0.20.149 (it has the card and the sign-in fix).
2. Wait until a chat asks you something or needs your approval, while
   that chat's window is NOT in front. A card shows at the bottom right,
   above the taskbar: "WinCraft · ClaudeDeck", then
   "{chat name} asks you" (or "needs your approval"), the question, and
   the amber **Open** button.
3. Click **Open** (or anywhere on the card). That chat comes to the
   front: its own window if it has one. The card closes.
4. Next time, click the × instead. The card closes; the chat keeps its
   mark in ClaudeDeck.
5. When two chats wait, the card shows the newest one and, at the bottom
   left, "1 more chat needs you". A click on those words opens ClaudeDeck
   with the other chat picked.
6. Press `Alt+Space`, type "needs you", pick
   **ClaudeDeck: Open the chat that needs you**. The waiting chat opens.
   With no chat waiting, a balloon says
   "ClaudeDeck: no chat needs you now."
7. Done on 2026-12-14 (Claude notifications are off in Windows; the
   main switch stays on, checked). Was: to stop getting two notices for one question: in the Claude
   app, turn off its own notifications (Claude's settings, the
   Notifications part), or in Windows: Settings → System →
   Notifications → "Claude" → switch it off. Leave the main
   "Notifications" switch at the top on: when it is off, the WinCraft
   card stays quiet too.
8. Tell this chat "done 69", or what looked wrong.

**Done when:** a click on the card opens the chat that asks you.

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

### 72. Check four ClaudeDeck fixes: /compact, submenus, statuses after a start, Win+Alt+X

- **State:** Partly ready: steps 1, 2, 4, 5. Step 3 waits.
- **Kind:** test · **Added:** 2026-12-14 (PC)
- **Why:** the "Betterform activity tracker" chat showed Working and
  Thinking for an hour after /compact, though it was idle. Fixed in
  0.20.152 (commit 1468856). Also, the "Give a Quick access number"
  submenu covered the chat's menu, so you could not pick its items.
  Fixed in 0.20.153 (commit f636f83). Nobody has seen it on screen yet.
  And after a WinCraft start every chat showed Idle for minutes, because
  WinCraft read all chat histories (3.4 GB) first. Fixed in 0.20.154
  (commit 615c94d): it reads only their ends. Last, the names jumped
  right and back for a moment on Win+Alt+X. Fixed in 0.20.155 (commit
  977931b).
  On 2026-12-14 you saw /compact still leave this chat on Working in
  0.20.155, and NewsroomCMS too after a 3-second answer. The Claude app's
  end-of-turn time looked like a start. Fixed in 0.20.156 (commit
  0acafd0): the transcript now shows that the turn ended.
  Then you saw this chat stay on Idle the whole time /compact ran.
  /compact writes nothing to the transcript until it ends, and it does
  not move the time of your last message. Fixed in commit after 0.20.156
  (see `git log --grep "while /compact runs"`): the chat is Working while
  the Claude app marks its turn as open (`turnOpenAt`), or while a prompt
  it took has written nothing yet.
- **Agent can check:** after the update, wincraft.log has the line "first
  look at the end of N chat transcripts took M ms" (step 1's timing).

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`. The palette's bottom line should
   say v0.20.156.
   Right after the update, chats that work show **Working** within a
   few seconds, and each row has its "Last:" line.
2. Press `Win+Alt+X`. "Betterform activity tracker" now shows **Idle**.
3. Wait: the fix for Idle during /compact is not released yet.
   The next time you run /compact in a chat, check that its row shows
   **Working** while it runs, and goes back to Idle within a few
   seconds of "Compacted". A chat that answers in under 3 seconds goes
   Idle too.
4. Right-click a chat and point at **Give a Quick access number**. In
   the narrow window, the row now has a small arrow. Click it: the
   numbers open under the row, and the other items stay visible. In a
   wide window the numbers open to the side, as before.
5. Click another window, then press `Win+Alt+X` a few times. The
   first nine rows get their number boxes once, and the names do not
   jump back and forth.
6. Tell this chat "done 72", or what looked wrong.

**Done when:** no chat shows Working after /compact, no submenu covers
the menu, statuses are right within seconds of a start, and the names
stay still on Win+Alt+X.
