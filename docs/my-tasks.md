# Tasks on you: WinCraft

Updated: 2026-12-17. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 97
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 96. Try chat icons in ClaudeDeck, and the Bg status fix

- **State:** Ready to test, on 0.23.0 (released and checked 2026-12-17).
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** stage E1, chat icons, which you designed and approved on
  2026-12-17; plus the fix for the Rodovid chat that showed Done while
  its background subagent still ran. The icon window was not seen on a
  real screen by the coder yet.
- **Agent can check:** after you update, `wincraft chats icon <chat> 🦀
  --dry-run` answers with the change.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. Give a chat an icon** (Partly ready: steps 1-3, 5-6. Wait: deploy 0.23.1 for step 4)

Result 2026-12-17: step 4 failed on 0.23.0. The "Type or paste any emoji"
box takes no text. Sent to WinCraft Rust.

1. In ClaudeDeck, right-click a chat and pick **Set an icon…**.
2. Expect: a small window over the top of the list, titled **Icon for
   "{chat name}"**, with 40 emoji in 8 columns, a box with **Type or
   paste any emoji**, and **Remove the icon**, **Cancel**, **Save**.
3. Click an emoji in the grid. Expect: the window closes and the emoji,
   in colour, shows between the status mark and the chat's name.
4. Open the window again, type or paste an emoji that is not in the
   grid (for example with `Win+.`), press `Enter`. Expect: that emoji
   shows.
5. Open it once more and click somewhere outside it. Expect: it closes,
   nothing changes.
6. Right-click the chat. Expect: **Remove the icon**. Click it: the
   emoji goes away.

**Part B. Group icons and faded icons** (Ready to test)

1. Right-click a group header, pick **Set a group icon…**, pick an emoji.
2. Expect: the emoji replaces the group's colour dot. Chats in that
   group without their own icon show it faded.
3. A fork (an indented chat) without its own icon shows its parent
   chat's icon faded, if the parent has one.

**Part C. Mini mode and search** (Ready to test)

1. Press `Ctrl+M` for mini mode. Expect: the column is wider, with the
   status mark and the emoji in each row; a chat with no icon has an
   empty place.
2. Rest the mouse on a mark. Expect: the panel shows the emoji before
   the name.
3. Back in the full list, press `Ctrl+F` and paste an emoji you used.
   Expect: the chats with it are found.

**Part D. Bg while a subagent runs** (Ready to test)

1. When a chat runs a background subagent (the Claude app shows "1
   subagent working" under its last message), look at its row.
2. Expect: **Bg** with "1 job", not **Done**, until the subagent ends.

**Report:** tell this chat "96 A B C D done", or which part and step
looked wrong. Say if the icon window's place or look feels wrong.

**Done when:** all four parts work.

### 95. Try the search in Settings

- **State:** Ready to test, on 0.22.0 (released and checked 2026-12-17).
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** stage S1, settings search. Two coder decisions to judge: `Enter`
  empties the box so the opened page shows, and a hotkey can show twice
  (on its plugin's page and on the Hotkeys page).
- **Agent can check:** after you update, `wincraft setting find tray`
  returns a JSON list.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. Find a setting in Settings** (Ready to test)

1. Open Settings. Press `Ctrl+F`.
2. Expect: the keyboard is in the box at the top of the left list, with
   the grey text **Search settings**.
3. Type `tray`. Expect: the right side shows **Search results** with
   settings from many plugins, each with where it is (for example
   "ClaudeDeck › …") and its help text in grey.
4. Type a few letters with gaps, for example `stytop`. Expect: **Stay on
   top** is still found.
5. Type nonsense, for example `qqzz`. Expect: **No setting matches**.

**Part B. Open a result** (Ready to test)

1. Search `hold until`. Press `↓` to pick **Hold until I answer**, then
   `Enter`.
2. Expect: Settings → Plugins → ClaudeDeck opens, scrolled to the
   setting, which is marked for a moment. The box is empty.
3. Search again, then press `Esc`. Expect: the page you were on comes
   back.
4. Search a hotkey name, for example `mini mode`, and open the result
   that says "Hotkeys". Expect: the Hotkeys page opens, filtered to it.

**Part C. Settings in the palette** (Ready to test)

1. Press `Alt+Space` and type `stay on top`.
2. Expect: a **Settings** group with the matching settings, after the
   commands.
3. Pick one, press `Enter` (**Open in Settings**). Expect: Settings
   opens at that setting, marked.

**Report:** tell this chat "95 A B C done", or which part and step
looked wrong. Say if one of the two coder decisions feels wrong.

**Done when:** all three parts work.

### 94. Try ClaudeDeck on two monitors, the focus frame and the card time

- **State:** Ready to test, parts A, C and D on 0.21.0 (released and
  checked 2026-12-17). Part B passed on 0.20.187 (2026-12-17). Part A
  failed on 0.20.187; 0.21.0 has the fix.
- **Kind:** test · **Added:** 2026-12-17 (PC)
- **Why:** stage M1, the three things you asked for on 2026-12-17. The
  move with `Win+Shift+arrows` is not checked on a real PC yet.
- **Agent can check:** after you update, `wincraft setting get
  claude_deck.hold_until_answered`.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`.

**Part A. Move ClaudeDeck to the other monitor** (Ready to test, 0.21.0)

1. Open ClaudeDeck and click in it.
2. Press `Win+Shift+→` (or `Win+Shift+←`).
3. Expect: ClaudeDeck jumps to the other monitor, the same size, not
   full screen. The first time it keeps the same distance to the same
   edges as before.
4. Drag it to another spot on that monitor. Press `Win+Shift+←` to go
   back, then `Win+Shift+→` again.
5. Expect: it lands on the spot you dragged it to in step 4.
6. With three monitors: on the right one, press `Win+Shift+→`.
   Expect: it goes round to the left monitor.
7. Expect: the Start menu does not open when you let go of `Win`.
8. If nothing moves, just tell this chat. The log now shows where it
   stops, and I read it myself.

**Part B. The focus frame** (passed on 0.20.187, 2026-12-17)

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

**Part D. The View submenu of the gear menu** (Ready to test, 0.21.0)

1. In ClaudeDeck, click the gear in the header (or press `Ctrl+,`).
2. Rest the mouse on **View**.
3. Expect: the View list opens in its own small window beside the
   menu, to the right (or to the left when there is no room). It does
   not cover **All settings…**.
4. Close it, open the gear menu again, and use only keys: `↓` to
   **View**, then `Enter` or `→`. Expect: the list opens with the first
   item picked.
5. Press `Esc` or `←`. Expect: only the View list closes; the gear menu
   stays open.
6. Open View again, pick an item with `Enter`. Expect: it turns on or
   off; `→` takes you back into the list.
7. In mini mode, the View items still open under the row (no change).

**Report:** tell this chat "94 A C D done", or which part and step
looked wrong.

**Done when:** all four parts work.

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

