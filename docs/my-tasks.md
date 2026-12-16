# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 91
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 90. Try ClaudeDeck changes: the submenu, the answer card, and the cc search

- **State:** Ready to test: all parts, on 0.20.182 (released and
  checked 2026-12-16).
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** three things you asked for on 2026-12-16.
- **Agent can check:** nothing; only you can see the screen.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. The submenu opens at the side** (Ready to test, 0.20.181)

1. In ClaudeDeck, right-click a chat.
2. Rest the mouse on **Give a Quick access number** (on a chat that
   has a number it reads **Quick access number 1**, with its digit).
3. Expect: the list opens in its own small window, to the right of the
   menu, even past ClaudeDeck's edge.
4. Move ClaudeDeck to the right edge of the screen. Do steps 1-2 again.
5. Expect: now the list opens to the left. It never opens under the
   row and never covers the menu.
6. Keys: open the menu, go to the row with `↓`, press `→`. `↑` and `↓`
   move. `Enter` picks, and both menus close. `Esc` or `←` closes only
   the list.

**Part B. The answer card for another chat** (Ready to test, 0.20.182)

1. In the Claude app, open any chat except this one, and keep the
   mouse over that chat.
2. Ask this chat (in ClaudeDeck, or by a message from another session)
   for a test question, for example "AskUserQuestion red or green".
3. Expect: the answer card with the Red and Green options shows, not
   only the small "asks you" notice with **Open**.

**Part C. The cc search** (Ready to test)

1. Press `Alt+Space`, type `cc` and a space.
2. Expect: a "ClaudeDeck" chip shows, and your chats are listed, newest
   first.
3. Type part of a chat name. Expect: only matching chats show, server
   chats too while the ClaudeDeck window is open.
4. Press `Enter` on a chat. Expect: that chat opens.
5. Open the palette again, type `cc` and a space, then press `Backspace`
   on the empty box. Expect: the chip goes away.

**Part D. The cc search finds loose matches** (Ready to test, 0.20.182)

1. Press `Alt+Space`, type `cc` and a space.
2. Type only some letters of a chat name, in order, for example `wcr`
   for "WinCraft Rust".
3. Expect: that chat is at or near the top of the list.
4. Clear the text. Type two words of a chat name in the wrong order,
   for example `rust win`.
5. Expect: the same chat is found.

**Report:** tell this chat "90 A B C D done", or which part and step
looked wrong.

**Done when:** all four parts work.

