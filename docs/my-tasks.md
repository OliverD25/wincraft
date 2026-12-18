# Tasks on you: WinCraft

Updated: 2026-12-18
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 99
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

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

