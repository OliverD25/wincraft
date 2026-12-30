# Goal plan G1 'Fleet is fast and stays fast'

<!-- Made by /roadmap-plan-next-goal (the roadmap-goal-plan skill). Agents
refresh the box, the task rows and the Now line when a task changes. The
goal, the done-when points and "Not in this plan" change only by the user's
word. No end date: the plan is active until its points are met. -->

> **✅ Finished 2026-12-31** · **7 of 7 tasks done** · `██████████` 100%
> **Goal:** Fleet answers at once, also with 200 chats, and a test before each release keeps it so.
> **Now:** closed. The memory is nearly level, not perfectly flat; the user accepted that on 2026-12-30.
> Made 2026-12-24 in a Q&A with the user · updated 2026-12-31 · [roadmap](../roadmap.md)

Marks: ✅ done · 🟡 in progress · ⬜ not started · ⛔ waits · ✖ dropped.

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ✅ | One file holds Fleet's limits for time and memory, with numbers from real measurements | 2026-12-24: `tools/fleet-limits.json`, measured with `tools/measure-fleet.ps1` |
| ✅ | A test checks every limit before each release, and a release that breaks one stops | 2026-12-24: `tools/fleet-limits.ps1` in `check.ps1` and `release-fleet.ps1`; a dry run with a limit broken on purpose said that a real run would stop |
| ✅ | Fleet stays within all limits with 200 chats | 2026-12-24: the release script measured the published Fleet 0.18.0; first opening 114 ms, keys and clicks 14 to 31 ms, 204 MB |
| ✅ | Fleet's memory does not grow over a whole day of real use on the user's PC | 2026-12-30: Fleet 0.25.1 on the user's PC, 2026-12-29 23:26 to 2026-12-30 23:28: 178 MB at the start, 266 at 05:00 after the first uses of the tray, the menu and Settings, 276 at the end of a full day of use. That is about 10 MB in 18 hours, so not perfectly flat. The user saw the numbers and clicked "Yes, close the goal" |
| ✅ | Update all works, the design shows what is built, and one task was done by keyboard alone and one by mouse alone | 2026-12-27: Update all updated both apps with one notice (2026-12-26 21:15, the log); the design artifact shows all that is built in Fleet, up to section 38 (task Q23; older rows of other WinCraft pages are not part of it); the user did test 126 |

## Tasks

In the order agents take them. Details of each task:
[agents-tasks-queue.md](../agents-tasks-queue.md); finished ones:
[agents-tasks-log/](../agents-tasks-log/).

| | Task | Stage | Moves stage point | Size | State |
|---|---|---|---|---|---|
| ✅ | **Q18** Update all: one command that updates WinCraft and Fleet | none (small feature) | none | M | done 2026-12-24, in WinCraft 0.36.0 and Fleet 0.17.1; the user's test is task 125 |
| ✅ | **Q19** Measure Fleet: start, opening the window, keys and clicks, the list, memory, work while hidden | D6 'Fast' | the limits file and its measured numbers | M | done 2026-12-24 |
| ✅ | **Q20** The limits file, and the test that checks every limit before a release | D6 'Fast' | a test checks every limit before each release | M | done 2026-12-24 |
| ✅ | **Q21** Make the slow places fast, with 200 chats | D6 'Fast' | within all limits with 200 chats | M | done 2026-12-24, in Fleet 0.18.0 |
| ✅ | **Q22** Bring the memory down, set its limit, measure a whole day | D6 'Fast' | within all limits with 200 chats | M | done 2026-12-31, in Fleet 0.18.0 to 0.25.1 |
| ✅ | **Q23** Bring the design artifact up to date with the built Fleet | D13 'More in one view' | none | M | done 2026-12-24 |
| ✅ | **Q24** Prepare the test: one task by keyboard alone, one by mouse alone | D10 'Work through your tasks in Fleet' | a task with the keyboard alone, and with the mouse alone | S | done 2026-12-27: the user passed task 126 |

## Stage points this plan should tick

- Stage D6 'Fast': "the limits file exists, and its numbers come from measurements" · ticked 2026-12-24
- Stage D6 'Fast': "a test checks every limit before each release" · ticked 2026-12-24
- Stage D6 'Fast': "Fleet stays within all limits with 200 chats" · ticked 2026-12-24, and the stage is done
- Stage D13 'More in one view': "Fleet still meets its limits for time and memory" · ticked 2026-12-24, and the stage is done
- Stage D10 'Work through your tasks in Fleet': "a task is done from the first step to the report with the keyboard alone, and with the mouse alone" · ticked 2026-12-27, and the stage is done

## Not in this plan

- MCP tools for WinCraft (stage A2): not planned yet.
- Your own Fleet plugins (stage D7): the largest step, a goal of its own.
- Linux and macOS (stage D5).
- The public launch of Fleet: waits until it is clear that Defender accepts Fleet.
- Taking the old list out of WinCraft (Q17, stage D11): not before 2027-01-06.

## Decisions from the Q&A

- 2026-12-24 · What is the next goal? → Fleet is fast and stays fast.
- 2026-12-24 · How large? → As much as the goal needs.
- 2026-12-24 · What else may be in it? → Update all, the last point of the tasks page, the design artifact, and faults from the user's tests.
- 2026-12-24 · How are the limits set? → By what the user feels: the window shows within 0.2 seconds, a key or click answers within 0.05 seconds, and Fleet does almost nothing while hidden. The memory limit is set after the memory was brought down. The user is not asked again.
- 2026-12-24 · New wishes meanwhile? → A small one (about an hour) is built at once beside the goal; a larger one goes on the list for a later goal. Faults from the user's tests always go first. Reports say how much work was outside the goal.

## Waits for you

Nothing now.

## Result

Finished on 2026-12-31. All five points are met, the memory point on the user's word.

- **Speed:** with 200 chats every limit holds. The limits are in `tools/fleet-limits.json`, and a test checks them before each release.
- **Memory:** Fleet 0.25.1 on the user's PC, 2026-12-29 23:26 to 2026-12-30 23:28: 178 MB at the start, 266 at 05:00 after the first uses of the tray, the menu and Settings, 276 at the end of a full day of use. Fleet 0.17.0 and 0.18.2 grew by 4 to 5 MB an hour, Fleet 0.21.0 from 246 to 334 MB in 22 hours. Eight causes were found and fixed.
- **Left:** about 10 MB in 18 hours have no explained cause. The memory is still recorded; it is looked at again when it goes over 300 MB.
- **Stage points ticked:** three of D6, one of D13, one of D10.
- **Outside the goal meanwhile:** more tasks than inside it, among them Q26 to Q37 and stage D14; each has its record in the task log.

<details>
<summary>History (click to open)</summary>

- 2026-12-24 · made: 7 tasks from stages D6, D10 and D13, and one small feature with no stage
- 2026-12-27 · Q24 done, the fifth point met; only the memory day (Q22) is left
- 2026-12-31 · finished: the day on Fleet 0.25.1 was read, and the user clicked "Yes, close the goal (Recommended)"

</details>
