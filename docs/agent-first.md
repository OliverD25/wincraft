# Agent-first

Agent-first: yes (since 2026-12-15; the conversion runs as stages A1-A4 of [roadmap.md](roadmap.md))
CLI: `wincraft <noun> <verb>`: `describe`, `cmd list|run`, `setting list|find|get|set|press`, `hotkey get|set`, `plugin list|on|off`, `path add|remove|status`, `tasks list [--project <name>] [--sort <order>]`, `tasks hide|show <project> [<number>]`, `tasks steps <project> <number>`, `tasks tick <project> <number> <step>`, `favorites list|add|remove|move`, `chats icon`, `groups icon`, `help` (stage A1 steps 2-4); JSON out, exit 0 done, 1 failed, 2 refused; `--dry-run` on every change. It talks to the running WinCraft through one `WM_COPYDATA` (src/core/agent_door.rs); `describe`, `help`, `path`, `tasks list|steps|tick` and `favorites list` work without it. Try it on a test copy: `WINCRAFT_INSTANCE=<suffix>` on both the test WinCraft and the command (CONTRIBUTING.md, "Testing next to your own WinCraft").

In a terminal: `wincraft.exe` is a windows-subsystem exe, so a command typed with nothing after it attaches to the terminal's console to print (src/core/console.rs, since 0.20.180). An interactive PowerShell does not wait for such an exe: its prompt shows first, the output after it, and `$LASTEXITCODE` does not get the exit code. Piped (`wincraft describe | Out-String`, or any agent's captured run) it waits, and the exit code arrives.
Audit: one JSON line per change in `%LOCALAPPDATA%\WinCraft\agent-audit.jsonl` (never a secret); a WinCraft notice with Undo after each change.
Switch: `agent_door` in config.json (on by default); Settings -> General has the switch "Let agents change WinCraft". Install and update never change the PATH: Settings -> General has the button "Add wincraft to PATH" (then "Remove wincraft from PATH"), and `wincraft path add|remove|status` does the same from a terminal (it runs in the terminal process and writes only the user's HKCU PATH; not through the door).
Describe: `wincraft describe [<name>] [--goal "<text>"]` (stage A1) / MCP tool `describe` (stage A2)
MCP: `wincraft --mcp` (stdio, stage A2)
Test data: a test copy of WinCraft next to the real one (CONTRIBUTING.md, "Testing next to your own WinCraft")
Verify: per command (stage A1)
Command registry: yes — about 250 actions and three doors (palette, CLI, MCP); the plugin command and setting declarations in src/core/traits.rs become the registry once they carry a stable name and a risk level.

Merge guard: it starts when stage A1 is done. Until then a new feature notes its
missing command as a row in [agent-first-gaps.md](agent-first-gaps.md).

## Actions

`wincraft describe` is the live list: it is built from the registry, so it is
always true. The CLI verbs, each with its risk (Low reads, Medium changes and
can be undone; High is refused until stage A4):

| Verb | What it does | Risk |
|---|---|---|
| `describe [<name>] [--goal "<text>"]` | The map, one name in detail, or the steps for a goal | Low |
| `cmd list` | Every palette command, its risk, and whether it can run now | Low |
| `cmd run <name>` | Runs a palette command; High, list-pick and Bitwarden secret commands are refused | Medium |
| `setting list [<plugin>]`, `setting get <name>` | Settings, plugin and WinCraft's own, dynamic fields included | Low |
| `setting find <text>` | The Settings search: rows whose name, help, plugin or section match, best first, each with `key`, `kind` (setting, hotkey, row, page), `label`, `where` and `score` | Low |
| `setting set <name> <value>` | Changes a setting; read back, logged, Undo | Medium |
| `setting press <name>` | Presses a button field; buttons named reset, clear, delete, forget or connect are refused | Medium |
| `path status` / `path add` / `path remove` | Whether the WinCraft folder is on the user PATH; puts it there or takes it out. Runs in the terminal, WinCraft need not be running | Low / Medium |
| `tasks list [--project <name>] [--sort <latest-chat\|ready\|changed\|oldest\|name>]` | The tasks that wait for the user in each project's `docs/my-tasks.md` (projects from the Claude chats' folders and WinCraft Chats' **Task folders**; of the main folder's and its worktrees' copies, the one with the highest `Next number:`, then the newest file), with ready and waiting counts, as WinCraft Chats' **Tasks** tab shows them; it also lists projects with 0 and 0. The projects come in the order of the **Sort tasks by** setting (default: latest chat), or of `--sort`; the old and hidden ones last, as on the tab; the reply has `sort`. JSON per project: name, chat_at, path, file, ready, waiting, old, hidden, hidden_tasks, tasks (number, title, kind, state, added, ready, line, hidden). It still lists everything, old and hidden too; ready and waiting count every open task, while the tab leaves out the hidden and the old. Only reads files, in the terminal's own process; WinCraft need not be running | Low |
| `tasks hide <project> [<number>] [--dry-run]` / `tasks show <project> [<number>] [--dry-run]` | Hides or shows a project, or one task, on WinCraft Chats' **Tasks** tab (`<project>`: the name the tab shows, or the folder path). Only WinCraft remembers it, in the settings `fleet.hidden_projects`, `fleet.shown_projects` and `fleet.hidden_tasks`; `docs/my-tasks.md` is never written. It works out the new text and sends it as `setting set` to the running WinCraft (so the notice with Undo, the audit line and `--dry-run` are the door's); WinCraft must be running | Low |
| `tasks steps <project> <number>` | One task as WinCraft Chats' Tasks page shows it. Only reads, in the terminal's own process; WinCraft need not be running. JSON: project, file, checked, number, title, state, ready, you_do, done, wrong and total (a range such as "1-4" counts as four), current (the name of the step the user is on), choice, reported, report (the text the user pastes into the chat), blocks (heading, text, option, step), done_when, why. A step has name (what `tasks tick` takes), label, stand (`open`, `done` by the user, `ticked in the file`, `looks wrong`), note, at, box (null when the file has none), line, text, you_see, proof, copy, key | Low |
| `tasks tick <project> <number> <step> [--open\|--wrong "<note>"] [--dry-run]` | What a click on a step does: ticks it, says it looks wrong, or takes that back. `<step>` is its number, its name from `tasks steps` ("Part B step 1", when the parts count from 1 again) or how its words begin; two that fit are refused with their names. It changes one box in the project's `docs/my-tasks.md` (only when the step's line is still there word for word; a step with no box is only remembered) and WinCraft Chats' memory, `plugins\fleet.tasks.json`. It runs in the terminal's own process; WinCraft need not be running, and a running one reads both again within 30 seconds. The switch "Let agents change WinCraft" stops it, the audit line is written, `box` says what happened to the file, and `--open` undoes it (no notice shows) | Low |
| `favorites list` | WinCraft Chats' favorite chats in order: place, Quick access digit (1 to 9, then 0; none from the eleventh on), id and name. Only reads, in the terminal's own process; WinCraft need not be running | Low |
| `favorites add <chat> [--dry-run]` / `favorites remove <chat> [--dry-run]` / `favorites move <chat> <number> [--dry-run]` | Adds a chat to the end of WinCraft Chats' **Favorites**, takes it out, or moves it to place `<number>` (from 1). `<chat>` is the chat id or its exact name (any case); a fork or a server chat is refused. It works out the new order and sends it as `setting set fleet.favorites` to the running WinCraft (so the notice with Undo, the audit line and `--dry-run` are the door's); the Quick access numbers follow, and QuickJump moves a hand-given pin that is in the way. WinCraft must be running | Medium |
| `chats icon <chat> <emoji> [--dry-run]` / `groups icon <group> <emoji> [--dry-run]` | Gives a chat or a group in WinCraft Chats an emoji icon (the menu's **Set an icon…** / **Set a group icon…**); `""` removes it. `<chat>` is the chat id or its exact name (any case), `<group>` the group id (`g1`) or name; two chats with that name are refused with their ids. It changes WinCraft Chats' list in the running WinCraft (or its file while WinCraft Chats is off), reads the emoji back, logs it, and shows a notice with Undo | Medium |
| `pins list` | QuickJump's Quick access pins: each taken place (`1` to `9`, `0`, `A` to `Z`) with its kind (number or letter), name, chat id and window handle (`0x1A2B`, while the window is open). Needs the running WinCraft with QuickJump on | Low |
| `pins put <pin> <place> [--dry-run]` / `pins remove <place> [--dry-run]` | Puts a pin at a place, or takes the pin at a place away. `<pin>` is a place that holds a pin (`3`, `C`; read first), a chat id (`local_...`, a chat WinCraft Chats knows) or an open window's handle from `pins list` or elsewhere (`0x1A2B` or decimal). It follows Put at number and Put at letter: a window has one place, so it leaves its old one; a letter another pin held unpins that pin, and QuickJump's notice names both and has Undo; a pin at a taken number moves down; full numbers take no new pin. Read back, audit line, the door's notice. WinCraft must be running | Medium |
| `hotkey get <plugin>[.<action>]`, `hotkey set <name> <keys>` | Plugin hotkeys, `wincraft.palette`, and the shortcut of any command | Low / Medium |
| `plugin list`, `plugin on <id>`, `plugin off <id>` | Plugins and their switch | Low / Medium |

A new plugin command, settings field or hotkey is reachable by agents with no
extra work. `cargo test parity` fails when one is not, and when this list and
`wincraft describe` drift apart. What is still not a door is in
[agent-first-gaps.md](agent-first-gaps.md).
