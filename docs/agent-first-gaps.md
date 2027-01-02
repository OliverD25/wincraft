# WinCraft and Fleet: what agents can do, and what they cannot yet

Agent-first means: every action a person can do, an agent can do too, through a CLI command and an MCP tool, with JSON output, `--dry-run` for changes, a verify step, an audit log line and a risk level.

The table below is written from the code (`src/core/agent_coverage/`), so it is always true. `wincraft coverage` and `fleet coverage` print it for one app, and `--missing` prints only the gaps.

What keeps the table whole:

- Each enum of actions in the code names a row for each action (`covered!` beside the enum). A new action does not compile in the tests without one.
- Each label of [ui-map.md](ui-map.md) is sorted in `src/core/agent_coverage/labels.txt`: under a row, or as one that only looks, or as plain text. A new label fails a test until it is sorted.
- [tools/agent-gaps.txt](../tools/agent-gaps.txt) lists the known gaps. A test compares it with the table, and `tools\check.ps1` fails when it has a name that `main` does not have. So the list only gets shorter.

After a change of the rows, write the table again: `cargo test write_the_gap_table -- --ignored`.

<!-- coverage: made by src/core/agent_coverage, do not edit -->
MCP: no MCP server yet (stage A2).

| Area | Action | Name | Where | App | Agents |
|---|---|---|---|---|---|
| Agents | See what agents can do in this app | `agents.map` | A terminal | both | `describe` |
| Agents | See which actions have a command | `agents.coverage` | A terminal | both | `coverage` |
| Agents | Let agents change WinCraft, or stop them | `agents.switch` | Settings, General | both | closed: only the user opens or closes the agents' door |
| Agents | Connect Claude Code or Codex, or disconnect it | `agents.connect` | The chat list's settings page | both | closed: only the user connects an agent's tool; waits for stage A4 |
| Commands | See the commands, their risk and whether they can run now | `commands.list` | The command lists, a click on a command | both | `cmd list` |
| Commands | Run a command | `commands.run` | The command lists, a click on a command | both | `cmd run`, every one |
| Commands | Run a command that quits, deletes, installs or moves a window | `commands.high-risk` | The same places, often with a second Enter | both | closed: high risk: waits for the owner queue of stage A4 |
| Commands | Pick the sound device | `commands.audio-output` | Palette, Audio: Switch Output Device | WinCraft | **missing** |
| Commands | Keep the PC awake for a picked time | `commands.keep-awake-for` | Palette, Display: Keep Awake for | WinCraft | **missing** |
| Commands | Write a few words into the detailed log at this moment | `commands.log-mark` | Palette, Detailed log: Mark this moment | WinCraft | **missing** |
| Settings | See the settings and their values | `settings.list` | Settings | both | `setting list` |
| Settings | See one setting | `settings.read` | Settings | both | `setting get` |
| Settings | Find a setting by its words | `settings.find` | Settings, the search box | both | `setting find` |
| Settings | Change a setting | `settings.change` | Settings | both | `setting set`, every one |
| Settings | Press a button of a settings page | `settings.press` | Settings | both | `setting press`, every one |
| Settings | Press a button that deletes, resets or connects | `settings.press-risky` | Settings | both | closed: high risk: waits for the owner queue of stage A4 |
| Settings | Set a page of settings back to its defaults | `settings.reset-page` | Settings, the page, Reset to defaults | both | `setting reset` |
| Settings | Change how the palette searches: files, web and AI address, shell, learning | `settings.palette-search` | Settings, General, Palette search | WinCraft | `setting set` |
| Settings | Write the custom command of the terminal shell, or switch to it | `settings.terminal-custom` | Settings, General, Terminal shell, Custom | WinCraft | closed: only the user chooses the program the palette starts for typed commands |
| Settings | Clear what the palette learned from your picks | `settings.clear-usage` | Settings, General, Clear usage history | WinCraft | **missing** |
| Settings | Show or hide the tips, or show all again | `settings.tips` | Settings, General, Show tips | WinCraft | `setting set` |
| Settings | See whether the command is on the PATH | `settings.path-status` | Settings, General | both | `path status` |
| Settings | Put the command on the PATH | `settings.path-add` | Settings, General | both | `path add` |
| Settings | Take the command off the PATH | `settings.path-remove` | Settings, General | both | `path remove` |
| Plugins | See the plugins and which are on | `plugins.list` | Settings, Plugins | WinCraft | `plugin list` |
| Plugins | Turn a plugin on | `plugins.turn-on` | Settings, Plugins | WinCraft | `plugin on` |
| Plugins | Turn a plugin off | `plugins.turn-off` | Settings, Plugins | WinCraft | `plugin off` |
| Plugins | See the plugins of the store | `plugins.store` | Settings, Plugin Store | WinCraft | **missing** |
| Hotkeys | See the keys of a command | `hotkeys.read` | Settings, Hotkeys | both | `hotkey get` |
| Hotkeys | Give a command other keys | `hotkeys.change` | Settings, Hotkeys | both | `hotkey set`, every one |
| Hotkeys | Take the keys of a command away | `hotkeys.remove` | Settings, Hotkeys, Remove hotkey | both | `hotkey remove` |
| Hotkeys | Set the keys of a command back to the default | `hotkeys.reset` | Settings, Hotkeys, Reset to default | both | `hotkey reset` |
| Hotkeys | Set all keys back to the defaults | `hotkeys.reset-all` | Settings, Hotkeys, Reset all | both | `hotkey reset` |
| Hotkeys | See what holds a combination, and which are free | `hotkeys.check` | Shortcut manager | WinCraft | **missing** |
| Hotkeys | Change or remove the keys of a Windows shortcut file | `hotkeys.shortcut-file` | Shortcut manager, Change and Remove key | WinCraft | **missing** |
| Hotkeys | Press a combination for real to see what it does | `hotkeys.try` | Shortcut manager, Press it for real | WinCraft | **missing** |
| Updates | Only look for a newer version | `updates.check` | Settings, About, Check for updates | both | **missing** |
| Updates | Stop the download of a new version | `updates.cancel` | Settings, About, Cancel | both | **missing** |
| Updates | Hide the "Update ready" row until the next version | `updates.hide` | Palette, Ctrl+Del on the row | WinCraft | **missing** |
| Updates | Install WinCraft on this PC, or remove it, with an answer in JSON | `updates.install-app` | A terminal: --install and --uninstall | both | **missing** |
| Palette | Search as the palette does and read the results | `palette.search` | Palette, the search box | WinCraft | **missing** |
| Palette | Use a result: open it, copy it, or run its terminal command | `palette.use-result` | Palette, Enter on a row | WinCraft | **missing** |
| Palette | Forget one pick, so the result ranks lower | `palette.forget-pick` | Palette, Forget this pick | WinCraft | **missing** |
| Palette | Put the palette at another place of the screen | `palette.place` | Palette, drag it | WinCraft | **missing** |
| Windows | See the open windows | `windows.list` | Palette and the WindowDeck strip | WinCraft | **missing** |
| Windows | Bring a window to the front | `windows.switch` | Palette, Switch to window; a card of the strip | WinCraft | **missing** |
| Windows | Minimize a window | `windows.minimize` | Palette, the actions of a window | WinCraft | **missing** |
| Windows | Close a window | `windows.close` | Palette, Close window; the strip; Quick access | WinCraft | **missing** |
| Windows | Move a window to another monitor | `windows.monitor` | Palette, Move to next monitor; the strip | WinCraft | **missing** |
| Windows | Move a window to another desktop, or show it on all | `windows.desktop` | The strip, the menu of a card | WinCraft | **missing** |
| Windows | Change the order of an app's windows in the taskbar | `windows.order` | The strip, drag a card; two hotkeys | WinCraft | **missing** |
| Windows | Give a window a name, or take it away | `windows.rename` | The strip, Rename; palette, Rename the active window | WinCraft | **missing** |
| Windows | Open a new window of an app | `windows.new` | The strip | WinCraft | **missing** |
| Windows | Group windows: make, rename, add to, take out, ungroup | `windows.groups` | The strip, the menu of a card or a stack | WinCraft | **missing** |
| Monitors | Cover a monitor with black, or uncover it | `monitors.cover` | The hotkeys Cover the monitor | WinCraft | **missing** |
| Monitors | Turn a monitor off | `monitors.turn-off` | The hotkeys Turn the monitor off | WinCraft | **missing** |
| Monitors | Wake all monitors | `monitors.wake` | The tray menu and a hotkey, Wake all monitors | WinCraft | **missing** |
| Saved layout | Save the layout now | `layout.save` | Settings, Layout, Save now; a hotkey | WinCraft | `layout save` |
| Saved layout | Put all windows back as they were saved | `layout.restore` | Settings, Layout, Restore now; the tray menu; a hotkey | WinCraft | closed: moves the user's windows: waits for the owner queue of stage A4 |
| Saved layout | Read the saved layout and its recent activity | `layout.read` | Settings, Layout | WinCraft | `layout list` |
| Saved layout | Forget a saved window | `layout.forget` | Settings, Layout, Forget | WinCraft | `layout forget` |
| Saved layout | Save another desktop for a window | `layout.desktop` | Settings, Layout, a window's desktop | WinCraft | `layout desktop` |
| Saved layout | Put an app's windows back after it restarted | `layout.put-back` | The LayoutKeeper notice, Restore old order and Restore old places | WinCraft | closed: moves the user's windows: waits for the owner queue of stage A4 |
| Quick access | See the pins | `pins.list` | Quick access | both | `pins list` |
| Quick access | Put a chat, a window or a pin at a number or a letter | `pins.put` | Quick access; the menu of a chat | both | `pins put` |
| Quick access | Take a pin away | `pins.remove` | Quick access, Unpin; the menu of a chat | both | `pins remove` |
| Quick access | Jump to a pin | `pins.jump` | Quick access, its number or letter | WinCraft | **missing** |
| Quick access | Give the place and label of a pin to another window | `pins.replace` | Quick access, Re-pin the window I was in | WinCraft | **missing** |
| Quick access | Change how a pin finds its window, and its label | `pins.edit` | Quick access, Edit details | WinCraft | **missing** |
| Bookmarks | See the bookmarks | `bookmarks.list` | Settings, Bookmarks | WinCraft | `bookmarks list` |
| Bookmarks | Add a bookmark | `bookmarks.add` | Settings, Bookmarks, Add bookmark | WinCraft | `bookmarks add` |
| Bookmarks | Change a bookmark | `bookmarks.edit` | Settings, Bookmarks, Edit | WinCraft | `bookmarks edit` |
| Bookmarks | Remove a bookmark | `bookmarks.remove` | Settings, Bookmarks, Delete | WinCraft | `bookmarks remove` |
| Bitwarden | Unlock the vault with the master password | `bitwarden.unlock` | Palette, Unlock Bitwarden | WinCraft | closed: no Bitwarden secret goes to an agent |
| Bitwarden | Search the vault, show an item, copy a password, a code or a card | `bitwarden.secrets` | Palette, bw | WinCraft | closed: no Bitwarden secret goes to an agent |
| Chats | Read the chats: state, project, model, forks, what each waits for | `chats.read` | The list of chats | both | `chats list` |
| Chats | Read one chat: what it says, its context, tokens and tasks | `chats.look` | The page Stats beside the list | both | `chats show` |
| Chats | Turn mini mode on or off | `chats.mini-mode` | The header of the list; a hotkey | both | **missing** |
| Chats | Open a chat in its app or its terminal | `chats.open` | The list, Open the chat | both | **missing** |
| Chats | See the favorite chats | `chats.favorites` | The list, Favorites | both | `favorites list` |
| Chats | Make a chat a favorite | `chats.favorite-add` | The menu of a chat, Add to favorites | both | `favorites add` |
| Chats | Take a chat out of the favorites | `chats.favorite-remove` | The menu of a chat, Remove from favorites | both | `favorites remove` |
| Chats | Change the order of the favorites | `chats.favorite-move` | The list, drag a favorite | both | `favorites move` |
| Chats | Give a chat an icon, or remove it | `chats.icon` | The menu of a chat, Set an icon | both | `chats icon` |
| Chats | Put a chat or a sub-session that is not listed into the list | `chats.add` | The list, Add a chat; the page Sessions, Add | both | **missing** |
| Chats | Keep a chat in the list always, or stop | `chats.keep` | The menu of a chat, Always keep | both | **missing** |
| Chats | Write a note on a chat, or remove it | `chats.note` | The menu of a chat, Add a note | both | **missing** |
| Chats | Hide a chat, or show it again | `chats.hide` | The menu of a chat, Hide this chat | both | **missing** |
| Chats | Hide a sub-session from the list, or show it again | `chats.sub` | The eye and the menu of a sub-session; the line under its chat; the page Sessions | both | `chats sub` |
| Chats | Fold the sub-sessions of a chat, in the list or at the right | `chats.fold` | The arrow before the chat or above its sub-sessions, its menu, or Space | both | `chats fold` |
| Chats | Show the folded sub-sessions of a chat again | `chats.unfold` | The arrow before the chat or above its sub-sessions, its menu, or Space | both | `chats unfold` |
| Chats | Rename a chat, also in its app | `chats.rename` | The menu of a chat, Rename the chat | both | **missing** |
| Chats | Start a fork of a chat | `chats.fork` | The menu of a chat, Fork in a terminal | both | **missing** |
| Chats | Put a chat into a group, or at another place in it | `chats.move` | Drag the chat; its menu, Move to group; Alt+Up and Alt+Down | both | `chats move` |
| Chats | Make a new group, empty or with a chat | `chats.move-to-group` | The menu of a chat, Move to group, New group with this chat; the menu of a group | both | **missing** |
| Chats | Give a group an icon, or remove it | `groups.icon` | The menu of a group, Set a group icon | both | `groups icon` |
| Chats | Rename a group | `groups.rename` | The menu of a group | both | **missing** |
| Chats | Give a group a colour | `groups.colour` | The menu of a group, Colour | both | **missing** |
| Chats | Move a group up or down | `groups.move` | The menu of a group | both | **missing** |
| Chats | Take a group apart | `groups.ungroup` | The menu of a group, Ungroup | both | **missing** |
| Open chats as tabs | See the open tabs | `tabs.list` | The tabs over the right part | both | `tabs list` |
| Open chats as tabs | Open a chat in a tab that stays | `tabs.open` | The tabs over the right part | both | `tabs open` |
| Open chats as tabs | Close a tab | `tabs.close` | The tabs over the right part | both | `tabs close` |
| Open chats as tabs | Pin a tab | `tabs.pin` | The menu of a tab, Pin, or Ctrl+Shift+P | both | `tabs pin` |
| Open chats as tabs | Take the pin off a tab | `tabs.unpin` | The menu of a tab, Unpin, or Ctrl+Shift+P | both | `tabs unpin` |
| Open chats as tabs | Change the order of the tabs | `tabs.move` | The tabs, drag one or press Ctrl+Shift+PageUp | both | **missing** |
| The Inbox | See the chats that need you, the new replies and the count | `inbox.read` | The tab Inbox | both | `inbox list` |
| The Inbox | Read the questions and approvals that wait, and the ones handled | `waits.read` | The tab Inbox | both | `waits list` |
| The Inbox | Answer a question or an approval of a chat | `waits.answer` | The answer card and the tab Inbox | both | closed: an agent must not approve its own request; waits for stage A4 |
| The Inbox | Take a chat out of Handled and older replies | `waits.remove-handled` | The tab Inbox | both | **missing** |
| The Inbox | Read the replies of the last day | `news.read` | The tab Inbox, unfold a chat | both | `news list` |
| The Inbox | Mark the replies as seen | `news.mark-seen` | The tab Inbox, Mark all seen | both | **missing** |
| Tasks | See the tasks that wait for you | `tasks.list` | The tab Tasks | both | `tasks list` |
| Tasks | Hide a project or a task | `tasks.hide` | The tab Tasks, Hide project; the page Tasks, Hide this task | both | `tasks hide` |
| Tasks | Show a hidden project or task again | `tasks.show` | The tab Tasks, Show project and Show this task | both | `tasks show` |
| Tasks | See the steps of a task, its options and the report | `tasks.steps` | The page Tasks | both | `tasks steps` |
| Tasks | Tick a step, say it looks wrong, or take that back | `tasks.tick` | The page Tasks, a step | both | `tasks tick` |
| Tasks | Pick an option of a decision | `tasks.choose` | The page Tasks, an option | both | **missing** |
| Tasks | Mark a task with no steps as done | `tasks.mark-done` | The page Tasks, Mark as done | both | **missing** |
| Tasks | See the files of a step and the apps that open them | `tasks.apps` | The page Tasks, a right-click on a file | both | `tasks apps` |
| Tasks | Open a file of a step with an app | `tasks.open-with` | The page Tasks, Open with | both | `tasks open` |
| Tasks | Add an app to the list Open with | `tasks.add-app` | The page Tasks, Add an app to this list | both | **missing** |
| Roadmap | Read the goal, the stages and the work of a project | `roadmap.read` | The page Roadmap | both | `roadmap show` |
| Usage | Read the tokens and the cost by chat, model and day | `usage.read` | The tab Stats and the page Stats | both | `usage show` |
| Servers | Read the servers: load, chats, jobs, services | `servers.read` | The tab Servers | both | `servers list` |
| Servers | Open a terminal on a server | `servers.terminal` | The command Open a terminal on a server | both | **missing** |
| First start | Copy the chat list and its settings from the other app | `start.copy-list` | The first window; the settings page | Fleet | `setting press` |
| First start | Start with an empty list | `start.empty` | The first window, Start empty | Fleet | `cmd run` |
<!-- coverage end -->

## History

The first report (2026-12-15) was made by hand: about 250 actions, none with a command. Stage A1 (2026-12-16) built the door and closed most of them. On 2026-12-29 bookmarks turned out to have had no command all along, because they were neither a palette command nor a setting. The check above is there so that this cannot happen again. The old report is in the git history of this file.

## Design notes that still hold

### How a second process reaches the running WinCraft

Two ways, both on the hidden host window (class name from `host::CLASS_NAME`, found with `FindWindowW`):

1. `PostMessageW(WM_CLOSE)`: used by `--quit` (`src/core/quit.rs:52-56`).
2. `SendMessageTimeoutW(WM_COPYDATA)` with a private `dwData` code and a text payload: used by the Claude hooks (`src/core/claude_waits.rs:248-287`). The handler is `copy_data` (`src/core/host/waits.rs:16`, routed at `src/core/host/wndproc.rs:589`). It returns 0 for a code it does not know, so it can be extended with new codes.

There is no named pipe, no local socket, no HTTP port. A generic "run command X" message does not exist yet, but the WM_COPYDATA path is the natural place for one.

### Config files: not re-read while running

`Config::load()` is called once, at start (`src/main.rs:164`; also `install.rs` for the installer). Plugin files `plugins/<id>.json` are loaded when a plugin slot is created (`src/core/host/plugins.rs:95`). A grep for file watchers (`ReadDirectoryChanges`, `FindFirstChangeNotification`, `notify::`) finds none. So an agent that edits `config.json` or `plugins/<id>.json` while WinCraft runs changes nothing, and WinCraft may overwrite the edit on its next save. Editing the files is **not** a valid door.

### Hard cases

- **Bitwarden** is a question of policy, not of work: reading a password into an agent's output breaks the point of the vault. Agents may lock and sync it, and no more.
- **Answering an approval on the card** approves something for an agent. An agent must not approve its own request, so this waits for the owner queue of stage A4.
- **Palette search** needs its search providers called without the palette's window: a result is a `ResultItem` with a UI `Action`.
- **The MCP server** (stage A2) is a separate small process (stdio) that talks to the running WinCraft through the same door. WinCraft itself opens no network port (Principle 5).
- **The older flags** (`--quit`, `--install`, `--uninstall`, `--hotkey-verdict`) print plain text, with no JSON and no `--dry-run`.
