# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q18 | Update all: one palette command, one **Update ready** row and one notice that update Fleet first and WinCraft last; a failed one does not stop the other. Goal plan: G1 | none (small feature) | M | src/core/host/updates.rs, src/core/other_update.rs, src/core/registry.rs, docs | tests for both, one, none and one failed; a run of the released files from old to new | WinCraft-Fleet |
| Q19 | Measure Fleet with the same data each time, today's chats and 200 invented ones: the start, opening the window, a key and a click, painting and refreshing the list and each page at the right, memory after the start and after an hour, processor time while hidden. Only a test copy, never the user's running Fleet. Goal plan: G1. Stage point: the limits file exists, and its numbers come from measurements | D6 | M | tools/, src/plugins/fleet/demo | one command prints all numbers, twice with nearly the same result | WinCraft-Fleet |
| Q20 | The limits file, and a check of every limit in the full check and the release script. Fixed by the user on 2026-12-24: the window shows within 0.2 s, a key or click answers within 0.05 s, almost no work while hidden. Goal plan: G1. Stage point: a test checks every limit before each release. After: Q19 | D6 | M | docs/fleet/, tools/check.ps1, tools/release-fleet.ps1 | a limit broken on purpose stops the release check | after Q19 |
| Q21 | Make every place that breaks a limit fast, with 200 chats. Goal plan: G1. Stage point: Fleet stays within all limits with 200 chats. After: Q20 | D6 | M | src/plugins/fleet, crates/deck-engine | the check of Q20 passes with 200 chats | after Q20 |
| Q22 | Bring the memory down, then write its limit into the file (measured value plus a small reserve), and measure one whole day of the released Fleet on the user's PC, reading only. Seen on 2026-12-24 with 0.17.0 after 4 minutes: 222 MB in use, 338 MB reserved. Goal plan: G1. Stage point: Fleet stays within all limits with 200 chats. After: Q19 | D6 | M | src/plugins/fleet, crates/deck-engine/src/workers | the limit is in the file and holds; the day's numbers show no growth | after Q19 |
| Q23 | Bring sections 31 to 34 of the design artifact in line with the built Fleet, and add the tab keys and their numbers, the goal card, the stage strip and "No goal now". Goal plan: G1 | D13 | M | design/claude-design | no row "not yet in design" is left for Fleet in CODE-CHANGES.md | the design and tasks session |
| Q24 | Prepare the user's test: one real task from the first step to the report with the keyboard alone, one with the mouse alone. Goal plan: G1. Stage point: a task is done with the keyboard alone, and with the mouse alone | D10 | S | docs/my-tasks.md | the user did both | the design and tasks session |
| Q17 | Step 2 of stage D11: the list, its switch and its texts go from WinCraft. Not before 2027-01-06 (14 days after the release of 0.35.0 on 2026-12-23), and only when nothing removed Fleet from the creator's PC in that time | D11 | M | src/core/host/list_off.rs, src/apps.rs, src/plugins/mod.rs, the settings page, docs | the last point of stage D11 | waits for the date |
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-fleet`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does. Probably not needed any more: the list is off in WinCraft from 0.35.0 (D11) | D4 | S | src/lib.rs, src/plugins/fleet/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
