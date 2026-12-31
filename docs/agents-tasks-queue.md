# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q38 | Make and read the start task through Windows' own Task Scheduler interface (COM) in place of `schtasks.exe` and an XML file in `%TEMP%` (the user's click, 2026-12-29). The version after Q37. Outside goal G1 | D4 | M | src/core/autostart.rs, src/core/autostart/ | no hidden `schtasks.exe` runs at a start; the task, its repair and its removal work as before in a test with a throwaway task name | built, public in Fleet 0.26.0 since 2026-12-31; waits only for a real sign-in with the new task |
| Q17 | Step 2 of stage D11: the list, its switch and its texts go from WinCraft. Not before 2027-01-06 (14 days after the release of 0.35.0 on 2026-12-23), and only when nothing removed Fleet from the creator's PC in that time | D11 | M | src/core/host/list_off.rs, src/apps.rs, src/plugins/mod.rs, the settings page, docs | the last point of stage D11 | waits for the date |
| Q25 | Low priority (the user's click, 2026-12-25). `--uninstall` of WinCraft or Fleet takes its own Claude Code hook lines out of `settings.json` when the other app is not on the PC, keeps a backup of the file and says so. While the other app is there, the lines stay, and it says that. Tests with test copies only, never the user's own settings. After the goal plan G1 | D4 | S | src/core/install.rs, src/core/claude_hook/settings.rs, src/plugins/fleet/README.md | a test copy's uninstall alone leaves the file as it was before Connect; with the other app there nothing changes; other hooks stay in both cases | free, after G1 |
| Q13 | A taskbar pin of the deck in WinCraft opens it: the pin starts `wincraft.exe --open-fleet`, which only a test copy obeys. A second start with this flag shows the deck of the running WinCraft, as `fleet.exe --open` does. Probably not needed any more: the list is off in WinCraft from 0.35.0 (D11) | D4 | S | src/lib.rs, src/plugins/fleet/mod.rs, src/core/quit.rs | a test with a test copy: the second start shows the window | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
