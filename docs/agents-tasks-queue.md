# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q17 | Step 2 of stage D11: the list, its switch and its texts go from WinCraft. Not before 2027-01-06 (14 days after the release of 0.35.0 on 2026-12-23), and only when nothing removed Fleet from the creator's PC in that time | D11 | M | src/core/host/list_off.rs, src/apps.rs, src/plugins/mod.rs, the settings page, docs | the last point of stage D11 | waits for the date |
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-fleet`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does. Probably not needed any more: the list is off in WinCraft from 0.35.0 (D11) | D4 | S | src/lib.rs, src/plugins/fleet/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
