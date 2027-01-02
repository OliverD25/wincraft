# WinCraft Chats

A small window that lists your Claude Code chats from the Claude desktop
app, so you see at a glance which chat asks you something, which one works,
and which one is idle.

**In WinCraft this list is off.** The app **Fleet** has it now. In WinCraft
`Win+Alt+X`, the palette and the tray menu open Fleet, or offer to install it;
a key press alone never downloads anything. **Show the chat list in WinCraft**
on this page (Settings → Plugins → WinCraft Chats) brings the list back at
once, with your groups, favorites and settings, for example while Fleet is not
installed. While Fleet runs, only Fleet shows the list. The rest of this page
is about the list itself, in Fleet or with that switch on.

With the list off, WindowDeck's cards still show which chat works, waits or
needs approval, QuickJump's numbers still open your chats, and the palette
still finds them by name. A question of Claude Code or Codex goes to its chat
at once, because no card is there to hold it.

It is called **WinCraft Chats** inside WinCraft. **Fleet** is the same list as
an app of its own (see "With the Fleet app on the same PC"). The header starts
with the icon and the name of the one you use: WinCraft's "W" and "WinCraft
Chats", or Fleet's three rows and "Fleet". In a narrow window, and in one wide
enough to have the tabs in the header, the name goes and the icon stays, and mini mode shows the icon at its top. Pointing at the icon
says the name. WinCraft Chats' own icon, next to the clock and on its taskbar
button, is the three rows on WinCraft's dark tile with the gold line.

- Open it with `Win+Alt+X`, from the tray menu (**WinCraft Chats**), from
  WinCraft Chats' own tray icon, or from the palette (**Open WinCraft Chats**).
  Press the hotkey again while it is in front to hide it to the tray (or to
  close it, with **Live in the tray (no taskbar button)** off).
- The list has three parts, from top to bottom: **Favorites**, the groups you
  made, and **All chats** with every other chat. Favorites, your groups and
  the chats in them keep the order you give them: no chat moves there by
  itself, and a new message only changes its mark. In **All chats** the chat
  with the newest message is on top. A message is one you sent, a finished
  reply, a question or an approval request, also in a sub-session of the
  chat. A step of work does not move a chat, and opening a chat does not
  either. A new chat starts in **All chats**.
- Before, the newest message was on top in your groups too. The first start
  with your own order keeps the order you saw, in every group. The old list
  stays beside the new one as `fleet.list.before-own-order.json`. The small
  file `fleet.list.own-order-done.json` says that the order was written; leave
  it there, so that your order also stays after an older version ran in
  between. If the order cannot be saved, a notice says so, nothing changes,
  and Fleet tries again.
- The first start with this order keeps your own groups (renamed, with a
  colour or an icon, or made by you) and your favorites. The groups made for
  project folders, **New** and **Cold chats** are gone, and their chats
  are in **All chats**. A notice says so once, and the old list stays beside
  the new one as `fleet.list.before-one-list.json`. If that copy cannot be
  made, the file of the old list is not changed.
- A sub-session (a forked chat, or a chat started by another chat) has a thin
  line under its main chat as long as that chat is in the list. Only you hide
  one. All of them are at the right, under the title. See "Sub-sessions". When
  the chat a fork came from was archived, a grey stand-in holds its line.
  A chat that you moved to the top level in the Claude app stands on its own
  here too.
- Click a group's header to fold it. A thin line runs above each group but
  the first.
- No row moves while you press the mouse, while a menu is open, or while you
  type in the list or in the search. The picked chat stays picked and in
  view.
- Click a chat to bring its window to the front. A chat with no open window
  does nothing.
- The header shows how many chats need approval, ask you, work, or are done.
  **Only open windows** lists the chats that have a window open, the kept
  chats, the sessions that run in a terminal, and the chats that ask you
  or need approval. The pin
  keeps WinCraft Chats above other windows. The arrow button switches to mini
  mode. When the four counts need the room, the switch's label goes and its
  tooltip names it.
- The gear in the header (tooltip **Quick settings**, or `Ctrl+,`) opens a
  menu of WinCraft Chats' on/off settings, with the same names as on its
  Settings page: **Fade when the mouse is away**, **Only open windows**,
  **Stay on top**, **Mini mode**,
  **Show a count on WinCraft Chats' icons**, then the submenu **View** with what
  each row shows (the same items as the Settings page's **View** heading).
  A click (or `Enter` on a row picked with the arrow keys) turns it on or
  off and saves it at once; the menu stays open. **View** opens in a small
  window of its own beside the menu, to the right, or to the left when
  there is no room, as the chat menu's submenus do; it never covers the
  menu and can go past WinCraft Chats' edge. `Enter` or `→` on **View** opens
  it with the keyboard on its first item; `Esc` or `←` closes only it. **All settings…** opens WinCraft Chats' page
  in WinCraft's Settings window. `Esc` closes the menu. While a menu is
  open the window does not fade. In mini mode `Ctrl+,` opens the same menu
  beside the column; there the **View** items open under the **View** row. The palette command **WinCraft Chats: Quick settings**
  opens WinCraft Chats with the menu open.
- Drag the header to move the window, and its edges to resize it. It opens
  again at the same place and size.
- Focus frame: while WinCraft Chats has the keyboard, the thin line around the
  whole window is the accent colour; when another window has the keyboard
  it is the normal grey border. Mini mode's column does the same.
- On-top line: while **Stay on top** is on, a blue line goes round the whole
  window, also while you work in another window and in mini mode. The line of
  the keyboard is then inside it.
- Across monitors: `Win+Shift+←` and `Win+Shift+→` move WinCraft Chats to the
  monitor on the left or right, going round at the ends. Windows does not
  move a tray window on these keys, so while WinCraft Chats has the keyboard,
  and only then, it takes these two combinations itself with a keyboard
  hook (every other key goes on untouched, and the Start menu does not
  open when Win goes up). When Windows does move it (with **Live in the
  tray** off), WinCraft Chats follows the same way. It goes to the place it
  had last on that monitor; the first time there it keeps the same distance
  to the same edges (20 px from the right and 40 px from the bottom stays
  so). Its size stays; it shrinks only when that monitor is too small. Mini
  mode's column moves the same way, and the full list comes back on the new
  monitor. A drag to another monitor is not answered: where it ends becomes
  the place on that monitor. The places are kept per monitor (by its
  rectangle) in `fleet.monitors.json`, so they survive a restart.
- The window stays covered until it has drawn itself, so it never shows a
  white flash when it opens, comes back from the tray or is restored.
- **Live in the tray (no taskbar button)** (on by default): WinCraft Chats has
  a tray icon of its own beside WinCraft's (an amber tile with three list
  rows) and no taskbar button and no Alt+Tab entry, in mini mode too. A
  left click on the icon shows WinCraft Chats at its last place and tab, or
  hides it when it is shown and in front. Its right-click menu:
  **Show WinCraft Chats** (or **Hide WinCraft Chats**), **Inbox**, **Mini mode** (ticked while
  on), a line, **Quick settings…** and **All settings…**. The window's
  close and minimise buttons hide it to the tray; its place, tab and
  selection stay. While it is hidden, WinCraft Chats keeps reading your chats
  (every 3 s) and your servers (every 30 s), so the icon's count, the Inbox
  and the job history stay current; nothing is painted while hidden.
- With that setting off, WinCraft Chats has a taskbar button of its own instead,
  apart from WinCraft's other windows such as Settings (its own
  AppUserModelID, `WinCraft.Fleet`), with the same icon, and the close
  button closes it. Mini mode's hover panel stays out of the taskbar. Dragged to a monitor with another
  scale, the window keeps its size to the eye, and back on the first monitor
  it has exactly its old size.

## Status marks

Each status has its own colour and its own shape, so it reads without colour
too:

- **Needs approval** (triangle): Claude waits for your OK to use a tool.
- **Asks you** (speech bubble): Claude asked you a question.
- **Done, not seen** (tick): the chat finished while you were not looking.
- **Working** (turning ring): Claude is busy on its turn.
- **Waits on a server** (two stacked boxes): the chat runs an ssh command
  to one of your servers and waits until it ends (see "Homelab servers").
- **Server job** (the server as a thin outline): the turn is over, a job
  the chat started still runs on one of your servers (see "Homelab
  servers"). It pulses slowly while the job uses CPU.
- **Background** (dashed ring): the turn is over, background jobs still run.
- **Idle** (hollow circle): nothing happens. Grey when fresh, lighter after
  an hour, blue once it is cold (after **Cold after (hours)**, 48 hours
  unless you change it), a snowflake 2 days after that.
- **Stopped** (square): you stopped the chat.
- **Failed** (cross): its last request failed.
- **Unknown** (dashed "?"): WinCraft cannot tell.

The setting **Status mark** adds a short word for the status at the start
of the line of text (after the shape when that line is off), or hides the
marks.

The marks of chats that work or wait for you move: **Asks you** and
**Needs approval** breathe (a little bigger and lighter, and back, in
1.2 s), the **Working** ring turns once in 2 s, and the **Background** mark
turns once in 4 s. A folded group shows its most urgent mark, and it
moves too; mini mode moves its marks the same way. The
header's counts, the notice card and the tray badge stay still. The
setting **Animate status marks** decides it: **Follow Windows** (the
default: only while Windows' animation effects are on), **Always** or
**Never**. While a moving mark is in view, the window paints 20 times a
second; hidden in the tray, minimized, or with every moving chat folded or
scrolled away, it paints no extra frames. After a minute with no key or
mouse input the marks stand still too, so a night of working chats costs no
CPU; they move again after the next input, within a few seconds.

How WinCraft tells each status:

- **Needs approval** and **Asks you**: a Claude Code hook said the chat
  waits. Click **Connect to Claude Code** under **Claude Code** on
  WinCraft Chats' settings page, and WinCraft adds its own hook
  (`wincraft.exe --claude-hook`) to your Claude Code settings. A permission
  prompt shows **Needs approval**; a question card, or a reply whose last
  paragraph ends with "?", shows **Asks you**. The row above the button says
  "Connected to Claude Code" or "Not connected", or that the connection is
  broken because the program it starts is gone. An older hook of your own
  can still call `wincraft.exe --waiting` (with `--kind approval` for a
  permission prompt).
- **A session you run in a terminal**: the same hook writes it down (see
  "Sessions in a terminal" below), with the time of your message and of the
  turn's end; the rest comes from its transcript, as for any chat.
- **A Codex session**: the same, through a hook in Codex's own settings (see
  "Codex" below). Without the hook the row shows only what Codex's session
  file says: working or idle.
- **Working**, **Background**, **Idle**: the same rules as WindowDeck.
  One addition: a chat that was active in the last hour and whose
  transcript ends in a message or a tool shows **Working**, because the
  Claude app marks a chat idle when you send a message in the middle of a
  turn.
- The marked row follows you: when a chat's window comes to the front, its
  row becomes the marked one at once, so the list shows which chat you work
  in. This works for QuickJump jumps too. When QuickJump or WinCraft Chats
  opens a chat in the Claude app's main window, that chat is marked while
  the main window is in front. A chat you pick inside the app yourself is
  not seen: the main window's title does not change. While WinCraft Chats is
  hidden in the tray, the mark still follows, so it is right when it shows.
- **Done, not seen**: the chat's turn ended while WinCraft Chats was open, and
  since then you have not had its window in front. A turn that ended while
  WinCraft Chats was closed shows as Idle, because WinCraft cannot know whether
  you saw it.
- **Stopped**: the chat's last record is your stop. **Failed**: its last
  record is a failed request. Both only for chats active in the last day.
- **Unknown**: the session file does not say enough.

## The keyboard

- `Win+Alt+X` brings WinCraft Chats to the front with the keyboard in it. The
  chat that has waited longest (Needs approval or Asks you) is selected;
  with none waiting, the row you used last. When that chat is inside a
  folded group, the folded line is selected; it does not unfold by itself.
- `Up` and `Down` move, `Home` and `End` go to the first and the last line.
- `F8` shows the next session that waits for you, and `Shift+F8` the one
  before: those that need approval, then those that ask, then those that are
  done, round at the ends. It works from every tab and from both parts, and only picks the row.
  With none waiting a short line says so.
- `F11` gives the window the whole monitor, over the taskbar, and `F11`
  again brings back the size, the place and the maximized state from
  before. An app that comes to the front on the same monitor shows over it,
  and with it the taskbar. The title row stays; `Esc` does not leave full
  screen. The window is one pixel larger than the monitor then: at exactly
  its size the graphics driver takes it for a game, and the screen goes
  dark for a moment. It works
  while a text field has the keyboard, and not in mini mode. After a hide
  to the tray it is still full screen; after a restart it has its old size.
- `0` to `9` pick the chat that holds that Quick access number: the same
  chat that `` Win+` `` and the digit opens. A digit that no shown chat holds
  does nothing. Sub-sessions and chats without a number use the arrows, `Home`,
  `End` and the search.
- `Ctrl+2` opens the page **Tasks** at the right and gives it the keyboard;
  again, and it goes back to **Stats** and to the list. `Ctrl+3` does the
  same with **Sessions**, and `Ctrl+4` with **Roadmap**. `Ctrl+1` opens
  **Stats**. See "The picked chat at the right".
- The keys of the tabs follow one rule: `Alt` is for the tabs at the top,
  `Ctrl` for the pages at the right. `Alt+PgDn` and `Alt+PgUp` go round the
  tabs, and `Alt` with a digit opens one at once: 1 **Chats**, 2 **Inbox**,
  3 **Tasks**, 5 **Servers**, 6 **Stats** (5 while no server is listed; from
  the number row, not the number pad). `Ctrl+PgDn` and `Ctrl+PgUp` go
  round the pages, and the keyboard stays where it is. `Ctrl+Tab` goes round
  the open chats, and in a window without the right part round the tabs at
  the top. Hold `Alt` or `Ctrl`
  alone for half a second, and the tabs show their numbers.
- `Ctrl+P` finds any session and shows it. See "The quick jump".
- **Switch between sessions**, a hotkey you set yourself, goes to the session
  you were in before, from any program. See "Switch between sessions".
- `F1` lists all these keys in the window. See "All keys".
- `Left` folds the picked group, `Right` unfolds it. On a chat `Right` goes to
  its sub-sessions at the right, and `Left` or `Esc` comes back. `H` hides the
  picked sub-session from the list or shows it again, and `Space` folds the
  sub-sessions of the picked chat. While they are small
  buttons, all four arrow keys go between them.
- On a picked chat `Enter` moves the keyboard to the right part, which shows
  the chat (a hidden right part shows first), and `Ctrl+Enter` opens the chat.
  Where there is no right part for it (mini mode, or a server chat that has no
  page), `Enter` opens it too. On a picked group `Enter` folds it.
  The three keys work in the search and on the **Inbox** too, and with the
  keyboard in the right part `Ctrl+Enter` and `Ctrl+Shift+Enter` act on the
  chat shown there (not while you type in a box).
- `Ctrl+Shift+Enter`
  (or **Show in the Claude app** in the menu, or the palette command
  "WinCraft Chats: Show the picked chat in the Claude app") makes the main
  Claude window show the chat, also when it has a window of its own. It works
  only for a chat of the Claude app on this PC.
- `Esc` gives the keyboard back to the window that was in front when you
  pressed `Win+Alt+X`. It closes nothing. While you rename a group, drag a
  line or have a menu open, `Esc` first ends that.
- `Ctrl+W` closes the picked tab of the right part (see "The open chats as
  tabs"). With no tab open, and in a window without the right part, it does
  what the header's minimise button does: with **Live in the
  tray (no taskbar button)** on it hides WinCraft Chats to the tray; with it off
  it minimises the window. It works on every tab and in mini mode. While a
  rename, a drag or a menu is open it does nothing.
- The hotkey command **WinCraft Chats: Token mark on or off** (`Win+Alt+Shift+T`
  by default) turns the token mark off, and on again in the style it had.
  **WinCraft Chats: Token mark, today or 7 days** switches it between today and
  the last 7 days; it has no keys until you set some in Settings → Hotkeys.
  Both work from anywhere, also while WinCraft Chats is hidden in the tray.
- `Ctrl+Plus` and `Ctrl+Minus` make the text of the part that has the
  keyboard larger and smaller, and `Ctrl+0` gives it its first size back.
  See "Text size".
- `Ctrl+L` turns **One line for each chat** on or off, on every tab, on the
  pages at the right and in the search box. The picked chat stays where it
  is in the list. It does nothing in mini mode, and while **A line of text**
  is off.
- `Ctrl+Shift+L` gives the sub-sessions their next look: two lines, one line,
  buttons. It changes the part that has the keyboard, the list or the right
  part. Where no sub-session shows it does nothing. See "Sub-sessions".
- `Ctrl+T` switches **Stay on top**, as a click on the pin does (tooltip
  **Stay on top (Ctrl+T)**). The palette command **WinCraft Chats: Stay on
  top** does the same from anywhere, also while WinCraft Chats is hidden.
- Whether WinCraft Chats is in the taskbar and in Alt+Tab is a row of the quick
  settings (`Ctrl+,`) too: **Live in the tray (no taskbar button)** in
  WinCraft, **Show in the taskbar and Alt+Tab** in the Fleet app. It works at
  once. The command **WinCraft Chats: Live in the tray** does the same (the Fleet app
  has one for its own row).
- `Ctrl+M` switches mini mode. The hotkey command **WinCraft Chats mini mode**
  does the same from anywhere; it has no keys until you set some in
  Settings → Hotkeys.
- The arrow keys go on from the PC chats to each server and the server
  chats. `Enter` on a server opens its card on the **Servers** tab; on a
  server chat, a terminal in its folder (`Ctrl+Enter` when the right part has
  a page for the chat, and `Enter` goes there). `Ctrl+C` copies the name.
- The palette command **WinCraft Chats: Open a terminal on a server** lists
  your servers ("WinCraft Chats: Open a terminal on home2"); `Enter` opens a
  terminal there, in the home folder.
- `Alt+Up` and `Alt+Down` move the picked group, the picked favorite, or the picked chat in its group, `F2` renames the
  picked group, `Ctrl+C` copies the picked chat's name, `F2` on a picked chat opens the rename box for its window (WindowNamer keeps the name, and WinCraft Chats shows it), and the Menu key or
  `Shift+F10` opens its menu.

## Mini mode

Click the arrow button in the header (or press `Ctrl+M`) and the window
becomes a narrow column of status marks: one per chat and sub-session, in list
order, with a thin line between groups. A folded group shows one mark, its most urgent.
Hidden chats are left out. So is a sub-session you hid; the hover panel of its
main chat says "1 sub-session hidden by you". A chat whose sub-sessions you
folded has one mark, and its panel says "3 sub-sessions, folded" and what they
ask.

- Click a mark to bring that chat's window to the front.
- Rest the mouse on a mark to see the hover panel beside the column.
- Drag the strip at the top to move the column.
- The button under the app icon (**Full list**) brings the full list back, at the
  place and size it had.

When some chat has an icon (see "Icons" below), the column grows from 30
to 52 px and shows each chat's emoji after its mark; the marks stay in one
line, and a chat with no icon leaves that place empty. The hover panel
shows the emoji before the name.

Mini mode is remembered when WinCraft starts again. While chats need you or
have new replies (see "Inbox" below), their number sits under **Full list**;
a click on it brings the full window back on the Inbox.

## Inbox

With many chats at once, a chat can wait or go idle while nobody read its
last reply. The tab **Inbox** (`Alt+2`) has every chat that needs you, each
one once, PC and server chats, Claude Code and Codex:

- **Asks you**: the chats that need approval, then those that ask you; in
  each, the longest wait first.
- **New replies**: the chats with a reply you have not seen, the newest on
  top. **Mark all seen** counts every reply as seen, without opening a chat.
- **Handled and older replies**, folded at first: the chats that left the two
  parts above since WinCraft started (at most 10), and the chats whose replies
  of the last 7 days you have seen.

A click on the line of a part folds it, and it stays so. The number on the
tab counts the chats of the first two parts. Mini mode shows
the same number. The tray icon and the taskbar button show the first part, or
the second when nobody asks.

A row is the normal row of the list, with the question or the newest reply as
its second line, so one click brings you to the chat. A sub-session is named
after its main chat: "Garden shop › Design".

- The arrow at the right of the second line, or `Space`, shows the replies
  under the row. One reply opens at once. Several are listed, with the seen
  ones behind "2 earlier replies"; the row says how many are new.
- Click a reply to read it in place. It then counts as seen. A long reply is
  cut after 11 lines with **Show all**.
- **Open the chat**, `Ctrl+Enter` or a double-click opens the chat the way the
  Chats tab does, and all its replies count as seen. So does opening it from
  another tab.
- Rows rest while you click, read, type or pick an answer, so nothing jumps
  under the mouse and no half-written answer is lost.
- Take a row out of the last part with the × that shows at its right while
  the mouse rests on it, or with `Delete` on the picked row. The chat itself
  is not changed, and it comes back with its next reply.
- Keys: `↑` `↓` move over the parts, the chats and the replies; `→` shows the
  new replies of a chat, and pressed again goes to its sub-sessions at the
  right; `←` goes back and folds; `Home` and `End` go to the ends. The other keys are those of
  the Chats tab.

A reply is **new** when the chat finished it after you last opened the chat in
the Claude app, and you have not opened it here. A server chat has no "last
opened" time, so its replies stay new until you open them here. On **Chats**,
a row with a new reply has an amber dot after its name.

How a finished reply is found: Claude's text at the end of a turn, that is
an answer with no tool call after it before your next message. Words Claude
writes before it calls a tool are not a reply. WinCraft Chats reads this from
the same part of the transcript it already reads for the statuses, so
nothing is read twice. Which replies you read here is kept in
`fleet.news.json` next to the list's file, for 7 days.

## Your own order

- Drag a group's header to move the group. Drag a chat to a place in its own
  group or in another one: a blue line shows where it lands. Over a group's
  header, or a folded or empty group, it lands at the end, and over **All
  chats** it leaves its group; then that whole part gets a frame. A chat that
  does not show now (hidden, or closed with **Only open windows** on) keeps
  its place among the others. When one stands between the two rows you drop
  between, it stays above the dropped chat. A chat takes its sub-sessions
  along. A drag that starts on the line of one moves the whole family. A small card
  with the name follows the mouse and leaves the place where it lands in
  sight. Hidden chats cannot be dragged. With the keyboard, pick a
  group, a favorite or a chat in a group with the arrow keys and press
  `Alt+Up` or `Alt+Down`. On a chat in **All chats** a notice says that the
  newest message decides its place.
- In a terminal: `wincraft chats move <chat> <group> first` (or `last`,
  `before <chat>`, `after <chat>`), and `wincraft chats move <chat> all` to
  take it out of its group.
- Double-click a group's header, or pick it and press `F2`, to rename it:
  `Enter` saves, `Esc` puts the old name back. Scrolling the group out of
  sight saves the new name too.
- Right-click a chat (or press the Menu key or `Shift+F10`) to open it,
  add it to favorites, hide it, copy its name, move it to
  the end of another group (or to **All chats**), or start a new group with it.
- Right-click a group to rename it, fold it (or all groups), give it a
  colour, make a new group, move it up or down, or ungroup it.
  **Ungroup (chats go to All chats)** removes the group and keeps its
  chats in the list. No chat is ever lost.
- A hidden chat leaves the list, with its sub-sessions. The line
  **N hidden chats** at the end lists them; right-click one and pick
  **Show this chat** to bring it back.

## Notes

Pin a short note to a chat: right-click it and pick **Add a note…**, or
pick it and press `N`. A one-line box opens on the row. `Enter` saves,
`Esc` keeps the old note, and `Enter` on an empty box changes nothing. A
note has at most 120 characters. It shows as a third line under the row,
with a small note icon on an amber tint; a long note is cut with "…", and
the hover panel shows all of it. Double-click the note, or use
**Edit the note…**, to change it. **Remove the note** in the menu, or the
small × at the end of the note while the mouse is on the row, removes it.
Each chat has its own note, forks too. A note is saved with the list, so
it stays after a restart and when the chat moves. It
changes nothing in the real chat. Mini mode, the Board and Stats do
not show notes.

## Icons

Give a chat an emoji, as in Notion, to find it at a glance without
reading: right-click it and pick **Set an icon…**. A small window opens
(**Icon for "{chat name}"**) with 40 common emoji in 8 columns, a box to
type or paste any emoji (**Type or paste any emoji**, or press `Win+.` for the Windows emoji
panel; 👩‍💻 and flags stay whole), and **Remove the icon**, **Cancel** and **Save**. The arrows move
in the grid, `Enter` saves, `Esc` closes; a click on an emoji saves it at
once. **Remove the icon** is also in the chat's menu, on a chat with its
own icon.

The row shows the status mark, the emoji, then the name, in full colour
(Windows draws it with the Segoe UI Emoji font). A group can have one too:
**Set a group icon…** and **Remove the group icon** in the group header's
menu, after **Colour**; it takes the colour dot's place. A chat with no
icon of its own shows its chat's icon if it is a fork, else its group's,
faded, until it gets its own. While no chat shows an emoji, the rows keep
no empty place for one.

The search (`Ctrl+F`) and the palette's `cc ` find a chat by its emoji. An
icon is saved with the list, like a note: it stays
while the chat is listed, and goes 30 days after the chat is gone, unless the chat is kept.
It changes nothing in the real chat. Agents set them too:
`wincraft chats icon <chat> <emoji>` and `wincraft groups icon <group>
<emoji>`, each with `--dry-run`; `""` as the emoji removes it, and the
notice has Undo.

## Always keep

Some chats should never go away from the list. Right-click a chat and pick
**Always keep**, or pick it and press `K`. A small grey bookmark shows
after its name. **Stop keeping** (or `K` again) takes the mark away. In
the palette, `Shift+Enter` on a chat of the **WinCraft Chats** group
does the same (**Always keep** or **Stop keeping**); the palette stays
open. With **Only open windows** on, a kept chat is listed even when it has
no window.

- Its note, group, pin, Quick access number and hidden state are never
  dropped, also after 30 days out of the Claude app's list.
- A kept sub-session that you hide from the list keeps its mark, and has it
  again when you show it. **Stop keeping** ends the keeping.
- When the Claude app archives a kept chat, it stays in its group with a
  small grey **archived** tag. A click opens it with the app's link.
- When the app no longer has a kept chat at all, its row stays with its
  last name and a grey **not found** tag, until you stop keeping it.
- Server chats can be kept too: they stay on the **Servers** tab and under
  their server, read however long ago they were written, and never fold
  into the server's cold chats.
- The palette always lists kept chats under **WinCraft Chats**, archived
  ones too ("· archived" at the end of the second line).
- Favorite and keep can both be on. **Hide this chat** still works on a kept
  chat. Terminal forks and grey stand-ins cannot be kept. Mini mode shows
  no bookmark.

## Sub-sessions

A sub-session is a chat that another chat started, or that was forked from
one. A main chat with sub-sessions has a small grey sign with their number
after its name.

**In the list** a sub-session has a line under its main chat: its mark,
its short name, its text and the time. The one with the newest message is on
top, here and at the right. The short name leaves out the words of the main
chat's name and "(fork)".

- Every sub-session has its line as long as its main chat is in the list, a
  quiet one too, with **Only open windows** on or off. No line goes by itself.
- Only you hide one: with `H`, with the eye at the right, or with **Hide from
  the list** in the right-click menu. It stays hidden after a restart.
- An arrow before the chat's mark folds its sub-sessions, and the same arrow
  before **Sub-sessions 3** at the right folds them there. See "Folding them".
- While you hide some, the last line under the chat says **2 hidden by you**. A
  click on it, or `Enter` or `Space`, shows all of them again. For only one of
  them, pick it at the right and press `H`, or click its eye.
- One that you hid and that asks you is still in the **Inbox**, on the card and
  in the counts.
- Sessions you marked **Not needed** in an older version are hidden from the
  list now: it was the same idea.

**At the right** all of them stand between the title of the chat and the names
of the pages, on every page. They take at most a third of the height, then they
scroll. A hidden one is dim there, with a stroke through its eye, and its hover
panel says so. A chat with none takes no room there. `Right` on a chat goes there, the
arrow keys move, `Esc` goes back. The keys of the list of chats work there too.

**Folding them.** Each chat with sub-sessions has a small arrow before its mark
in the list. The same arrow stands at the right, before the line
**Sub-sessions 3** (a click on those words does the same) or before the first
line of buttons. A click folds the sub-sessions of that chat there, and another
click shows them. It picks and opens nothing. `Space` does it for the side that
has the keyboard: on a chat, or on one of its sub-sessions (then the chat is
picked), and at the right, where the keyboard then goes back to the list. The
right-click menu of the chat has **Fold its sub-sessions** and **Unfold its
sub-sessions** for the list.

- The list and the right part fold on their own, each chat by itself, and stay
  as you left them, also after a restart. Everything is open at first. Only you
  fold and unfold.
- A folded chat still shows the number of its sub-sessions: in orange when one
  asks you or needs approval, else in blue when one has a new reply, also when
  you hid that one. Rest the mouse on the chat or on the arrow for the words:
  "6 sub-sessions, folded: 1 asks you, 2 with new replies".
- Nothing gets lost. `F8`, `Ctrl+P`, the **Inbox** and a card still go to a
  sub-session of a folded chat: its page shows at the right, its chat is marked
  in the list, and nothing unfolds. The search finds it too. `Right` on a chat
  opens the right side again and goes in.
- In a terminal: `wincraft chats fold <chat> list` (or `right`, or `both`), and
  `wincraft chats unfold <chat> both`.

**Three looks.** The list and the right part each keep their own, also after a
restart:

- **Two lines**: the mark, the name and the time, and under them the question,
  the step or the last words.
- **One line**: the same in one line. The list starts with it.
- **Buttons**: small buttons with only the mark and the short name, as many
  beside one another as fit. The right part starts with it. A button whose
  sub-session asks you or needs approval has a frame in the colour of its mark.
  The picked one is filled and has an accent line at its bottom, thicker while
  the keyboard is on it. Rest the mouse on a button for the whole name, the text
  and the time.

While **A line of text** is off, two lines look like one line: `Ctrl+Shift+L`
leaves that look out and its icon is grey. While you search, each sub-session in
the list has one line, so you see why it was found.

The three small icons at the right end switch the right part. `Ctrl+Shift+L`
switches the part that has the keyboard. Both are also in the quick settings
(the gear, **View**) and on the settings page: **Sub-sessions in the list** and
**Sub-sessions at the right**. In a terminal it is, for example,
`wincraft setting set fleet.sub_sessions_in_list Buttons`.

With buttons, `Left` and `Right` go to the button beside, `Up` and `Down` to the
line of buttons above or below, and `Left` on the first one goes back to the
chat. Buttons keep the order the sub-sessions were made in, so
a new message moves none of them. They have no eye: `H` and the right-click menu
do the same.

With **Only open windows** on, a main chat with no window is not in the list, and
then its sub-sessions are not there either. One that has a window, works, asks
you or has a new reply brings its main chat in, with all its sub-sessions.
Mini mode shows a mark for each of them too, but not for those of a folded chat.

- **2 forgotten sub-sessions**, at the end of the list, has the sub-sessions of
  chats that are not in the list, when they are quiet for 3 days or more. Each
  says "From" and its main chat. A click opens the line: each session has a
  dashed row with the button **Add**, which does what **Always keep** does (so
  does `K`), and brings its main chat in too. Until then they are in no count,
  not in the Inbox and on no card.
- The page **Sessions** at the right shows the whole family of the picked
  chat: those not in the app, those in it, the chats of the same project
  folder with no link to it (the last 30 days, at most 20), the archived ones
  and those hidden from the list. `↑` `↓` pick one, `A` adds it, `Enter` opens it
  and `H` hides it from the list or takes that back.

`wincraft chats sub <chat> show|hide` does the same from a terminal.

## Search

Find a chat by typing instead of looking for it. On the **Chats** tab,
press `Ctrl+F`, click the small magnifier after the tabs, or just
type a letter: a box opens under the tabs with that letter in it. `N`, `K`, `T` and
the digits `0`–`9` keep their jobs, so for a word that
starts with one of them press `Ctrl+F` first. The list then shows only the chats
whose name, note, project folder or group name holds the text; case does
not matter, and the text can be anywhere in a word. A group whose name
matches shows whole. Groups keep their fold and count only
the matches, and the matching letters are marked in amber. The box says
how many chats match ("5 of 10"). `↑` `↓` move over the matches, `Enter`
opens the picked chat, and `Esc` (or the ×) clears the box; the same chat
stays picked. Hidden chats and server chats are not searched. In mini mode
`Ctrl+F` or a letter opens the full list with the box, and `Enter` or `Esc`
goes back to mini mode. The search is not kept after a restart.

The palette (`Alt+Space` or your palette hotkey) finds the same chats under
**WinCraft Chats**: `Enter` brings an open chat's window to the front, or
opens a closed chat in the Claude app.

Type `cc` and a space in the palette to search only your chats. Inside
this scope the chats on your servers are found too, with the same keys:
`Enter` opens a terminal on the server in the chat's folder (what a click on
it does in the window), and `Shift+Enter` keeps it or stops keeping it. An
empty `cc ` lists every chat, newest first. The scope matches names, notes,
projects and groups only, never the text of a chat. The match is loose,
as elsewhere in the palette: `wcr` finds "WinCraft Rust", and the words of
`rust win` may come in any order. Server chats are known
only while the WinCraft Chats window has read the servers; hidden chats are not
listed. Without `cc` the palette shows the PC chats only, as before.

## Quick access numbers

WinCraft Chats can give a chat a QuickJump number, so `` Win+` `` and a digit
reach it from anywhere, without opening WinCraft Chats first. Right-click a
chat of the Claude app on this PC and pick **Give a Quick access number**:
**First free number**, or one of the numbers 1 to 9 and 0, each with what
holds it now ("3 · WinCraft Rust Master", "4 · free"). Any number can be
picked, and the chat lands at that number: at a taken one, that pin moves
down one, as with QuickJump's Put at number. A chat that has a number shows **Quick access number
{n}** instead (the same list, to move it) and **Remove the Quick access
number**. QuickJump shows its usual notice with Undo.

Under it, **Give a Quick access letter** gives the chat one of the letters
A to Z instead, so `` Win+` `` and that letter reach it. Its submenu is a
grid of the 26 letters in six columns, each with what holds it now or
"free"; click a letter or press its key. A letter another window or chat
holds goes to this chat, and that one is unpinned, as it had no other
place; QuickJump's notice names both, with Undo. A chat holds one place, a
number or a letter: a chat with a letter shows **Quick access letter {L}**
(the grid, its own letter in an accent frame, to move it) and **Remove the
Quick access letter**, and no number items. Letters are never filled by
themselves: **First free number** takes a number.

A chat with a number or a letter shows it in a small box with an accent outline
after its mark (a digit key picks the chat that holds that number).
Rest the mouse on the box to see the keys. Mini mode does not show it. The
setting **Quick access numbers** (under **View**, on by default) hides the
boxes; the numbers still work.

QuickJump keeps the numbers, not WinCraft Chats. The two plugins never call
each other: QuickJump writes what each number holds to `core::quick_pins`,
and WinCraft Chats reads it there and leaves its asks there. With QuickJump off
the menu items and the boxes are gone.

## Claude Projects (beta)

A Claude Project is a workspace in the Claude app: one main chat, and threads,
the separate jobs it starts. The switch **Claude Projects (beta)** in the
settings, under **Claude Code**, adds the tab **Projects** (`Alt+4`). It is off
until you turn it on; while it is off, there is no such tab and nothing of your
projects is read.

- The project with the newest message is on top. Each has a row with a box
  before its name. Under it stand, as thin lines, only the threads that work
  or wait for you.
- "as of 8 minutes ago" says how old the data is. The Claude app keeps a copy
  of your projects on this PC and writes it seldom while a project is quiet, so
  an old time is normal. The copy is only read, about every 10 seconds, and only
  when it changed.
- At the right of a project stands when its newest message came. Its mark says
  that it asks you while any of its threads does.
- A click or `Ctrl+Enter` opens the project or the thread in the Claude app.
  `Enter` goes to the button in the right part; there it opens it too. The
  answer to a question is given there: the copy does not hold the question.
- The search on **Chats** finds projects and threads by name too. Projects are
  no favorites, have no notes and no Quick access numbers, and cannot be hidden
  one by one.
- Nothing pops up for a project and it is in no count, because its state can be
  some minutes old.
- The copy is the Claude app's own and can change with any update of it. Then
  the tab says that the projects cannot be read now, and all chats go on as
  before.

## Favorites

Right-click a chat and pick **Add to favorites**. It moves into
**Favorites**, the first group, above all project groups, with the lines of
its sub-sessions under it. The group's header has a small star. Only a chat at the top of
its family can be a favorite: not a fork and not a server chat.

The favorites also hold the first Quick access numbers: favorite 1 holds
number 1, and so on to the tenth, which holds 0. Each shows its digit in a
box at the very left of its row (with **Quick access numbers** on); from
the eleventh on the place stays empty. A new favorite goes to the end, and
**Remove from favorites** sends the chat back to its group and closes the
gap. To reorder, drag a favorite inside the group, or pick it and press
`Alt+Up` or `Alt+Down`; the numbers follow at once. If you gave a number
by hand to another window and a favorite needs it, that pin moves after
the favorites to the next free number, and QuickJump shows its notice with
Undo. Only a change of your favorites moves pins. When the app starts, every pin stays where it is, and the favorites only take their
numbers when all of those are free. So the box can show another number than
the chat's place in the list, or none: it shows the one that works. A favorite has no **Give a Quick access number** and no **Give a
Quick access letter**: its place is its number. **Move to group** on a favorite picks the group it goes back to.

The order is the setting `fleet.favorites`, so agents change it too:
`wincraft favorites list`, `add`, `remove` and `move <chat> <place>`, each
with `--dry-run`. The first start after this change made every pinned chat
a favorite, in pin order, group by group. Server chats keep **Pin to the
top**.

All of this changes only WinCraft Chats' own list (the Quick access numbers
below are QuickJump's). Hiding a chat hides its row
in WinCraft Chats; it never archives, closes or renames the real chat, and
nothing in the Claude app changes.

The order is kept in `%LOCALAPPDATA%\WinCraft\plugins\fleet.list.json`
(next to `fleet.place.json`, the window's place). It is written
through a temporary file, so a crash cannot leave half a file. A file that
cannot be read is kept as `fleet.list.json.bad` and the list starts
again from project folders; a file from a newer WinCraft is used but never
written. A chat that is no longer listed keeps its place for 30 days, so it
comes back where it was; after that it is forgotten.

## The context ring

Each chat row has a small ring just before its time. It fills clockwise as
the chat's context grows; full is the point where Claude Code compacts the
chat. That point is `autoCompactWindow` from Claude Code's `settings.json`
(read at most once a minute, never written), or else 80% of the model's
window: 1,000,000 tokens for a model id with `[1m]` or a chat that has used
more than 200,000, else 200,000. The colour tells the band: grey under 15%,
green to 45%, amber to 75%, red above. Even a fresh chat shows a short arc;
a chat whose size is not known yet shows only the faint track. The hover
panel says it in words: "Context 318k of 777k (41%) · compacted 2 times".

The size is the last request's input, cache reads and cache writes, from
the transcript WinCraft Chats already reads for the line of text, so it is
known for chats with an open window or activity in the last 24 hours. A
server chat's size comes from the end of its transcript that WinCraft Chats
fetches, and its compaction count only from that end; the server's own
`settings.json` is not read. There is no setting, and mini mode has no
ring.

## The line of text and the hover panel

**One line for each chat** (`Ctrl+L`, or the gear, **View**; off by default) puts the text
after the name, so about half as many chats again fit into the window. A long
text is cut sooner, and the words "Idle" and "Last:" are left out, because the
round mark says it. The **Inbox** keeps two lines. The hotkey command
**WinCraft Chats: one line for each chat** switches it from anywhere; it has no
keys until you set some.

With **A line of text (the question, or what it does)** on, each row has a
second line: the question when the chat waits, what it does while it works
("Running a command"), or the first sentence of its last reply. Rest the
mouse on a chat to see the full question or reply, the chat's project and
branch, and "No open window" when a click would do nothing.

The text is only what Claude showed in the chat, at most 600 characters.
Code blocks are left out, and words that look like keys or tokens show as
"[hidden]". A tool's input, a command, a file or a tool's result is never
shown; a tool shows only as plain words for its name. The one exception is
a foreground ssh command to one of your servers, for **Waits on a server**:
its first 120 characters, with the same hiding. For **Server job**,
WinCraft Chats also keeps the ssh commands of the last 7 days (their first 120
characters, and the names of the units and programs they start) and shows
a job's command line as the server reports it.

## Settings

- **Stay on top**: keep WinCraft Chats above other windows (the pin, `Ctrl+T`
  and the palette command **WinCraft Chats: Stay on top** do the same).
- **Only open windows**: list the chats that have a window open, the chats
  marked **Always keep**, and the chats that ask you or need approval (until
  you answer them). A listed chat with no window of its own shows a small
  grey crossed-out window after its name (tooltip "No window of its own. A
  click opens it in the main Claude window."). The line
  **Add a chat… (N not shown)** at the end lists the other chats, newest first, dimmed: a click, `Enter` or `K`
  on one keeps it, so it moves up into its group (it does not open it). The
  line folds again when the window closes. When no
  chat window is open at all (for example after the Claude app restarted),
  the list stays as it was, under the blue line "No chat windows are open.
  This is your last list." (in mini mode, a blue info icon with that
  tooltip). It holds the chats whose window was open in the minute before the
  last one closed. When the windows come back after a restart of Claude, each
  of these chats stays until its own window is there, or until no other one
  came back for a minute, 5 minutes at most. The time the PC sleeps does not
  count. WinCraft Chats knows a restart by Claude's main window: while the same
  one stands, you closed the chats yourself. Then they leave at once when
  another chat window or a chat in a terminal is open; only when nothing is
  open, the last ones stay under the line until you open one. In a restart
  they stay also while a chat in a terminal is open, and then there is no blue
  line. The ids of these chats are kept in `fleet.last-list.json`
  beside the list, so the list is the same after a restart of the app or the
  PC. The last list is never
  forgotten: it is back whenever no window is open at all. Only when there
  never was one, all chats show under "No chat windows are open.
  Showing all chats." The setting stays on.
  A click opens a chat in the main Claude window, as with the setting off.
- **Switch between sessions on the main monitor** (off by default): the
  list of **Switch between sessions** opens in the middle of the main
  monitor of Windows. Off: on the monitor of the window in front.
- **Fade when the mouse is away**: 3 seconds after the mouse leaves,
  WinCraft Chats turns half see-through. It is solid again when the mouse comes
  back, when it has the keyboard, or when a chat starts to wait.
- **Cold after (hours)**: after this many hours with no activity the mark of
  an idle chat turns blue, and 2 days later it gets the snowflake; 48 by
  default, from 1 to 720 (30 days). On the **Servers** tab a chat goes to
  the server's **Cold chats** after the same time.
- **Show a count on WinCraft Chats' icons**: a number on the tray icon and on
  the window's taskbar button. Orange: the chats that need your approval or ask you. Blue, only
  when none asks: the chats with a new reply. No number: nothing is new. It
  is exact up to 99, then "99+". The tray icon's tooltip says both, for
  example "WinCraft Chats — 2 chats ask you, 11 with new replies". With
  **Live in the tray (no taskbar button)** on there is no taskbar button.
  With it off, WinCraft Chats has no tray icon of its own; WinCraft's says
  it in its tooltip, and only while WinCraft Chats is open.
- **Notify when a chat needs you**: a card above the taskbar when a chat
  asks you something or waits for your approval (on by default; see
  Notice).
- **Answer from the card**: a question or an approval from a chat on this
  PC waits on the card, so you answer it there or in the **Inbox**
  (on by default; see "Answer from the card").
- **Hold until I answer** (off by default): a question or an approval
  stays on the card until you answer it or close the card, and the chat
  waits all that time. WinCraft holds for at most one hour (the longest
  its hook takes), then the question goes to the chat. WinCraft does not
  hold while you are away from the PC (locked, or no input for 2
  minutes), so the question shows in the Claude app. While it is on,
  the seconds box below is greyed out. It needs **Connect to Claude Code**
  again, so the hook's timeout fits the hour. Agents set it with
  `wincraft setting set fleet.hold_until_answered true`.
- **Hold a question on the card (seconds)**: how long it waits there
  before it goes to the chat as before (10 to 600, 120 by default). A
  longer time needs **Connect to Claude Code** again.
- **Answer card width** (480 to 1400 pixels, 720 by default): how wide
  the answer card is at 100% display scale. It never goes wider than the
  work area.
- **Answer card text size** (12 to 24, 15 by default): the text on the
  card; the rest of the card grows with it. The small text is one size
  smaller, never under 12. A change shows on the next card.
- Under **View** (called "On each row" before 2026-11-18; the saved
  settings stayed): **Status mark**, **Animate status marks**, **A line of text (the question, or
  what it does)**, **One line for each chat** (off by default, and grey while
  the line of text is off), **Time in the status**, **Git branch**
  (off by default: the page Stats shows it), **Job
  count**, **Model name**, **Quick access numbers** (the number box on a
  chat's row), **Sub-sessions in the list** and **Sub-sessions at the
  right** (**Two lines**, **One line** or **Buttons**), **Token mark** (**Line**, **Fill**, **Signal bars** or
  **Off**; it was the on/off **Token bar**, and a saved Token bar on
  reads as Line, off as Off), **Token mark counts** (**Today** or **The
  last 7 days**).
- **Task folders**: more folders with projects for the **Tasks** tab,
  split by semicolons (empty by default; the folders of your chats are
  always read).
- **Hidden projects**, **Old projects shown**, **Hidden tasks**: what you
  hid on the **Tasks** tab (see "Tasks"), split by `|`. Change them on the
  tab; the boxes are for agents and for fixing a typo.

## Notice

When a chat gets **Asks you** or **Needs approval**, a card shows above
the taskbar at the bottom right: "WinCraft Chats", the status mark,
"{chat name} asks you" or "{chat name} needs your approval", the question
or the command (two lines at most) and an amber **Open** button. A click
on the card or on **Open** opens the chat as `Ctrl+Enter` on its row does: its
own window, the main Claude window with that chat, or a terminal on its
server. The × closes the card; the mark and the tray count stay.

- One card at a time, for the newest wait. While other chats wait, the
  bottom left says "1 more chat needs you" or "3 more chats need you"; a
  click there opens WinCraft Chats with the chat that waited longest picked.
- Each question shows once. No card when the chat's window is in front,
  while Windows asks for quiet (another full-screen app or a game, presentation
  mode, quiet time, or notifications off in Windows settings), or for a
  wait that began before WinCraft started.
- The card goes when the chat no longer waits or its window comes to the
  front. It never takes the keyboard.
- From the keyboard: **WinCraft Chats: Open the chat that needs you** in the
  palette, also a hotkey with no keys until you set some.
- It needs the **Claude Code hook** (Settings → WinCraft Chats → **Claude
  Code**) for app chats, and WinCraft Chats must be reading: living in the
  tray (the default) or open.

## Answer from the card

A chat on this PC that asks a question (Claude's question card) or waits
for a permission can be answered on the card, without opening the chat.
WinCraft's hook keeps the chat waiting for up to **Hold a question on the
card (seconds)**, 2 minutes by default (up to an hour with **Hold until
I answer**); then the question goes to the chat as before. A Claude app
window in front still lets a held question go to the app at once (see
below), with either setting.

- A question: its options as rows. One question with one choice: a click
  sends it. Check boxes: tick, then **Send**. **Other: type your own
  answer**: click it and type. Several questions: one after another
  ("1 of 3", **Back**, **Next**), then **Send all** sends every answer at
  once. Each option shows what it means under its label. The card is
  720 px wide (the **Answer card width** setting) and grows with the question; past 70% of the screen's
  height the question and its options scroll inside it (mouse wheel, or
  the keys), while the buttons stay in place.
- An approval: the command, **Allow once** and **Deny**. Never "always
  allow", and no permission rule is written. A command that can delete or
  overwrite things (`rm`, `del`, `Remove-Item`, `git push --force`,
  `git reset --hard`, `git clean`, `DROP`, `TRUNCATE`, `format` and the
  like) shows in red, and **Allow once** asks **Allow anyway?** first.
- "Goes to the app in 1:40" counts down. **Answer in the app** lets the
  question go to the chat now and opens it; the × lets it go too. The
  Claude app shows the question meanwhile but greys it out until then.
- Switch to the Claude app to the asking chat while a question waits,
  and its question goes to the app at once; the card closes. The app
  greys a held question out, so this lets you answer there. A Claude
  window that shows another chat leaves the card up; one whose chat
  WinCraft cannot tell (the main window titled "Claude") lets every held
  question go.
- The same controls unfold under the chat's row in the **Inbox**.
- `Ctrl+Enter` is **Answer in the app** from the keyboard: the question
  goes to the chat and the chat opens. On the card it works from every
  place, also from **Other**; in the **Inbox** it is for the picked
  row or the control that has the keyboard. The link shows the key then.
- `Win+Alt+Z` (**WinCraft Chats: Answer on the card**; both cards show the
  keys) gives the card the
  keyboard: `1`-`9` pick or tick, `Space` ticks, `Tab` moves, `Enter`
  sends, a letter starts **Other**, `Esc` gives the keyboard back. With the
  small card it opens the chat; with no card it opens the **Inbox**.
- No hold, and the chat asks in the app at once as before: when the
  chat's window, or a Claude app window that may show it, is in front
  (the app greys a held question out, so it could not be answered
  there; a Claude window that shows another chat does not count, and
  the chat's own window, and a Claude window whose chat WinCraft cannot
  tell, count only with the mouse pointer over them), while
  Windows asks for quiet, when
  **Answer from the card** or **Notify when a chat needs you** is off,
  when WinCraft is not running, and for server chats.
- Nothing is ever answered without your click or key. The first answer
  wins: if you answer in the app, the card says "Answered in the app".
- It needs the **Claude Code hook**, connected by this WinCraft or later:
  a hook connected by an older WinCraft says "needs an update"; click
  **Connect to Claude Code** again.
- With two of these apps on the PC, the hook is the program of the one that
  was connected first. When it is too old to pass on the answers you gave on
  the card before the question went to the chat, a notice says which app to
  update.

## Tasks

The **Tasks** tab (the third tab, after **Inbox**) shows the tasks
that wait for you in your projects: the tests, clicks, decisions and
secrets each project keeps in its `docs/my-tasks.md`. You close a task in
the project's chat, as before ("done 3"). WinCraft Chats writes one thing into the
file: the box of a step, and only when you tick that step with a click or a
key.

- One line per project with open tasks: the fold arrow, the project's
  folder name, and **3 ready · 6 waiting** at the right. The tab shows the
  number of ready tasks of all projects. A project with nothing open is
  not listed; with none at all the tab says **Nothing waits for you in
  your projects.** Hidden and old tasks and projects do not count (see
  below).
- A click (or `Enter`) unfolds a project into its tasks: a blue dot for a
  ready task, a grey ring for a waiting one, **12. Title**, and the kind
  (test, click, decision, ...) at the right.
- A click on a task (or `Enter`) opens it on the page **Tasks** of the right
  part, step by step. In a window with no right part it opens over the
  list. The button **‹ All tasks** goes back; it stays at the top while
  the task scrolls.
- **Old and hidden projects (3)**: a folded group at the bottom of the tab
  (closed until you click it). A project goes there by itself when it has
  no open chat and its task list has not changed for 14 days or more, and
  when you hide it. Their tasks do not count in the tab's number. Under an
  unfolded project, **Hide project** puts it in the group; inside the group
  the button says **Show project** and brings it back. An old project you
  bring back stays on the main list.
- **Hide this task** only hides it on this tab. WinCraft remembers it (the
  settings below); hiding writes nothing into `docs/my-tasks.md`. The task is
  remembered by its project, number and title, so when its title changes
  it shows again by itself. The project's line then reads **3 ready · 1
  waiting · 1 hidden**; **Show hidden tasks** under the project lists them,
  each with **Show this task**.
- Which projects: the folders of your Claude chats (a worktree counts as
  its repository), plus the folders of **Task folders** in Settings, each
  looked through two folders deep. Of the main folder's and its worktrees'
  copies of the list, the one with the highest "Next number:" is read
  (a fresh worktree has a new file time but old content); on a tie, the
  newest file.
- Ready or waiting: a task waits when its State starts with "Wait:" (or
  "Waiting"), or when it has a "Wait:" line that is not "none". Everything
  else is ready, "Waits for your answer" and "Partly ready" too.
- Keys: `↑` `↓` move over projects, tasks, the group's title and the
  buttons; `→` unfolds or opens, `←` folds or goes up; `Enter` or
  `Space` does what a click does, on every button too.
- It reads on a short background thread, only while the window shows,
  at most every 30 s, and parses a file again only when it changed.
  Nothing reads while WinCraft Chats is hidden.
- Settings (text boxes; the tab is the main way to change them):
  **Hidden projects**, **Old projects shown** (old projects you brought
  back) and **Hidden tasks** (`folder#number#code`). Entries are split by
  `|`, because Windows does not allow that sign in a folder name.
- Sort: the **Sort:** button at the top picks the order of the projects:
  **Latest chat** (default: the project whose chat was active last comes
  first), **Most ready tasks**, **Recently changed list**, **Oldest task
  first** (by the Added date) or **Name A-Z**. Each item in the menu says
  what it does. The old and hidden group stays at the bottom. The choice
  is the setting **Sort tasks by**. The same menu has the order of the
  tasks inside a project: **As in the file** (default), **Oldest first** or
  **Newest first** (by the Added date, then the number; ready tasks stay on
  top). The button at the top of the Tasks page (`S`) changes it too; the
  setting is **Order of the tasks**.
- Agents: `wincraft tasks list [--project <name>] [--sort <latest-chat|ready|changed|oldest|name>] [--order <file|oldest|newest>]` gives the same as JSON,
  with `old`, `hidden` and `hidden_tasks` per project and `hidden` per
  task; it still lists everything. `wincraft tasks hide <project>
  [<number>] [--dry-run]` and `wincraft tasks show <project> [<number>]
  [--dry-run]` hide and show a project or a task through the running
  WinCraft (`setting set`), so its notice with Undo appears.
- `wincraft tasks steps <project> <number>` gives one task step by step:
  what is done, the step you are on and the report. `wincraft tasks tick
  <project> <number> <step> [--open|--wrong "<note>"] [--dry-run]` ticks a
  step, as your click does: it changes that one box in the task file and
  WinCraft Chats' memory (`plugins\fleet.tasks.json`). WinCraft need not run for
  either.
- `wincraft tasks apps <project> <number> <step>` lists the files a step
  names and the apps under **Open with** for each. `wincraft tasks open
  <project> <number> <step> --with "<app>" [--file <name>] [--dry-run]` opens
  one with an app of that list, and with no other program.

## Stats

The **Stats** tab (the last tab; `Alt+PgUp` on **Chats** reaches it) shows how many
tokens your Claude Code chats used. **Today** and **7 days** pick the time
(`Left` and `Right` do the same). Under them:

- **Top chats**: the 10 chats that used most, as bars, with each chat's
  tokens and share at the right ("41.2M tokens · 31%"). Each bar is cut
  into its models, in the colours of **Models** (Opus in the accent colour,
  Sonnet green, Haiku amber, other models the next free colour), and one
  line under the list names them. So you see why a chat is big: many
  tokens, or an expensive model. A chat's subagents count for it. Rest the mouse on a bar for the raw counts (input, output,
  cache read, cache write), the subagents' share, the cache read share and
  the chat's context now (its last reply's input and cache). A click opens
  the chat, as on the **Chats** tab.
- **Groups**: the same, summed by your WinCraft Chats groups. A fork counts for
  its chat's group.
- **Days** (7 days only): one column per day.
- **Models**: one bar cut by model, with each model's share.
- **Busiest hours**: 24 columns, one per hour of the day.

Bars weigh each token by its model's public API price, each kind at its own
rate, so an Opus token weighs more than a Haiku token. The tab shows shares,
never money. A model WinCraft does not know is counted at the Sonnet price
and says "Other model" in its tooltip. The rates are in
`crates/deck-engine/src/claude/usage/prices.rs`, with their source and date.

The **Token mark** setting (under **View**) shows each chat's share on its
row, where the chat that used most fills the row:

- **Line** (the default): a thin line at the bottom of the row.
- **Fill**: the row's background fills in grey from the left.
- **Signal bars**: four small bars at the row's left edge, before the
  status mark; 1 is lit under 6%, 2 under 12%, 3 under 25%, 4 from 25%.
- **Off**: no mark.

**Token mark counts** picks the tokens: **The last 7 days** (the default)
or **Today**. With Today, a chat that used no tokens today shows no mark.
Resting the mouse on a chat says which: "12% of the last 7 days" or "12% of
today". The hotkey commands **WinCraft Chats: Token mark on or off**
(`Win+Alt+Shift+T`) and **WinCraft Chats: Token mark, today or 7 days** (no keys
until you set some) turn the mark off and on again in the style it had, and
switch between today and the last 7 days; the palette has both too. The gear's **View** submenu has the same choices.
Mini mode shows no mark.

How it counts: WinCraft reads the chats' files on this PC
(`%USERPROFILE%\.claude\projects\<folder>\<chat>.jsonl` and their
subagents' files) on a low-priority thread of its own. It reads only what
was added since the last pass, and only files changed in the last 8 days.
The first pass reads every such file (on the creator's PC: 1,654 files,
5.9 GB, about 9 s); the tab says "Counting… N of M files" meanwhile. Later
passes take under a second. What it read is kept in
`%LOCALAPPDATA%\WinCraft\plugins\fleet.usage.json`, so a restart
does not read everything again. It reads once a minute, and only while
WinCraft Chats' window shows and the **Stats** tab is open or **Token mark** is
on. It never changes a chat's files.

Limits: chats on the homelab servers are not counted, because their files
are not on this PC. A chat WinCraft Chats does not list shows by its project
folder, with "(not listed)". Times are this PC's local time.

## Text size

`Ctrl` and the mouse wheel make the part under the mouse larger or smaller:
the list at the left, or the page at the right. Each keeps its own size, from
100% to 200%. The list starts at 100% and the page at 115%. Icons, buttons,
rows and menus grow with the text, and the tabs too. The new size
shows for a second. Mini mode has the list's size, and its window grows with
it.

`Ctrl+Plus`, `Ctrl+Minus` and `Ctrl+0` do the same from the keyboard. The
sizes are kept as **Text size of the list** and **Text size of the page at the
right** in the settings (`fleet.list_text_size` and `fleet.page_text_size`),
so an agent can set them with `setting set`.

For contributors: a part is drawn in its own points on its own layer
(`scale/`), and that layer is made larger on the way to the screen. The code
that draws a part knows nothing of the size. Three things to keep in mind:
use `.tip(` in place of `.on_hover_text(`, `scale::menu` in place of a plain
popup, and `scale::from_window` for a mouse place taken from `ui.input`.

## The picked chat at the right

A window at least 800 px wide has two parts: the list at the left and the
picked chat at the right. A click on a chat opens it and shows it at the
right; `Ctrl`+click and the arrow keys only show it. `Ctrl+Enter` opens the
picked chat. This is the same on every tab, at every width and in mini mode. If you
prefer two clicks, set **Open a chat with** to **Double-click**: then one
click only shows the chat, everywhere. `Ctrl+E` or the header button hides
the right part, and the line between them can be dragged.

`Ctrl+→` gives the keyboard to the right part, and `Ctrl+←` gives it back to the
list. When the right part is hidden, `Ctrl+→` shows it first. `F6` goes to the
other part, and `Esc` comes back to the list. While you type, `Ctrl+→` and
`Ctrl+←` go one word on, as in every text field.

Its pages are **Stats** (`Ctrl+1`), **Tasks** (`Ctrl+2`), for a chat with
sub-sessions or with other chats in its project folder **Sessions**
(`Ctrl+3`; see "Sub-sessions"), and for a project
that has a `docs/roadmap.md` **Roadmap** (`Ctrl+4`). The keys work
from anywhere in the window, and so do `Ctrl+PgDn` (the next page) and
`Ctrl+PgUp` (the one before). With the keyboard in the page `←` and `→` change
them too. The page
you pick stays while you pick other chats.

The page **Stats** shows the chat's git branch after a branch symbol (a click copies it), its model and a link to the project's
Notion desk, its question or last words, the steps the
session keeps for itself, your open tasks in its project, the context, the
tokens with their cost, and when the session worked and when it waited for
you.

- **Your tasks** show how long each one takes you, and the total. The time is
  the one in the brackets of the task's heading in `docs/my-tasks.md`, for
  example "(about 5 minutes)". A task without one shows a dash and is not in
  the total.

- **Notion: Open the desk**, at the top after the branch and the model, opens
  the project's Notion desk (its task board) in the browser; resting the mouse
  on it shows the whole address. With less room it says only **Notion**. From
  the keyboard: `Ctrl+→`, `↑`, `Enter`. It is there when the project's `.claude/notion-desk.json` has
  the address as `board`. A chat in a worktree uses the worktree's own file,
  else the one of the main folder. Only an `https` address of notion.so or
  notion.com is taken, and WinCraft never contacts Notion itself.
- **Cost** is an estimate at the public API prices, also when you pay a
  plan. Tokens of a model with no known price are counted, but not priced.
- **Worked** is the time of the agent's turns. A background task that the
  agent goes on after counts too, up to an hour. **Waited** is the time from
  the end of a turn, or from a question, to your next message, up to an hour;
  after that the chat is idle.
- An approval that waits for you counts as work, because a chat's file does
  not hold it.
- The sums of a fork include the part it took over from its parent.

Only the picked chat's file is read, by a thread of its own and only while
the window shows. The first read of a long chat takes a few seconds. After
that only what was added is read. The sums are kept in
`plugins\fleet.sessions.json`, next to `fleet.usage.json`.

### The Tasks page

The page **Tasks** walks you through the tasks of the picked chat's project,
so you never lose the step you are on.

- The list says when `docs/my-tasks.md` changed and when an agent checked it.
  The update icon (`F5`) reads the lists at once. **Check with the agent**
  copies `/my-tasks` and opens the project's chat, where you paste it.
- **Continue** goes back to the task and the step you left, also after a
  restart.
- In a task the step you are on has a frame. `Enter` or `Space` ticks it and
  goes on, `W` says it looks wrong and takes a note, `C` copies the command
  or the text to type. On a ticked step `Enter` or `Space` takes the tick
  back, as a click on its box does.
- The speech bubble at a task or a step (`R`) copies a line that names it and
  opens the project's chat. Paste it there with `Ctrl+V` and write your
  remark after it. Nothing is sent, and the task does not change.
- Drag over text to mark it, also over several steps, and press `Ctrl+C` (or
  right-click it and press **Copy**). A double-click marks a word, a
  triple-click the paragraph, and `Esc` takes the mark away. A click still
  picks a step, ticks a box or opens a link. The titles in the list and the
  page **Stats** can be marked too.
- A file or a folder of the project that a step names, as a link or as code
  (`clips/first.mp4`), opens with a click, with **Open** in its box, or with
  `O`. A film, a sound and a PDF open in their own app, a folder in File
  Explorer, the rest in VS Code. A path that starts at a drive or a server
  is not the project's and stays text. A right-click on a step that names one
  file opens that file's menu; with more files, right-click the name. In a
  step that is done the names are underlined.
- In a step that is not ticked, a file that is named but not there is grey
  with "(file not found)" after it. Only names that are surely files say so
  (a folder and a known ending). `wincraft tasks apps` lists them as
  `missing`.
- A right-click on such a file (its name in any step, its box or **Open**)
  shows a menu; the Menu key and `Shift+F10` show it too. **Open the
  containing folder** shows the file in File Explorer. Under **Open with** are the apps
  that Windows offers for this kind of file, and first the ones you picked
  there before. So a film opens in your player with a click, and in your film
  editor from the menu. **Add an app to this list…** takes a program that
  Windows does not offer: it opens the file and stands first from then on.
  **Choose another app…** is Windows' own window; WinCraft Chats cannot see
  what you pick there. The app that Windows opens such files with never
  changes. A folder, a program and a script have no **Open with**. The picked
  apps are kept in `%LOCALAPPDATA%\WinCraft\plugins\fleet.open_with.json`.
- A tick changes the letter in that step's box in the file, and nothing
  else. When the list has no boxes, or an agent changed the step meanwhile,
  WinCraft Chats keeps the tick in its own memory only and says so.
- After the last step WinCraft Chats shows the report, for example "2 done", or the
  steps that look wrong with your notes. **Copy the report and open the
  chat** puts it on the clipboard. WinCraft Chats sends nothing by itself.
- A decision shows its options. A click picks one, and one more click on it
  clears it. A task without steps has **Mark as done**.
- `N` and `P` go to the next task and the one before, `Esc` goes one step
  back.

### The Roadmap page

The page **Roadmap** shows where the picked chat's project stands. WinCraft
Chats draws it from the project's own files and never writes to them:

- `docs/roadmap.md`: the stages, as cards in a row for each track, with
  "You are here" on the one of now. A click on a card shows its points under
  the map. A stage is a heading such as `## Stage 4: Orders`, with a
  `Status:` line (done, current, planned, draft or dropped) and a list under
  `Done when:`. The version is the last one in `docs/roadmap-history.md`.
  The stage of now also stands in a strip at the top, with a piece of a bar
  for each point. With several current stages, a click on a name after "Also
  now:" puts that one into the strip. When no stage has the status current,
  the line `Current stage:` at the top of the file says which one it is.
- `docs/goal-plans/`, and the list `## Goal plans` in the roadmap: the active
  goal plan, as a ring with the part of its tasks that is done. With no
  active plan the page says **No goal now** and what became of the last one:
  it waits, it is paused, or it was finished.
- `docs/agents-tasks-queue.md` and `docs/agents-tasks-log/`: what the agents
  can take, what they hold, and what they finished in the last seven days.
  A click opens the file at the task.
- `docs/my-tasks.md`: your own tasks. A click opens one on the page
  **Tasks**.

**Plan a goal**, under **No goal now**, copies the command
`/roadmap-plan-next-goal` and opens the picked chat, with the cursor in its
text box. Paste it there with `Ctrl+V`; WinCraft Chats sends nothing itself. The
command is the author's own skill for Claude Code, so your agent has to know
one with that name. While a project has no active goal, a small flag stands
after the name **Roadmap** in the row of pages.

**Open the board** opens the roadmap's whiteboard in your browser, when the
roadmap has a `Board:` line with a link to claude.ai. No other link is
opened.

The files are looked at every three seconds, and only while the page shows.
For the flag, the roadmap and the goal plans of the picked chat's project are
looked at every 30 seconds while another page shows.
A file that is not there leaves its part out. A part that cannot be read
says so and has a button to open its file; the page never guesses a number.
When the repository has worktrees, the copy with the latest `Updated:` date
is shown.

## The open chats as tabs

Over the right part is a row of tabs, one for each open chat, as in VS Code.
A chat you pick in the list shows in the **preview**, the last tab, with its
name in italics, and the next chat you pick takes its place. To keep it,
double-click its tab, drag it, or press `T` in the list. Only you keep a tab: a
ticked step, a note or another page does not, so tabs do not pile up. A middle
click on a chat in the list opens it in a tab that stays and leaves the Claude app
alone.

A tab you did not look at for a day closes by itself. The setting **Close
unused tabs after** makes it 4 hours, a week or never. The tab that shows, a
pinned tab and one with a note you began stay open. The first time, a line under
the tabs says what closed and where to find it.

- `Ctrl+Tab` goes to the tab you used before; `Ctrl+Shift+Tab` goes the other
  way round. Keep `Ctrl` down and a list shows; each `Tab` goes one on, `Esc`
  leaves it.
- `Ctrl+W`, a middle click or the cross closes a tab, and the one used before
  it shows. `Ctrl+Shift+T` opens the last closed one again, up to 20, also after
  a restart.
- `Ctrl+Shift+P` pins the picked tab. A pinned tab stands first, has no cross and
  never closes by itself, and the menu's "Close all" leaves it.
- `Ctrl+Shift+A`, or the button at the end of the row, lists the open tabs with
  when you used each, and under them those closed lately. Enter or a click opens
  one.
- Drag a tab to move it, or press `Ctrl+Shift+PgUp` or `Ctrl+Shift+PgDn`.
- A right-click has all of it.
- A click on a tab only shows its page. `Ctrl+Enter` opens the chat.

Each tab keeps its page, its task and step and how far it was scrolled. A chat
with no tab opens where you left it too, if you did something on its page. A
note you began about a step is saved in a file of its own, and only you take it
away: save it with Enter or cancel it with Esc.
At most 20 are open: one more closes the one you did not use for longest, never
a pinned one. The
tabs that stay are saved in a small file of their own and are back after a restart; the preview is not. When a chat is
archived or deleted, its tab closes. A tab that does not show costs nothing:
nothing is read for it. A project of the Claude app and a chat on a server
show in the preview only. Mini mode and a window without the right part have
no tabs.

Agents: `wincraft tabs list`, and `wincraft tabs open`, `close`, `pin` and
`unpin <chat>`, these with `--dry-run`. A tab that an agent opens is not
picked, and the window does not come to the front.

## What agents can read

An agent reads what the window shows, as JSON: `wincraft chats list` and
`chats show <chat>`, `inbox list`, `waits list`, `usage show`, `servers
list`, `news list` and `roadmap show <project>`. In the Fleet app the same commands start with
`fleet`. They change nothing: no reply counts as seen, and an agent cannot
answer a question or an approval.

All but the last give what the window read last, also while it is hidden in
the tray, and say how old that is. They give no more than the window shows a
person; the command lines of a server's processes are left out.

## The quick jump

`Ctrl+P` opens a box with all your sessions, as VS Code does for files. It
works on every tab and in both parts of the window. Type a part of the name,
the note, the project or the group; the letters of a word may have others
between them, as behind `cc` in the palette.

- `Enter` or a click shows the session at the right, in its tab or in the
  preview. The list marks its row, if it has one.
- `Ctrl+Enter` opens the chat instead, as it does in the list.
- A middle click opens the session in a tab that stays.
- `↑` `↓`, `PgUp` `PgDn`, `Home` and `End` move. `Esc`, `Ctrl+P` again or a
  click beside the box closes it, and the keyboard goes back to where it was.

With nothing typed the sessions you used last come first. The mark stands on
the one before the one you look at, so `Ctrl+P` and `Enter` go back to it, and
the same again returns.

The box finds every session WinCraft Chats knows: also those in folded groups
and sub-sessions that are not in the list. After them come the
hidden ones, the archived ones that are still known, and those on your
servers, each with a small grey word. Showing a session changes nothing in the
list: it stays hidden, folded or left out. A session on a server or an archived
one has no page here, so `Enter` opens it, and the line at the bottom of the box
says so.

For the mouse the quick settings (the gear) have the row **Find a session
(Ctrl+P)**. The box does not open while you rename, write a note or an answer,
or drag, and not in mini mode.

## Switch between sessions

Like `Alt+Tab`, but for your sessions, and from any program. Give the command
**Switch between sessions** a key in Settings → Hotkeys. It has none at first.
Good keys are `Alt` and the key above `Tab` (`` Alt+` ``): that key works with
the English and the Ukrainian keyboard layout.

- Hold `Alt`, tap the key and let go: the session you were in before opens,
  ready to type. Two taps open the one before that.
- Keep `Alt` down for longer than about 0.15 seconds, and the list shows in
  the middle of the monitor you work on, or of the main monitor when the
  setting for it is on. Each tap moves the mark down.
- `Shift` with the key, or `↑`, goes back up. `↓`, `PgUp` `PgDn`, `Home` and
  `End` move too. The mouse marks a row, its wheel scrolls, a click opens.
- `Esc` before you let go: nothing happens, and the list goes. The same when
  the PC is locked while you hold the key.

The list has the sessions of this PC that you were in, the last one first. It
shows 12 of them, and more scroll. Sub-sessions are there when you were in
them. One that is hidden from the list is there too. Hidden chats, archived ones
and those on a server are not. A session in a terminal opens its terminal. While a
session is in front, the mark starts on the second row, else on the first.

The key you hold is the one of your hotkey, so other keys work as well. With a
key alone, such as `F9`, each press goes to the session before, with no list.
The other keys belong to WinCraft Chats only while you hold the key. If
another program has one of them, that one does not work in the list. With
`Win` as the held key that is so for `↑` `↓` and some more, because Windows
has them; the taps and the mouse work. With `Ctrl`, `Esc` closes the list and
Windows opens Start, because `Ctrl+Esc` is a Windows key.

How WinCraft Chats knows the order:

- The Claude app writes down which session it had in front, 1 to about 30
  seconds late. WinCraft Chats adds what it sees itself: which window came to
  the front, and which session it had the app show.
- So the order is exact for sessions in a window of their own, in a terminal,
  and for those you opened with WinCraft Chats. A session you pick inside the
  main window of the Claude app counts once the app wrote it down.
- Of several sessions in the tabs of one terminal window, WinCraft Chats takes
  the one you were in last, else the one that was active last.
- The notes are session ids and times, no names and no text, in a file beside
  the list's own on this PC. WinCraft Chats keeps them only while the command
  has a key.

There is no keyboard hook. The list never takes the keyboard from the program
you are in, and `Alt` alone does not open that program's menu bar after it.

Not tested yet: a window that runs as administrator in front, and a game in
full screen. Windows tells WinCraft Chats of the key also over an
administrator's window, but it may hide from it that `Alt` is still down; then
one tap goes to the session before, with no list. A game that takes the whole
screen can cover the list, and some games switch such keys off.

## All keys

`F1` opens a box with every key of the window, in groups. Open are the keys of
the page or the part you are in, those of the open chats as tabs and those
that work everywhere. Every other page or part is one line with its number of
keys, such as "The page Roadmap · 7 keys". At the end are the hotkeys that
work from any app, with the keys you gave them; in a low window they are one
line too. Each time the box opens, the lines are folded again.

- `↑` `↓` go over the folded lines and mark one. `→` unfolds it, `←` folds it,
  and `Enter` or a click does either.
- `PgUp` `PgDn`, `Home` and `End` scroll.
- Type to leave only the keys that have your words, in all groups. Nothing is
  folded then; with the field empty the folds are back.
- `Esc`, `F1` again or a click beside the box closes it, and the keyboard goes
  back to where it was.

It works while you type in a field too, and what you wrote there stays. The
quick settings (the gear) have the row **All keys (F1)** for the mouse. Mini
mode has no such box.

## Updating the Fleet app

The Fleet app looks for a new version every hour, and when you turn to its
window 15 minutes or more after the last look. It never installs one by
itself. When it found one, each of these installs it at once:

- a click on the notice "Fleet 0.6.0 is available. Click here to update."
  While WinCraft runs too, WinCraft shows it, one notice for both apps;
- **Update to 0.6.0** in the header, `Ctrl+U`, or the first row of the quick
  settings (`Ctrl+,`);
- **Update Fleet** or **Update all** in WinCraft's palette, also while Fleet
  does not run. **Update all** updates WinCraft after it.

Windows hides the notice while **Do not disturb** is on. The button and the
palette row show the new version anyway.

A small panel shows each step. Fleet then opens its window again at the same
place, with the same chat picked, when it was open before. It does not take
the keyboard. When the new version does not start properly, the old one comes
back and says so.

### An old copy

A Fleet that is older than the newest one you used on this PC has a red strip
under its header: "This is an old Fleet: 0.24.2. You used 0.25.0 before." It
stays as long as the old copy runs. **Install the newest** downloads the newest
version, checks it, closes the old copy and starts the new one. When the
installed copy is newer already, the button is **Open the installed one**. In
mini mode the strip is a red **Old**.

An old version writes back only the settings it knows. So before it writes
anything, it copies `config.json` and the files in `plugins` as the newer one
left them to the folder `before-old-version` in `%LOCALAPPDATA%\Fleet`. Older
Fleets than the one that brought this strip have neither the strip nor the
copy; WinCraft tells you about those.

## What WinCraft Chats never does

- It never archives, closes or sends a message to a chat. A click only
  brings the chat's own window to the front. The one exception is your
  own answer on the card or in the **Inbox** (see "Answer from the
  card"), sent only by your click or key. Three actions you pick
  change something: **Rename the chat…** renames it in the Claude app too
  (see "Privacy" below), **Show in the Claude app** makes the app's main
  window show that chat, **Fork in a terminal** starts a new chat, and
  **Give a Quick access number** changes QuickJump's pins.
  **Connect to Claude Code** adds WinCraft's hook to your Claude Code
  `settings.json`, and **Connect to Codex** adds it to Codex's
  `config.toml`.
- It never moves or closes another window, and never moves the mouse
  pointer. `Esc` only gives the keyboard back to the window that had
  it before the hotkey.
- It makes no sound. The list, the tray tooltip and the fade are its only
  signals.
- Nothing runs while its window is closed. While it lives in the tray its
  window is hidden, not closed, so it keeps reading (see above).

## With the Fleet app on the same PC

Fleet is also an app of its own, `fleet.exe`. The quick settings (`Ctrl+,`) of
WinCraft Chats have a row for it above **All settings…**, and the palette has
the same command. An agent cannot run it, because it can install a program:

- **Open the Fleet app** starts it with its window open.
- **Install the Fleet app** is there while it is not installed. A click
  downloads the newest release from Fleet's page on GitHub, checks it against
  the release's SHA-256 checksum, and runs its own installer; Fleet then opens
  by itself. Nothing is downloaded before the click. When a step fails, a
  notice says so and where to get Fleet by hand.

When both are there:

- **Fleet runs the list.** With **Show the chat list in WinCraft** off, that is
  all: WinCraft holds only `Win+Alt+X` while Fleet does not run, to start it.
  With the switch on, this plugin steps back while Fleet runs: its window,
  its tray icon and its cards go, its hotkeys are free, and its settings page
  says "Fleet runs the chat list now. Quit Fleet to use it here." A balloon
  says the same, at most once a day. The plugin's switch stays as it is. When
  Fleet ends, also by a crash, the plugin comes back within about two seconds.
  Its window stays closed until you open it.
- **WinCraft says when Fleet was taken away.** Windows Security can remove a
  new unsigned app. When Fleet's program file is gone from its folder and you
  did not uninstall it, WinCraft shows "Fleet was removed from this PC" with
  the button **Install**, 10 to 20 seconds after Fleet closed. The notice
  stays until you click it.
- **WinCraft says when an old Fleet runs**, such as one from your Downloads
  folder: "You are using an old Fleet: 0.5.0". This works for any version of
  Fleet, because WinCraft reads the version in the file that runs. It closes
  nothing by itself.
- **One connection serves both.** The hook in your Claude Code settings
  belongs to the app that connected first, and the other one adds none. The
  row says whose it is: "Connected to Claude Code by Fleet." **Disconnect from
  Claude Code** stops it for both. When that app was deleted, the row of the
  other says that the connection is broken, and **Connect to Claude Code**
  repairs it.
- **When the connected program is gone, you are told.** Within about two minutes
  a notice says "Claude's questions do not reach" the list, and its button
  **Repair** connects the app that shows it. Nothing changes before your click.
- **The Fleet app can take the connection over from WinCraft**: Settings →
  **Chats** → **Move to Fleet**, there while WinCraft's connection works.
- **A question is held once**: by Fleet while it runs, else by WinCraft with the
  switch on. With it off, the question goes to its chat. When
  Fleet crashes while it holds one, WinCraft's card shows it. When Fleet quits,
  the question goes to the chat.
- WindowDeck's cards work as before.
- **Quick access numbers work in Fleet too**, while WinCraft runs beside it
  with QuickJump on: the boxes, the menu items, the digit keys, the setting
  and the numbers of the favorites. WinCraft sends Fleet what each place
  holds, and Fleet sends WinCraft what you ask (`core::quick_pins::link`:
  window messages between the two, no network and no timer). It comes when
  WinCraft or QuickJump starts and goes when one of them stops. The notice
  with Undo is WinCraft's. A start of WinCraft or of Fleet moves no pin, also
  when their favorites differ. An older version of either does not know the
  messages; then Fleet shows no numbers. `fleet pins list`, `put` and
  `remove` ask WinCraft, and are there only while it runs.
- **Copy from WinCraft.** At its first start the Fleet app asks in its window
  "Take your list over from WinCraft?". **Copy from WinCraft** takes the
  groups, favorites, icons, notes, hidden chats, the settings of this page, the
  hotkeys and the theme, and a balloon says how many of each. **Start empty**
  takes nothing. The page stays until you choose. Later the same button is on
  Fleet's **Chats** settings page; what Fleet had goes to
  `%LOCALAPPDATA%\Fleet\before-copy`. WinCraft's files are only read, twice,
  and only a whole copy is used: when something fails, Fleet stays as it was.
  Agents press it with `fleet setting press fleet.copy_from_wincraft`,
  and `fleet cmd run fleet.start-empty` is **Start empty**.

## Homelab servers

List your servers' ssh names in **Servers (ssh names)** (under
**Homelab**), for example `rdehome1, rdehome2`. Empty, the default, turns
this off: nothing is read, and no server line and no **Servers** tab show.

- On the **Chats** tab the servers share one line under the PC chats, or two
  when there is no room: a green dot when the server answers, its name
  without a leading `rde`, and how many jobs your PC chats run there
  ("home1 · 9 jobs   home2 · 3"). A server that does not answer is grey and
  says "offline". Rest the mouse on a server for the counts of its chats that
  wait for you and that work ("1 waits for you · 2 working"), the details,
  its health ("Up 12 days · Restart needed", "Disk 120 GB free of 512 GB",
  "Busiest: dockerd 85%") and the PC chats that wait on it. Click the line
  (or press `Enter` on it) to open the **Servers** tab at that server's
  card. The server's chats that wait for you (approval or a question)
  stay as rows under the line, so nothing that needs you is hidden.
- The **Servers** tab has one folding card per server, in the setting's
  order. The header shows CPU, RAM, free disk, uptime and **Restart
  needed**, or "Offline · last seen ..." with the card's last data drawn
  see-through. Under it, each section only when it has something:
  **Chats** (all the server's chats), **Claude processes** (each running
  `claude` with its chat, folder, CPU, RAM and run time; one with no chat
  is marked **No chat (orphan)**), **Busiest** (the top five processes by
  CPU) and **Services** (failed systemd services, your own services, and
  every Docker container, each running, stopped, failed or restarting).
  The tab shows a red count of problems: offline servers, failed or
  restarting services and containers, and orphan `claude` processes; its
  tooltip lists them. It only reads: a process can be copied (**Copy the
  command line**, **Copy the PID**), nothing can be stopped from here.
- A server's chats are the Remote Control chats (`claude-rc@<folder>`
  units) and every other chat whose transcript changed in the last 24
  hours. Click one to open Windows Terminal with ssh in its folder;
  right-click for **Open a terminal there**, pin, hide, **Copy the name**
  and **Copy the folder path**.
- A PC chat whose running command is a foreground `ssh` to one of your
  servers (by any name on its `Host` line in `~\.ssh\config`) shows
  **Waits on a server**: "Waits on home2 · docker compose up", and the
  command in the hover panel. A background ssh job stays **Background**.
- Work started by PC chats: jobs a PC chat started on a server (a user
  unit, `nohup`, `setsid`, `tmux`, `systemd-run`) and a chat's running
  background ssh command. A job belongs to the chat whose ssh call of the
  last 7 days named its unit (`systemctl --user start <unit>`,
  `systemd-run --user --unit=<name>`) or what it runs (`nohup python -m
  tools.archive write` gives "tools.archive write") before it started.
  With no such call, the job's folder under `~/projects/<repo>` names the
  PC chats of that repo ("verdict-ai chats"). A unit a timer or the boot
  starts, with no such call, is left out: nobody started it from a chat.
  An idle PC chat with a job of its own shows **Server job**: "Runs on
  home2: tools.archive write · 1 h 48 m", and each job (CPU, RAM, the
  command) in the hover panel. The server's hover panel says "1 job from 1 PC chat
  · CPU 2%", and the server's card on the **Servers** tab gets a first
  section **Work from the PC**: the running jobs, then the ones that
  ended in the last 24 h, greyed ("ran 2 h 10 m · ended well", "failed
  (exit 1)"). Click a job to go to its chat. Ended jobs are kept in
  `fleet.server_jobs.json` next to the list's file (at most 200).
- Server statuses come from the end of each transcript: **Asks you** for an
  open question, **Working** for an open tool call or a write in the last
  minute, **Idle** after that, **Stopped** when neither a Remote Control
  unit nor a `claude` process runs in its folder. **Needs approval** cannot
  be seen on a server (on the PC a hook says it, and nothing is installed
  on the servers), so such a chat shows **Working**. A chat whose Remote
  Control service failed or keeps restarting shows **Failed** (red) with
  "Remote Control stopped". A Remote Control service that has not started
  a chat yet (it writes nothing until you do) still shows as a row:
  **Idle**, "Remote Control is ready", in `~/projects/<name>`.
  A chat whose Remote Control service runs is never folded into the cold
  line: once it would be cold it shows "Remote Control is ready",
  with the time of its last activity.

When two chats work on the same repo at the same time (told by the last
part of the folder, a git worktree counting as its repo), on this PC or a
server in any mix, both rows start with "Also busy on home2" (or "Also busy
on this PC"), and the hover panel says "Two chats work on this repo at the
same time. Their changes can conflict." Only chats that work or wait on a
server count; idle ones do not. It shows on the line of text.

How it reads: while the WinCraft Chats window is open, and only then, one
`ssh <name> sh -s` call per server every 30 s (the first at once), with
Windows' own ssh, `BatchMode=yes` (never a password prompt), a 6 s connect
time, and a stop after 20 s. The script it sends only reads: the clock, CPU,
memory and uptime from `/proc`, whether a restart is needed, the free disk
of `/`, the five busiest processes, the running Remote Control units, the
`claude` processes (folder, CPU, memory, run time, command line), the failed
systemd units, your own units, the units that run as you, `docker ps -a`
(skipped when Docker is missing or not allowed), your processes in user
units and login sessions whose folder is under your home folder (at most 40
lines: unit, PID, run time, CPU, memory, folder, command line), systemd's
result of the units your PC chats started, and the last 64 KB of each
recent transcript
under `~/.claude/projects` (a transcript that did not change is not sent
again). Nothing is installed, written or changed on a server.

Limits: mini mode shows only the PC chats. A pinned or hidden server chat
is forgotten after 30 days, like a PC chat that is gone.

## Privacy

**Fork in a terminal.** The right-click menu of a chat (on this PC or on a
server) can start a fork of it in a new terminal:
`claude --resume <session id> --fork-session`. The fork is a new chat with
the whole history; the chat it came from is not changed. On this PC it uses
Windows Terminal in the chat's folder (a console window when Windows
Terminal is missing). On a server it uses ssh and adds `--remote-control`,
so the fork also shows in the Claude app. A Remote Control service with no
chat yet has nothing to fork.

**Rename in the Claude app.** **Rename the chat…** (`F2`) asks for the new
name in WinCraft's rename box, then changes it in the Claude app, so the app
and WinCraft Chats share one name. The app has no link or command for a rename,
so this is the one place where WinCraft Chats presses the app's controls, and it
checks before every step (`core/claude_app/guards.rs`):

1. A chat with a window of its own is renamed through the rename button of
   that window's header. Any other chat is first shown in the main window
   with its link, as **Open the chat** does; no link, no rename.
2. Its button in the app's list must be the only one with its exact name,
   or the selected one of several, and must take the keyboard focus while
   the Claude window is in front. Otherwise nothing is pressed.
3. The menu opens (its **More options** button, else `Shift+F10`), and it
   must have an item named exactly Rename. Otherwise `Esc` closes it.
4. The name is put in only when the edit box with the focus holds the
   chat's name now, so it never goes into the message box. Otherwise `Esc`.

Every stop shows one notice ("WinCraft Chats could not rename … in the Claude
app. Rename it there.") and the log names the check that stopped it. The
name inside WinCraft is set either way. WinCraft Chats never writes the app's
own files, because the app does not notice that. There is no archive: the
app offers no direct command for it, and pressing through its screens was
judged too fragile. A WindowNamer name on the chat's window is cleared
after a rename. A test copy only reads.

**Opening a chat with no window of its own.** Such a chat lives only in the
Claude app's main window. WinCraft Chats opens the app's own link for it,
`claude://code/continue?session=<id>`, with the `local_` id of the chat's
session file; the app finds the chat, shows it in the main window and leaves
the Chat view for the Code view. WinCraft Chats then brings that window
forward. It presses no button in the app to open a chat: pressing through
the app's screens broke whenever the app changed (it once opened the
account menu, the "+" menu and the model menu instead of the chat). The row
reads "Opening in the Claude app…" until the window is in front, and a
repeat click within two seconds is ignored. A chat the app has no link for
(one that runs only in a terminal) is not opened: a notice says to open it
where it runs. `claude://resume` is not used, because it imports a CLI
session and can make a second copy of it. A test copy only reads and opens
no link.

**Forks in a terminal show as rows.** WinCraft names the new chat itself
(`--session-id`) and opens the terminal as a new window with a fixed title.
While a window with that title is open, the fork is listed under its chat
with a small terminal icon, and its status is read from its own transcript
(a server fork has no local transcript and says where it runs). Click the
row to bring the terminal forward. The starts are kept in
`fleet.forks.json` next to the list file: at most 20, and a fork whose
window is gone is forgotten. A console window (used when Windows Terminal
is missing) cannot be found again, so it gets no row. Once the hook told of
the fork's session, the row is a full one, as below.

**Sessions in a terminal.** A Claude Code session you start yourself in a
terminal is a row too, while WinCraft Chats is connected to Claude Code. The Claude
app keeps no file for it, so WinCraft's hook writes one:
`%LOCALAPPDATA%\WinCraft\claude-hook\terminals\<session id>.json`, with the
session's id, folder, transcript path and model, its Claude Code process
(number and start time), its console window, and the times of the first and
the last event, your last message and the last turn's end. No text of the
chat is in it.

- The hook tells such a session by the variable `CLAUDE_CODE_ENTRYPOINT`,
  which Claude Code sets to `cli` for a session you use in a terminal.
  `claude -p`, the Agent SDK, the desktop app and the VS Code extension have
  other values, and a background session has `CLAUDE_CODE_SESSION_KIND` set
  to `bg`; none of them is written down.
- Any event of the hook registers the session, so a hook you connected
  before works as it is. A new connection also gets `SessionStart` and
  `SessionEnd`: then a session shows before your first message and leaves at
  once. For an older one, disconnect and connect again. Without them it
  leaves when its process ends. WinCraft Chats looks every few seconds, and then
  deletes the file.
- A session that the Claude app lists too shows once, as the app's chat.
- `Enter` or a click asks a short `wincraft.exe --console-window=<number>`
  process for the terminal's window, because a process can hold one console
  at a time. In Windows Terminal it also finds the tab: it sets the tab's
  title to a marker for a moment, switches to the tab with that name and
  puts the title back, within one second. When that fails (a tab with a
  fixed title), the window alone comes to the front.
- Several sessions in tabs of one window: WinCraft Chats knows only that the window
  is in front, not which tab. So all of them count as seen, and the marked
  row is the first of them.
- A terminal inside another program (VS Code) has no window of its own to
  show, and a session in WSL runs no Windows hook.

**Codex.** When Codex is on this PC, its sessions are rows in the same list.
WinCraft Chats reads their names, times and last texts from Codex's session files
(`%USERPROFILE%\.codex\sessions`, or the folder in `CODEX_HOME`) and never
writes there. It never opens Codex's sign-in file.

- **Connect to Codex** (Settings → WinCraft Chats, under **Codex**) adds WinCraft's
  hook, `wincraft.exe --codex-hook | Write-Output`, at the end of Codex's `config.toml`.
  Everything else in the file stays as it is, letter for letter, and the file
  as it was is kept next to it as `config.toml.wincraft-backup`.
  **Disconnect from Codex** takes out only what the button added.
- Codex starts hooks with PowerShell, which does not wait for a program
  without a console window. The `| Write-Output` makes it wait.
- Codex runs a new hook only after you trust it: type `/hooks` in Codex and
  trust the WinCraft entries. It asks again when the entry changes, for
  example after the exe moved to another folder.
- With the hook a session shows **Asks you** and **Needs approval** at once,
  and an approval waits on the answer card with **Allow once** and **Deny**, as
  for Claude Code ("Answer from the card"). Codex waits for the hook at most
  630 seconds, so WinCraft Chats holds an approval for 10 minutes at most, also with
  **Hold until I answer** on. Then Codex asks in the terminal.
- `Enter` or a click brings the session's terminal forward. For a session
  WinCraft Chats knows no terminal of, a notice gives the command to go on with it,
  `codex resume <id>`.
- Listed are the sessions that started in the last 14 days, and every open
  one the hook told about. Not listed: `codex exec` runs, and older sessions
  that Codex packed (`.jsonl.zst`).
- While the list has chats of both Claude Code and Codex, each row shows its
  agent's name in grey after the chat's name. Then you can type the agent's
  name in the search (`Ctrl+F`, "codex"), or show only one agent's chats:
  `Ctrl+,`, then **Chats of**. A line on top says "Only Codex chats"; click it
  to show all again. The counts and the **Inbox** always include every
  agent, and the filter is off after a restart.
- When you also have hooks in Codex's `hooks.json`, Codex warns at its start
  that hooks are in two places. Both work.

WinCraft Chats only reads the Claude app's own session files on this PC
(`%APPDATA%\Claude\claude-code-sessions`, with a newer Claude app the same
folder in `%LOCALAPPDATA%\Claude-Data\<package>`) and the transcripts of the chats
it lists (those with a window, or active in the last day), in steps: only
what was added since the last read. Nothing leaves the PC, and nothing
runs while the window is closed (hidden in the tray, it keeps reading). With servers listed, it also reads your
servers over ssh as described under "Homelab servers"; what it reads stays
on this PC.
