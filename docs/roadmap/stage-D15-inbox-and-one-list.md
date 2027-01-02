# Stage D15: Inbox and one list

Planned 2026-12-30 on the creator's word, after a Q&A with drawings. The
creator approved the drawing and this stage the same evening. Drawing: section
39 of the design page `design/claude-design/Fleet.dc.html`.

**What the creator chose:** Waits for you and News become one tab **Inbox**.
The list is like a messenger: the newest message on top, no Cold chats.
Favorites and the creator's own groups stay above it. Sub-sessions leave the
list for the right part; only the active ones keep a thin line, and the creator
can show or hide each one by hand. Claude Projects get a tab of their own.

Lines marked "(default)" were chosen while planning, not by the creator.

## Facts, read on the creator's PC on 2026-12-30

- The window is about 810 px wide and 1390 px high; the list takes 439 px.
- The list has 36 chats: 9 favorites and 10 sub-sessions. Eight chats have one
  sub-session, one has two. 19 of the 36 are in the group **New**.
- 176 chats are known; **Only open windows** hides 140 of them and stays.

## Part 1: the order of the list

- **Favorites** first, in the creator's own order. Its numbers do not move.
- Then the groups the creator made or renamed. They keep their order; inside a
  group the newest message is on top.
- Then **All chats**, the newest message on top.
- The group **New** and the automatic folder groups go. Their chats stand in
  All chats. A group that was made, renamed, coloured or given an icon by hand
  is the creator's own and stays, with its chats (default for the last two).
- **Cold chats** goes, with its settings **Fold idle chats**. **Cold after
  (hours)** stays only for the Servers tab, if that still needs it (default).
- What moves a chat up: the user's own message, a finished reply, a question or
  a request for approval; the same in one of its sub-sessions. Not a step of
  its work, not opening it, not a title change.
- A row does not move while the mouse is pressed, a menu is open or the user
  types in the list. The picked chat stays picked and in view (default).
- A drag moves a group, a favorite, or a chat into another group. A place
  inside a sorted group cannot be chosen any more. `Alt+↑` and `Alt+↓` do the
  same: they move groups and favorites only (default).
- The first start keeps a copy of the old list file, and says once in a notice
  what changed (default; constitution, principle 1, Never surprise the user).

**Changed 2027-01-02 by the creator:** in the creator's own groups the chats
keep the creator's order, as in Favorites. No chat moves there by itself; a new
message only changes its mark. The order seen at the update is the start. A drag
chooses the place in a group, and `Alt+↑` and `Alt+↓` move a chat in it. **All
chats** still has the newest message on top. This replaces the two lines above
about the order inside a group and about a drag.

## Part 2: sub-sessions

- In the list, a thin line (22 px: mark, short name, text, time) under the main
  chat for each sub-session that is **listed**. After the name of a main chat
  with sub-sessions stands a small grey sign with their number.
- **Automatic** (at first, for all): listed while it works, asks, needs approval
  or has a reply that was not seen. A line never goes while it is picked.
- **The creator's own choice is stronger than the rule**: "maybe manually tell
  fleet to hide or show? because this rules often don't work" (2026-12-30).
  **Show in the list** and **Hide from the list** hold until the creator picks
  **Automatic**, also after a restart. A hidden one that asks is still in the
  Inbox, on the card and in the counts.
- At the right, at the bottom, under every page: **Sub-sessions of {chat}** with
  all sub-sessions of the picked chat, active or not. Never those of another
  chat. For a picked sub-session it is the family of its main chat, with that
  row marked. No list for a chat with none.
- Each row there has an eye: open when listed, struck through when not, in the
  accent colour when it is the creator's own choice. A click turns it. `H` does
  it on the sub-session that has the keyboard, at the right and on a thin line.
  The right-click menu has all three choices.
- The list at the right takes at most 40% of the height, then it scrolls. A
  click on its title folds it to one line; it stays so (default: open).
- The short name leaves out the words of the main chat's name and "(fork)". When
  nothing is left, the whole name shows. The tooltip has the whole name.
- **{n} more, not in Fleet** moves from under the chat to the end of this list.
  The page **Sessions** stays as it is (default).

**Changed 2027-01-02 by the creator:** "I don't like subsessions being hidden
without user knowing it, I already lost couple of subsessions." Fleet hides no
sub-session by itself any more. Each one has its line under its chat as long as
the chat is in the list. Only the creator hides one, and then the last line
there says "1 hidden by you"; a click brings them back. **Automatic** and
"{n} more, not in Fleet" are gone. Mini mode follows the same rule since the
same day, and the hover panel of the main chat tells about the hidden ones.
2027-01-02: the arrow that folds a chat's sub-sessions is back, in the list and
at the right, each side on its own, because the creator uses it often.
- Keys: `→` on a chat goes to its first sub-session at the right (a hidden right
  part shows first, a folded list unfolds), `↑` `↓` move, `←` or `Esc` goes back
  to the chat. `Enter`, `Ctrl+Enter`, `Ctrl+Shift+Enter`, `N`, `K`, `T`, `F8`,
  `Ctrl+P` and the right-click menu work as on a chat.
- Mini mode shows the marks of the listed ones only (default; changed
  2027-01-02, see above).

**Changed 2026-12-31 by the creator:** the list at the bottom of the right part
is gone, with its title that folds. All sub-sessions stand between the title of
the chat and the names of the pages, on every page; a chat with none takes no
space, and they take at most a third of the height (default). There are three
views: two lines each, one line each, and small buttons with only the mark and
the short name. The list and the right part each keep their own view: at first
one line in the list and buttons at the right. Three small icons at the right
and `Ctrl+Shift+L` switch it. As buttons they have no eye, and at the right they
keep the order they were made in (both default).

## Part 3: the tab Inbox

- `Alt+2`, in the place of **Waits for you**. The tabs: Chats, Inbox, Tasks,
  Projects, Servers, Stats. Tasks keeps `Alt+3`.
- Top to bottom: **Asks you** (needs approval first, then questions, the one
  that has waited longest first, as today), **New replies** (newest first, with
  **Mark all seen**), and **Handled and older replies**, folded.
- One row for each chat or sub-session, "{main chat} › {sub-session}". A chat
  with several new replies shows their number and unfolds to them (default).
- The answer controls of a held question and reading a reply in place work as
  they do today on the two old tabs. Nothing that worked there is lost.
- The count: questions, approvals and chats with new replies, each chat once.
- `Win+Alt+Z` with no card, the count in mini mode and the tray open Inbox.

## Part 4: the tab Projects

- `Alt+4`, only while the setting **Claude Projects (beta)** is on. The rows are
  those of today's group **Claude Projects**, the newest message on top; the
  active threads are thin lines. The group goes from the list.
- Their state can be some minutes old, so they are in no count and not in the
  Inbox, as today.

## For every part

- A command for each new action (agent-first): show, hide or automatic for a
  sub-session, and the Inbox as JSON. `waits list` and `news list` go on working.
- Fleet and WinCraft Chats share the code, so both change.
- The limits of tools/fleet-limits.json hold with 200 chats; none is loosened.
- `docs/ui-map.md`, the key list (`F1`), the README, the release notes and
  `marketing/CHANGES.md` say the new names. Old names of tabs stay in dated
  records only.
- Draw and test first at about 810 x 1390 px, then narrow and wide, light and
  dark, and with **One line for each chat** on.

## Tasks

| Task | What | Size |
|---|---|---|
| Q39 | Part 1, the order, with the move of the old groups | M |
| Q40 | Part 2, sub-sessions at the right, thin lines, show and hide | M |
| Q41 | Part 3, the Inbox | M |
| Q42 | Part 4, the tab Projects; then texts, limits and the release | S |

All four go out together as Fleet 0.27.0, after 0.26.0.

2027-01-02, Q50: while no chat window is open, for example while Claude
restarts, the list keeps the chats that were in it last instead of showing
all chats (the user chose "Keep my last list").
