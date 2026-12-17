# Tasks on you: WinCraft

Updated: 2026-12-17
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 97
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 93. Try letters in Quick access

- **State:** Wait: deploy 0.24.0 (the compact Quick access and the
  Win+Alt+` pin shortcut). On 2026-12-17 you found the window taller than
  the screen; you approved the compact design the same day. The steps
  will be rewritten for 0.24.0.
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** stage Q1 "Letters in Quick access", built from the design you
  approved on 2026-12-16.
- **Agent can check:** after you update, `wincraft pins list` and
  `wincraft pins put <pin> <place> --dry-run` (the agent part).

**Decided by the coder, not in the design.** Say if one is wrong:
- A ClaudeDeck chat that holds a letter shows only the letter items. To
  give it a number, remove the letter first.
- Dragging a card, or `Ctrl+arrows`, moves number cards only.
- The letter grid shows each window's label or app name, cut with "…".

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. Give a window a letter in Quick access** (Ready to test)

1. Press `` Win+` `` twice. Quick access opens.
2. Right-click a card, rest the mouse on **Put at letter**.
3. Expect: a grid of 26 letters in 6 columns. Each shows its window or
   "free".
4. Click a free letter, for example **T**.
5. Expect: the card moves into a new **Letters** section under the
   numbers, with **T** under it. Its old number is now free.

**Part B. Jump and pin with letters** (Ready to test)

1. Go to any other window. Press `` Win+` ``, then `T`.
   Expect: the window from part A comes to the front.
2. Go to another window you want on a letter. Press `` Win+` ``, then
   `Alt+C`. Expect: this window is now at letter C.
3. Press `` Win+` `` and read the tip. Expect: it lists your numbers,
   then your letters. Add is **Shift+A**, Unpin is **Shift+U**.
4. Press `` Win+` ``, then a free letter. Expect: nothing happens.

**Part C. Taking a letter that is held** (Ready to test)

1. Open Quick access, right-click another card, **Put at letter**, and
   pick **T** (held by the window from part A).
2. Expect: this card gets T. The old T window is unpinned. A QuickJump
   notice names both windows and has **Undo**.
3. Click **Undo**. Expect: both windows are back as before.
4. In Quick access, pick a card whose window is closed. Expect: the
   key hints show **Shift+R** for Re-pin.

**Part D. Letters in ClaudeDeck** (Ready to test)

1. In ClaudeDeck, right-click a chat that is not a favorite.
2. Rest on **Give a Quick access letter** and pick a free letter.
3. Expect: the chat row shows the letter in its small accent box.
4. Right-click it again. Expect: **Quick access letter {letter}** and
   **Remove the Quick access letter**, and no number items.
5. Press `` Win+` `` and that letter. Expect: the chat opens.

**Report:** tell this chat "93 A B C D done", or which part and step
looked wrong, and whether the three coder decisions are fine.

**Done when:** all four parts work, and the agent check passes.

