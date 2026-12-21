# Tasks on you: WinCraft

Updated: 2026-12-21
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 100
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 99. Restart Chrome and put its windows back

- **State:** Ready to test, on 0.24.3 (released and checked 2026-12-21).
- **Kind:** test · **Added:** 2026-12-21 (PC)
- **Why:** you asked on 2026-12-21 to test that Chrome windows come back
  in the right place after a Chrome restart. The first try found 3 bugs:
  no restart notice after you had closed many windows, "Dev Sandbox" and
  "Blogging" lost their names (same title "New Tab"), and one of those
  names would have been deleted on the next WinCraft start. 0.24.3 fixes
  all three.

**Steps**

**Update first, before anything else.** Do not quit or restart WinCraft
before the update: the old version would delete one of the two names.
Press `Alt+Space`, type "update", pick **Update WinCraft**, press `Enter`.

Chrome opens its old windows only when Chrome's Settings → "On start-up"
is "Continue where you left off".

**Part A. The two names come back** (Ready to test)

1. After the update, wait about 30 seconds.
2. Open WindowDeck on Chrome (rest the mouse on Chrome's taskbar button).
3. Expect: the two "New Tab" windows are called **Dev Sandbox** and
   **Blogging** again (in that taskbar order: Dev Sandbox first).
   If they are swapped, rename them once and go on.

**Part B. Close some windows, then restart Chrome** (Ready to test)

1. Leave the Chrome windows where you want them for at least one minute.
2. Close two or more Chrome windows you do not need.
3. In any Chrome window, type `chrome://restart` in the address bar and
   press `Enter`.
4. Wait about 30 seconds after the windows stop opening.
5. Expect: a WinCraft notice above the taskbar, "Chrome restarted. Put
   its {n} windows back in order?", with a **Put back** button. Nothing
   has moved by itself.

**Part C. Put back** (Ready to test)

1. Click **Put back** on the notice.
2. Expect: every Chrome window is on its old monitor, place and size, in
   the old taskbar order (for example "Your invoice" is again right after
   the YouTube window). Windows of other apps did not move.
3. Expect: **Dev Home**, **Dev Sandbox**, **Blogging** and **JOBS** still
   have their names, and each name is on the right window.

**Report:** tell this chat "99 done", or which part and step looked
wrong (a WindowDeck screenshot helps).

**Done when:** all three parts work.

### 98. Check that a held question reaches the phone when you are away

- **State:** Ready to test, on 0.24.2 (released and checked 2026-12-18).
- **Kind:** test · **Added:** 2026-12-18 (PC)
- **Why:** on 2026-12-18 a Job-Agent question stayed on ClaudeDeck's card
  ("Hold until I answer" is on), so the phone showed nothing. 0.24.2 lets
  the question go to the Claude app when the PC is locked or idle for
  2 minutes.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`. Keep **Hold until I answer** on.
Have the Claude app open on your phone.

**Part A. Lock the PC while a question waits** (Ready to test)

1. In any PC chat that is not in front, ask Claude: "ask me one test
   question with two options". Switch to another window right away.
2. Expect: ClaudeDeck's answer card shows the question.
3. Press `Win+L` to lock the PC.
4. Open that chat on the phone. Expect: within a few seconds the
   question box shows there, and you can answer it.

**Part B. Walk away without locking** (Ready to test)

1. Do Part A step 1 again, with another chat or the same one.
2. Expect: the answer card shows the question.
3. Do not touch the keyboard or mouse for 2 minutes.
4. Open that chat on the phone. Expect: the question box shows there.

**Part C. At the PC it still holds** (Ready to test)

1. Do Part A step 1 again, and stay at the PC (move the mouse now and
   then).
2. Expect: the question stays on the card until you answer it there.

**Report:** tell this chat "98 done", or which part and step looked
wrong.

**Done when:** all three parts work.

### 97. Try one number per chat in ClaudeDeck

- **State:** Ready to test, on 0.24.1 (released and checked 2026-12-17).
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** you found two digit boxes on each Favorites row on
  2026-12-17 and chose to keep only the Quick access number.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. One number on each row** (Ready to test)

1. Press `Win+Alt+X`. ClaudeDeck comes to the front.
2. Expect: each favorite shows one digit box at the left (1, 2, 3...).
   The second, inner digit box is gone. Forks show no digit.
3. Expect: the rows still line up and look tidy without the inner box.

**Part B. A digit picks the same chat as Win+`** (Ready to test)

1. In ClaudeDeck, press `2`. Expect: the chat with the box **2** is
   picked (VerdictAI on your list today).
2. Press `Enter`. Expect: that chat opens.
3. From another window, press `` Win+` `` then `2`. Expect: the same
   chat opens.
4. In ClaudeDeck, press a digit no chat holds. Expect: nothing happens.
5. Press a letter. Expect: the search box opens with that letter.

**Report:** tell this chat "97 done", or which part and step looked
wrong.

**Done when:** both parts work.

