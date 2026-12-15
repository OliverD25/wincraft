# Agent-first

Agent-first: yes (since 2026-12-15; the conversion runs as stages A1-A4 of [roadmap.md](roadmap.md))
CLI: `wincraft <noun> <verb>`: `describe`, `cmd list|run`, `setting list|get|set`, `hotkey get|set`, `plugin list|on|off`, `help` (stage A1 steps 2-4); JSON out, exit 0 done, 1 failed, 2 refused; `--dry-run` on every change. It talks to the running WinCraft through one `WM_COPYDATA` (src/core/agent_door.rs); `describe` and `help` work without it. Try it on a test copy: `WINCRAFT_INSTANCE=<suffix>` on both the test WinCraft and the command (CONTRIBUTING.md, "Testing next to your own WinCraft").
Audit: one JSON line per change in `%LOCALAPPDATA%\WinCraft\agent-audit.jsonl` (never a secret); a WinCraft notice with Undo after each change.
Switch: `agent_door` in config.json (on by default; the Settings switch comes in step 5).
Describe: `wincraft describe [<name>] [--goal "<text>"]` (stage A1) / MCP tool `describe` (stage A2)
MCP: `wincraft --mcp` (stdio, stage A2)
Test data: a test copy of WinCraft next to the real one (CONTRIBUTING.md, "Testing next to your own WinCraft")
Verify: per command (stage A1)
Command registry: yes — about 250 actions and three doors (palette, CLI, MCP); the plugin command and setting declarations in src/core/traits.rs become the registry once they carry a stable name and a risk level.

Merge guard: it starts when stage A1 is done. Until then a new feature notes its
missing command as a row in [agent-first-gaps.md](agent-first-gaps.md).

## Actions

Filled in during stage A1, from the registry. The full list today is in
[agent-first-gaps.md](agent-first-gaps.md).
