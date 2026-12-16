# Tasks on you: WinCraft

Updated: 2026-12-16. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 92
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 91. Try Favorites in ClaudeDeck

- **State:** Ready to test, on 0.20.184 (released and checked
  2026-12-16).
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** stage F1 "Favorite chats", built from the design you approved
  on 2026-12-16. Nobody has looked at the real window yet; only the
  automatic tests have drawn it.
- **Agent can check:** after you update, `wincraft favorites list` and
  `wincraft favorites move <chat> <place> --dry-run` (the agent part).

**Decided by the coder, not in the design.** Say if one is wrong:
- Server chats keep **Pin to the top**, inside their server group.
- A favorite never goes to **Cold chats**.
- A favorite whose chat is gone stays as a grey row, so you can remove it.
- Right-clicking the **Favorites** header gives only **Fold the group**
  (or **Unfold the group**), **Fold all groups** and **Unfold all groups**.

**Steps**

Before any part: update WinCraft. Press `Alt+Space`, type "update",
pick **Update WinCraft**, press `Enter`. Then open ClaudeDeck.

**Part A. Your pinned chats became favorites** (Ready to test)

1. Look at the top of the **Chats** tab.
2. Expect: a **Favorites** group with a small star comes first. It holds
   the chats you had pinned, in their old order.
3. Expect: each favorite has a small grey number box at the very left:
   1, 2, 3 and so on. These chats are gone from their project groups.
4. Expect: a favorite with forks still has them under it. They have no
   number box.

**Part B. The right-click menu** (Ready to test)

1. Right-click a chat in a project group (not a fork).
2. Expect: **Add to favorites** is where **Pin to the top** was.
3. Pick **Add to favorites**. Expect: the chat moves to the end of
   **Favorites**, with the next number.
4. Right-click a favorite. Expect: **Remove from favorites** is there.
   There is no **Give a Quick access number** and no **New group with
   this chat**.
5. Right-click a fork. Expect: no favorites item at all.

**Part C. Order and numbers** (Ready to test)

1. Drag a favorite to another place inside **Favorites**.
2. Expect: while you drag, the rows show their new numbers. When you
   drop it, the numbers stay in the new order.
3. Click a favorite to pick it, then press `Alt+↑`. Expect: it moves up
   one place, and its number changes with it.
4. Press `` Win+` ``, then the number of a favorite, for example `2`.
   Expect: that favorite's chat opens.

**Part D. Remove, and a number that is in the way** (Ready to test)

1. Right-click a favorite that is not the last one, and pick **Remove
   from favorites**.
2. Expect: it goes back to its project group. The favorites below it
   move up one number each.
3. Give a window or a chat outside Favorites a Quick access number by
   hand, at the number the next favorite will need (for example `4` if
   you have 3 favorites).
4. Add one more chat to favorites.
5. Expect: the new favorite gets that number. The hand-given pin moves
   to the next free number after the favorites, and a QuickJump notice
   says so, with **Undo**.

**Report:** tell this chat "91 A B C D done", or which part and step
looked wrong, and whether the four coder decisions are fine.

**Done when:** all four parts work, and the agent check passes.

