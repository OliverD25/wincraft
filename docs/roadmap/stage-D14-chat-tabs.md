# Stage D14: Tabs for chats

Planned 2026-12-26 on the creator's word, after a Q&A. The creator approved the
drawing [design.png](../../design/fleet/chat-tabs/design.png) and this stage
the same day.

**What the creator chose:** a tab holds a whole chat (its pages Stats, Tasks,
Sessions and Roadmap stay inside it). The row stands over the right part, and
the list stays at the left. `Ctrl+Tab` goes to the tab used before, as in VS
Code. A pick in the list shows in a preview tab. `Ctrl+W` closes the tab. The
blue frame marks Fleet and any window that is always on top.

Lines marked "(default)" were chosen while planning, not by the creator.

## Part 1: the row of tabs

- 34 px high, over the right part only, under the title bar. It has the text
  size of the right part (default).
- A tab: the chat's live status mark, its icon, its name, a cross. The picked
  tab has the page's colour and a 2 px accent line on top. Its cross always
  shows; on the others it shows under the mouse. A reply you have not seen is a
  dot in place of the cross.
- A tab is as wide as its name, at most 230 px. With too little room all get
  narrower, down to 120 px. After that the row scrolls with the mouse wheel,
  and the picked tab is always in view.
- At the right end a button with the number of tabs lists all of them.
- At most 20 tabs; opening one more closes the one not used for longest.
- Drag moves a tab. A middle click closes it. A right click opens the menu of
  the drawing.
- No tabs in mini mode and in a window without the right part.

## Part 2: the preview tab

- A pick in the list (click, arrow keys, digit, search) shows the chat in the
  one preview tab, its name in italics. The next pick replaces it. A chat that
  has a tab already gets its own tab picked instead.
- These keep it: a double click on the tab, `T` in the list, **Keep open** in
  the menu, a drag, a ticked step, a note, and choosing another page (Stats,
  Tasks, Sessions, Roadmap) while it is shown.
- A middle click on a chat in the list opens it in a kept tab and does not open
  the Claude app.
- A click on a chat in the list still opens the chat in the Claude app, as
  today. A click on a tab only shows its page. `Enter` opens the chat.
- A new preview starts on the page shown before it, as today (default).
- A project or a thread of Claude Projects shows in the preview tab too, and
  cannot be kept (default: that feature is a beta).

## Part 3: what a tab remembers

- Its page, its task and step, and how far it was scrolled.
- The kept tabs, their order, their pages and the picked one are saved in one
  small file of Fleet's own and are back after a restart. The preview is not.
- A chat that was archived or deleted closes its tab.
- The list follows: the chat of the picked tab is the picked row. A chat in a
  folded group does not unfold it (default).
- **Nothing is read for a tab that is not shown.** Twenty tabs may not cost
  time or memory worth measuring; the limits of `tools/fleet-limits.json` hold.

## Part 4: the keys

| Keys | What happens |
| --- | --- |
| `Ctrl+Tab`, `Ctrl+Shift+Tab` | The tab used before, and the other way round. A quick press switches at once. While `Ctrl` stays down longer than 0.15 s a list shows; each `Tab` goes on in it, `Esc` leaves it, letting go opens the marked tab |
| `Ctrl+W` | Closes the picked tab. With no tab left, or without the right part, it hides Fleet, as before |
| `Ctrl+Shift+T` | Opens the tab closed last again (the last 10 are kept until Fleet closes) |
| `T` in the list | Keeps the picked chat in a tab |

- `Ctrl+Tab` no longer goes round Chats, Waits for you, Tasks, News, Servers and
  Stats. `Alt+1` to `Alt+6`, `Alt+PgDn` and `Alt+PgUp` still do. Without the
  right part `Ctrl+Tab` works as before (default), so the key is never dead.
- None of them acts while a rename, a note, an answer or a remark is typed.
- The list closes without a switch when the window loses the keyboard.

## Part 5: for agents

Commands in Fleet's own list, all of low risk: the open tabs, open a chat in a
tab, close a tab. Same names and answers as the other commands of the list.

## Part 6: the frame while a window is always on top

- Fleet: a blue 2 px line round the window while its pin is on, also in mini
  mode, in every theme. The line that shows where the keyboard is stands inside
  it.
- Any other window: the same line while WinCraft's **Window: Toggle Always on
  Top** keeps it on top. It follows the window when it moves, goes when the
  window is minimized, closed or no longer on top, and never takes a click or
  the keyboard.
- When WinCraft closes, the lines go. The windows stay on top as they were.

## Order

Part 6 and parts 1 to 5 are built side by side, in two copies of the repo.
Then the full check and one release: Fleet 0.20.0 (tabs, frame) and WinCraft
0.38.0 (frame, and the tabs in WinCraft Chats). Fleet 0.19.0's day of memory is
measured before the new version is installed.
