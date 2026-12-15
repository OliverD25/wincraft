# Agent-first

Agent-first: yes (since 2026-12-15; the conversion runs as stages A1-A4 of [roadmap.md](roadmap.md))
CLI: `wincraft <noun> <verb>` (stage A1; today only --quit, --install, --uninstall, --hotkey-verdict, --claude-app-find)
Describe: `wincraft describe` / MCP tool `describe` (stage A1 / A2)
MCP: `wincraft --mcp` (stdio, stage A2)
Test data: a test copy of WinCraft next to the real one (CONTRIBUTING.md, "Testing next to your own WinCraft")
Verify: per command (stage A1)
Command registry: yes — about 250 actions and three doors (palette, CLI, MCP); the plugin command and setting declarations in src/core/traits.rs become the registry once they carry a stable name and a risk level.

Merge guard: it starts when stage A1 is done. Until then a new feature notes its
missing command as a row in [agent-first-gaps.md](agent-first-gaps.md).

## Actions

Filled in during stage A1, from the registry. The full list today is in
[agent-first-gaps.md](agent-first-gaps.md).
