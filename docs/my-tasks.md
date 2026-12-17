# Tasks on you: WinCraft

Updated: 2026-12-17
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 97
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 93. Try letters in Quick access

- **State:** Ready to test, on 0.24.0 (released and checked
  2026-12-17). 0.24.0 adds the compact Quick access and the Win+Alt+`
  pin shortcut (parts E and F), after you found the window taller than
  the screen.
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

**Part E. Quick access fits the screen** (Ready to test, 0.24.0)

1. Press `` Win+` `` twice. Quick access opens.
2. Expect: six cards in a row, each with a small live picture of its
   window. The whole window, the **Letters** section too, fits on the
   screen with no scroll bar, near the top.
3. Rest the mouse on a card with a long title. Expect: the title ends
   with "…" on the card, and the tooltip shows the whole title.
4. If you have many pins (more than about 24), expect one-line cards:
   the key, an icon and the title, still on one screen.

**Part F. Pin the window in front with Win+Alt+`** (Ready to test, 0.24.0)

1. Go to a window that has no place yet, for example Notion.
2. Press `` Win+Alt+` ``. Expect: a tip **Pin this window** with the
   line "Taken now. Any other digit or letter is free:", your taken
   places, then **Put this window at a number or letter**, **Add this
   window (first free number)**, **Unpin this window**, `Esc` **Cancel**.
3. Press a free letter, for example `N`. Expect: a QuickJump notice
   "Put Notion at letter N" with **Undo**.
4. Press `` Win+` ``, then `N`, from another window. Expect: Notion
   comes to the front.
5. In Notion again, press `` Win+Alt+` ``, then a letter another window
   holds. Expect: "Put Notion at letter {L}. {other} is unpinned.",
   with **Undo**. Click **Undo**: both are back.
6. Press `` Win+Alt+` ``, then `Esc`. Expect: the tip closes, nothing
   changes.

**Not in the design, decided by the coder** (say if one is wrong): a
16 px app icon on each card's title line; the window's top is 5 % down
the screen; with **Details** (`F2`) open the window keeps 640 px.

**Report:** tell this chat "93 done", or which part and step looked
wrong, and whether the coder decisions are fine.

**Done when:** all six parts work, and the agent check passes.

