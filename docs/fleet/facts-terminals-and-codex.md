# Facts: terminal sessions and Codex (stage D3, step 1)

Measured on 2026-12-22 on one PC: Windows 11 26200, Codex CLI 0.179.0, Claude Code on the same PC. No product code. Ids and handles below are shortened or made up.

## Result

| Question | Answer |
|---|---|
| Codex hooks run in `codex exec` | works |
| Codex hooks run in the interactive CLI | works |
| `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PermissionRequest`, `Stop` arrive | works |
| `SessionEnd` when `codex exec` finishes | works |
| `SessionEnd` when the process is killed or its window is closed | does not |
| `PermissionRequest` hook answers allow or deny | works (allow and deny in `exec`, deny in the interactive CLI) |
| A hook that takes 30 s | works: Codex waits, then goes on |
| A hook command that starts with a quoted path | does not: nothing runs, no message |
| From a hook to the Windows Terminal **window** | works |
| From a hook to one Windows Terminal **tab** | works with a title marker and UI Automation |
| Plain console (conhost) window | works |
| WSL inside Windows Terminal | works for the window and the tab (hook simulated, not a Claude or Codex run in WSL) |
| VS Code terminal | not tested: VS Code refused to start, an update was pending |
| Claude Code `Stop` hook in a terminal | not tested: `claude -p` could not sign in ("this login reached its time limit"; run `claude auth login`) |
| Codex desktop app hooks | not tested |
| Codex `/hooks` trust screen, hook timeout running out, split panes, `suppressApplicationTitle` | not tested |

## Recommendation for steps 2 to 5

**Done-when point 3 can hold for Windows Terminal at window level. Tab level also worked, but it rests on a trick, so promise the window and do the tab as best effort.**

- Step 2: keep the pid and start time of `claude.exe` or `codex.exe` from the hook's parent chain. Drop the row when that process is gone. `SessionEnd` alone is not enough.
- Step 3: do not look for `WindowsTerminal.exe` in the chain. On `Enter`, `AttachConsole(that pid)`, `GetConsoleWindow`, then `GetAncestor(..., GA_ROOTOWNER)`. In conhost this gives the console window itself.
- Step 3, tab: set a short marker title on the attached console, find the `TabItem` with that name by UI Automation, call `SelectionItemPattern.Select()`, restore the title.
- `AttachConsole` is one per process: do it on one thread, then `FreeConsole`.
- Step 4: write the Codex hook command so it does not begin with a quote (Codex ran hooks through `pwsh.exe`). A path with spaces probably needs `& "path" args`; not tested.
- Step 4: the hook input has `transcript_path`, `cwd`, `prompt` and `last_assistant_message`, so no file search is needed for status. Tell the person to trust the hooks once with `/hooks`.
- Step 5: answer `PermissionRequest` with `hookSpecificOutput.decision.behavior` = `allow` or `deny`. Give the hook a long timeout (default 600 s by the docs).
- `SessionEnd` has a 1 s default and 3 s maximum (docs): the hook must be fast there.

## Measured for step 5 (2026-12-22)

With a scratch `CODEX_HOME`, asking Codex itself which hooks it reads (`codex app-server`, the call `hooks/list`), and with PowerShell 7 and 5:

- Codex reads the entries as **Connect to Codex** writes them, all seven, with no warning. A new entry says `untrusted`. A `SessionEnd` or `Interrupt` time above 3 seconds is cut to 3 with a warning. An event name Codex does not know is ignored.
- PowerShell does not wait for `wincraft.exe --codex-hook`, because the exe has no console window. The answer would never reach Codex. With ` | Write-Output` after it PowerShell waits, the input arrives byte for byte, and the answer comes back. `$input | ...` changes the letters of other languages, so it is not used.
- A path with spaces works as `& "path" --codex-hook | Write-Output`.
- The whole way works with made-up events: PowerShell, the hook, a test copy of WinCraft, the card, and back `allow` or `deny`. The answers were written by a script, not clicked.

## Codex

### Install

`npm install -g @openai/codex` (publisher `openai-publisher` and OpenAI staff on npm, repository `github.com/openai/codex`). Installed 0.179.0 to `C:\Users\<you>\AppData\Roaming\npm`. Uninstall: `npm uninstall -g @openai/codex`.

### How the test ran

Six tiny runs with model `gpt-6-luna`, effort `low`, in an empty folder under `%TEMP%`: four `exec` runs, one `exec` run killed before its model call, one interactive run in Windows Terminal. Hooks were given only as `-c hooks.<Event>=[...]` overrides, with `--dangerously-bypass-hook-trust` for that run. `--trust` was not used, because it saves the trust.

The hook command ran as a child of `pwsh.exe`:

```
python.exe < pwsh.exe < codex.exe < node.exe < (the shell) < ...
```

With the command written as `"C:\...\python.exe" "C:\...\probe.py" ...` no hook ran and Codex reported nothing. Without the quotes all hooks ran.

### Events and fields

All fields are strings, except where noted.

| Event | Fields |
|---|---|
| every event | `session_id`, `transcript_path`, `cwd`, `hook_event_name` |
| `SessionStart` | `model`, `permission_mode`, `source` (`startup`) |
| `UserPromptSubmit` | `model`, `permission_mode`, `turn_id`, `prompt` |
| `PreToolUse` | `model`, `permission_mode`, `turn_id`, `tool_name` (`Bash`), `tool_use_id`, `tool_input` {`command`} |
| `PermissionRequest` | `model`, `permission_mode`, `turn_id`, `tool_name`, `tool_input` {`command`, `description`, `sandbox_permissions`} |
| `Stop` | `model`, `permission_mode`, `turn_id`, `stop_hook_active` (bool), `last_assistant_message` |
| `SessionEnd` | `reason` |

Example with made-up values:

```json
{"session_id": "0000-aaaa", "turn_id": "0000-bbbb", "cwd": "C:\\work\\demo",
 "transcript_path": "C:\\Users\\<you>\\.codex\\sessions\\2026\\01\\02\\rollout-....jsonl",
 "hook_event_name": "PermissionRequest", "model": "some-model", "permission_mode": "default",
 "tool_name": "Bash", "tool_input": {"command": "echo hi > a.txt", "description": "why", "sandbox_permissions": "require_escalated"}}
```

`PermissionRequest` fired in `exec` when run with `-s read-only` and `approval_policy="on-request"`. With allow, the command ran with exit code 0 and wrote its file. With deny, no file appeared. A 30 s `UserPromptSubmit` hook and a 30 s `PermissionRequest` hook (timeout 60) were both waited for. In the interactive run the deny answer also stopped the file.

`SessionEnd` arrived after each finished `exec` run. It did not arrive after `taskkill /F /T` of Codex, and not after the interactive window was closed (`WM_CLOSE`; the Codex process ended). It also did not arrive while the interactive session sat idle. Ending by `/quit` was not tested (no key input allowed).

### Files

- Sessions: `.codex\sessions\<yyyy>\<mm>\<dd>\rollout-<time>-<session id>.jsonl`. Each line: `timestamp`, `ordinal`, `type`, `payload`.
- Line types (with `payload.type`): `session_meta`, `turn_context`, `world_state`, `token_usage_record`, `event_msg` (`task_started`, `task_complete`, `token_count`, `item_completed`, `thread_settings_applied`), `response_item` (`message`, `custom_tool_call`, `custom_tool_call_output`, `additional_tools`, `configuration_update`).
- `session_meta` has `cwd`, `source`, `originator` (`codex_exec` or `codex-tui`), `cli_version`, and also account ids (do not show them).
- Title: the database `state_5.sqlite`, table `threads`, has `title` (the first prompt), `first_user_message`, `preview` and `name`. The interactive session got a short made name in `name` and in `session_index.jsonl` (`id`, `thread_name`, `updated_at`). `exec` sessions had no name. The terminal tab title was `<name> | <folder>`.
- Changed by Codex itself in `.codex` during the test (the desktop app was also running, so not all of it is surely ours): new `sessions\...`, `history.jsonl`, `turn_metadata_1.sqlite`, `version.json`, `tui-thread-reference-capabilities\`, a sandbox log; changed `session_index.jsonl`, the `state`, `logs` and model cache files, and `config.toml` (43 bytes longer after the interactive run; the new line was not read). No trust entry for the test folder was saved. `auth.json` did not change.

## Terminals

The test hook recorded its parent chain (pid, exe, start time), the visible windows of each parent, and tried `AttachConsole` on the parents.

### The parent chain

| Started as | Chain above the hook or script |
|---|---|
| `wt` tab, cmd | `cmd.exe < WindowsTerminal.exe < svchost.exe` |
| Claude Code hook in that tab | `bash.exe < bash.exe < claude.exe < cmd.exe < WindowsTerminal.exe` |
| Console that Windows handed to Windows Terminal (default terminal) | `cmd.exe < (the program that started it)`: no `WindowsTerminal.exe` |
| WSL tab, Windows program called from bash | `wsl.exe < wsl.exe < WindowsTerminal.exe` |
| conhost | `cmd.exe < conhost.exe` |

So the chain reaches Windows Terminal only when Windows Terminal started the shell. Even then it is useless for picking a window: one `WindowsTerminal.exe` process owned six windows at the time of the test.

### The console window

A Claude or Codex hook has no console window of its own. Attaching to its Git Bash or `pwsh.exe` parent succeeds but gives no window. Keep walking up:

```
bash.exe   attached, no window
bash.exe   attached, no window
claude.exe PseudoConsoleWindow -> root owner CASCADIA_HOSTING_WINDOW_CLASS (the right window)
codex.exe  PseudoConsoleWindow -> root owner CASCADIA_HOSTING_WINDOW_CLASS
conhost:   claude.exe ConsoleWindowClass (its own root owner)
```

This was right for a `wt` tab, a handed-over console (a second window) and a WSL tab. For WSL the pid to use is `wsl.exe`. `WT_SESSION` is set in `wt` tabs but was absent in the handed-over console, and no command turns it into a window or tab.

### One tab

`wt -w fleet-test focus-tab -t 0` and `-t 2` switched the tab. The numbers matched the order of tabs in UI Automation. The first call did not bring the window to the front, the second did. But `-w` needs the window's name or id, and there is no way to learn these for a window the person opened. So it cannot serve WinCraft.

What did work, from a separate process:

```
set console title FLEETMARK-x  ->  tabs: [0] 'FLEETMARK-x'  [1] 'claude'  [2] '...python.exe' selected
restore the title
SelectionItemPattern.Select() on [1]  ->  [1] selected=True
```

Tab names alone cannot identify a session: two tabs were both called `claude`. `Select()` switches the tab; bring the window forward separately with its handle. Select() was tried while our window was already in front.

## Codex 0.179: one service for every terminal (measured 2026-12-22)

- The first `codex` in a terminal starts `codex.exe app-server --listen unix://
  --managed-daemon` from `~\.codex\packages\app-server-daemon`. The sessions of
  every terminal run in it, and it goes on after the terminals end.
- The first line of such a session says source `vscode` and originator
  `codex-tui`. Before, the source was `cli`. An editor's session has another
  originator, so the originator tells a terminal's session.
- The hook runs under the service, not under the terminal's `codex`. Neither its
  input nor its environment names the terminal.
- The title of the terminal's console is the chat's name and its folder, "Say
  hello | fleet-test". The hook picks the terminal by the folder in the title,
  then one that no other session has, then the one that started last before the
  session was created.

## An approval that outlives its turn (2026-12-22, Codex 0.179, on the user's PC)

- Started with `codex -a on-request`. Without it Codex did not ask at all in
  this folder.
- 22:09:20 the `PermissionRequest` hook waits. 31 s later Codex puts the
  command in the background ("Script running with cell ID 1"), and at 22:09:58
  it ends its turn with "Approval is pending". `Stop` comes while the
  `PermissionRequest` hook still waits.
- Codex shows no question of its own while the hook waits. So a message,
  another tool or the end of the turn is never the answer. Only the hook's own
  end is, or `Interrupt`.
- Not known: whether the command still runs when the user allows it after the
  turn's end. The user's test 107 shows it.
