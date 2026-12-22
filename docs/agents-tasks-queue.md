# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-claude-deck`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does | D4 | S | src/lib.rs, src/plugins/claude_deck/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |
| Q14 | Two display faults on a plugin's settings page (the creator's picture of 2026-12-22): a hotkey with no keys ("Not set") says "registered" in green, and a long text in a text box is drawn over the box's left and right edge (Favorite chats) | D4 | S | src/ui/settings/plugins.rs (hotkey_row), src/ui/widgets/input.rs (text) | a row without keys shows no status; a long text stays inside the box, with a test and a picture | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
