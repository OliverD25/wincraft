# Goal plan G1 'Fleet is fast and stays fast'

<!-- Made by /roadmap-plan-next-goal (the roadmap-goal-plan skill). Agents
refresh the box, the task rows and the Now line when a task changes. The
goal, the done-when points and "Not in this plan" change only by the user's
word. No end date: the plan is active until its points are met. -->

> **🟡 Active** · **6 of 7 tasks done** · `█████████░` 86%
> **Goal:** Fleet answers at once, also with 200 chats, and a test before each release keeps it so.
> **Now:** the first day of memory (Fleet 0.18.2) failed: it grew from 261 to 369 MB in 22 hours. Three causes were fixed in Fleet 0.19.0, but its day failed too: 251 to 279 MB in 3 hours. The fourth cause: Windows kept 13 handles for each chat, link or file that Fleet opened. That is fixed in 0.20.0. Fleet 0.20.1 also shows its list at once when it opens right after a start: that took up to 0.93 seconds, and the limit is 0.2. The day on 0.21.0 failed too: 246 to 334 MB in 22 hours, flat while nobody used Fleet, in steps of 15 to 30 MB when they did. The fifth cause: the picture of drawn letters doubled, and the graphics driver kept each copy. That is fixed in 0.22.0. Fleet 0.22.1 grew less, 218 to 262 MB in 16 hours. The sixth cause: the colour icons took about 150 MB through the graphics card. That is fixed in 0.23.0, which starts at 181 MB. Its first 7 hours: 181 to 200 MB, almost level for the last 4, but Fleet was hardly used in them. Then use began: 253.6 MB after 22 hours, so its day failed. The seventh cause: each hide and show started new threads; fixed in 0.24.1. That one still grew, from 180 to 270 MB in 3.7 hours of real use, most of it in the first 75 minutes. The eighth cause: the session switcher kept a set of Windows' drawing tools for each thread, up to 70 MB; fixed in 0.25.1. Left: a whole day of real use on 0.25.1 (Q22).
> **Blocked by:** the day on Fleet 0.25.1, which the user's PC runs since 2026-12-29 23:26; read on 2026-12-30, about 23:34
> Made 2026-12-24 in a Q&A with the user · updated 2026-12-29 · [roadmap](../roadmap.md)

Marks: ✅ done · 🟡 in progress · ⬜ not started · ⛔ waits · ✖ dropped.

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ✅ | One file holds Fleet's limits for time and memory, with numbers from real measurements | 2026-12-24: `tools/fleet-limits.json`, measured with `tools/measure-fleet.ps1` |
| ✅ | A test checks every limit before each release, and a release that breaks one stops | 2026-12-24: `tools/fleet-limits.ps1` in `check.ps1` and `release-fleet.ps1`; a dry run with a limit broken on purpose said that a real run would stop |
| ✅ | Fleet stays within all limits with 200 chats | 2026-12-24: the release script measured the published Fleet 0.18.0; first opening 114 ms, keys and clicks 14 to 31 ms, 204 MB |
| ⬜ | Fleet's memory does not grow over a whole day of real use on the user's PC | Q22: `tools/watch-fleet-memory.ps1` records it. Fleet 0.17.0 grew by about 4 MB an hour and 0.18.2 by about 5. The three causes found on 2026-12-26 are fixed in 0.19.0. It still grew by about 9 MB an hour while the user opened many chats; the fourth cause is fixed in 0.20.0, and a new day must show it |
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
| 🟡 | **Q22** Bring the memory down, set its limit, measure a whole day | D6 'Fast' | within all limits with 200 chats | M | held by WinCraft-Fleet since 2026-12-24; the memory is down and has its limit, the whole day is left |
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

Not closed yet.

<details>
<summary>History (click to open)</summary>

- 2026-12-24 · made: 7 tasks from stages D6, D10 and D13, and one small feature with no stage
- 2026-12-27 · Q24 done, the fifth point met; only the memory day (Q22) is left

</details>
