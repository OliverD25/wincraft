# Roadmap: WinCraft

Project: WinCraft
Current stage: A2: MCP tools (Agent-first, not planned yet); D11: One chat app (Deck app); D15: Inbox and one list (Deck app)
Notion card: none
Board: none
Updated: 2026-12-31

Stages are rough drafts: no tasks, no cards. A stage is planned in detail only
when the user says "plan stage N". See the projects-roadmap skill.

Track: Agent-first. The creator decided on 2026-12-15 that agents and AI must
be able to change anything in WinCraft. The gap report is
[agent-first-gaps.md](agent-first-gaps.md): about 250 actions, none fully
agent-ready on 2026-12-15.

## Goal plans

No active goal plan.

Last closed: ✅ G1 'Fleet is fast and stays fast' · 2026-12-24 to 2026-12-31 · [plan](goal-plans/2026-12-24-g1-fleet-is-fast.md)

# Track 1: Agent-first

## Stage A2: MCP tools

Status: current (not planned yet: it waits for "plan stage A2")
Size: M
Goal: an AI chat changes WinCraft through MCP tools that call the same door as the CLI.
Scope:
- `wincraft --mcp`: a stdio MCP server in the same exe, no network port (Principle 5, Free and light)
- one tool per registry entry, generated, plus `describe`
- a parity test: every CLI command has its MCP tool
- a new crate for MCP only after the creator's yes (Principle 5)
Done when:
- Claude Code connects to `wincraft --mcp` and changes a hotkey with a tool call
- the parity test passes
Links:

## Stage A3: Reads for every screen

Status: draft
Size: M
Goal: an agent reads, as JSON, everything a person sees in WinCraft's windows.
Scope:
- ClaudeDeck chats, groups, waits and stats
- WindowDeck windows and arrangements, LayoutKeeper layouts
- updates, plugins and their state, hotkey verdicts
- screen-only actions of ClaudeDeck and WindowDeck moved to the host so the door reaches them
Done when:
- every screen in docs/ui-map.md has a read command
- the screen-only actions in the gap report have commands
Links:

## Stage A4: Owner queue and secrets

Status: draft
Size: M
Goal: risky actions wait for the creator, and secrets never reach an agent.
Scope:
- Bitwarden: agents may only lock and sync; copy, show and unlock stay for the person
- answering a Claude approval or question from an agent goes to an owner queue
- `exceptions list` / `exceptions resolve`, shown in WinCraft
- actions that close or move windows are high risk by default (Principle 1, Never surprise the user)
Done when:
- a high-risk command through the door lands in the queue and runs only after the creator's click
- no command returns a secret, checked by a test
Links:

# Track 2: Deck app

The creator decided on 2026-12-22 that the deck (ClaudeDeck today) becomes an
app of its own: for any coding agent, for terminal sessions too, and later for
Linux and macOS. It stays in this one repository. On 2026-12-23 the creator
decided that Fleet becomes the only app with the chat list (stage D11): the list
goes from WinCraft, which keeps only its links to Fleet. Two repositories are looked at again only
when the deck has its own contributors, or when its releases block WinCraft's.

Each stage's plan is adjusted after the stage before it is done, before its
first task (the creator, 2026-12-22). How Fleet and WinCraft relate:
[fleet/relation.md](fleet/relation.md). Fleet has its own
constitution, adopted 2026-12-22: [fleet/CONSTITUTION.md](fleet/CONSTITUTION.md).

## Stage D11: One chat app

Status: current (planned 2026-12-23 on the creator's word, after a Q&A)
Size: M
Goal: Fleet is the only app with the chat list; WinCraft only links to it.
Scope:
- Fleet gives a chat its QuickJump number or letter, through WinCraft
- WinCraft's own list is off; its hotkey and commands open or install Fleet
- one switch brings WinCraft's list back while Fleet is new
- later the list and that switch go from WinCraft
- WindowDeck's cards keep the state of each chat
Done when:
- ✅ a chat gets and loses its number in Fleet, and `` Win+` `` with that number opens it (met 2026-12-24: the creator gave a number and opened the chat with it, test task 120, steps 9 and 10; losing it is proven by tests only: src/plugins/fleet/tests/drop.rs, src/plugins/quick_jump/pins.rs)
- ✅ after the update WinCraft shows no list of its own, says so once, and `Win+Alt+X` opens Fleet (met 2026-12-24: test task 120, step 11, on 0.35.1; the one notice: src/core/host/tests/list_off.rs)
- ✅ the switch brings WinCraft's list back with everything that was in it (met 2026-12-23: tools/two-apps-test.ps1, steps "list on" and "killed, list on", with the real programs; src/core/host/tests/list_off.rs)
- after 14 days in which nothing removed Fleet from the creator's PC, the list is gone from WinCraft
Links: plan [roadmap/stage-D11-one-chat-app.md](roadmap/stage-D11-one-chat-app.md)

## Stage D15: Inbox and one list

Status: current (added and planned 2026-12-30 on the creator's click, after a Q&A)
Size: M
Goal: Fleet's list reads like a messenger, and one Inbox holds all that needs the creator.
Scope:
- one tab Inbox in place of Waits for you and News
- the newest message on top; Favorites and own groups above; no Cold chats
- active sub-sessions as thin lines, all of the picked chat's own at the right
- each sub-session can be shown or hidden by hand
- Claude Projects in a tab of their own
Done when:
- the creator finds all questions and new replies in the Inbox, and opens a sub-session with the keyboard alone (test task)
- ✅ a sub-session shown or hidden by hand stays so after a restart (met 2026-12-31: tests of the saved choice; public in Fleet 0.27.0)
- ✅ the first start moves no chat out of the creator's own groups or Favorites (met 2026-12-31: the creator's first start of 0.28.0; all 7 own groups are the same as before, chat by chat, and all 9 Favorites are there)
- ✅ the limits of tools/fleet-limits.json hold with 200 chats (met 2026-12-31: the full check and the release of Fleet 0.27.0)
Links: plan [roadmap/stage-D15-inbox-and-one-list.md](roadmap/stage-D15-inbox-and-one-list.md)

## Stage D7: Your own plugins

Status: planned
Size: L
Goal: a user's own coding agent writes a Fleet plugin from a short description.
Scope:
- a plugin is one text file; Fleet loads it when it is saved, with no build tools (principle 4)
- walls: a plugin touches only the files, programs and sites the user allowed
- a slow or broken plugin is stopped, and Fleet says which one and why
- a plugin never acts on an agent by itself (principle 1)
- a guide written for agents, a working example, and one command that checks a plugin
- the script engine inside Fleet is a new dependency: compare the choices and ask the creator first
Done when:
- an agent that has only the guide writes a plugin that works
- a plugin that hangs does not slow the list down
- a plugin cannot read a file the user did not allow
Links: [Fleet's constitution](fleet/CONSTITUTION.md)

## Stage D5: Linux and macOS

Status: planned (draft)
Size: L
Goal: the deck app works on Linux, then on macOS.
Scope:
- starts only if stage D4 brings users
- windows, tray, hotkeys and notices for each system
- a Mac for testing, and an Apple developer account (paid, needs the creator's yes)
Done when:
- the same list and statuses work on both systems
Links: plan [roadmap/stage-D5-linux-and-macos.md](roadmap/stage-D5-linux-and-macos.md)

## Finished stages

### Stage D14: Tabs for chats

Status: done 2026-12-30 (all 4 points ticked; planned 2026-12-26 on the creator's click, after a Q&A; released in Fleet 0.20.0)
Size: S
Goal: the creator keeps several chats open in Fleet and goes between them with Ctrl+Tab, as in VS Code.
Scope:
- a row of tabs over the right part, one tab for each chat
- a preview tab for a pick, so the row does not fill by itself
- Ctrl+Tab with the tab used last first, Ctrl+W and Ctrl+Shift+T
- the tabs are back after a restart
- a frame round Fleet and round any window that WinCraft keeps on top
Done when:
- ✅ the creator works with three or more tabs and goes between them with the keyboard alone (met 2026-12-30: the creator's test 131, steps 1-3, on Fleet 0.25.1)
- ✅ after a restart of Fleet the kept tabs are back in the same order (met 2026-12-26: `chat_tabs/tests/store.rs::the_kept_tabs_come_back_with_their_pages_and_the_picked_one`, in Fleet 0.20.0)
- ✅ twenty tabs stay inside the limits of tools/fleet-limits.json (met 2026-12-26: the limits test opens twenty tabs first; Fleet 0.20.0 holds all 13 limits, Ctrl+Tab 24 ms of 50, memory 208 MB of 220)
- ✅ the creator sees at a glance which window is always on top (met 2026-12-30: the creator's test 131, steps 10-11)
Links: plan [roadmap/stage-D14-chat-tabs.md](roadmap/stage-D14-chat-tabs.md), design [design.png](../design/fleet/chat-tabs/design.png)

### Stage D10: Work through your tasks in Fleet

Status: done 2026-12-27 (all 4 points ticked; planned 2026-12-22 on the creator's word, after a Q&A; released in WinCraft 0.33.1 and Fleet 0.7.1; text size, remark button and Ctrl+1/Ctrl+2 in 0.35.0 and 0.9.0)
Size: M
Goal: the creator does a project's tasks step by step in Fleet and always knows the step they are on.
Scope:
- a second page in the right part, Tasks: all tasks of the project, and one task with its steps
- ticks by mouse and keyboard, kept in the task file and in Fleet
- a note for a step that looks wrong, and a report for the project's chat at the end
- how old the list is, an icon that reads it again, and a button that asks an agent to check it
- the same for agents, by command
Done when:
- ✅ a task is done from the first step to the report with the keyboard alone, and with the mouse alone (met 2026-12-27: the creator's test 126, all 10 steps)
- ✅ after a restart of Fleet, Continue opens the same step (met 2026-12-23: the creator's test 119, step 4; Fleet was restarted at 01:56 between the ticks)
- ✅ a tick changes one box of the task file and nothing else, also when an agent changed the file meanwhile (met 2026-12-22: the tests in src/plugins/fleet/tasks/tick/tests.rs)
- ✅ the creator did three real tasks in Fleet without opening VS Code (met 2026-12-23: my-tasks 113, 119 and 107)
Links: plan [roadmap/stage-D10-task-walk.md](roadmap/stage-D10-task-walk.md), design [design.png](../design/fleet/task-walk/design.png), [Fleet's constitution](fleet/CONSTITUTION.md)

### Stage D6: Fast

Status: done 2026-12-24 (planned 2026-12-22; released in Fleet 0.18.0; all 3 points ticked)
Size: M
Goal: Fleet answers at once, and a test keeps it so.
Scope:
- measure Fleet first: the start, opening the window, a key press, a refresh of the list, and memory (the app used about 420 MB on the creator's PC on 2026-12-22)
- one file with the limits; a limit may only get stricter (Fleet's constitution, principle 3)
- the list shows what it knows and never waits for a file, the network or a server
- bring the memory down
Done when:
- ✅ the limits file exists, and its numbers come from measurements (met 2026-12-24: `tools/fleet-limits.json`)
- ✅ a test checks every limit before each release (met 2026-12-24: `tools/fleet-limits.ps1`, run by the full check and by the release script)
- ✅ Fleet stays within all limits with 200 chats (met 2026-12-24: `tools/fleet-limits.ps1` on the published Fleet 0.18.0)
Links: [Fleet's constitution](fleet/CONSTITUTION.md)

### Stage D13: More in one view

Status: done 2026-12-24 (released in Fleet 0.13.0 to 0.18.0; all 5 points ticked). Added 2026-12-23 on the creator's click; the design pages 31 to 34 were approved
Size: L
Goal: the creator sees more of their work in Fleet at once: more chats, the sub-sessions they forgot, and the project's roadmap.
Scope:
- more rows in the left part: the tabs in the title bar, lower group names, one line for the servers, one line for "Cold chats" and "Add a chat"
- a switch "One line for each chat", off for a new user
- a Notion link in "About" on the page Stats, for a project that has a desk
- sub-sessions that are not in Fleet: a line under the main chat, a page Sessions at the right, one line for the forgotten ones
- a page Roadmap at the right, drawn from the project's own files: stages, goal, points, work now
Done when:
- ✅ the creator's 24 chats, 4 groups and 3 servers fit in about 1020 px, and in about 730 px with one line for each chat (met 2026-12-24: 1018 px and 730 px in the test `more_rows`, Fleet 0.13.0)
- ✅ a click on the Notion link opens the desk, and a project without a desk has no such line (met 2026-12-24: the creator clicked it and the log shows the opened desk; the test `two_parts` covers a project without one; Fleet 0.14.2)
- ✅ the creator finds a sub-session that was not in Fleet, adds it with one click, and nothing joined the list by itself (met 2026-12-24: the creator did it, task 121 steps 6 to 9, Fleet 0.14.2)
- ✅ the page Roadmap shows the same stages, points and tasks as the files of three of the creator's projects (met 2026-12-24: compared with a separate script on 26 real files; 23 were equal, and the 3 differences were explained, Fleet 0.14.0)
- ✅ Fleet still meets its limits for time and memory (met 2026-12-24: `tools/fleet-limits.ps1` on the published Fleet 0.18.0)
Links: [the detailed plan](roadmap/stage-D13-more-in-one-view.md), design artifact, page Fleet, sections 31 to 34 (copy: `design/claude-design/Fleet.dc.html`), [Fleet's constitution](fleet/CONSTITUTION.md)

### Stage D12: Claude Projects in the list (beta)

Status: done 2026-12-24 (released in Fleet 0.12.0; the creator passed test task 120, part D). Planned 2026-12-23 on the creator's word; made a small beta the same day
Size: S
Goal: the creator sees in Fleet which of their Claude Projects work or wait, and opens them with one click.
Scope:
- a switch "Claude Projects (beta)" in Fleet's settings, off until the user turns it on
- one row per project with an icon of its own and a "beta" mark; under it only the threads that work or wait
- the source is the Claude app's own copy on this PC: read only, no sign-in, no network
- the row says how old that copy is, and says so when Fleet cannot read it
- no pop-up cards for projects; these and the rest of the first plan wait for the creator's word
Done when:
- ✅ with the switch on, a project and its thread that works or waits show in Fleet with the state of the copy and its age (met 2026-12-23: the creator's real copy, read and drawn by the test renderer)
- ✅ a click on a project or a thread opens it in the Claude app, or on the web when the app has no link for it (met 2026-12-24: test task 120, steps 13 and 14; the app has a link for both)
- ✅ with the switch off, Fleet does not read the copy; with a copy it cannot read, the row says so and all other chats work as before (met 2026-12-23: tests in `src/plugins/fleet/projects/tests.rs` and `src/plugins/fleet/tests/projects.rs`)
Links: plan [roadmap/stage-D12-claude-projects.md](roadmap/stage-D12-claude-projects.md), [Fleet's constitution](fleet/CONSTITUTION.md)

### Stage A1: Agent door

Status: done 2026-12-24 (planned 2026-12-15; released in 0.20.170 on 2026-12-16, its points were checked and ticked on 2026-12-24)
Size: L
Goal: an agent changes any setting, hotkey or plugin and runs any command of the running WinCraft from a terminal, with no restart and a JSON answer.
Scope:
- a command door into the running WinCraft (a new WM_COPYDATA code, as the Claude hooks already use) with JSON replies
- `wincraft describe`, `cmd list`, `cmd run <name>`, `setting get/set`, `hotkey set`, `plugin on/off`, with `--dry-run` on every change
- stable names and a risk level on plugin commands and setting fields, so those declarations are the command registry (Principle 3: plugins declare, the host gives the doors)
- an audit log file of every change made through the door
- a test that fails when a command or setting has no door
Done when:
- ✅ `wincraft hotkey set bitwarden.search Win+Alt+Q` works on the running WinCraft and answers in JSON (met 2026-12-24: the running 0.35.1 takes it as a dry run and answers in JSON; a real change was tried on a test copy on 2026-12-16)
- ✅ every palette command and setting field is reachable by `cmd run` / `setting set`, checked by a test (met 2026-12-16: `src/core/host/agent/parity.rs`, green on 2026-12-24)
- ✅ `wincraft describe` lists every command with its risk level (met 2026-12-24: 67 commands, all with a risk)
- ✅ each change through the door writes one audit line (met 2026-12-16: four changes on the creator's PC, four lines)
Links: [agent-first-gaps.md](agent-first-gaps.md), plan [roadmap/stage-A1.md](roadmap/stage-A1.md), queue [agents-tasks-queue.md](agents-tasks-queue.md)

### Stage Q1: Letters in Quick access

Status: done 2026-12-17 (released in 0.20.186, compact layout and the Win+Alt+` pin key in 0.24.0; the creator passed test task 93, parts A-F, on 0.24.0). Planned 2026-12-16 on the creator's word, after F1 was done; design approved 2026-12-16, "Quick Access Letters" page. The creator also chose: after `` Win+` ``, **Add this window** moves to `Shift+A` and **Unpin this window** to `Shift+U`, so all 26 letters are places
Size: M
Goal: besides 1 to 0, Quick access has 26 letter places, so `` Win+` `` and `C` jumps to the window or chat you gave the letter C.
Scope:
- letter places A to Z after the digits; digits stay as they are, and favorites (F1) still take the digits
- **Re-pin the window I was in** moves from `R` to `Shift+R`, shown in the key hints
- a letter is given by a **Put at letter** submenu (on a Quick access card, and in ClaudeDeck next to **Give a Quick access number**), or by pressing the letter in **Pin this window…**
- agent-first: the pin commands take a letter too
Done when:
- [x] `` Win+` `` and a letter jumps to the window or chat that holds it (proof: task 93 on 0.24.0)
- [x] a letter can be given from both menus and from **Pin this window…** (proof: task 93 on 0.24.0)
- [x] `Shift+R` re-pins, and `R` is a letter place (proof: task 93 on 0.24.0)
Links:

### Stage M1: ClaudeDeck: monitors, focus frame, answer card time

Status: done 2026-12-17 (released in 0.20.187 and 0.21.0; the creator passed test task 94, parts A-D, on 0.21.0). Added 2026-12-17 on the creator's word; widened the same day with the focus frame and the answer card time
Size: S
Goal: `Win+Shift+←` / `Win+Shift+→` moves ClaudeDeck to the next monitor, to the place it was last left there, not full screen.
Scope:
- ClaudeDeck remembers its place per monitor, and the places survive a restart
- the first time on a monitor: the same distance to the same edges as on the monitor it came from
- the size stays; it shrinks only when the target monitor is too small, and never grows
- works in mini mode and with "Live in the tray"; if Windows ignores the keys for ClaudeDeck, ClaudeDeck takes them while it has the keyboard
- a thin accent-coloured frame around ClaudeDeck while it has the keyboard, the normal grey border when it does not, in mini mode too
- the answer card can be held until the user answers or closes it ("Hold until I answer"), next to the seconds setting; agents can set it
Done when:
- [x] `Win+Shift+→` and `Win+Shift+←` move ClaudeDeck to the next monitor, to its last place there (proof: task 94 part A passed on 0.21.0)
- [x] after a restart, the per-monitor places are still used (proof: test `spots_are_kept_per_monitor_and_survive_a_restart` in src/plugins/claude_deck/monitors/tests.rs; task 94 ran across the 0.20.187 → 0.21.0 update)
- [x] the accent frame shows only while ClaudeDeck has the keyboard (proof: task 94 on 0.21.0)
- [x] with "Hold until I answer" on, a question stays on the card until it is answered or closed (proof: task 94 on 0.21.0)
Links:

### Stage S1: Settings search

Status: done 2026-12-17 (released in 0.22.0; the creator passed test task 95, parts A-C). Added 2026-12-17 on the creator's word, after a Q&A
Size: M
Goal: any WinCraft setting is found by typing a few letters, from the Settings window or the palette.
Scope:
- a search box at the top of the Settings window's left list (`Ctrl+F` focuses it); results list every matching setting from all pages and all plugins, with the page and plugin it is on
- the palette (`Alt+Space`) shows matching settings as results too
- picking a result opens the right page, scrolls to the setting, highlights it for a moment and gives it the keyboard
- fuzzy match on the setting's name, its help text, its plugin and section, and hotkey names: letters in order, words in any order; name matches rank first
- one index of all settings, built from the declared fields (Principle 3), shared by both doors
Done when:
- [x] typing part of a setting's name in Settings finds it, and Enter jumps to it highlighted (proof: task 95 on 0.22.0)
- [x] the palette finds the same setting and opens Settings at it (proof: task 95 on 0.22.0)
- [x] a test checks that every declared setting field is in the index (proof: `every_field_and_hotkey_of_a_plugin_is_in_the_index_with_its_place` in src/core/settings_index/tests.rs)

### Stage K1: ClaudeDeck page on intellekt.dev

Status: done 2026-12-17 (live at https://intellekt.dev/claudedeck/ after the creator approved the preview)
Size: S
Goal: intellekt.dev/claudedeck explains, in English and Ukrainian, which problems ClaudeDeck solves, with real screenshots.
Scope:
- a ClaudeDeck demo scene in WinCraft's screenshot tool, with made-up chats and projects, light and dark (nothing private on a public page)
- the page in the intellekt.dev repo, built from its own design, text from `marketing/features/claudedeck.md` with every claim sourced
- a private preview link first; it goes live only after the creator's yes, then the WinCraft card links to it
Done when:
- [x] the demo screenshots exist in light and dark (10 PNGs in `marketing/media/claudedeck/`, made-up chats, from `tools/claudedeck-demo-shots.ps1`)
- [x] the preview link is approved and intellekt.dev/claudedeck is live (approved 2026-12-17; /claudedeck/ and /uk/claudedeck/ answer 200, in the sitemap, no noindex, the WinCraft card links to it; intellekt.dev commit on main, Worker version a950dbe9)

### Stage E1: Chat icons

Status: done 2026-12-17 (released in 0.23.0, emoji box fixed in 0.23.1; the creator passed test task 96, parts A-D, on 0.23.1). Added 2026-12-17 on the creator's word; design "ClaudeDeck Chat Icons" approved the same day
Size: M
Goal: each ClaudeDeck chat can have a colour emoji icon, like in Notion, so chats are easy to tell apart, also in mini mode.
Scope:
- the icon shows after the status mark in the full list and in mini mode (the column grows to about 52 px); the hover panel shows it before the name
- **Set an icon…** on a chat (a grid of 40 emoji, a box for any emoji, **Remove the icon** / **Cancel** / **Save**), and a group icon from the group header menu; a chat without its own icon shows its group's or its parent's, faded
- full colour from the Windows emoji font (Segoe UI Emoji)
- search finds a chat by its emoji; the icon survives the 30-day clean-up
- agent-first: `wincraft chats icon` and `wincraft groups icon`, with `--dry-run`
Done when:
- [x] a chat's icon shows in colour in the full list and in mini mode (proof: task 96 passed on 0.23.1; demo shots chats-light/dark, mini-dark)
- [x] icons are set and removed from both menus and by the agent commands (proof: task 96 on 0.23.1; door tests in src/core/host/agent/icons_tests.rs)
- [x] an inherited icon shows faded (proof: task 96 on 0.23.1; icons inheritance tests)

### Stage D4: Separate Windows app

Status: done, 2026-12-23 (planned 2026-12-22; Fleet 0.1.1 to 0.8.0; all 3 points ticked; the public launch of the scope is still to come)
Size: L
Goal: people install the deck without WinCraft.
Scope:
- its own exe, icon, settings folder, updates and release
- a rule for a PC that has both apps
- its own page, and a small public GitHub repository with only a README and downloads
- the public launch, posted by the creator
Done when:
- ✅ the deck app installs, runs and updates on a PC with no WinCraft (met 2026-12-23: install, update and removal on GitHub's clean Windows; my-task 111 on the creator's laptop)
- ✅ with both apps installed, only one runs the deck (met 2026-12-22: my-task 109, the creator's word; WinCraft's log shows it stepping back and coming back)
- ✅ the page and the download repository are live (met 2026-12-22: https://github.com/OliverD25/fleet, Fleet 0.1.1, https://fleet.intellekt.dev/)
Links: plan [roadmap/stage-D4-separate-windows-app.md](roadmap/stage-D4-separate-windows-app.md)
Delivered: people can install Fleet without WinCraft, from https://fleet.intellekt.dev/. Not done: the public launch; it waits until Windows Defender leaves new versions alone, and the creator posts it.

### Stage D3: Terminal sessions and Codex

Status: done, 2026-12-23 (planned 2026-12-22; released in Fleet 0.6.1 to 0.8.0; all 3 points ticked)
Size: M
Goal: one list shows Claude Code and Codex chats, in apps and in terminals.
Scope:
- terminal sessions of Claude Code on this PC
- a Codex adapter on Codex's own hooks
- a mark that shows which agent a chat belongs to
- only these two agents until stage D4 is released
Done when:
- ✅ a terminal session shows working, needs you or done (met 2026-12-22: a real session showed working and done, my-task 107 part A; "needs you" passes with made-up sessions)
- ✅ a Codex approval request shows as "needs approval" (met 2026-12-23: my-task 107 on Fleet 0.8.0; the log shows both cards, and Codex wrote the file after Allow once)
- ✅ `Enter` on a terminal session brings its terminal to the front (met 2026-12-22: my-task 107 part A, the creator's word)
Links: plan [roadmap/stage-D3-terminals-and-codex.md](roadmap/stage-D3-terminals-and-codex.md), [Codex hooks](https://developers.openai.com/codex/hooks)
Delivered: Fleet shows Claude Code and Codex chats, in apps and in terminals, and answers their approvals.

### Stage D8: Two-part window

Status: done, 2026-12-22 (planned 2026-12-22; released in WinCraft 0.31.0 and Fleet 0.5.0; all 4 points ticked)
Size: M
Goal: Fleet fills the screen: the list at the left, the picked session at the right.
Scope:
- a maximize button; it ships first, on its own
- the right part: it follows the picked row, shows in a wide window, and hides with a button
- a row of pages at its top; the first page is Stats
- the Stats page: now and context, the session's plan, your tasks with links, tokens and an estimated cost, the activity of the day
- the page never waits for a chat's file (Fleet's constitution, principle 3)
Done when:
- ✅ Fleet maximizes and comes back to its old size and place (met 2026-12-22: my-task 114, the creator's word)
- ✅ the arrow keys and a click change the session at the right, and Enter opens it (met 2026-12-22: src/plugins/fleet/tests/two_parts.rs; the mouse on a real window: my-task 116)
- ✅ a chat file of 300 MB does not slow the list or the page down (met 2026-12-22: a real chat of 1,020 MB was read in 3.7 seconds in the background; docs/agents-tasks-log/2026-12.md)
- ✅ the creator has used the Stats page and says it is right (met 2026-12-22: my-task 116, the creator's word)
Links: plan [roadmap/stage-D8-two-part-window.md](roadmap/stage-D8-two-part-window.md), design section 27 of [Fleet.dc.html](../design/claude-design/Fleet.dc.html), [Fleet's constitution](fleet/CONSTITUTION.md)
Delivered: the list at the left, the picked chat with its Stats page at the right, and a full screen window.

### Stage D9: One name: Fleet

Status: done, 2026-12-22 (planned 2026-12-22; released in WinCraft 0.30.0 and Fleet 0.4.0; all 5 points ticked)
Size: M
Goal: the old name ClaudeDeck is gone from everything in use, and nobody loses a group, a note, an icon or a hotkey.
Scope:
- the saved files move to new names at the first start; the old ones stay as a backup
- the hidden id, the agent commands, the names Windows sees and the code folder; old commands still work
- the documents, the pictures, the website and the design pages
- a check that stops the old name from coming back
- old records stay as they are; typing "claudedeck" still finds Fleet
Done when:
- ✅ the creator's groups, icons, notes, favorites, hotkeys and window place are the same after the update, in WinCraft and in Fleet (met 2026-12-22: my-tasks 115 and 117 part A, the creator's word)
- ✅ a failed update followed by a good one loses nothing (met 2026-12-22: src/core/renamed/tests.rs, and a trial with copies of real files)
- ✅ an old agent command such as `claude_deck.open` still works (met 2026-12-22: src/core/renamed/tests.rs)
- ✅ the check passes and runs before each release (met 2026-12-22: tests/one_name.rs)
- ✅ the website, both GitHub pages and the design no longer show the old name (met 2026-12-22: live check of four pages and both READMEs, no hit; the picture loads from the new folder)
Links: plan [roadmap/stage-D9-one-name.md](roadmap/stage-D9-one-name.md)
Delivered: Fleet is the only name in use; saved files moved safely, and typing "claudedeck" still finds it.

### Stage D1: New name

Status: done, 2026-12-22 (planned 2026-12-22; released in 0.25.0; all 3 points ticked)
Size: S
Goal: no public text uses "Claude" as the name of our product.
Scope:
- the name is Fleet and the address is `fleet.intellekt.dev` (the creator, 2026-12-22); other agent tools use "Fleet" too, so public texts say "Fleet by intellekt" at first use
- the app's labels, the README, docs/ui-map.md, the web page and the post draft
- plain text may still say that the deck works with Claude Code
- old command names, setting keys and hotkeys keep working
Done when:
- ✅ the app, the README, the web page and the post draft use the new name (met 2026-12-22: 0.25.0, https://fleet.intellekt.dev/)
- ✅ the old page address leads to the new one (met 2026-12-22: 301 from /claudedeck/ and /uk/claudedeck/, live check)
- ✅ the creator's settings, groups and hotkeys still work after the update (met 2026-12-22: my-tasks 109 parts 1-5 and 103, the creator's word)
Links: plan [roadmap/stage-D1-new-name.md](roadmap/stage-D1-new-name.md), [Anthropic's rule on names](https://code.claude.com/docs/en/legal-and-compliance)
Delivered: the deck is called Fleet everywhere people read it; its page is https://fleet.intellekt.dev/, and the old address leads there.

### Stage D2: Deck engine

Status: done, 2026-12-22 (planned 2026-12-22; released in 0.26.0; all 3 points ticked)
Size: L
Goal: the deck's logic is separate from Windows and from Claude.
Scope:
- one Cargo workspace in this repository, with the engine as its own crate
- chats, groups, statuses, waiting times and search live in the engine
- an adapter interface (one small module per agent tool); Claude Code is the first adapter
- no change that the user sees in WinCraft
- a short goal document for the deck app, because the WinCraft Constitution covers only the Windows 11 tray app
Done when:
- ✅ the engine has no Windows code, and its tests also pass on Linux (met 2026-12-22: a test looks for Windows code; 300 engine tests pass on Windows and in WSL)
- ✅ Claude Code is connected only through its adapter (met 2026-12-22: src/core/agents.rs; servers and My tasks still read Claude's files, which was never in this stage)
- ✅ the deck in WinCraft works as before (met 2026-12-22: 129 real chats and 40 groups give the same list as 0.25.0, and the demo windows look the same)
Links: plan [roadmap/stage-D2-deck-engine.md](roadmap/stage-D2-deck-engine.md)
Delivered: the crate deck-engine (chats, groups, states, waits, search, the hook's decisions) and the first adapter; Codex can be added without touching the list.

### Stage F1: Favorite chats

Status: done, 2026-12-16 (added and designed 2026-12-16; released in 0.20.184; all 4 points ticked)
Size: M
Goal: the chats you use most sit in a Favorites group at the top of ClaudeDeck, each with a Quick access number by its place, so `` Win+` `` and a digit opens it.
Scope:
- a Favorites group at the top of the Chats tab; a favorite leaves its project group and comes back on unfavorite; its forks stay under it
- **Add to favorites** / **Remove from favorites** replace **Pin to the top**; today's pins become favorites in their order
- only top chats (not forks, not server chats) can be favorites
- favorite N holds Quick access number N (1 to 9, then 0); favorites past 10 have no number; a hand-given number of another chat or window moves after the favorites, with the usual notice and Undo
- a grey number badge at the left of each favorite row, the Quick access look
- reorder by dragging inside the group, or `Alt+↑` / `Alt+↓`; the numbers follow
- agent-first: commands to add, remove and move a favorite, with `--dry-run`
Done when:
- [x] a favorite shows only in Favorites, with its forks under it, and goes back to its group when removed (task 91 parts A-D passed on 0.20.184, the user's word 2026-12-16)
- [x] `` Win+` `` and a digit opens favorite N, and the numbers follow a reorder by drag or by keys (task 91 parts A-D passed on 0.20.184, the user's word 2026-12-16)
- [x] today's pinned chats became favorites on the first start, in their order (task 91 parts A-D passed on 0.20.184, the user's word 2026-12-16)
- [x] `wincraft` can add, remove and move a favorite, with `--dry-run` (2026-12-16 on 0.20.184: `favorites list` gave 6 favorites with digits 1-6; `move` with `--dry-run` showed from/to and changed nothing)
Links:

### Stage T1: My tasks in ClaudeDeck

Status: done, 2026-12-16 (planned 2026-12-16; released in 0.20.172 to 0.20.183; all 5 points ticked)
Size: M
Goal: the creator sees in ClaudeDeck how many of their tasks wait in each project, ready and waiting, and reads each task's steps without opening the repo.
Scope:
- read every project's docs/my-tasks.md (the newest local copy of the main folder and its worktrees; no network)
- a Tasks tab in ClaudeDeck: one row per project, "3 ready · 6 waiting", the total on the tab; a project unfolds to its tasks; a task unfolds to its steps, with Open the file and Open the project's chat
- read only: closing a task stays in the project's chat ("done N")
- the agent command `wincraft tasks list` (agent-first)
- a `cc` scope in the palette that finds every ClaudeDeck chat: app, cold, kept and server chats, by name, note, project and group, never the text inside a chat (added 2026-12-16 on the creator's word)
Done when:
- [x] the Tasks tab lists every project with open tasks and the right ready and waiting counts (task 88, the user said "done 88" on 2026-12-16)
- [x] the newest copy wins when the main folder is behind a worktree (2026-12-16: the main folder's list has Next number 26, this worktree's 88; `tasks list` read the worktree's copy)
- [x] a task's steps show in ClaudeDeck, and Open the file lands on its heading (task 88, the user said "done 88" on 2026-12-16)
- [x] `wincraft tasks list` answers the same counts in JSON (2026-12-16, the 0.20.172 build: 22 projects, 27 ready, 26 waiting; WinCraft 8 ready, 3 waiting, as in docs/my-tasks.md)
- [x] `cc ` and a word in the palette finds the matching ClaudeDeck chats, server chats too, and an empty `cc ` lists them newest first (proof: task 90 part C and D passed on 0.20.182, the user's word 2026-12-16)
Links:

### December 2026 and earlier: WinCraft 0.1 to 0.20
Status: done, 2026-12-15
Delivered: the tray app and its plugins up to 0.20.167, before the roadmap existed.
