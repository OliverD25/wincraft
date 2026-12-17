# Tasks on you: WinCraft

Updated: 2026-12-17. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 95
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 94. Try ClaudeDeck on two monitors, the focus frame and the card time

- **State:** Partly ready: parts B and C. Part A waits: deploy the
  monitor move fix (failed on 0.20.187: the keys moved nothing).
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** stage M1, the three things you asked for on 2026-12-17. The
  move with `Win+Shift+arrows` is not checked on a real PC yet.
- **Agent can check:** after you update, `wincraft setting get
  claude_deck.hold_until_answered`.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. Move ClaudeDeck to the other monitor** (Wait: deploy the
monitor move fix)

1. Open ClaudeDeck and click in it.
2. Press `Win+Shift+→` (or `Win+Shift+←`).
3. Expect: ClaudeDeck jumps to the other monitor, the same size, not
   full screen. The first time it keeps the same distance to the same
   edges as before.
4. Drag it to another spot on that monitor. Press `Win+Shift+←` to go
   back, then `Win+Shift+→` again.
5. Expect: it lands on the spot you dragged it to in step 4.
6. If nothing moves in step 2, tell this chat. Say whether **Live in
   the tray (no taskbar button)** is on (Settings → ClaudeDeck).

**Part B. The focus frame** (Ready to test)

1. Click in ClaudeDeck.
   Expect: a thin line in the accent colour around the whole window.
2. Click another window. Expect: the line turns grey.
3. Try the same in mini mode.

**Part C. The answer card stays until you answer** (Ready to test)

1. Open Settings → ClaudeDeck. Turn on **Hold until I answer**.
   Expect: **Hold a question on the card (seconds)** greys out.
2. On the same page, click **Connect to Claude Code** once more, so the
   hook gets the longer time.
3. Ask a chat for a test question, for example "AskUserQuestion red or
   green". Then work in other windows, also with `Alt+Tab`, for more
   than 2 minutes.
4. Expect: the answer card stays until you answer or close it (at most
   1 hour).

**Report:** tell this chat "94 A B C done", or which part and step
looked wrong.

**Done when:** all three parts work.

### 93. Try letters in Quick access

- **State:** Ready to test, on 0.20.186 (released and checked
  2026-12-17).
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

