# Claude Design fetch record

Project: "Wincraft Windows Utilities Design" (design project)
Id: 2799b359-d98e-4741-afbe-67e08618bcf1
Link: https://claude.ai/design/p/2799b359-d98e-4741-afbe-67e08618bcf1

## 2026-10-17

Fetched (read-only, byte for byte):
- `design_handoff_arrange_strip/README.md` (≈5.4 KB) — new: spec for the Arrange strip grouped by monitor and desktop.
- `design_handoff_arrange_strip/Arrange Strip.dc.html` (≈11 KB) — new: visual reference, dark + light artboards.

Left out:
- `_ds/…`, `support.js`, the `design_handoff_*/_ds` copies — the Classical design-system bundle the page needs to render; not needed for the spec.
- `design_handoff_wincraft_ui/*`, `WinCraft Handout*.dc.html` — handouts 1 and 2, already received as zips on 2026-09-24/25 (`Wincraft Windows Utilities Design*.zip`) and built.
- `uploads/*.png` — two pasted screenshots (binary), not needed.

## 2026-10-17 (evening)

Fetched (read-only):
- `design_handoff_wincraft_ui/README.md` (≈14 KB) — changed since handout 2: section 4.1 now says
  "Fuzzy query: highlight only the main run — the first contiguous match of ≥ 3 characters — in
  accent colour, no underline. Scattered single-character hits stay plain text." Built in 0.16.1
  (`fuzzy::main_run`); queries shorter than 3 letters highlight when the whole query is unbroken.
  Not copied byte for byte this time: only the changed bullet matters, and the full README is in
  the project.

## 2026-10-25

Read (read-only); not copied byte for byte — the substance went into plan files:
- `Plugins Grid.dc.html` — new: option 3a, Plugins and Plugin Store as a tile grid with optional
  plugin thumbnails, dark + light. User chose to build it → `~/.claude/plans/wincraft-plugins-grid.md`.
- `Arrange Strip Width Options.dc.html` — new: "Turn 2", column widths 2a / 2b (recommended) / 2c.
  User chose 2b → `~/.claude/plans/wincraft-strip-widths.md`.

Seen, not read:
- `Plugins Grid Options.dc.html` (the variants behind 3a), `Match Highlight Options.dc.html`
  (likely the source of the 0.16.1 highlight change), root `Arrange Strip.dc.html` (copy of the
  handout page), 4 new `uploads/*.png` screenshots.

## 2026-10-25 (later)

Read (read-only); not copied byte for byte — the substance went into a plan file:
- `Arrange Strip.dc.html` — changed by the user: the primary monitor's column now shows
  "ghosts" for windows on other monitors at their taskbar position (84 px, edge strip with
  arrow + monitor name, faded picture, number, title), and the column width cap became
  "min(content, proportional share)". The user said this page is the chosen version
  → `~/.claude/plans/wincraft-strip-ghosts.md`.
- `Arrange Strip Ghost Options.dc.html` — new: the variants (4a–4c, 5a–5c) behind it. The user
  said not to build from this page.

Seen, not read:
- `uploads/pasted-1792950433432-0.png` — a new pasted screenshot (binary), not needed.

## 2026-10-25 (night)

Read (read-only); substance went into plan files:
- `Arrange Strip.dc.html` — changed again: new ghost layout (20 px name strip with monitor pill,
  vertical title, number chip; full-height picture) → `wincraft-strip-ghosts.md` "Update 2".
- `WinCraft Themes.dc.html` — new: five themes (Classic default, Fluent, Terminal, Paper, High
  contrast) with all token values → `~/.claude/plans/wincraft-themes.md`. User chose tiles with
  live hover preview instead of the page's dropdown; Fluent in step 2.

Seen, not read: `Palette Main View*.dc.html` (4 pages), `Palette Suggestions.dc.html`, new uploads.

## 2026-10-26

Read (read-only); substance went into a plan file:
- `Keyboard Shortcuts.dc.html` — new: the shortcuts editor (search, search by keys, chips, grouped
  list, recording with chords, four checks, Reset all, palette "Change shortcut…")
  → `~/.claude/plans/wincraft-shortcuts-editor.md` (replaces wincraft-chords.md as the build plan).

- `QuickJump.dc.html` — new, read later the same day: strips, notices, pin list, details,
  picker, palette → `~/.claude/plans/wincraft-quickjump.md`.

- `Palette Main View.dc.html` (6a base) and `Palette Main View v2.dc.html` (6a + eight additions) —
  read 2026-10-26 → `~/.claude/plans/wincraft-palette-v2.md`. Ask AI changed to "open the AI website"
  (Principle 5); currency conversion dropped by the user.

## 2026-10-26 (later)

Read: `design_handoff_arrange_strip/README.md` — Badge layout (chips on the thumbnail, icons on narrow cards) → built in 0.20.19; Compact view reorder (header, button, hints, card with title row first and thumbnail last) → being built. The README still says compact = exactly 1 window; the user decided 1 or 2 (override list).
- Same day: README "Monitor column" rewritten — one row first (content counts ghosts, real card widths; spare to the last column), else the widest content takes 1fr. Being built.

## 2026-10-26
- `Plugins Grid v2.dc.html` (~17 KB): option 1a for Plugins and Plugin Store. Not copied; substance in ~/.claude/plans/wincraft-plugins-grid-1a.md.

## 2026-10-26 (2)
- `design_handoff_hotkey_editor/README.md` (~2.6 KB): hotkey editor dialog, option 1c. Page `Hotkey Editor Options.dc.html` not fetched (README is the spec).

## 2026-10-27
- `About Updates.dc.html` (~8 KB): About page with Updates on top, one state-following button, no-wrap rule. Not copied; substance in ~/.claude/plans/wincraft-about-updates.md.

## 2026-10-27 (2)
- `design_handoff_arrange_strip/README.md` (~14 KB): Footer section gained Ctrl+H to hide/show the hint strip (setting showHints, default on; "Ctrl + H Hints" in the header while hidden; last chip "Ctrl + H Hide hints"). Being built. The README's older footer key list stays overridden by the overrides table (Ctrl+arrows, Ctrl+W, Ctrl+N, F2).

## 2026-10-27 (3)
- `Shortcut Detector.dc.html` (~11 KB): new page, first fetch. A redesign of the ShortcutDetector window in the WinCraft look (today it is plain Win32 controls). Copied to design/claude-design/ (first pull with copies in git); build plan `wincraft-shortcut-detector.md`. The copies moved here from the git-ignored _dev_docs/claude-design/ the same day; design_handoff_arrange_strip/ is the 2026-10-26 copy and is refreshed at its next pull.

## 2026-10-28
- `design_handoff_quickactions_toggles/README.md` (2490 bytes): new. Toggle rows in the palette: state tile + title + state line + switch ("Chosen", b + a), the eight toggle commands with icons, tile colours and state wording, the "Show Desktop Icons" rename, and three rules (real state read on each palette open; Always on Top with no window says "No window selected"; unreadable state says "State unknown", no switch).
- `design_handoff_quickactions_toggles/Toggle States Options.dc.html` (14720 bytes): new, the options page (a, b, c per toggle plus the Chosen block).
- Left out: `support.js` (renderer), `_ds/` bundles, `uploads/`. Other pages unchanged since their last pull were not fetched (this pull is narrowed to the new handoff).

## 2026-10-28 (2)
- `Update Available Options.dc.html` (18603 bytes): new, first fetch. How the palette tells the user an update is ready. Chosen: 1b "Pinned at the top", drawn in two states: on open (an "Update ready" group with one framed row above Recent, not selected; Enter still runs the top recent item; footer "↵ Switch · ↑ Select update") and after ↑ (the update row selected, Enter button "Update", inspector with old → new version, What's new, Update now / Open release page / Change hotkey; footer "↵ Update · ↑↓ Move · Ctrl+Del Hide until next version"). 1a (the row itself) and 1c (a footer button, Ctrl+U) are the options not chosen.
- Left out: `support.js`, `_ds/` bundles, `uploads/`. Other pages were not fetched (this pull is narrowed to this page).

## 2026-11-01
- `Open or Switch Options.dc.html` (41974 bytes): new, first fetch. When an app the user types is already running, Enter still opens a new instance and Shift+↵ switches to its most recent window. Round 1: 1a (running windows nested under the best-match row) chosen over 1b (list in the inspector) and 1c (a second "N open" button that drills in). Round 2, apps with many windows, all on 1a: 2a (3 recent + "N more" row that expands in place to 8 scrolling rows), 2b ("Show all N windows" opens an app-only list you can filter), 2c (a second typed word filters window titles, "note rel"). Shared rules: window rows show only the title; desktop, monitor and process go to the inspector; Alt+1–9 on the first nine windows; the inspector shows "N windows on M desktops" with a bar per desktop; Ctrl+D groups windows by desktop. Still open in the design: the pick between 2a, 2b, 2c (or 2a + 2c), and real window titles in place of placeholders.
- Not built in code yet: palette app rows only open a new instance today.
- Left out: `support.js`, `_ds/` bundles, `uploads/`. Other pages were not fetched (this pull is narrowed to this page).

## 2026-11-01 (2)
- `Open or Switch Options.dc.html` (43958 bytes): changed. New option 3a at the top, "Final: expand in place + keep typing to narrow (2a + 2c)", in four states: collapsed with a "12 more windows" row (subtitle "Enter to expand · or keep typing to filter"), expanded in place (8 rows, scrolls, PgUp/PgDn), filtered by a second word in either state, and Ctrl+D by desktop. Rules: Shift+↵ goes to the top match while a filter is on; Alt+1–9 follow the order on screen after filtering. The design session said a final check was still running when this was pulled.

## 2026-11-05
- `Chord Tip Options.dc.html` (11580 bytes): new, first fetch. A small tip while a chord waits for its next key (Win+` in the sketch). Chosen: 5b "Next keys, empty keycap": the keys so far, an empty dashed keycap with three moving dots, Esc Cancel, then two columns of the keys that can follow (from the registered chord commands, so plugins show up too), and a 3 s countdown bar. 620 wide, bottom centre of the monitor with the mouse pointer, 24 px above the taskbar, shown 150 ms after the first key, never takes focus. Closing states: Matched (600 ms, then 150 ms fade), "Nothing assigned to X" (key swallowed, 1.2 s), Cancelled (timeout or Esc, 600 ms). 5a (waiting line only) not chosen. The key list in the sketch is a placeholder.
- `Quick Access Options.dc.html` (13428 bytes): new, first fetch. The pinned-windows window as cards in the window-deck style. 4a (rows of 4, keycap under each card, pin order, gaps close), 4b (3 larger cards per row, large numeral), 4c (fixed slots 1–9 with dashed empty slots). The design has not chosen; the user chose 4a in chat on 2026-11-05.
- Left out: `support.js`, `_ds/` bundles, `uploads/`. Other pages were not fetched (this pull is narrowed to these two pages).

## 2026-11-06
The design session's own record (`github.md`, last sync 2026-11-05T23:52Z) says it brought the CODE-CHANGES entries of 2026-10-27 to 2026-11-06 into the design.
- `Window Hint.dc.html` (14031 bytes): new. Glow and pill after a QuickJump jump to another monitor, light and dark, timing, rules.
- `QuickJump v2.dc.html` (34797 bytes): new. Ordered list of up to ten, keys after Win+`, Quick access 4a as built (shared picture scale, two-card minimum width, empty state, F2 details), notices, settings, palette rows.
- `Shortcut Manager.dc.html` (23793 bytes): new. The renamed window with the Owner column, the answer line and results for a typed shortcut.
- `Chord Tip Options.dc.html` (23283 bytes): changed. New section 6a, "5b as built, for every chord", with the real key lists and the closing states.
- `Arrange Strip.dc.html` (103243 bytes): first copy of the root page. WindowDeck with the neutral selected ring, Ctrl+M Mark all as seen, 12 px minimum text.
- `Detailed Log.dc.html` (10095 bytes): first copy. Palette toggle row and LOG tag, Settings row, tray item, notice.
- `About Updates.dc.html` (11784 bytes): first copy. Check states including "Could not check", the two update switches, the update panel.
- `Palette Main View v3 Fluent.dc.html` (33595 bytes): first copy. Glass 88 %, 8 px corner on glass, drag to move.
- `Window Deck Options.dc.html` (49837 bytes): first copy. Option 3a, larger thumbnails.
- `design_handoff_window_deck_size/README.md` (1210 bytes): first copy. The 3a sizes and the rollback values.
- `github.md` (2806 bytes) and the project's `CLAUDE.md` (629 bytes), copied as `design-project-notes.md` so that Claude Code does not load it as instructions for this folder.
- Left out: `support.js`, `image-slot.js`, `_ds/` bundles, `uploads/`, `.thumbnail`, and pages not named in the design's sync record.

## 2026-11-07: the project moved into a Design artifact

Standalone Claude Design closes by 2026-12-14. Claude's own migrator
(`artifact-migrator`) moved the whole project to
https://claude.ai/artifact/S5fEimN5sS6oqHgwJVRxPn at 14:27 UTC: 38 of 38
pages "ok", none partial, none left out (its `project/compat.json` report).
All files kept their names, under `project/` (spaces kept): 33 top-level
pages, the 6 `design_handoff_*` folders, the `_ds/` Classical bundle,
`support.js`, `image-slot.js`, `CLAUDE.md`, `github.md` and the 24
`uploads/*.png`. From now on pages are read with the Artifact tool (action
`read`, `path: "project/<page name>"`), not with DesignSync. The old project
id 2799b359-… stays behind the move.

Checked against the moved pages the same day (read-only): the 6 rows of
CODE-CHANGES.md that were "not yet in design". Five are in the design; the
Quick access app icon (2026-11-07) is in except the first-letter tile for an
app with no icon.

## 2026-11-07: Window Deck Few Windows Options

Drawn from this repo's session at the user's request and published to the
design artifact as a new page, then copied here byte for byte:
`Window Deck Few Windows Options.dc.html`. Today, A (grow together), B
(equal tiles) and C (compact cards). The user chose C, with no toolbar on a
monitor that is not the main one, a setting "Show the toolbar on other
monitors" (off by default), and the short header of the compact popup.

## 2026-11-10: Window Deck Drop Gap Options

Drawn by the forked design session ("Design the WindowDeck drop gap") and
copied here byte for byte: `Window Deck Drop Gap Options.dc.html` (144730
bytes, new). While a card is dragged in By monitor, the other cards slide
apart and leave a slot as big as the dragged card; the 2 px accent bar goes
away. The user chose B: fill `text_primary` at 5 % and a 1 px solid ring in
`text_primary` at 35 %, never orange, accent or dashed. A and C stay on the
page for the record.

## 2026-11-11 — Window Deck Claude Status (proposal, written from Claude Code)

`Window Deck Claude Status.dc.html` (74,457 bytes, new; artifact version 17).
A WindowDeck app profile for the Claude desktop app: a status chip on each
card (Waiting in the attention orange, Working with a turning `info` ring,
Idle in grey), an age line with four steps (fresh, cooling after 1 hour,
cold after 1 day, frozen after 3 days), toolbar counters that light up cards
in place (key S), a separate Board view (key B), and a small score for
today. The user's rule: cards are never sorted by status. Waiting for the
user's approval; no code yet.

## 2026-11-11 — Window Deck Claude Status, four styles (artifact version 18)

`Window Deck Claude Status.dc.html` (161,888 bytes, changed). The user asked
for the card look to be a setting: Classic (the first proposal, default) and
three fun styles to study: Quest board (quest tags, a draining wait bar, chat
levels, daily XP), Chat pets (a small face per chat whose mood shows the
status) and Arcade (glowing clocks, combo, a scoreboard). A switch at the top
of the page changes the style; the setting "Claude card style" sits in
Settings › WindowDeck. Waiting for the user's choice; no code yet.

## 2026-11-11 — Window Deck Claude Status: crabs in, Arcade out (artifact version 19)

`Window Deck Claude Status.dc.html` (188269 bytes, changed). The user kept
Classic, Quest board and Chat pets, dropped Arcade, and asked for animated
Claude crabs. Each crab takes its status colour, not Claude's orange, so
orange still means only "wants you". Classic now shows even when the design
viewer drops the default selection of the style switch. The page always
animates the crabs; the legend notes that in the app they stand still when
Windows animations are off.
## 2026-11-11: Window Deck Groups Options

Drawn by the forked design session and published to the design artifact
(version 15), copied here byte for byte: `Window Deck Groups Options.dc.html`
(84166 bytes, new), and an entry for it in the artifact's `compat.json` page
list. Related windows fold into one stack card with one number; the number
opens the group in place and a second number opens one of its windows. The
user's decisions: you make a group yourself (drag onto a card, or Ctrl + G);
a stack look; open in place; groups remembered by window names; a stack
stands with most of its windows; one app per group; closing a stack asks
first. Not built yet.

## 2026-11-11 (later): Window Deck Groups Options, names in a stack

Version 16 of the artifact, copied byte for byte. A closed stack now names
its other windows: up to two lines under the group name, without the start
they share with it, ending in "+N more"; and a numbered list under the stack
while it is selected or under the mouse (user's choice "A + D"). New frame 1b.

## 2026-11-11 (evening): Window Deck Group Opens In Place, options

Version 21 of the artifact, copied byte for byte. A new page for the user's
ask "nothing should jump": today an open group pushes the cards after it
right, wraps the last cards onto a second line and grows the window. Three
options, all drawn on the 11-card Centre row from the user's 0.20.96
screenshot: A cover to the right (window 1 on the stack's place, slides left
at the column end; recommended), B centred on the stack, C a fan on the
stack's place. A "Rules for every option" list. Not picked yet.

## 2026-11-12: ClaudeDeck, a new page

Version 24 of the artifact, copied byte for byte. A new page for the new
standalone plugin ClaudeDeck: a compact list of Claude Code chats in its own
small window (brief of 2026-11-12). The window in dark and light, rows, the
fork tree, groups, the header, mini mode, fading, the hover panel, the menus,
the keyboard, the empty state, the tray count and Settings. Two choices are
shown for the user to pick: the shapes of the 9 status marks (A shapes, B
signs in a box, C short words) and how a fork hangs under its chat (A tree
lines, B indent and a branch mark, C a side rail). Picked by the user on
2026-11-12: A shapes and A tree lines; the rest of the page approved as drawn.

## 2026-11-12 (later): ClaudeDeck, status mark setting

Version 25 of the artifact, copied byte for byte. The user's change: the
status marks get a setting. Settings → ClaudeDeck → "Status mark" with the
choices Shapes (default), Shapes and words, Off. "Shapes and words" puts a
short coloured word after each shape: Approve, Asks, Done, Working, Bg,
Idle, Stopped, Failed, Unknown. Section 1 adds a window in that style;
section 2 shows both styles; the options "Signs in a box" and "Short words"
alone are dropped. The rest is unchanged and approved.

## 2026-11-12 (evening): ClaudeDeck, in line with the released code

Version 29 of the artifact, copied byte for byte (145,504 bytes). Versions
26 to 28 (the homelab servers section, from the ClaudeDeck build session)
are inside it. The user said yes to bringing the page in line with the
ClaudeDeck code of WinCraft 0.20.100 and later. What changed, by section:
the line of text never shows a command ("Waits for your OK to run a
command", "Running a command", "Last: ..."); 5 names the "Chat not found"
stand-in; 6 adds "New group" and the "2 hidden chats" line; 8 gives mini
mode a strip with the Full list button, the fade 3 s and 50 %, the chat
menu "Rename the window…" (F2), the group menu "Fold all groups",
"Unfold all groups", Alt+Up and Alt+Down, and a colour list (No colour,
Blue, Green, Yellow, Red, Grey); 9 numbers the digits from 1 and lists
Home, End, ← →, Ctrl+M; 10 adds the empty list "No chat has a window
open." and drops the number badge on the tray icon (tooltip only); 11 puts
"Also busy on ..." at the start of the line of text and adds an idle
"Remote Control is ready" row. Rows of CODE-CHANGES.md that this covers
are marked "in design", each with what is still not drawn.

## 2026-11-12 (night): ClaudeDeck, icon options

Version 32 of the artifact, copied byte for byte. The user asked for a
ClaudeDeck icon of its own (via the ClaudeDeck coding session). The page
gets section 12, "The ClaudeDeck icon (pick one)": four ideas (A. The list,
B. Amber list, C. A deck of chats, D. A chat bubble), each at 16, 24, 32,
48 and 256 px on a light and a dark taskbar, next to the WinCraft icon.
The SVG sources are in `claudedeck-icon/` (claudedeck-icon-a.svg to -d.svg,
drawn on a 32 px grid), with `make_claudedeck_icons.py`, the script that
writes them and the section. The pick is task 22 in docs/my-tasks.md.
Version 31 was the same section with a two-column layout; version 30 was
another session's change to a different page.

## 2026-11-12 (night, later): ClaudeDeck, the News tab (for approval)

Version 38 of the artifact, copied byte for byte. Asked for by the WinCraft
"CC HomeLab upgrade" chat, with the creator's decisions from its Q&A. The
page gets section 13, "News: the latest replies of every chat (for your
OK)": the News tab dark and light (pinned "Waits for you", then "Last 24
hours" with unseen and seen replies, server chats with the server icon);
the item look as two options (1. rows, recommended; 2. cards); the signals
on the Chats tab (the count on the tab, a dot on rows, the tray tooltip,
a proposal for mini mode); an open item (short, and a long reply cut with
"Show all", recommended, or an inner scroll area); the empty state; the
keyboard; and two proposed extras ("Mark all seen", "Only unseen").
`make_claudedeck_news.py` is the script that wrote the section. Nothing is
built yet: the build waits for the creator's approval.

## 2026-11-12 (night, last): ClaudeDeck, the News tab approved

Version 39 of the artifact, copied byte for byte. The creator approved
section 13 (via the CC HomeLab upgrade chat) and picked: item look 1, rows;
long replies A, cut with "Show all · N lines"; both extras ("Mark all
seen", "Only unseen"); the unseen count in mini mode; the tab count counts
unseen replies only. The picks now carry a "Chosen" chip. New: the "Older"
group below "Last 24 hours", folded at first, unfolded showing each chat's
latest older reply as the same rows (drawn folded and unfolded, and folded
at the end of the main drawings). The section title says "approved
2026-11-12".

## 2026-11-13: ClaudeDeck, News grouped by chat (for approval)

Version 42 of the artifact, copied byte for byte (323 726 bytes). New
section 14, made by `make_claudedeck_news_grouped.py` from version 39. The
creator asked for the News tab grouped by chat: one block per chat with its
name, folder, server and status mark shown once, and each reply as one or
two lines with its time. Option A lists every reply. Option B (recommended)
lists the unseen replies and folds the seen ones into "N earlier replies".
Option B is also drawn unfolded, in light, and with the keyboard focus on a
block line and on a reply. Section 13 is unchanged.

## 2026-11-13 (later): ClaudeDeck, News grouped by chat approved

Version 43 of the artifact, copied byte for byte. The creator picked option
B: unseen replies listed under their chat, seen ones folded into "N earlier
replies". Option B carries the "Chosen" chip, and the section title says
"approved 2026-11-13".

## 2026-11-13 (night): ClaudeDeck, collapse any News chat

Version 45 of the artifact, copied byte for byte. Section 14 gets
"Collapse a chat": the arrow on a block line folds any chat to its block
line alone, read or unread, with the amber count kept; a new reply opens
it again. The arrows of section 14 now point down while any reply shows,
as the code does. The keyboard text says → shows the replies, ← collapses.
This follows the user's request after 0.20.117 (CODE-CHANGES row of
2026-11-13 is now "in design (artifact v45)").

## 2026-11-14: ClaudeDeck, context ring on each chat (for review)

Version 47 of the artifact, copied byte for byte (365106 bytes). New
section 15 "Context ring on each chat", asked by the WinCraft Rust chat:
a 12 px ring per Chats row, 100% = the compaction point (777k on this PC),
bands grey under 15%, green 15-45%, amber 45-75%, red over 75%, track
only when the size is not known. Two placements, A (before the time,
recommended) and B (after the model name), in dark and light, and the
hover panel's new "Context 318k of 777k (41%) · compacted 2 times" line.
Not built yet. Made by make_claudedeck_context_ring.py from version 45.

## 2026-11-18: ClaudeDeck, tokens per chat (options to pick)

Version 50 of the artifact, copied byte for byte (441955 bytes). New
section 16 "Tokens per chat", asked by the WinCraft Rust chat: the Stats
tab and the row token bar as 0.20.135 draws them, then four options for
the Top chats graph (A1 bars split by model, recommended; A2 tiles; A3 a
ranked list with 7 days per chat; A4 a donut) and four for the mark on
each Chats row (B1 share chip; B2 7-day mini chart; B3 signal bars;
B4 a faint fill behind the row, recommended), each in dark and light.
Made by make_claudedeck_tokens.py from version 47.

## 2026-11-18 (later): ClaudeDeck, tokens per chat decided

Version 51 of the artifact, copied byte for byte (452650 bytes). Section
16 gets "Decided 2026-11-18": the Stats tab's Top chats use A1 (bars cut
by model, token count beside the share). The row keeps today's 2 px line
by default; "Token bar" becomes "Token mark" (Line, Fill = B4, Signal
bars = B3, Off) plus "Token mark counts" (Today, The last 7 days).
Ctrl+B turns the mark on and off, Ctrl+Shift+B switches Today and 7 days,
both in the ClaudeDeck window, with two palette commands. Drawn: the
line in both ranges, the Quick settings lines and the Settings rows.

## 2026-11-18 (night): ClaudeDeck, View menu radio dots

Version 52 of the artifact, copied byte for byte (455120 bytes). Section
16 follows 0.20.137: in the gear's View submenu the Token mark styles and
the two Count lines are radio dots (as the Status mark choices), the
Settings heading reads "View", and a new line gives the model colours
(a second model of one family takes info, then danger, then grey; the
Models bar uses the same colours). CODE-CHANGES row of 2026-11-18 (last)
is now "in design (artifact v52, section 16)".

## 2026-11-18 (late night): ClaudeDeck, token mark hotkeys

Version 53 of the artifact, copied byte for byte (455200 bytes). Section
16 follows 0.20.138: Ctrl+B and Ctrl+Shift+B are gone (they went to the
Claude chat input). The hotkey "ClaudeDeck: Token mark on or off" has the
default Win+Alt+Shift+T and shows at the right of the Token mark row in
the View submenu; "ClaudeDeck: Token mark, today or 7 days" has no
default keys, so its grey note is not drawn.

## 2026-11-18 (morning): QuickJump fixed numbers (0.20.139)

Version 54 of the artifact, three pages copied byte for byte.

- `QuickJump v2.dc.html` (57494 bytes). Built on the live page, which was
  newer than the repo copy of 2026-11-06: it also brings the earlier
  design edits (app icon on each card, 14 px detail buttons, section 4b
  on the empty-state shortcut line). New: title "up to ten windows on
  fixed numbers", section 2b (four cards with keycaps 1, 2, 5 and 9; the
  card menu's "Put at number" with all ten numbers; the unpin fade with
  numbers kept), and the keys table and rules for fixed numbers
  (A takes the lowest free number, U frees the number, Ctrl+arrows and
  drag move cards).
- `Quick Access Options.dc.html` (13476 bytes): the 4a rule on numbering
  now points to fixed numbers.
- `ClaudeDeck.dc.html` (456314 bytes): section 8's chat menu gains
  "Give a Quick access number ›", with its submenu drawn (First free
  number, then 1 to 9 and 0 with what holds each; every one can be
  picked). The server chat menu has no such item.

## 2026-11-23: ClaudeDeck, a note on a chat (options)

Version 59 of the artifact, `ClaudeDeck.dc.html` copied byte for byte
(492764 bytes). New section 17, built by `make_claudedeck_notes.py` from
the v54 page: three options for a note on a chat row (A a third line,
recommended; B a chip after the name; C the note in place of the "Last:"
line), dark and light, with a long note and a fork; adding and editing
(Add a note… / Edit the note…, key N, a one-line box, Enter saves, Esc
cancels, a count to 120); removing (Remove the note, a × on hover); the
note in the hover panel only. For the user's pick; nothing is built yet.

## 2026-11-26: ClaudeDeck, groups and cold chats (options)

- Asked by the user on 2026-11-26: set the cold chats apart from the active chats, make them foldable, and split the groups with a line and bigger names.
- Artifact v62. Changed: `ClaudeDeck.dc.html` (530982 bytes), new section 18 "Groups and cold chats: clearer sections (options for review 2026-11-26)".
- Option A (recommended): 14 px group names with a 1 px line above each group; the cold chats in a darker shelf with a foldable "Cold chats" header. Option B: header bands and a centred cold divider.
- Built on the live page (same as the repo copy, sha 64d25f25…) by `make_claudedeck_sections.py`. Waits for the user's pick; no code yet.
- Later on 2026-11-26, artifact v63 (531055 bytes): the user picked Option A ("Option A, approved"). Section 18's heading now says "decided 2026-11-26: Option A"; Option B stays on the page as the option not taken. Ready to build.
- Later on 2026-11-26, artifact v64 (531267 bytes): section 18 matches 0.20.144. The shelf colour is the window colour 29% toward black in dark and 6% in light. The 4 px padding under the shelf is gone. The Servers tab keeps a 24 px Cold chats header with no shelf. The CODE-CHANGES row of 2026-11-26 is marked in design.

## 2026-11-29: ClaudeDeck, search (options)

- Asked by the WinCraft Rust session for the user ("so I can click ctrl+f there and find session I have in mind"), with the user's Q&A decisions of 2026-11-29.
- Artifact v66. Changed: `ClaudeDeck.dc.html` (566401 bytes), new section 19 "Search in ClaudeDeck (options for review 2026-11-29)", built on the v64 page by `make_claudedeck_search.py`.
- Option A (recommended): a 30 px search box under the tabs; a match in a note shows the note line. Option B: the box takes the place of the tabs; a note match shows an "in the note" tag.
- Also drawn: the empty box with the hint "N and 1–9 keep their keys", "no matches", mini mode (opens the full list), and the palette group "ClaudeDeck chats". Waits for the user's pick; no code yet.
- Later on 2026-11-29, artifact v67 (583097 bytes): the user asked for "small search icon but only when it opens it works like option A". Section 19 now starts with a 26 × 24 px magnifier at the right end of the tab bar (tooltip "Search chats (Ctrl+F)", amber while the box is open, a second click closes the box); the open box is Option A. Waits for the user's approval to build.
- Later on 2026-11-29, artifact v68 (583203 bytes): the user approved it ("Approved, build it"). Section 19's heading now says "decided 2026-11-29: a search icon, then Option A". Ready to build.
- 2026-11-29, artifact v69 (583975 bytes): section 19 matches 0.20.147. Changes: square amber behind marked letters; server lines and chats left out while searching; folded forks open, and a fork whose parent does not match moves to the top level; Ctrl+F on another tab switches to Chats; Enter keeps the search open, except from mini mode; palette rows use the window icon or the sparkles mark, underline the typed letters, use "group · status · time", and the palette orders its groups by best match. The CODE-CHANGES row of 2026-11-29 is marked in design.

## 2026-11-29: ClaudeDeck, the cold time setting (0.20.146)

- Artifact v70 (589578 bytes), built from v69 by `make_claudedeck_coldtime.py`. Section 10's settings drawing: "Fold idle chats" plus the number row "Cold after (hours)" (48, with its help line). Section 18: a new part "The cold time is a setting (built in 0.20.146)" with the quick settings row ("Fold chats idle for over 2 days", "… 36 h") and the idle mark stages (cooling until 48 h, cold from 48 h, frozen from 4 days). The CODE-CHANGES row of 2026-11-28 is marked in design.

## 2026-12-02: ClaudeDeck, a notice when a chat needs you (for review)

- Asked by the WinCraft Rust session for the user (approved to design on 2026-12-02). Q&A answers of 2026-12-02: Asks you and Needs approval only; WinCraft's own notice card; quiet when the chat's window is in front, once per question, and during Do not disturb; on by default.
- Artifact v71 (598345 bytes), built from v70 by `make_claudedeck_notice.py`: new section 20 with three cards, the behaviour, the palette command and hotkey, the settings switch "Notify when a chat needs you". Waits for the user's approval.
- Correction: the review page above was artifact v75, not v71 (other pages had new versions in between).
- Later on 2026-12-02 (598401 bytes): the user approved it ("Approved, build it"). Section 20's heading now says "approved 2026-12-02". Ready to build.
- 2026-12-02, artifact v77 (599131 bytes): section 20 matches the build (commit 2c6499e, 0.20.148): fixed help line ending "Needs the Claude Code hook."; the card also closes when the chat's window comes to the front; the "more" words close the card and pick the chat that waited longest; no card for questions from before the start or its first 10 seconds; 12 px from the work area's right and bottom edges; quiet during full-screen, games, presentations, quiet time and with notifications off (the Do not disturb switch itself is not checked yet); no card while ClaudeDeck reads no chats; the palette command and hotkey work with the setting off. The CODE-CHANGES row for it is on the coding branch; the coding session marks it.

## 2026-12-14: ClaudeDeck, an "Always keep" mark

- Asked by the WinCraft Rust session for the user on 2026-12-14 ("I want be able to mark some chats so they never go away from the list"). Q&A answers of 2026-12-14: a grey bookmark after the name; a normal row with an "archived" tag after the Claude app archives it; the menu words "Always keep" / "Stop keeping" with K; Claude app and server chats can be kept (terminal forks cannot).
- Artifact v79 (617204 bytes), built from v77 by `make_claudedeck_keep.py`: new section 21 with the list in dark and light, both menus, the hover panel, and the behaviour. Defaults named on the page: a deleted kept chat keeps its row with a "not found" tag; the palette always lists kept chats; mini mode shows no bookmark.
- Artifact v80 (617233 bytes): the user approved it ("Approved, build it"). The heading now says "approved 2026-12-14". Ready to build.

## 2026-12-14: ClaudeDeck, status marks that move

- Asked by the WinCraft Rust session for the user on 2026-12-14 ("not idle session would have animated statuses"), with the coding session's Q&A: the setting "Animate status marks" (Follow Windows, Always, Never; default Follow Windows); Working keeps its ring, Background turns slowly, Asks you and Needs approval pulse; the other marks stay still.
- Artifact v81 (648459 bytes), built from v80 by `make_claudedeck_motion.py`: new section 22 with live CSS motion, three pulse options (breathe, halo, fade), the frame rates side by side, the list, the setting.
- Artifact v82 (650388 bytes), after the Q&A of 2026-12-14: Option A (breathe: 115% and 60% every 1.2 s), Background one turn in 4 s, 20 frames a second only while a moving mark is in view, mini mode moves too (notice card, tray badge and header counts stay still), the setting under View right after Status mark as drawn.
- Artifact v83 (650415 bytes): the user approved it ("Approved, build it"). Ready to build.

## 2026-12-14: ClaudeDeck, all chats when no chat window is open; sections 21 and 22 match 0.20.150

- Asked by the WinCraft Rust session for the user on 2026-12-14 (with "Only open windows" on, the list was empty after all chat windows closed). Q&A answers of 2026-12-14: a slim info line with no button; mini mode shows all chats with an info icon and tooltip; no sign in the header. The page also says, as a fact, that reopening chat windows cannot be built.
- Artifact v84 (663229 bytes), built from v83 by `make_claudedeck_nowindows.py`: new section 23. Waits for approval.
- Artifact v85 (664300 bytes): the user approved section 23 ("section 23 approved"). Sections 21 and 22 match the build (commits cfb709d and 13fd12e, 0.20.150), made by editing their generators and rebuilding from v77:
  - 21: a kept chat's mark stays real (blue past the cold time, then the snowflake; the drawing shows it); the keep item also on Claude app forks, cold rows and hidden chats; no Show in the Claude app, Quick access or Rename for archived and not-found chats; the not-found hover line and palette suffix; the search hint keeps "N and 1–9"; K works on server chats on both tabs; terminal-only chats cannot be kept, and terminal forks are the only PC chats with a 24 h drop.
  - 22: the setting is never greyed; the server job pulse follows the setting; the hover panel mark moves; the header's Working ring stands still; the breathing uses a cosine curve.
- Artifact v86 (664830 bytes): section 23 notes the build (0.20.151, commit f5f627f, no differences) and adds three details from it: the header counts count all chats shown; hidden chats never count as open windows (all hidden: no fallback, the old text stays); with search open the info line sits under the box, and in mini mode the info icon sits above the news count badge (the window grows 22 px).
- Artifact v87 (667406 bytes): section 8 shows the submenu fix of 0.20.153 (commit f636f83) with two new cards after "Colour of a group": a narrow window where "Move to group" shows ⏵, and the same menu after a click, with the groups under the row, indented, and ⏷. The note says the same works for "Give a Quick access number" and "Colour", a second click folds the items, only a picked item closes the menu, and with room on the right the submenu opens to the side as before. Made by `make_claudedeck_submenu.py` on v86.
- Artifact v88 (678175 bytes): new section 24 "The Waits for you tab (built in 0.20.158)", from the code change of 2026-12-14 (commit 4631f7c; the user chose "build now, tell design after"). Three decks: dark with 6 PC chats (approve, asks, done, the longest wait first) and one server chat with the server icon and name; light; and the empty tab with no count. The tab bar is Chats, Waits for you (amber count in the Asks colour), News, Servers, Stats. Bullets follow docs/ui-map.md "ClaudeDeck: the Waits for you tab". Made by `make_claudedeck_waits.py` on v87.
- Artifact v89 (677787 bytes): section 24's server chat row follows commit 246812e: no server icon; the grey tag after the chat name reads "home2 · main" (just "home2" with no branch, only while Project and branch is on). The bullet says the same. Rebuilt with `make_claudedeck_waits.py` on v87.
- Artifact v93 (707565 bytes): new section 25 "A new ClaudeDeck icon (decided 2026-12-16: Option A, Fanned deck)". Four options (A Fanned deck, B Dark deck, C Chat bubbles, D Amber tile, dark cards) at 16, 24, 32 and 48 px on a light and a dark taskbar, as a palette row and at 128 px. The user picked A on 2026-12-16. It replaces both the palette's sparkles tile and "Amber list" (section 12) everywhere. SVGs in `claudedeck-icon-2/`, rect only on a 32 grid, so `tools/claudedeck-icon.py` can render them. Made by `claudedeck-icon-2/make.py` and `add_section.py` on v89.

## 2026-12-16: ClaudeDeck Favorites, a new page (stage F1, waits for approval)

- Artifact version 1797453438-7f12: new page `ClaudeDeck Favorites.dc.html` (55169 bytes), drawn from the F1 "Favorite chats" Q&A of 2026-12-16. Five sections: the Chats tab with a Favorites group of 4 (dark and light; one favorite with forks unfolded) above two project groups; the right-click menu for a chat, a favorite and a fork ("Add to favorites" / "Remove from favorites" in place of "Pin to the top"); a drag in progress and Alt+↑ before and after, with the numbers following; 12 favorites (9, 0, then no badge); and the build rules. Not yet approved by the user.

## 2026-12-16: Quick Access Letters, a new page (stage Q1, waits for approval)

- Artifact version 1797457844-69bf: new page `Quick Access Letters.dc.html` (19727 bytes), drawn from the Q1 "Letters in Quick access" Q&A of 2026-12-16. Five sections: the Quick access window with a Numbers section and a Letters section (B, C, M, T); the card menu with **Put at letter** and its 6-column letter grid; ClaudeDeck's **Give a Quick access letter**; the Win+` tip and the **Pin this window…** tip with Shift+A, Shift+U and Shift+R (the user chose Shift for Add and Unpin, 2026-12-16); and the build rules. Not yet approved by the user.

## 2026-12-17: ClaudeDeck Chat Icons, a new page (waits for approval)

- Artifact version 1797506985-5791: new page `ClaudeDeck Chat Icons.dc.html` (48719 bytes), from the emoji icon Q&A of 2026-12-17. Four sections: the full list (status mark, emoji, name; group icons, faded inherited icons, forks); mini mode at 52 px with mark plus emoji; the chat and group menus with **Set an icon…** / **Set a group icon…** and the icon window (40 emoji, a box for any emoji); and the build rules. Not yet approved by the user.

## 2026-12-17: Quick Access Compact, a new page (waits for approval)

- Artifact version 1797518988-b4f1: new page `Quick Access Compact.dc.html` (28662 bytes), from the task 93 Q&A of 2026-12-17 (Quick access was taller than the screen). Four sections: the compact window (6 cards in a row, small previews, fits 90 % of the work area); the very full case (previews go away, one line per card, all 36 places fit); **Pin this window…** with the default keys Win+Alt+` and its tip and notices; and the build rules. Not yet approved by the user.

## 2026-12-22, ClaudeDeck is called Fleet

Changed in the Design artifact from here (version 1797898217-107a), copies updated:
- `ClaudeDeck.dc.html`, `ClaudeDeck Chat Icons.dc.html`, `ClaudeDeck Favorites.dc.html`, `Quick Access Letters.dc.html`: the shown name ClaudeDeck is now Fleet (116 places), and the first page says it was called ClaudeDeck before 0.25.0. The page file names, the icon file paths and the layout are unchanged.

## 2026-12-22, Fleet section 26: agents, terminals and the Fleet app

Changed in the Design artifact from here (version 1797937016-51b1), copy updated:
- `ClaudeDeck.dc.html`: new section 26, drawn after the code of 0.27.0. 26a terminal rows, 26b the agent name and the filter **Chats of**, 26c **Connect to Codex**, 26d the texts while WinCraft steps back, 26e the first-start page of the Fleet app. The other sections are unchanged.

## 2026-12-22 (the two-part window)

Changed from this side, in the artifact and in the copy (version `1797947591-ac51`):
- `ClaudeDeck.dc.html` — new section 27, with three options for the page (A, B, C): Fleet maximized with the list at the left
  and a Stats page of the picked session at the right (27a to 27g). Made by
  `make_claudedeck_twopart.py`. Decided by the user in a Q&A; they picked
  option C, work first, on the same day. The copy here is the newest version.

## 2026-12-22 (the old name ClaudeDeck is gone)

Stage D9, step 8. Version `1797949672-2e15` of the artifact:
- `ClaudeDeck.dc.html`, `ClaudeDeck Favorites.dc.html` and `ClaudeDeck Chat Icons.dc.html`
  are now `Fleet.dc.html`, `Fleet Favorites.dc.html` and `Fleet Chat Icons.dc.html`, in the
  artifact, in its page list `compat.json` and here. The sentence "Called ClaudeDeck before"
  is gone. The drawings did not change.
- Here also: the scripts `make_fleet_*.py` and the folders `fleet-icon` and `fleet-icon-2`.
- Entries above this one keep the old names: they are records.

## 2026-12-24 (Update all)

Version `1798124392-7b05` of the artifact:
- `Update Available Options.dc.html`: new drawing 1b·both, the row for both apps. The copy here was older
  than the live page, so it also takes over the live changes (row height, texts of the update check).
- `About Updates.dc.html`: two new steps of the update panel for "Update all".

## 2026-12-25 (the connection to Claude Code)

Version `1798202037-bbe2` of the artifact:
- `Fleet.dc.html`: new part 36f, the notice "Claude's questions do not reach Fleet" and the settings row
  "Connection through WinCraft". Drawn after the app's own test pictures.

## 2026-12-26 (files in a step)

Version `1798279602-b277` of the artifact:
- `Fleet.dc.html`: new part 28g, a file or folder named in a task step is a link, and its box has the button
  "Open". Drawn after the app's own test pictures.

## 2026-12-26 (Open on the main monitor)

Version `1798290249-be26` of the artifact:
- `WinCraft Handout.dc.html`: a new row "Open on the main monitor" under "Palette hotkey" in
  4.2 + 4.3 Settings · General. Edited in the artifact; this folder has no copy of that page.

## 2026-12-26 (tabs for chats and five smaller things)

Version `1798306403-5d81` of the artifact:
- `Fleet.dc.html`: new section 37: tabs, the blue line, `Win+Alt+Z`, the order of the tasks, the right-click menu
  of a file, the place of the notices. Made by `make_fleet_chattabs.py` (run after `ideas`, before `nav`) from
  `pictures/`: the app's own test pictures and parts of `design/fleet/chat-tabs/design.png`.

## 2026-12-26 (the large way back from a task)

Version `1798311635-6255` of the artifact:
- `Fleet.dc.html`: new part 37g, the large button "‹ All tasks"; the titles of 37e and 37f name the released versions.

## 2026-12-27 (new keys)

Version `1798398771-00ca` of the artifact:
- `Fleet.dc.html`: new section 38: the quick jump `Ctrl+P`, the list of keys `F1`, `Ctrl` with the arrows, `F8`, `F11`.
