# WinCraft: agent-first gap report

Date: 2026-12-15. Read-only research of branch `claude/wincraft-design-artifact-move-4b267d`. Nothing was changed except this file.

Agent-first means: every action a person can do, an agent can do too, through a CLI command and an MCP tool, with JSON output, `--dry-run` for changes, a verify step, an audit log line and a risk level.

## Status after stage A1 (2026-12-16)

The agent door now exists: `wincraft describe | cmd | setting | hotkey | plugin` talk to the running WinCraft over `WM_COPYDATA`, answer in JSON, support `--dry-run`, read back what they changed, write `agent-audit.jsonl` and show a notice with Undo. Big gaps 1 (one door), 4 (audit log), 5 (dry-run) and 9 (stable names) are closed; the rest of this report is the state before the door. Rows the door covers are marked **done (A1)** in the Gap column below.

Still not doors: the MCP server (stage A2), reading windows, layout and chats as JSON, commands that need a list pick or a prompt (`list: true`), High-risk commands (refused until the owner queue of stage A4), the Bitwarden secrets (refused by design), plugin reset, palette search fields and tips, removing or resetting a hotkey, and "check for updates" / "cancel update" as separate actions. `wincraft describe` lists what is reachable now; `cargo test parity` fails when a command or setting has no door.

## Small gaps still open (checked 2026-12-29 against the commands of WinCraft 0.39.0)

Closed since the report, next to the rows marked below: bookmarks, the Quick access pins, favorites, icons of chats and groups, chat tabs, the tasks of the projects, finding a setting, and whether the palette opens on the main monitor.

Still only on a screen or a key, although the logic is reachable:

- **Layout:** restore the layout, save it now, read it as JSON, rename or forget a saved window, set its desktop.
- **Hotkeys:** remove one, set one back to its default, set all back.
- **Settings:** the 8 search fields and the 2 tips of the palette, set a plugin back to its defaults.
- **Updates:** only check, cancel, hide the "update ready" row.
- **Windows:** list the open windows, jump to a pin, give a window a name.
- **Commands that ask for a value or a pick:** resize to a size, keep awake for a time, the audio output, a terminal on a server.
- **Fleet:** read the chats, what waits, the usage and the servers as JSON.
- **Plugin Store:** list the plugins of the store.
- **Older flags** (`--quit`, `--install`, `--uninstall`, `--hotkey-verdict`): no JSON and no `--dry-run`.

Closed on purpose, not gaps: High-risk commands and Connect to Claude Code (they wait for the owner queue of stage A4), and Bitwarden secrets.

## Summary

- Actions a person can do: about 250 single actions, grouped here into 38 rows. Rough split: 14 WinCraft palette commands, 3 tray items, about 55 plugin palette commands, about 25 plugin hotkeys, about 75 plugin setting fields, 17 General/Themes/About settings, hotkey editing, layout, bookmarks, and about 30 actions that live only inside ClaudeDeck and WindowDeck screens.
- Agent-ready (CLI + MCP + JSON + dry-run + audit): **0 of 38 rows**.
- Have any CLI door at all: **5 rows** (quit, install, uninstall, hotkey verdict, ClaudeDeck app search). All print plain text, not JSON. None has `--dry-run`.
- MCP server: **none** (grep for "mcp" finds only ClaudeDeck labels about Claude Code, not a server).
- Audit log of actions: **none**. There is a normal log (`log.txt`) and an optional "detailed log" that writes plugin calls with timing (`src/core/host/detailed_log.rs:214`), but it is off by default and is not an audit trail.
- Good news: the logic is mostly in core (`Host`), not in screens. Most gaps are "no door", not "logic is trapped".

## Doors that exist today

| Door | What it does | Output | Proof |
|---|---|---|---|
| `wincraft.exe --quit` | Posts WM_CLOSE to the running instance's host window (found by window class), waits for the process to end. Exit codes per outcome. | Text line | `src/main.rs:75`, `src/core/quit.rs:50` |
| `--install`, `--uninstall` | Copy/remove the installed exe and shortcut; close the running copy first. | Exit code | `src/main.rs:107-112`, `src/core/install.rs:449,469` |
| `--hotkey-verdict=A,B` | Reports if key combinations are free, taken by an app or by Windows. Read-only. | Text, one line per combo | `src/main.rs:57-72` |
| `--claude-app-find=<title>` | Searches the Claude desktop app for a chat. Read-only. | Text | `src/main.rs:41-54` |
| `--claude-hook`, `--waiting`, `--answered` | Internal: Claude Code hooks talk to the running WinCraft. They are the only second-process to running-process messages besides `--quit`. | Exit code 0 / text | `src/main.rs:85-105` |
| Start flags `--open-palette`, `--open-settings`, `--open-arrange`, `--open-detector` | Open a screen right after start. They work only on the **first** instance: a second copy loses the single-instance mutex and returns silently, so the flag is lost. | none | `src/main.rs:136-139,241-244`, `claim_single_instance` at `src/main.rs:466` |
| Test-instance flags (`--show-*`, `--update-now`, `--ddc-test=`) | For tests only, refused unless `WINCRAFT_INSTANCE` is set. | log notes | `src/main.rs:194-228` |
| `--write-plugin-index` | Contributor tool. | log | `src/main.rs:31` |

### How a second process reaches the running WinCraft

Two ways, both on the hidden host window (class name from `host::CLASS_NAME`, found with `FindWindowW`):

1. `PostMessageW(WM_CLOSE)`: used by `--quit` (`src/core/quit.rs:52-56`).
2. `SendMessageTimeoutW(WM_COPYDATA)` with a private `dwData` code and a text payload: used by the Claude hooks (`src/core/claude_waits.rs:248-287`). The handler is `copy_data` (`src/core/host/waits.rs:16`, routed at `src/core/host/wndproc.rs:589`). It returns 0 for a code it does not know, so it can be extended with new codes.

There is no named pipe, no local socket, no HTTP port. A generic "run command X" message does not exist yet, but the WM_COPYDATA path is the natural place for one.

### Config files: not re-read while running

`Config::load()` is called once, at start (`src/main.rs:164`; also `install.rs` for the installer). Plugin files `plugins/<id>.json` are loaded when a plugin slot is created (`src/core/host/plugins.rs:95`). A grep for file watchers (`ReadDirectoryChanges`, `FindFirstChangeNotification`, `notify::`) finds none. So an agent that edits `config.json` or `plugins/<id>.json` while WinCraft runs changes nothing, and WinCraft may overwrite the edit on its next save. Editing the files is **not** a valid door.

### The in-process registry that already exists

- `CommandId` = `Host(HostCommand)` or `Plugin { index, kind: Hotkey|Tray|Palette, action: u32 }` (`src/core/ui_bridge.rs:43-76`).
- `Host::run_command(CommandId)` runs any of them without the UI (`src/core/host/requests.rs:4-64`). The palette, hotkeys, the tray and `HostRequest::RunAction` all end here (callers at `requests.rs:201,221,249`).
- `HostRequest` is a typed list of host-level changes: `SetPluginEnabled`, `SetHotkey`, `SetSetting{plugin,key,value}`, `PressButton`, `ResetPlugin`, `SetShortcuts`, `SetHostSetting(HostSetting)`, `CheckForUpdates`, `UpdateNow`, `CancelUpdate`, `OpenPath`, `Exit` (`src/core/ui_bridge.rs:722-818`). The settings window only sends these; it holds no logic.
- `host::save_setting(plugin, key, value)` already exists as a public core call (`src/core/host/api.rs:189`).
- Plugins declare commands and settings as data: `palette_commands()`, `hotkey_actions()`, `tray_actions()`, `settings_fields()` with `FieldKind` Toggle/Slider/Number/Text/Choice/Path/Button (`src/core/traits.rs:73-134,312-359,400`). `PaletteCommand` already has a `confirm` text for commands that cannot be undone (`traits.rs:177-190`), which is a ready-made high-risk flag.
- Gaps in that registry: ids are numeric (`u32`) per plugin, not stable names. Hotkey actions have a `name` (e.g. `"open"`, `"wake_all"`), palette commands only a numeric id and a label. Host commands have stable slugs (`host_slug`, `src/core/host/arrange.rs:621-637`, e.g. `quit`, `open-settings`).

## Gap table

Legend: Cmd = a CLI command exists; MCP = an MCP tool exists; JSON = output is JSON; Dry = `--dry-run` exists. All are "no" except where marked. Logic in core: Y = reachable without a screen (via `Host::run_command` / `HostRequest` / a plain core function), N = only inside a screen closure, P = partly. Risk is my proposal: L low (read or easy undo), M medium (real change with undo), H high (no undo).

| Area | Action | Cmd | MCP | JSON | Dry | Risk | Logic in core? | Gap | Proof |
|---|---|---|---|---|---|---|---|---|---|
| Host | Quit WinCraft | yes (`--quit`) | no | no | no | H | Y | small | `src/main.rs:75`, `src/core/quit.rs:50`, `requests.rs:30` |
| Host | Open palette / settings (pages General, Store, Layout, About) | start flag only, first instance | no | no | no | L | Y (`UiCommand::ShowSettings`) | small | `src/main.rs:241-244`, `requests.rs:6-21` |
| Host | Open config file / log file (opens Notepad) | no | no | no | no | L | Y | **done (A1): `wincraft cmd run wincraft.open-the-config-file`**; was: small | `requests.rs:22-23` |
| Host | Update WinCraft (check + install), check only, cancel | `--update` (check + install; `--update-now` is test-only) | no | no | no | M | Y (`HostRequest::UpdateNow`, `CheckForUpdates`) | **partly done (A1): `cmd run wincraft.update-wincraft` runs the palette command, and `cmd run wincraft.update-fleet` updates the installed Fleet; check only and cancel are not doors yet**; was: small | `requests.rs:24`, `ui_bridge.rs:811-815` |
| Host | Install / uninstall the exe | yes | no | no | no | M / H | Y | small | `src/core/install.rs:449,469` |
| Host | Detailed log on/off, mark, save report, delete files | no | no | no | no | L / H (delete) | Y; mark asks a text box (P) | **done (A1) for the switch, mark and report; Delete is High and refused**; was: small | `requests.rs:25-31`, `detailed_log.rs` |
| Host | Palette: move back to centre, mark all windows seen | no | no | no | no | L | Y | **done (A1): `cmd run`**; was: small | `requests.rs:32-35` |
| Host | Turn a plugin on/off, reset plugin to defaults | no | no | no | no | M | Y | **partly done (A1): `plugin on/off`; reset plugin is not a door yet**; was: small | `requests.rs:36-44`, `ui_bridge.rs:787,806` |
| Settings | General: start with Windows, palette hotkey, palette search fields (8), tips (2) | no | no | no | no | M | Y (`HostSetting`) | **partly done (A1): start with Windows is `wincraft.start_with_windows`; the palette hotkey is `hotkey set wincraft.palette`; the palette search fields (8) and tips (2) are not doors yet**; was: small | `ui_bridge.rs:166-179,809` |
| Settings | Themes: theme and mode | no | no | no | no | L | Y | **done (A1): `wincraft.theme`, `wincraft.mode`**; was: small | `ui_bridge.rs:167-169` |
| Settings | About: auto-check, download ahead | no | no | no | no | L | Y | **done (A1): `wincraft.check_updates`, `wincraft.download_updates_ahead`**; was: small | `ui_bridge.rs:172-174` |
| Settings | Plugin settings fields (about 75 over 9 plugins) | no | no | no | no | M | Y (`SetSetting`, `save_setting`) | **done (A1): `setting list/get/set`, dynamic fields included**; was: small, generic | `ui_bridge.rs:796`, `api.rs:189`, `traits.rs:359` |
| Settings | Plugin button fields (e.g. open state file, Connect to Claude Code) | no | no | no | no | M | Y (`PressButton` -> `on_button`) | **done (A1): `setting press`; buttons that delete, reset or connect are refused (High)**; was: small | `ui_bridge.rs:802`, `traits.rs:386` |
| Hotkeys | Set / remove / reset one hotkey, reset all, find who holds keys | no (only `--hotkey-verdict`, read) | no | no | no | M | Y (`SetHotkey`, `SetShortcuts`) | **partly done (A1): `hotkey get/set` for plugin hotkeys, `wincraft.palette` and command shortcuts; remove, reset to default and reset all are not doors yet**; was: small | `ui_bridge.rs:791,808`, `main.rs:57` |
| Palette | Run a WinCraft command by name | no | no | no | no | per command | Y (`Host::run_command`) | **done (A1): `cmd run`**; was: small | `requests.rs:4` |
| Palette | Search the palette (windows, folders, files, bookmarks, calc) and pick a result | no | no | no | no | L / M | P: providers are `SearchProvider` objects, the pick is `Action` in the UI | big | `traits.rs:412`, `ui_bridge.rs:740` |
| Palette | Update-ready row (hide until next version) | no | no | no | no | L | Y (`HideUpdate`) | small | `ui_bridge.rs:727` |
| Layout | Restore layout now, Save layout now | no | no | no | no | M (restore moves windows) | Y (`LayoutAction::RestoreNow/SaveNow`) | small | `ui_bridge.rs:546-547` |
| Layout | Rename / Forget a saved window, set its desktop | no | no | no | no | M | Y (`LayoutAction`) | small | `ui_bridge.rs:536-545` |
| Layout | Read the saved layout and the recent log | no | no | no | no | L | P: `layout_snapshot()` returns data, no JSON | small | `traits.rs:512` |
| Bookmarks | Add, edit, delete a bookmark | no | no | no | no | M | Y (`bookmarks::Store::set/edit/remove`), but driven from a settings thread | **done (2026-12-29): `bookmarks list`, `add`, `edit`, `remove`**; was: small | `src/search/bookmarks.rs:176,205,218`, `src/ui/settings/bookmarks.rs` |
| Plugin store | Browse the store, open a plugin on GitHub | no | no | no | no | L | P: index loading is core (`store::index`), tiles are UI | small | `src/ui/settings/store.rs`, `main.rs:31` |
| LayoutKeeper | Restore layout, Save layout now, move window left/right in taskbar (4 commands, 4 hotkeys) | no | no | no | no | M | Y (`on_hotkey`/`on_palette_command`) | small | `src/plugins/layout_keeper/mod.rs`, `requests.rs:47-62` |
| ScreenDimmer | Wake all monitors, test monitors again, darkness | no | no | no | no | L / M | Y | small | `src/plugins/screen_dimmer/mod.rs:634` |
| WindowDeck | Open, taskbar hover on/off; card right-click actions (close window, move, group) | no | no | no | no | L / H (close) | P: commands Y; strip and card menus are UI | big | `src/plugins/window_deck/`, ui-map "WindowDeck card, right-click menu" |
| QuickJump | Jump to a pinned window, pin this window | no | no | no | no | L / M | P: "pin" asks a prompt | **partly done (Q1): `pins list`, `pins put <pin> <place>` and `pins remove <place>` read and change the Quick access pins, numbers and letters (JSON, `--dry-run`, read back, audit line); jumping to a pin is not a door yet**; was: small | `src/plugins/quick_jump/mod.rs`, `ui_bridge.rs:742` |
| WindowNamer | Rename the active window, clear all names | no | no | no | no | M | P: rename asks for a name through a prompt (`PromptAnswer`) | small | `requests.rs:270`, `ui_bridge.rs:742` |
| ShortcutManager | Open, show free combinations | no | no | no | no | L | Y | small | `src/plugins/shortcut_detector/` |
| LanguageIndicator | Show current input language | no | no | no | no | L | Y | small | `src/plugins/language_indicator/` |
| QuickActions | 25 commands: window (always on top, centre, resize), display (keep awake), switches (dark mode, desktop icons, taskbar auto-hide, hidden files, extensions, mic mute), one-step (copy IP, flush DNS, plain-text clipboard, UUID, empty Recycle Bin, environment variables, kill process on port, audio output, eject USB) | no | no | no | no | L to H (empty Recycle Bin, kill process, eject USB have `confirm`) | Y for commands; some take a typed value (resize, keep awake for, port) via a list or prompt (P) | small | `src/plugins/quick_actions/`, `traits.rs:177-198` |
| Bitwarden | Search vault, copy password/username/2FA/notes/card number, lock, sync | no | no | no | no | H for copy of secrets (secret leaves the vault); L for lock/sync | P: `bw` runs in core jobs, but a secret must never go to an agent's output | big, needs a policy | `src/plugins/bitwarden/` |
| Bitwarden | Unlock with the master password | no | no | no | no | H | N: a password box | big (do not build) | ui-map "Bitwarden: the unlock box", `password_box.rs` |
| ClaudeDeck | Open, mini mode, quick settings, token mark toggles, open chat that needs you (8 hotkeys, 9 palette commands) | no | no | no | no | L | Y (commands) | small | `src/plugins/claude_deck/mod.rs:457-473` |
| ClaudeDeck | Connect / disconnect Claude Code hook | no | no | no | no | M | Y (`claude_hook::settings::connect_file/disconnect_file`) | small | `src/core/claude_hook/settings.rs:363,374` |
| ClaudeDeck | Answer a held question or approval on the card, keep / stop keeping a chat, hide a chat, group chats, show picked chat in the Claude app | no | no | no | no | M to H (answers an approval for Claude) | P: hold logic is core (`claude_hold`, `host/waits.rs`), the answer is a UI action | big | `src/core/claude_hold.rs`, `src/core/host/waits.rs:16-80`, `src/plugins/claude_deck/answer/` |
| ClaudeDeck | Read state: chats, waits, usage, news, servers, stats | no | no | no | no | L | Y: data comes from core modules (`claude_sessions`, `claude_waits`, `claude_usage`), not rendered to JSON | small | `src/core/claude_sessions.rs`, `claude_usage.rs` |
| ClaudeDeck | Open a terminal on a server (ssh) | no | no | no | no | M | Y (list pick) | small | `traits.rs:453-459` |
| Windows | List open windows, switch to / close / move to next monitor (palette inspector actions) | no | no | no | no | L / H (close) | P: `window_actions.rs`, `windows_list.rs` are core | small | `src/core/window_actions.rs`, `src/core/windows_list.rs` |

## Big gaps

1. No way to reach the running WinCraft with an arbitrary command. A second copy exits silently; only `--quit` and the Claude hooks reach it. Needs one new door (a `WM_COPYDATA` code, or a named pipe) that carries a command id plus arguments and returns a JSON reply. Without it, nothing else below can be called.
2. No MCP server at all. It must be a separate small process (stdio) that talks to the running WinCraft through the new door. WinCraft itself must not open a network port (Constitution Principle 5, no background things the user did not switch on, and no server).
3. No JSON anywhere. Every read (windows, layout, chats, settings values, plugin list) needs a serializer. Settings and config already use serde, so settings reads are cheap; windows and chats are not.
4. No audit log of actions. A line per agent call (who, command id, arguments, dry-run or real, result, risk) must be added, kept in `%LOCALAPPDATA%\WinCraft\`, with no secret values.
5. No `--dry-run`. Every changing action needs a "what would change" answer. Plugin commands do not declare this; only `PaletteCommand.confirm` hints at risk.
6. Bitwarden is a policy problem, not a build problem. Reading a password into an agent's output breaks the point of the vault. Proposal: agents get no copy-secret and no unlock; they may lock and sync only.
7. ClaudeDeck "answer an approval on the card" (and the answer card itself) is an action that approves things for Claude. Needs risk H, an exceptions queue entry for the owner, and care that an agent cannot approve its own request.
8. Palette search and the window strip/card menus are screen-driven. Search results are `ResultItem` with a UI `Action`; a headless "search, then act on result N" needs the providers called without the palette window.
9. Plugin commands have no stable name. The numeric `u32` ids and the labels change over time, so an agent's script would break. A stable `slug` per command is needed (hotkey `name` strings exist for hotkeys only).

## Small gaps

About 28 rows are small: the logic is already in `Host::run_command` or `HostRequest`, and only the door, the JSON, the dry-run and the audit line are missing. Examples:

- All WinCraft palette commands (open settings, update, detailed log, mark seen, centre palette).
- Plugin on/off and reset, theme and mode, General and About toggles.
- All plugin settings fields through the one `SetSetting` request (one door for about 75 fields).
- Hotkey set / remove / reset (`SetHotkey`, `SetShortcuts`).
- Layout restore / save / forget, bookmark add / edit / delete.
- Connect / disconnect Claude Code hook.
- Read-only status calls: version, update state, plugin list and enabled state, hotkey owners (like `--hotkey-verdict`).
- Existing CLI doors (`--quit`, `--install`, `--uninstall`, `--hotkey-verdict`) only need `--json`, an exit-code table and, for quit/uninstall, `--dry-run`.

## Registry judgement

A command registry would pay off, and WinCraft is unusually well placed for one. There are about 250 actions but only a few mechanisms: `CommandId` (host commands and plugin hotkey / tray / palette actions), `HostRequest` (settings, hotkeys, plugin on/off, updates), `LayoutAction`, and plugin-declared `settings_fields()`. All of them already run in `Host` without a window, and the plugins already declare commands and settings as data (Constitution Principle 3). That declaration can BE the registry: add to `PaletteCommand` and `SettingField` a stable `slug`, a `risk` (L/M/H, with `confirm` already meaning H), and an optional `dry_run` hook that returns "what would change". Then one generic dispatcher gives `wincraft cmd list`, `wincraft cmd run <slug> [--dry-run] [--json]`, `wincraft setting get|set <plugin>.<key>`, and an MCP server that lists the same table. Writing a new plugin command then gives the agent door for free, which keeps the "agent-first or it does not merge" rule cheap to follow.

What the registry would not cover for free, and needs its own work: the read side (JSON for windows, layout, chats), the prompt-driven commands (rename, resize, pin, keep awake for) that ask for a value, the secret policy for Bitwarden, and the ClaudeDeck card answers.

Suggested order: (1) one door into the running instance with JSON reply and an audit line; (2) stable slugs and risk on host commands and plugin commands; (3) generic `setting get/set` over `SetSetting`; (4) `--json` and `--dry-run` on the existing four CLI flags; (5) the stdio MCP server over the same door; (6) read-side JSON; (7) the hard cases.
