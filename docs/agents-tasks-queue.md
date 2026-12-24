# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q21 | Make every place that breaks a limit fast, with 200 chats. Goal plan: G1. Stage point: Fleet stays within all limits with 200 chats. After: Q20 | D6 | M | src/plugins/fleet, crates/deck-engine | the check of Q20 passes with 200 chats | WinCraft-Fleet since 2026-12-24 |
| Q22 | Bring the memory down, then write its limit into the file (measured value plus a small reserve), and measure one whole day of the released Fleet on the user's PC, reading only. Seen on 2026-12-24 with 0.17.0 after 4 minutes: 222 MB in use, 338 MB reserved. Goal plan: G1. Stage point: Fleet stays within all limits with 200 chats. After: Q19 | D6 | M | src/plugins/fleet, crates/deck-engine/src/workers | the limit is in the file and holds; the day's numbers show no growth | WinCraft-Fleet since 2026-12-24 |
| Q24 | Prepare the user's test: one real task from the first step to the report with the keyboard alone, one with the mouse alone. Goal plan: G1. Stage point: a task is done with the keyboard alone, and with the mouse alone | D10 | S | docs/my-tasks.md | the user did both | the design and tasks session |
| Q17 | Step 2 of stage D11: the list, its switch and its texts go from WinCraft. Not before 2027-01-06 (14 days after the release of 0.35.0 on 2026-12-23), and only when nothing removed Fleet from the creator's PC in that time | D11 | M | src/core/host/list_off.rs, src/apps.rs, src/plugins/mod.rs, the settings page, docs | the last point of stage D11 | waits for the date |
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-fleet`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does. Probably not needed any more: the list is off in WinCraft from 0.35.0 (D11) | D4 | S | src/lib.rs, src/plugins/fleet/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
