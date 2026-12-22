# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q15 | Fleet's very first start opens its window, not only the tray icon (the user's answer to my-task 110, 2026-12-22). Later starts stay in the tray | D4 | S | src/plugins/claude_deck/mod.rs, docs/ui-map.md, docs/fleet/release-notes/ | a test copy with an empty data folder shows the window on the first start and not on the second | free |
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-claude-deck`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does | D4 | S | src/lib.rs, src/plugins/claude_deck/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
