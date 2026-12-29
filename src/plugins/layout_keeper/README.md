# LayoutKeeper

Remembers where your windows were and puts them back after a reboot. It
works for any app: Chrome, Claude, Telegram, anything with a window.

Apps that bring their windows back after a restart (Chrome with "Continue
where you left off", Telegram and many others that start with Windows) do it
in random order: the thumbnails in their taskbar group are scrambled,
windows land on the wrong virtual desktop, and the wrong one is in front.
LayoutKeeper records the layout while you work and restores it.

## Which windows

Every app window, the way Alt+Tab counts them: visible windows with a
title, not tool windows, dialogs or windows an app keeps hidden. Windows on
other virtual desktops count too.

**Programs** is `*` (every app) by default; it can also be a list of exe
names, such as `chrome.exe, telegram.exe`. **Never touch** lists apps to
leave alone, such as `telegram.exe` if Telegram should stay where it opens.
WinCraft's own windows are always left out, and so are Windows' own helper
processes that can show a titled window but are not apps: `rundll32.exe`
(the Sound control panel, for one), `dllhost.exe`, `ShellExperienceHost.exe`,
`StartMenuExperienceHost.exe`, `SearchHost.exe`, `TextInputHost.exe`,
`LockApp.exe` and `ShellHost.exe`, whatever the two settings say. Settings
and other Store apps are still tracked. Settings from before 0.8 that
still had the old default `chrome.exe` were changed to `*` once; any other
list you wrote was kept.

## What it records

For every window:

- its name or title, size and position,
- the virtual desktop it is on,
- the monitor it is on (the one it returns to when minimized),
- its place in the taskbar group,
- its place in the front-to-back order, across all apps.

The layout is saved every 30 seconds when it changed, when Windows shuts down
or restarts, and when you press **Save layout now**. After **Save layout now**
(`Win+Alt+J`, the **Save now** button on the Layout page or the palette
command) a short notice above the taskbar says what was saved, such as
"Layout saved: 23 windows in 7 apps.", or "Could not save the layout." with
the reason. The 30-second saves stay silent. It lives in
`%LOCALAPPDATA%\WinCraft\plugins\layout_keeper.state.json`; the palette command
**Open state file** shows it. Its `saved` field is your local time with its
offset from UTC, such as `2026-09-25T02:48:11+03:00`. Files written before
WinCraft 0.6.1 have UTC time (`...Z`) there and are still read.

The 30-second save reads the windows on a thread of its own and writes the
file on another, so the hotkeys and the tray never wait for it. During a
restore it reads them as before, and a read that comes back after a restore
started is not saved. The saves at shutdown, when LayoutKeeper is switched
off and when you press **Save layout now** write the file before they
return.

If an app is closed, its last saved windows are kept, so closing Chrome or
Telegram before a restart loses nothing. At shutdown, programs close their windows
while the layout is being saved, so a list that got shorter at that moment
keeps the complete one from before.

### The layout at the end of a session

When Windows shuts down, restarts or signs you out, and when WinCraft quits
or stops, LayoutKeeper saves the layout and also keeps a copy of it in
`layout_keeper.state.shutdown.json`, next to the state file. Saves during
the day never write that copy. After you sign in again, LayoutKeeper starts
from the copy when nothing was saved after it, so the restore puts back the
layout of the last moment before the shutdown, even after the first saves
of the new session. If the state file is newer, the session before ended
without a shutdown (a crash or a power cut), and its last save is used.
An installer or update that closes WinCraft while Windows keeps running
does not count as the end of a session.

### After a browser crash or restart during the day

When Chrome crashes or restarts, its windows come back in a scrambled order.
LayoutKeeper does not save that scrambled order over the good one:

- If a taskbar group loses more than half of its windows, or all of them,
  timer saves keep that group's saved windows. If the windows come back
  within 3 minutes, it was a restart; saving stays held until the number of
  windows has not changed for 30 seconds. If they do not come back, you
  closed them on purpose, and saving goes on as normal.
- If, within those 3 minutes, the windows that were left restart too (you
  close most windows on purpose, then restart Chrome), that is a restart of
  what was left: most of them are replaced by new windows, or all of them go
  and new ones come. Saving stays held the same way, and the layout kept for
  **Restore old order** is that of the windows that were left, not the larger one
  saved before you closed the others.
- If more than a third of a group's windows are replaced by new windows
  between two saves, saving is held the same way until the number is steady.
- Before the new windows of a held group are first written into the file,
  the file is copied to `layout_keeper.state.prev.json`, next to it. To go
  back to the layout from before the crash, quit WinCraft, copy that file
  over `layout_keeper.state.json` and start WinCraft again.

Other groups are saved as normal during a hold, and **Save layout now** is
never held. The log says when a hold starts and ends.

When the number of windows has been steady for 30 seconds after a restart,
WinCraft offers to fix the order: a notice above the taskbar says, for
example, "Chrome restarted" and "Its 5 windows may be mixed up now. WinCraft
can move them to where they were before: same monitors, same taskbar order.",
with the line "Or press Win+Alt+L (all apps)" (your own Restore layout
hotkey) and a **Restore old order** button. Nothing moves until you click it.
The button restores only that
app's windows (their monitors, desktops, taskbar order and front-to-back
order) from the layout saved before the restart, with the please-wait panel
as for any restore. When several apps or profiles restart together, such
as Chrome's main windows and a Chrome web app, they share one notice: "Chrome
restarted" with "Its 28 windows", or "Chrome and Telegram restarted" with
"Their 9 windows" for different programs. One click then restores all of them, and each new one that joins starts
the 15 seconds again. `Win+Alt+L` restores every app as usual and closes the
notice. The notice stays about 15 seconds, longer while the mouse is on it.
While it shows, the saved order of that app is kept; if it goes unanswered,
saving goes on as normal. There is no offer for an app with one window, an
app on the **Never touch** list, after windows were closed on purpose, or
while a restore runs (such as the one after sign-in). The setting **Offer to
put windows back after an app restarts** switches it off.

### When WinCraft starts late

LayoutKeeper restores by itself only when the sign-in task started WinCraft
(it passes `--from-task`) within 15 minutes of sign-in (Principle 1). When
the first WinCraft start since this sign-in came from somewhere else, such
as you starting it by hand because the task did not run, or the task ran
later than that, nothing moves by itself. A notice asks instead: "WinCraft
started after you signed in" and "Your windows may not be where you left
them. WinCraft can move them back: same monitors, same taskbar order.", with
"Or press Win+Alt+L" and a **Restore old places** button. It stays 60 seconds, longer
while the mouse is on it. The button restores the whole saved layout, the
same as the restore after sign-in. While it shows, an app's restart offer
does not replace it. A marker file in the data folder (`last-sign-in.txt`)
holds the sign-in time WinCraft last started in, so a second start in the
same session (after you quit it, or an update) offers nothing.

## Restoring

Apps open their windows at their own pace after you sign in. **Each window
is put on its saved monitor and desktop the moment it appears**, within a
second, without waiting for the rest of its app; the log says "placed 5
Chrome windows on their monitors and desktops as they opened". A window is
placed once; after that it stays where you put it.

The taskbar order, and the front-to-back order, are put back per taskbar
group, because the order needs the whole group. Each group has its own
clock, which starts when its first window appears, not when WinCraft starts.
A group gets its order 2 seconds after all its saved windows are open, or
once no window has come or gone for 3 seconds (**Wait for windows**). A
window that does not answer yet, such as a Chrome window still loading,
holds its group back up to 10 seconds more, because Explorer may not have
made its taskbar button yet. After a sign-in, each group gets its taskbar
order once more 8 seconds later: on 2026-10-24 three Chrome windows that had
opened a second before the first rebuild kept the places Chrome gave them.
Rebuilding the order again re-adds every button of the group, which pulls
its windows from other desktops onto the current one, so this second pass
moves each of them back to the desktop it was on and checks them 3 seconds
later, like the first pass. On 2026-11-15 it did not: 10 Chrome windows
stayed on the wrong desktop because the second pass has no summary line of
its own, and the moves ran only for a pass with one.
A taskbar call that Windows refuses is logged with the window's title. If the number
keeps changing, the group gets its order 4 minutes after its first window
with the windows that are open then. Settings that still had the old
defaults of 5 or 15 seconds are changed to 3.

- A group that has opened no window is waited for 30 minutes after WinCraft
  starts. Chrome is the usual reason: Windows can start it without a window,
  and it opens its windows only when you first open it.
- After a group is restored it is watched for 5 more minutes. Each time more
  of its windows come in during that time and their number holds still, the
  taskbar order is rebuilt again with them, and the group is watched 5
  minutes more from then, but never past the 30-minute wait. The new windows
  were already placed when they appeared; windows placed earlier stay on the
  desktop they are on then, so a window you moved yourself is not taken
  back, and the front-to-back order is not touched.
- An app you open later than that is left where you put it. Apps with
  nothing saved are not touched.

For each group, LayoutKeeper:

1. moves every window back to its saved monitor (see **Monitors** below),
2. puts the taskbar thumbnails back in the saved order,
3. moves every window back to its saved virtual desktop,
4. puts the restored windows back in their saved front-to-back order,
5. 3 seconds later, looks at every restored window again: is it on the
   desktop and the monitor it was put on? Putting the taskbar order back pulls
   each window onto the current desktop, and Windows can do that a moment
   after the window was already sent back, more so on a busy PC right after
   sign-in. A window that is not in place is moved once more, and 3 seconds
   after that the log gets one line per app ("check after the restore: all 23
   Chrome windows are on their desktops and monitors"), one line for each
   window still out of place, with the desktop it wants and the one it is on
   (name and id), and WinCraft's order on each desktop, wanted and now. That
   order is WinCraft's own list, not a reading of the taskbar, and the log
   line says so.
   Until that last look, saves keep the app's saved windows.

The monitors come first: with taskbar buttons shown on the taskbar of the
monitor a window is on, moving the window moves its button too, so the
order is rebuilt after that.

The desktop you are on and the window you are using stay as they are. A
notification says how many windows were found, and the log lists the ones
that were not. There is one notification for each restore run, for its first
restored group; the other groups and the second passes are in the log and in
the status line on this page. The log also says which apps never opened a
window and which were restored only because of the 4-minute limit.
**Restore layout** runs the same steps at any time.

### The please-wait panel

While windows are being put back, a small panel at the bottom right of the
main monitor asks you to wait, so you do not start moving windows at the same
time. It lists each app that has windows open and is not done yet ("Chrome:
12 of 22 opened, waiting for the rest", "Claude: moving 4 windows"), and
which apps are done. It cannot be clicked and never takes the focus. When
nothing is moving any more it says "Layout restored: 22 Chrome windows, 6
apps" for 4 seconds and fades. If some apps never opened a window within the
wait, it says "Layout restored, 2 apps skipped", and the tray icon's tooltip
names them.

The panel never waits for an app that is not opening windows:

- An app with no window open has no line, whether it has not opened one yet
  (Surfshark or ShareX, which start hidden in the tray) or closed the one it
  had. If it opens its window later, the window is still placed, without
  the panel.
- An app's line goes away 20 seconds after its last new window, even if it
  has fewer windows open than were saved, or a window that matches none of
  the saved ones.
- The whole panel closes at the latest 60 seconds after the last window was
  placed.
- It shows at most once per restore. Once it has faded, windows that open
  later (Explorer, when you open a folder) are placed or left alone without
  it.

The bar counts the windows of the apps that have opened at least one, so it
can reach its end while other apps stay in the tray. When another app opens
its first window, the numbers grow, but the bar does not move back.

While a restore runs, the tray icon's tooltip shows the same progress, for
example "WinCraft - restoring layout: Chrome 12/22 settling; waiting for 3
apps to open". When nothing is moving but some apps have not opened their
windows yet, it says "WinCraft - layout restored; waiting for 3 apps to
open" until the 30-minute wait ends. With **Show restore progress** on, the panel's last line takes
the place of the notification balloon; with it off there is no panel and no
tooltip, and the balloon stays.

**Never moved between desktops:** a window pinned to all desktops, a window
of an app set to show its windows on all desktops (in Task View, right-click
the window, **Show windows from this app on all desktops**), and a window
Windows does not place on any desktop (WhatsApp's, for example). They still
get their place in the taskbar. Older versions saved the windows of such an
app on desktop `{BB64D5B7-4DE3-4AB2-A87C-DB7601AEA7DC}`, the id
Windows gives them, and a restore logged that this desktop "no longer
exists"; such entries now read as "All desktops".

### Monitors

A window that comes back on another monitor than the one it was saved on is
moved back, at the same size and place relative to the screen: a window
that covered the left half of the big monitor covers the left half of it
again, whatever the scale of each monitor. A maximized window is maximized
on its monitor again; a minimized one stays minimized and comes back on its
monitor when you open it. Nothing is brought to the front for this.

A monitor is recognised by the name it gives itself (such as "DELL
U2720Q"). Windows numbers its monitors (`\\.\DISPLAY1` and so on) anew when
they are plugged in again, so the number only decides between two monitors
of the same model, and then their place from the left. A monitor without a
name, like many laptop panels, is recognised by its number.

When the saved monitor is not connected, the window stays where it is: it is
not piled onto the main monitor. Saves keep its saved monitor while that
monitor is unplugged, so the next restore with it plugged in again puts the
window back. Putting the window on another monitor in WindowDeck
replaces the saved monitor. **Restore monitors** turns the step off.

While a group waits for its restore, and during the 5 minutes after it,
saves keep its saved windows, so the scrambled windows of a fresh start never
overwrite the layout they are about to be put back into. Everything else is
saved as normal.

## The Layout page

**Layout** in the settings window (or **Saved window layout** in the
palette) lists everything LayoutKeeper has saved, grouped by app with the
same names as WindowDeck. For each saved window it shows:

- its title (the WindowNamer name, when an open window has one),
- whether it is **open now**, or **closed since** the last day it was seen
  open,
- the monitor chip (Left, Right) when it is not on the main monitor,
- the virtual desktop it comes back to, in a dropdown, and
- **Forget**, for a closed window. An open window is saved again at once, so
  forgetting it would do nothing; the button is off for it.

Choosing another desktop saves it at once and applies at the next restore. If
the window is open, it also moves there now, the same way **Move to desktop**
does in the strip. A window saved on a desktop that has since been removed
shows **desktop removed** in amber. A restore leaves such a window where it
is, and says so in the log; pick a desktop to fix the entry.

The header has **Restore now** (the same as `Win+Alt+L`), **Save now** (the
same as `Win+Alt+J`) and the time of the last save. The list refreshes every
two seconds while the page is open.

### Recent activity

Under the list, **Recent activity** shows the last 200 lines LayoutKeeper
wrote to `wincraft.log`, newest first. The filter box keeps the lines that
contain its text. The list reads the log again every few seconds while the
page is open, on a thread of its own, so the page never waits for the disk.
**Refresh** reads it now, and **Open log file** opens the whole log in
Notepad. Each start of WinCraft begins a new log and keeps the one before
as `wincraft.prev.log` next to it, so the lines of the last restore are
still there after the next restart or reboot.

### For agents

The `wincraft` command does what the page does, where no window moves:

```
wincraft layout list
wincraft layout save
wincraft layout forget notes-1a2b3c
wincraft layout desktop "Weekly plan" "Desktop 2"
```

`layout list` gives each saved window an id, and has the last lines of the
recent activity. A title works too when only one saved window has it. Only a
closed window can be forgotten or get another desktop. Each change shows a
notice with **Undo**, which puts back what was saved before. After a `layout
save` that lasts only until LayoutKeeper's next save of its own, every 30
seconds by default. `layout save` is
refused during a restore, and while LayoutKeeper keeps the layout from before
an app closed its windows or restarted. Restoring the layout moves your
windows, so agents cannot do it.

## Windows with the same title

A restore tells the windows of an app apart by their titles. When two or more
windows of one app have the same title (capitals and the spaces around do not
count, and a name given with WindowNamer is the title), they cannot be told
apart. Both WindowDeck and the Layout page mark them with an amber
**Same title** chip. Its tooltip says "Restores cannot tell these windows
apart. Give one a name." On a strip card, clicking the chip opens WindowNamer's
rename box for that window. On the Layout page an open window has a
**Rename...** button next to the chip. Windows of different apps with the
same title are not marked.

The log notes which windows share a title the first time it happens and
whenever the set changes, never at every save.

## Naming windows

Chrome can give a window a name: right-click the tab strip and choose
**Name window…**. A named window keeps the same title whatever tab is open,
which is the surest way for LayoutKeeper to recognise it after a restart.
Unnamed windows are recognised by title and position, which works less well
when many windows are maximized. An app with a single window in its taskbar
group, such as Telegram whose title shows the open chat, is recognised by
being the only one.

## Virtual desktops

Windows lets a program read which desktop any window is on, but only lets it
move its own windows. To move other apps' windows, LayoutKeeper uses the same
undocumented interfaces as
[MScholtes' VirtualDesktop](https://github.com/MScholtes/VirtualDesktop)
(MIT), for Windows 11 24H2 and later. Microsoft changes them between builds,
so LayoutKeeper checks them against the desktop list in the registry the
first time it needs them. If anything does not match, desktop moves are off
for the session, the plugin page says why, and everything else still works.

## Taskbar order

Windows has no setting for the order of thumbnails inside a taskbar group,
and no way to read it. LayoutKeeper keeps its own list of the wanted order for
each taskbar group and makes the taskbar match it. New windows join at the end, as
Windows adds them; a window that stays closed for one save interval is
dropped from the list.

When Explorer restarts (it rebuilds every taskbar button in its own order),
LayoutKeeper waits 5 seconds for the taskbar to come back and puts each
group's order back on the desktop you are on. It tries once more at 15
seconds if the taskbar was slow or more windows had appeared. It restores
nothing else and moves no window. Groups the crash guard holds are left
alone, and a test instance does nothing.

### When the saved order is not what the taskbar shows

The saved order is that list, never a reading of the taskbar. With taskbar
buttons shown only for the desktop you are on (the Windows default), what
matters is the order inside each desktop, and the list keeps it as long as
the buttons change only by windows opening and closing, which LayoutKeeper
sees, and by WinCraft itself. The list and the taskbar differ in these
cases, and a restore then puts back the list, not what was on screen:

- **A window that comes back within one save interval** (30 seconds by
  default), for example a Chrome window closed and reopened at once, or all
  of Chrome's windows after a browser restart. Windows gives it a new button
  at the end of the group; LayoutKeeper recognises it and keeps its old
  place, on purpose, so a browser restart does not scramble the saved order.
- **Several new windows at once.** LayoutKeeper adds them from the back
  window to the front one; Windows adds them in the order they opened,
  which cannot be read.
- **A new order for another desktop, made in WindowDeck.** It is saved at
  once but reaches that desktop's buttons only at the next restore (see
  WindowDeck's page).
- **Explorer restarting**, which rebuilds every button in its own order
  (LayoutKeeper puts its list back a few seconds later, as described above,
  but not for other desktops), and
  changes made inside Explorer by other tools, such as the Windhawk mod
  "Taskbar Thumbnail Reorder".
- **A window moved to another desktop without WinCraft**, in Task View for
  example, if Windows gives it a new button there; this has not been
  measured.

After a restore the log lists, for each app and each desktop, WinCraft's
order that was put back and the windows on that desktop ("WinCraft's order
for Chrome on Home (its own list, not read from the taskbar)"). It shows
whether a window did not reach its desktop. It cannot show a button that
the taskbar left in another place; only the taskbar itself shows that.

### Groups

Windows groups taskbar buttons by app, not by program: Chrome's installed web
apps (Gemini, for example) get buttons of their own, next to Chrome's. They
do because each window carries an app ID, and LayoutKeeper groups windows by
that same ID, so each taskbar group keeps its own order. A window without an
ID is grouped by its program's path, as Windows does. **Programs** and
**Never touch** take exe names, so `chrome.exe` covers Chrome and all its web
apps. A group is named by the app's own name ("Telegram", "Claude"), else
the description in its program file, else the file name.

### WindowDeck

The strip that shows every window of an app above the taskbar, to drag
them into order, to another desktop or to another monitor, is the plugin
**WindowDeck** (see its own page). It shows the windows LayoutKeeper
sees, so it needs LayoutKeeper on. A change made there goes through
LayoutKeeper: the new order goes to the taskbar and is saved at once.

### Without the mouse

Without the mouse, bring a window to the front and press **Move window
left in taskbar** or **Move window right in taskbar**. The group's thumbnails
are rebuilt in the new order, which is visible for a moment.

The taskbar shows one desktop's windows at a time, so a move swaps the window
with its neighbour on the same desktop. Windows cannot rebuild a button
without also bringing its window to the current desktop, so a move only
rebuilds the buttons of the desktop you are on. A restore rebuilds them all
and then sends every window back to its desktop.

### Why not drag in the taskbar itself

The mouse way to reorder is WindowDeck. Dragging a thumbnail
inside the taskbar's own flyout is not possible from outside Explorer on
Windows 11 24H2: the flyout exposes no accessible thumbnail items, so another
program cannot tell which thumbnail is under the pointer (probed on
2026-09-25). The Windhawk mod "Taskbar Thumbnail Reorder" still works for
reordering by hand, but it changes the order inside Explorer where WinCraft
cannot see it, so the next restore replaces its changes with LayoutKeeper's
saved order.

## Hotkeys

| Action | Default |
|---|---|
| Restore layout | `Win+Alt+L` |
| Save layout now | `Win+Alt+J` |
| Move window left in taskbar | `Win+Alt+[` |
| Move window right in taskbar | `Win+Alt+]` |

## Settings

| Setting | Default | Meaning |
|---|---|---|
| Programs | `*` | `*` for every app, or exe names separated by commas. |
| Never touch | (empty) | Exe names to leave alone, separated by commas. Windows' helper processes are always left alone. |
| Restore on start | on | After you sign in to Windows, restore once the windows have settled. Only a start within 15 minutes of signing in restores (the time is the logon time of your Windows session, so fast startup does not fool it). A later start, such as after an update or a restart of WinCraft, restores nothing and shows no panel; the log says why. **Restore now** and `Win+Alt+L` work at any time. |
| Wait for windows (seconds) | 3 | How long a group's window count must hold still before its taskbar order is put back. Windows are placed on their monitor and desktop at once, whatever this says. |
| Wait for apps to open (minutes) | 30 | How long to wait for an app that has opened no window yet. |
| Save every (seconds) | 30 | How often the layout is saved when it changed. |
| Show restore progress | on | The please-wait panel and the tray tooltip while windows are put back. |
| Offer to put windows back after an app restarts | on | When an app such as Chrome closes and opens all its windows again, WinCraft shows a notice with a **Restore old order** button. Nothing moves until you click it. |
| Restore which window is in front | on | Also restore the front-to-back order. |
| Restore monitors | on | Also move each window back to its saved monitor; a window whose monitor is not connected stays where it is. |
