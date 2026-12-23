# WindowDeck

Shows all windows of an app in a row above the taskbar, with a live picture
of each, to pick, move and close them from the keyboard or the mouse. In
WinCraft 0.20.25 and earlier it was part of LayoutKeeper, as "the Arrange
strip". The first start after the update moves its settings and its hotkey from
LayoutKeeper to WindowDeck with the same values, and switches WindowDeck on
if you used the strip (its hotkey was set or the hover strip was on).

## Opening it

`Win+Alt+A` waits 3 seconds for a taskbar number. Press a number (with or
without Win and Alt still held) to open WindowDeck above that button, with
that button's window picked; with more than ten buttons, two digits typed
quickly make a two-digit number. If no number comes within 0.7 seconds, a
number shows over each button of the main taskbar, with a line at the
bottom of the screen; if you type the number sooner, nothing shows at all.
Press `Win+Alt+A` again to open WindowDeck for the app in front, or for the
app whose taskbar button is under the mouse. Esc, any other key, a click or
3 seconds without a key end the wait and nothing opens. The palette, the
tray menu and the button on this page open WindowDeck at once.

### Win+1…9

This is off until you switch it on: **Open WindowDeck with Win+1…9** in
Settings → Plugins → WindowDeck. With it on, Win and a number (1 to 9, and
0 for button 10) open WindowDeck above that taskbar button with its window
picked, even for an app with only one window, instead of Windows' own
switch. Nothing is switched to until you press Enter, click a card or type
a card's number, and WindowDeck stays open after you let go of Win.

While WindowDeck is open:

- The same number again picks the next card, whether you still hold Win
  or let go of it in between.
- Win and another number move the open WindowDeck to that app.
- Win pressed and let go alone closes WindowDeck, and Start opens as usual.
  Nothing closes while you only hold Win down.

- A pinned app that is not running has no window to show, so Win and its
  number go to Windows, which starts the app as always.
- Win+Shift, Win+Ctrl and Win+Alt with a number stay with Windows.
- With the switch off, Win+number works exactly as Windows makes it work.
  Switching WindowDeck off switches this off too.

To see the keys before Windows does, WinCraft uses a keyboard hook (a way
for a program to look at each key press), only while this switch is on. It
keeps only Win and a number; every other key goes on unchanged. If Windows
refuses the hook, the plugin page says so and Win+number stays with
Windows.

Switching WindowDeck off frees `Win+Alt+A`, stops the hover strip and
closes WindowDeck if it is open.

### With or without LayoutKeeper

WindowDeck works on its own. With LayoutKeeper on, it shows the windows
LayoutKeeper watches, in the order LayoutKeeper saves, and a new order is
saved with the layout. With LayoutKeeper off, WindowDeck lists the windows
of every app itself (not WinCraft's own, and not Windows' helper programs)
when it opens, and keeps a new order only until WinCraft closes.

Switching to a window, closing it, moving it to another monitor or desktop
and putting a group in a new taskbar order work the same either way. A few
things need a saved layout, so they show only while LayoutKeeper is on:

- the **Moved** chip and the **(disconnected)** column of an unplugged
  monitor;
- the line "Order on other desktops applies at the next restore": without
  LayoutKeeper there is no restore, so a new order for windows on another
  desktop is kept in WindowDeck but not put on their taskbar.

WindowDeck shows a live picture of every window in one app's taskbar group,
whatever the app, like the taskbar's own thumbnails. The list at the top left switches
to every other app that has windows, most windows first; the right end of
the toolbar counts the monitors, desktops and the app's windows. The
pictures are drawn by Windows itself (DWM thumbnails) and stay live while
the strip is open; windows on other desktops have pictures too. A window
Windows cannot picture shows its name instead.

When the app has only one or two windows on this desktop, the strip opens
as a small popup instead: the app's name (click it, or press Tab, to pick
another app), those windows in their monitor's shape, and a button such as
"+2 on Desktop 5" when the app has windows on other desktops. → from the
last window, or the button, opens those to the right, faded until picked,
under their desktop's name and monitor; ← from the first of them goes
back. Enter switches to the picked window, on its own desktop. Drag one of
this desktop's two windows onto the other one's place to swap their order;
the taskbar follows, as in the full strip.

The switch next to the app list picks one of two views, and the strip keeps
the one you picked last (`arrange_view` in the settings file). Until you
pick one, it is **By monitor** with two or more monitors and **Flat** with
one.

Both views show **only this desktop** when they open, every time. Under its
windows, a small link reads "+ 2 other desktops" (the count is the other
desktops that have windows of the app; there is no link when there are
none). Click it, or press **D**, to show the other desktops; the link then
reads "Hide other desktops". The strip is shorter while they are hidden. A
window moved to a hidden desktop with Shift+↑ or Shift+↓ opens them, to show
where it went, and so does a picture dragged onto the link and held there for
a moment (then it can be dropped in one of their rows). They stay open until
you hide them or close the strip. The right-click **Move to desktop** works
as always.

### By monitor

**By monitor** is a map of your desk. There is one band per virtual
desktop: this desktop first, its name in the accent colour, then (when
shown) the others in Task View order, slightly faded. A desktop with none of the app's windows
is just its header. Inside a band there is one column per monitor, from left
to right as the monitors stand. A column is as wide as its windows need to sit
in one row (never narrower than 200 pixels and never wider than half of the
band); the column with the most windows takes all the space that is left, and
the main monitor's column wins a tie. The size of the monitors does not
matter. If the columns still do not fit, that band scrolls sideways. Monitors
stacked one above the other get a row of columns each. A column's label gives the monitor's place ("Left",
"Centre", "Right"; "Monitor 4" and so on with four or more), its resolution,
a **Primary** chip for the main monitor and how many windows it has; the
monitor's own name is its tooltip. A monitor with no windows, while other
monitors have some, folds into a narrow dashed rail (40 pixels) with its name
written upward and the word "empty". While you drag a picture, every rail
opens to a full column with a dashed box ("Drop a window here") and closes
again when you let go. A strip that shows one monitor only, or has no windows
at all, keeps ordinary columns.

- **Drag** a picture to another monitor's column to move the window there
  now, at the same size and place relative to the screen (a maximized
  window is maximized there). Dropping it in another desktop's band moves
  it to that desktop too. The picture lifts and follows the mouse, and the
  other pictures slide apart to open an empty place where it will land.
  Drop it and it slides into that place; the order goes to the taskbar at
  once (and is saved, with LayoutKeeper on). Esc, or a drop outside the
  columns, puts everything back and moves nothing.
- A window that is on another monitor than in the last saved layout has a
  **Moved** chip in its title line: you moved it since the last save (saves
  run every 30 seconds), or a restore has not put it back yet. Only with
  LayoutKeeper on.
- A monitor that is unplugged but still has saved windows of the app keeps
  its column, marked **(disconnected)**, with those windows faded; they are
  on another monitor until it is back. Drag one to another column to give it
  a new place. Only with LayoutKeeper on.
- When the main taskbar lists every window, the primary monitor's column
  also shows a dashed **stand-in** for each window on another monitor, at
  its taskbar number, so the column reads in taskbar order. A stand-in can
  be picked with the keys, clicked to switch to its window, and dragged like
  a picture. Dragged within the primary column, or moved with Ctrl+← and
  Ctrl+→, it only changes the window's taskbar number: the window stays on
  its monitor. Dragged to another monitor's column or another desktop's
  band, or moved with Ctrl+Shift and the arrows, it moves the window as
  dragging its own picture does.
- **Keyboard:** the arrow keys only pick a window: ← and → the one before
  or after, ↑ and ↓ the nearest one on the line above or below, across
  columns and desktops. Ctrl+← and Ctrl+→ move the picked window within its
  column; Ctrl+Shift+← and Ctrl+Shift+→ move it to the end of the next
  monitor's column (a rail counts, and it opens while the window lands on
  it); Ctrl+Shift+↑ and Ctrl+Shift+↓ move it to the next desktop, on the same
  monitor (or the main one when its own is unplugged). Enter switches to the
  window, a number switches to the window whose card shows that number
  (0 is 10), Shift and a number switches to the card ten higher (Shift+1 is
  11, Shift+0 is 20; the footer says so when this desktop has more than ten
  cards), Ctrl and a number open WindowDeck for that taskbar button, D
  shows or hides the other desktops, Esc closes the strip, Alt+← and Alt+→ give it the next
  lower or higher number (see **Changing a window's number**). Ctrl+W
  closes the picked window and Ctrl+N opens a new window of the app (see
  **Close and new window**). The footer lists the keys.

### Flat

**Flat** is the strip as it was before WinCraft 0.13: one row per virtual
desktop, this desktop first, then (when shown) the others under their names. A window
that is not on the primary monitor has a small label above its picture
saying which monitor it is on ("Left", "Right").

The pictures are small, about the size of the taskbar's own, and like the
taskbar's they keep each window's shape: every picture has the same height,
and its width follows the window, so a narrow window has a narrow card and a
wide one a wide card. The whole window is shown, never cut. A very narrow or
very wide window stops at a card 0.6 or 2.4 times as wide as it is tall, with
a margin beside or above its picture. A window Windows cannot picture gets a
16:9 card with its name. A card changes width only when its window changes
size. A desktop with many windows wraps onto more lines instead of running
off the screen. The strip takes at most 90 % of the screen's width and 60 % of
its height; beyond that the mouse wheel scrolls it. In both views:

- **The small number** at the start of each name is the window's place in
  the taskbar row of this app: 1, 2, 3 and so on, the same order that
  Win+number goes through. Windows shows one row for the whole app, so the
  By monitor columns cut that row into pieces; the numbers show how the
  pieces fit back together. Each desktop counts from 1 on its own, because
  the taskbar shows one desktop at a time. The numbers change at once when
  you drag a picture. To give a window another number without moving it to
  another monitor, see **Changing a window's number** below.
- **Move the mouse** onto a picture to pick it. The mouse counts only once
  it moves after the strip opened, so a strip that opens under a resting
  mouse picks nothing by itself; after that the picture under the mouse is
  the picked one, and the keys go on from it. A click works at once.
- **Rest the mouse** on a picture for a quarter of a second to see that
  window where it really is: its monitor goes dark and the window's live
  picture is drawn on top, even for a window on another desktop. The window
  itself is not raised or moved, and the peek goes away when the mouse
  leaves the picture. **Preview window on hover** turns this off.
- **Click** a picture to switch to that window; the strip closes.
- **Drag** a picture to a new place. Every change goes to the taskbar at once
  and, with LayoutKeeper on, is saved. Dropping it in another desktop's row moves the window to
  that desktop (show the other desktops first, or hold the picture over the
  link).
- **Right-click** for **Close window**, **Taskbar place** (see below),
  **Move to desktop** and **Show on all desktops** (a check item, like
  Windows' "Show this window on all desktops"). Closing is only offered
  here, never on a key.
- **An orange card** is a window that wants your attention, like an orange
  taskbar button: the app flashed it, for example for a new chat message.
  The card has a soft orange tint and an orange border until you switch to
  that window (click it, here or anywhere else); a window that only stops
  flashing keeps its mark. WinCraft only listens to what Windows tells every
  program about windows (it changes no window). The marks stay after a
  restart or an update of WinCraft. It cannot know about a window that
  flashed while WinCraft was not running, so such a window shows no mark
  until it flashes again.
- **Ctrl+M** marks every orange card as seen, in every view, on every
  monitor and desktop (not only the cards you see). WinCraft also asks the
  taskbar to clear its orange: it tells Windows that these windows stopped
  flashing, and tells it once more a second later. These windows are every
  marked window, every window of the app the strip shows (on all desktops
  and monitors), and every window that flashed without getting a mark
  (when 4 or more windows flash within 3 seconds, as when an app starts,
  none of them gets one). So press it also when the taskbar is orange and
  no card is. WinCraft does this only on this key (or the palette command
  **Mark all windows as seen**, which leaves out the unmarked windows of
  the app in the strip), never on its own. The strip stays open and shows
  "Marked N windows as seen · Ctrl+Z Undo" for 4 seconds. **Ctrl+Z** in
  that time brings the orange cards back (it cannot make the taskbar flash
  again). With no orange card it shows "No orange cards. WinCraft asked the
  taskbar to clear its orange." and there is nothing to undo; WinCraft
  cannot see whether a taskbar button is still orange. The hint "Ctrl + M
  Mark all as seen" shows while a card is orange, or while a window flashed
  without getting a mark. A test copy of WinCraft clears its own marks but
  never touches the real taskbar buttons.
- **Keyboard (Flat):** ← and → pick a window, Ctrl+← and Ctrl+→ move it,
  Alt+← and Alt+→ change its number, D shows or hides the other desktops,
  Enter switches to it, a number switches to the window whose card shows it,
  Ctrl and a number open WindowDeck for that taskbar button, Ctrl+W closes
  the window, Ctrl+N opens a new one, Esc closes the strip. The strip also
  closes when you click elsewhere.

### Close and new window

These keys work in every view, on a card or a ghost.

- **Ctrl+W** asks the picked window to close, as its own close button
  would, so the app can still ask to save first. The next card is picked
  (or the one before, after the last); WindowDeck stays open, and closes
  when the app has no window left.
  A middle click on a card does the same, also on the narrow dashed card
  of a window on another monitor. The card shrinks and fades; when
  the window is gone, the cards after it slide into the gap. If the window
  is still open after about 1.5 seconds (the app asks to save, or refuses),
  the card grows back with the note "Waiting for <app>" until the window
  closes. With Windows' "Animation effects" off, cards change at once.
- **Ctrl+N** starts the app again, as Shift and a click on its taskbar
  button do: from its Start menu entry, or else from its program file with
  nothing added. WindowDeck closes, and the new window comes to the front
  when it appears within 5 seconds. Some apps only bring an old window
  forward; then nothing more happens, and no other window is touched.

A test instance closes and starts nothing.

### Key hints

- **Ctrl+H** hides or shows the key hints at the bottom of the By monitor
  view. While they are hidden the window is that much shorter, and the
  toolbar ends with a small "Ctrl + H Hints" to bring them back. WindowDeck
  remembers the choice; **Show key hints** on the Settings tab does the same.

### Rename

- **F2** renames the picked window, card or ghost, in every view. Its title
  turns into a text box on the card with the current name selected. Enter
  saves, and WindowDeck stays open with the new name. Esc cancels the edit
  and does not close WindowDeck. A click anywhere else also cancels, so a
  window is only renamed by an Enter you pressed. An empty name takes the
  custom name away.
- While the box has the keyboard, no other WindowDeck key acts.
- The name is the one WindowNamer keeps, so it lasts after a restart. With
  WindowNamer off, F2 shows a short line and opens no box.

A test instance renames nothing from WindowDeck.

### Changing a window's number

A drag in the By monitor view can move a window to another monitor. These
three ways change only the window's number, in both views. The window stays
on its monitor and on its desktop, and no other desktop's order changes. Each
one is the same change a drag makes: it shows at once, is saved at once
(with LayoutKeeper on) and is put on the taskbar for the desktop you are on. In By monitor the card
stays in its column and the column follows the numbers, so a window made
number 2 on the right monitor is still in the right column, now shown as 2.

- **Right-click, Taskbar place.** The submenu lists 1 to N, where N is how
  many windows the app has on that desktop. The window's own number is
  marked "(now)". Pick a number and the window takes it. The entry is not
  shown when the app has only one window on that desktop.
- **Alt+← and Alt+→** on the picked card make its number one lower or one
  higher. Nothing happens at number 1 or at the last number. The strip must
  have the keyboard (click once inside it, or open it with `Win+Alt+A` and a
  number). The
  hover strip normally closes when Alt goes down, so that Alt+Tab keeps
  working; once you have clicked into the strip, Alt no longer closes it.
  Alt+Tab then still works: it moves the keyboard to another window, and the
  strip closes because it lost the keyboard.
- **Ctrl while you drag.** Hold Ctrl, drag a picture and drop it on another
  picture of the same desktop: the dragged window takes that picture's
  number. Dragged up (to a lower number), it goes in front of the picture;
  dragged down, it takes the picture's place and the ones between move up. While Ctrl is held, the picture under
  the pointer gets an accent outline and a hint says "Change number only".
  Nothing is moved to another monitor or desktop, and dropping on empty
  space, on yourself or on a picture of another desktop (whose numbers are
  that desktop's own) does nothing. Without Ctrl a drag works as before.

The taskbar only shows the current desktop's buttons, and Windows cannot
rebuild a button without bringing its window to the current desktop. So a
new order for windows on other desktops is saved at once but reaches their
taskbar at the next restore; the strip says so while other desktops are
shown. Without LayoutKeeper there is no restore, so such an order stays in
WindowDeck only.

## Groups of related windows

With **Group related windows** on (the default), you can keep windows that
belong together as one card, for example the three windows of one project.
WindowDeck never groups windows by itself.

- **Make a group.** Drag a card onto the middle of another card: the card
  shows "Drop to group", and the drop opens a small name box. Over the gap
  between cards the drag moves the window as before. Or pick cards with
  Ctrl + click or Shift and an arrow key (a white check mark shows), then
  press **Ctrl+G**. The name box ("Group 3 windows") suggests the start
  the window names share; Enter makes the group, Esc cancels. Dropping a
  card on a group adds it to the group.
- **A closed group** is one stack card with one number. Its picture is the
  window you used last, a chip on it says how many windows it holds, and
  under the group's name are the other windows' names without the start
  they share with it ("+2 more" when they do not fit). The numbers after a
  stack move up. The orange frame shows on the stack when any of its
  windows wants attention. While the stack is picked or under the mouse, a
  list shows all its windows with the numbers they get when it opens. The
  list stays open while the mouse moves from the stack into it; a row
  lights up under the mouse and, as on a card, the window itself comes
  forward to look at after a short rest; a click on a row switches to it.
  A name that starts like the group's is cut only between whole words:
  "WinCraft Rust (fork) - Design" in "WinCraft Rust" shows as
  "fork - Design".
- **Open a group** with its number, Enter or a click. It opens over the
  row and moves nothing: every card, the stack included, stays where it
  is, and the WindowDeck window keeps its size. The group's windows show
  on a panel above the stack, with the group's name and keys on top, as
  cards numbered 1, 2, 3; every one of them is there, also a window on
  another monitor. The cards under the panel dim and do not react to the
  mouse. So 6 then 2 opens the second window of the group on card 6.
  Left and Right pick a window, Enter or a click switches to it, and a
  window under the mouse comes forward to look at after a short rest, as
  a card does. **Esc** closes only the group, and WindowDeck stays open
  with the stack selected; Esc again closes WindowDeck. A click outside
  the panel also closes the group and does nothing else, so the card
  under the mouse does not open.
- **Open a group as** (a setting) picks how the panel lays out the
  windows. **A row centred on the stack** (the default) puts them side
  by side, centred on the stack, with their tops level with it; near the
  edge of the window the row slides in just enough to fit, and a group
  too wide for the window gets narrower cards. **A fan** lets them
  overlap, starting on the stack's place, so a big group stays close to
  it. The picked window is in front; Left and Right, or resting the mouse
  on the part of a window that shows, bring another one to the front.
- **Change a group.** Ctrl+G on a window in an open group takes it out of
  the group. Ctrl+G on a stack ungroups it. **F2** on a stack renames the
  group. A window in an open group has the same right-click menu as a
  card, **Rename…** included. Groups know their windows by name, so a
  window renamed somewhere else (a Claude chat renamed in the app) keeps
  its group under the new name. A group made in one version of a Store
  app (Claude, Notepad) stays after the app updates itself. In an open
  group each Claude window shows its own status chip, as on its card.
- **Close a group's windows.** Ctrl+W or a middle click on a stack asks
  first: "Close 3 windows in NewsHQ?". Inside an open group they close the
  picked window only, as on a card.
- **Right-click** a window card for **Add to group** and **New group…**;
  right-click a stack for **Open the group**, **Rename the group**,
  **Ungroup** and **Close 3 windows…**.
- A group lives in one app's list. Groups are remembered by the names of
  their windows (the WindowNamer name, else the title), so a window that
  opens again with the same name joins its group by itself. A group with
  one window open shows as a normal card with a small stack mark; a group
  with none waits until a window comes back.
- The stack stands on the monitor that holds most of its windows. The
  Flat view shows the same stacks, list and open panel, and the compact
  popup shows a stack as a normal card with the count chip and opens it
  on the same panel.

The groups are kept in `plugins\window_deck.groups.json`. With the setting
off, every window is its own card again and nothing reads the file; your
groups come back when you switch it on.

## WindowDeck instead of Windows' taskbar preview

This is off until you switch it on. Turn on **Show WindowDeck instead of
Windows' taskbar preview** in Settings → Plugins → WindowDeck, or use the
tick **WindowDeck on taskbar hover** in the tray menu, or the palette
command **WindowDeck: Switch taskbar hover on or off**. It works at
once, and switching it off gives you Windows' own preview back at once.

With it on:

- **Rest the mouse** on the taskbar button of an app with 2 or more windows
  (on any desktop). After the **Hover delay** (0.15 s unless you change it,
  from 0.05 to 1.5 s) WindowDeck opens above that button, on that
  monitor, with the same view as `Win+Alt+A`. Windows' own preview for that
  hover is hidden, also each time Windows tries to show it again.
- **A secondary monitor's taskbar lists only its own windows, and so does
  the strip.** Windows decides which windows each taskbar shows in Settings,
  Personalization, Taskbar, Multiple displays ("Show my taskbar apps on").
  WinCraft reads that choice (`MMTaskbarEnabled` and `MMTaskbarMode`) every
  time you rest the mouse on a button, and shows what that taskbar shows:
  - *All taskbars* (mode 0): every taskbar lists all windows, and so does
    the strip.
  - *Main taskbar and taskbar where window is open* (mode 1): the main
    taskbar lists all windows, a secondary taskbar only the windows on its
    own monitor.
  - *Taskbar where window is open* (mode 2): every taskbar, the main one
    too, lists only the windows on its own monitor.
  - *Only the main taskbar exists* (the "Show taskbar on all displays"
    switch is off): the strip lists all windows.

  A strip limited to one monitor shows that monitor's windows only: in By
  monitor a single column, in Flat the cards of those windows, and the other
  desktops link and the window count follow the same limit. The numbers on
  the cards stay the numbers of the whole row, so they can skip (7, then
  12): they are what Win+number goes through. Dragging inside such a strip
  reorders as always; windows that are not shown keep their places. A window
  cannot be dragged to another monitor there, because only one is shown.
  `Win+Alt+A` always shows everything.

  On a monitor that is **not the main one**, such a strip has no toolbar
  (no app list, no By monitor | Flat switch, no "Ctrl + H Hints"), unless
  **Show the toolbar on other monitors** is on. It keeps the view picked
  last. A short header takes the toolbar's place: the app's name, a
  down-arrow button at the right that shows or hides the other desktops
  (as D and the "+ N other desktops" link do), and under it "↵ Open", with
  "Ctrl + M Mark all as seen" when some windows are marked. All keys work
  as before, Ctrl+H and D included.

  When all of this desktop's cards fit on one line at the compact popup's
  size (180 px a card), that strip draws them as the compact popup's
  cards: the number and the title on their own line on top, the picture
  under them in the monitor's shape (90 to 240 px tall). The cards share
  the width equally, up to 280 px a card. There is no "This desktop" line;
  other desktops, when shown, keep their names. Click, drag, the
  right-click menu, Ctrl+W, Ctrl+N, F2 and the number keys work as on
  today's cards. When the cards do not fit on one line, the view is the one
  of today, under the short header.
- **Apps with one window** keep Windows' own preview. "One window" counts
  the windows that taskbar would list: an app with two windows on the main
  monitor and one on the right monitor keeps Windows' own preview on the
  right monitor's taskbar in mode 1 or 2. While LayoutKeeper is on, so do
  apps it does not watch (see **Programs** and **Never touch** on
  LayoutKeeper's page).
- **Move the mouse up** into the strip: it stays open. It closes half a
  second after the mouse has left both the button and the strip. Moving to
  another app's button moves the strip to that app.
- **Click** a picture to switch to that window; the strip closes. Drag and
  right-click work as in the strip you open with `Win+Alt+A`.
- **A left click on the taskbar button opens the strip at once**, without
  the hover delay, for an app the strip opens for on a hover (two or more
  windows). Windows' own list of the app's windows, which a click would
  bring up, never shows. A click while the strip is open keeps it open; a
  click on another such app's button moves the strip there. A click on an
  app with one window, or on a place that is not an app button (Start, the
  tray), does what Windows does and closes the strip. Each click the strip
  takes is written to the log ("hover_preview: a click on ... opens
  WindowDeck"), and so is a click on an app button that is left to
  Windows, with the number of windows counted. Between two buttons Windows'
  own preview is hidden for at most 0.4 seconds; when the button is not
  known by then, or you clicked and moved the mouse up, it shows again.
- **Esc**, a click anywhere outside the strip and the taskbar, or a right
  or middle click on another button closes it. A right click on its own
  button closes it too and opens the app's jump list as always.
- **Keys follow the mouse.** The strip never takes the keyboard from the
  window you are working in. But while the mouse is inside the strip (not
  only on the taskbar button), the strip's keys go to it: a digit, Shift
  and a digit, Ctrl and a digit, the arrows (also with Ctrl or Ctrl+Shift),
  Enter, Esc, Ctrl+W, Ctrl+N and D. The strip shows "Keys go to WindowDeck
  while the mouse is here" at its foot while this is so. Every other key,
  and typing in general, still goes to your window. F2 makes the strip
  take the keyboard and opens the rename box, as a click would. A key you
  pressed before the mouse came in, and the release of a key the strip
  got, never reach the wrong place.
- **Digits work from the taskbar button too.** While the mouse still rests
  on the taskbar button that opened the strip, a digit (or Shift and a
  digit) opens that card at once, so you need not move the mouse up first.
  Only the digits go to the strip there; every other key stays with your
  window.
- **Win+number and Alt+Tab work exactly as before** (unless you switched
  on **Open WindowDeck with Win+1…9**). Windows' preview is
  never hidden while a Windows key or Alt is down, within 1.5 s of
  Win+number, within half a second of letting go of a Windows key or of
  pressing an arrow key, Tab, Enter, Space or Esc, or while the right or
  middle mouse button is down. Pressing a Windows key or Alt also closes the strip (with
  **Open WindowDeck with Win+1…9** on, a Windows key closes it only when
  you let go of it without a number), with one exception: after you click inside the strip it has the keyboard, and Alt
  no longer closes it, so Alt+← and Alt+→ can change a window's number.
  Windows' own preview is still left alone while Alt is down.

WinCraft only hides Windows' preview window, the way any program can; it
never moves it, changes Explorer or changes a setting. If WinCraft stops,
Windows shows its own preview again on the next hover.

Windows can show its preview a moment before WinCraft hides it, which
looks like a short flash. So while the mouse is on a taskbar, WinCraft also
makes Windows' preview window fully transparent once it has hidden it. You
see it again at once where it belongs to Windows: on an app with one
window, away from app buttons, while a Windows key or Alt is down, or after
a right or middle click. Its normal look comes back the moment the mouse leaves the
taskbar, when you switch the feature off, and when WinCraft quits. If
WinCraft ever crashes while the preview is transparent, it puts the preview
back the next time it starts. If Windows' preview cannot be made
transparent, WinCraft only hides it, as before.

It costs almost nothing while you do not use it: away from the taskbar,
WinCraft looks at the mouse position 10 times a second and does nothing
else. Only while the mouse is on a taskbar does it look more often, and only
once the mouse rests there does it ask Windows which button it is on.

A test copy of WinCraft (`WINCRAFT_INSTANCE`) opens the strip on hover but
never hides Windows' preview or makes it transparent, so a test cannot
touch your real taskbar; the
log says "hiding Windows' taskbar preview skipped". The flag
`--allow-hide-popup` lets a test copy hide it, for a test you watch.

## Custom WindowDeck: the Claude desktop app

When WindowDeck shows the windows of the Claude desktop app, each card
also tells you what its Claude Code chat is doing and how old it is. Other
apps keep the usual cards. The cards stay exactly where you put them:
WinCraft never sorts or moves them by status.

- **The status chip**, in the top left corner of the picture:
  - "Waiting 4 min" (orange, with the orange frame): the chat asked you
    something. The time is how long it has waited.
  - "Working 2 min" (blue, with a turning ring): Claude works on your last
    message. The time is how long this turn has run.
  - "Background 3 min · 1 job" (blue, with a still, empty ring): the turn
    ended, but a background job of the chat still runs (a background
    command or a background subagent). The time is how long the oldest job
    has run. It is never orange, because nothing waits for you.
  - "Job 1 h 48 m · home2" (blue, with WinCraft Chats' outlined server mark):
    the turn ended, but a job the chat started runs on a homelab server
    ("· 2 servers" when its jobs run on more than one). The time is how
    long the oldest job has run. The mark pulses slowly while the job uses
    the CPU, and stays still when Windows' animation effects are off. It
    shows only while WinCraft Chats reads your servers (its window is open or
    it lives in the tray, with **Servers (ssh names)** set); with no fresh
    read in the last 2 minutes the chat is plain Idle again.
  - "Idle" (grey): the turn ended and nothing waits for you.
- **The age**, at the end of the title line: the time since the chat's last
  activity. Under 1 hour the picture looks as always; from 1 hour it fades
  a little; from 1 day it fades more, gets a light blue tint and the age
  turns blue; from 3 days it fades most and shows a snowflake. An old chat
  is only shown: WinCraft never closes, archives or moves it.
- **The counters** in the toolbar: Waiting, Working, Idle and Cold (idle for
  1 day or more). Click one, or press `S`, and its cards stay bright while
  the others dim. Background and Job chats count under Working and light
  with it.
  `S` steps Waiting, Working, Idle, Cold, then none. While a
  status is lit the arrow keys move only between the lit cards. `Esc` clears
  the light first, then closes WindowDeck as before.
- **The Board** (`B`, or the Board button): a panel over the deck that
  lists the same chats in four columns: Waiting for you (longest wait
  first), Working (longest run first, then the Background chats, then the
  Job chats), Idle (under 1 day, newest first) and
  Cold (1 day or more, oldest first). Arrows move, `Enter` opens the chat,
  `Esc` goes back to the deck exactly as it was.

The waiting mark comes from the Claude Code hook that runs
`wincraft.exe --waiting`. Working, idle and the age come from the Claude
app's own session files (`%APPDATA%\Claude\claude-code-sessions`, or the same folder in
`%LOCALAPPDATA%\Claude-Data\<package>`), which
WinCraft only reads, a few seconds apart and only while WindowDeck is open.
The background jobs come from the chat's own transcript
(`%USERPROFILE%\.claude\projects`), read only for the chats WindowDeck
shows, and only what was added since the last look. A job with no end
after 3 hours is ignored. Nothing leaves your PC. If a Claude update
changes those files, the cards simply show no status.

## Hotkeys

| Action | Default |
|---|---|
| WindowDeck: Open | `Win+Alt+A` |

## Settings

| Setting | Default | Meaning |
|---|---|---|
| Preview window on hover | on | Resting the mouse on a picture in WindowDeck shows that window on its monitor. |
| Show key hints | on | Ctrl+H hides or shows them in WindowDeck. |
| Show the toolbar on other monitors | off | The app list and the By monitor and Flat switch, in the strip that opens from the taskbar of a monitor that is not the main one. Off gives the pictures more room. |
| Group related windows | on | Keeps windows you group as one card (see **Groups of related windows**). Off shows every window as its own card; your groups are kept for when you switch it on again. |
| Open a group as | A row centred on the stack | How an open group shows its windows above the row: side by side centred on the stack, or **A fan** that overlaps them. Nothing in the row moves either way. |
| Show WindowDeck instead of Windows' taskbar preview | off | Resting the mouse on the taskbar button of an app with 2 or more windows opens WindowDeck above it (see **WindowDeck instead of Windows' taskbar preview**). Also in the tray menu and the palette. |
| Hover delay (seconds) | 0.15 | How long the mouse rests on a taskbar button before WindowDeck opens, from 0.05 to 1.5. |
| Open WindowDeck with Win+1…9 | off | Win and a number open WindowDeck for that taskbar button (see **Win+1…9**). Win+Shift, Win+Ctrl and Win+Alt with a number stay with Windows. |
| Claude card style (Custom WindowDeck) | Classic | Classic shows the status and age on the Claude desktop app's cards (see **Custom WindowDeck**). Off shows them like any other app. |
| Animate the Claude cards (Custom WindowDeck) | on | The ring on a working chat's card turns. It does not follow the Windows setting for animation effects. |

The view you pick last is kept as `arrange_view` in
`plugins\window_deck.json`.
