# Stage D2 'Deck engine'

> **Running** · **0 of 3 points met** · `░░░░░░░░░░` 0%
> **Now:** steps 1 to 5 of 9 are done; steps 6 and 7 (the hook, the snapshot) are being built.
> **Blocked by:** nothing
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| 🟡 | the engine has no Windows code, and its tests also pass on Linux | holds for the code moved so far: 208 tests on Windows and in WSL; a test looks for Windows code and agent names (2026-12-22) |
| 🟡 | Claude Code is connected only through its adapter | the chat list is (2026-12-22); the hook, the answer card and forks in a terminal still ask Claude directly |
| 🟡 | the deck in WinCraft works as before | the golden list did not change; the pictures of the list and the Tasks tab match 0.25.0 to the pixel; 129 real chats give the same list with the old and the new code (2026-12-22) |

---

# Plan

Plan level: detailed
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: 2026-12-22, after D1
Roadmap: docs/roadmap.md, stage D2. Rules: the `projects-roadmap` skill.

**Before the first task: adjust this plan** (the creator's rule, 2026-12-22:
"adjust each stage after previous development ends"). When stage D1 is done,
an agent re-reads the code, the finished stage and the open questions, corrects
the steps, writes the date in `Refreshed:` and adds a History line. A change of
the goal, the scope or a done-when point waits for the creator's yes.

## Goal

The deck's logic is separate from Windows and from Claude.

## Assumes

- Stage D1 is released, so labels do not change while files move.

## The five hard places

1. The chat model is the Claude desktop app's file format (`Session` in src/core/claude_sessions.rs).
2. `Chat` holds window handles, and `Mark` mixes agent states with server states (src/plugins/claude_deck/model.rs).
3. The readers keep their data in global statics, which WindowDeck and QuickJump also read.
4. `reading::read` (src/plugins/claude_deck/reading.rs) builds the list together with servers, forks, news, statistics and saving.
5. A wait is tied to a window: the hook's message marks windows, and the status is found through the window.

## Steps

Each step is its own branch and leaves WinCraft working. No step changes what the user sees.

1. A Cargo workspace with the new crate `deck-engine`. Make tools/check.ps1, tools/test-map.ps1 and the coverage floor cover all crates. A script runs the engine's tests on Linux (WSL or a home server; GitHub CI stays manual) · M
2. Move the pure code: claude_turns, claude_launches, the age and lineage parts of claude_sessions, the parser and prices of claude_usage, the fuzzy search, the clock and JSON helpers. The old paths re-export them, so callers do not change · M
3. Neutral types: a chat id with its agent's name, a chat record, an activity, a wait. Move `Mark`, model, arrange, tree, store and listed. A window becomes an opaque number the engine never uses. The wait's time is plain Unix ms (the bug fixed in 0.24.5 came from an `Instant`) · M
4. One engine object owns the caches instead of the statics, and gets its folders from outside. Move the readers of jobs, usage and sessions · M
5. The adapter trait: list sessions, read turns, parse a hook event, open and fork a chat, prices. Claude Code becomes the first adapter · M
6. The hook's decision table and the hold file protocol move to the adapter. Window messages and window search stay in WinCraft, behind two small traits · M
7. `engine.snapshot()` replaces `reading::read`. The demo chats become a second, made-up adapter, which proves that the trait is neutral. WindowDeck and QuickJump read from the engine too · M
8. The palette search and the view logic of waits, news and statistics move · M
9. Check the code against docs/fleet/relation.md. Fleet's constitution draft (docs/fleet/constitution-draft.md) waits for the creator. The WinCraft Constitution is not touched · S

Servers and My tasks stay in the plugin for now. They are not in this stage's scope.

## How we know nothing broke

- In step 1, before any code moves: save what the demo scene shows (chats, order, marks, texts) as a test. Each step must give the same result.
- `tools/check.ps1 -Quick` after each step, and a release after step 8, so a fault is found in daily use and not at the end. (Changed 2026-12-22: no releases after steps 3 and 5. The creator was away, so nobody would have used them; the old and the new code were compared on real chats instead.)
- The time and memory of one refresh, measured before and after the stage (Principle 5, Free and light).

## Open questions

- Decided 2026-12-22: the Linux tests run in WSL, and on rdehome2 when WSL does not work. Files over 550 lines may be split while they move, each split in its own commit.
- Do the servers belong to the engine later? (default: decide in stage D4, when Fleet needs them)

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as detailed
- 2026-12-22 · adjusted after stage D1: D1 changed only texts, plus one new thing, the old-name search (`former_name` in src/core/traits.rs), which stays in WinCraft. No step changes. WSL has Rust and a C compiler, so the Linux tests run there. Saving the demo scene as a test is now part of step 1.
- 2026-12-22 · steps 1 and 2 done: crate `deck-engine`, `tools/engine-linux.ps1`, the golden list in src/plugins/claude_deck/tests/golden.txt. Stayed in the app: writing files (`write_atomic`), local time, window matching, the readers' statics
- 2026-12-22 · step 3 done: chat id, record, activity, wait and window number in crates/deck-engine/src/chats.rs; the list in crates/deck-engine/src/list. A bare saved id means Claude Code; another agent's chat is saved as `agent:<name>:<id>`
- 2026-12-22 · steps 4 and 5 done: `Engine`, the trait `Agent`, the Claude Code adapter; the app's one copy is src/core/agents.rs. A refresh takes 15.0 ms, before 14.4 ms (200 made-up chats)
- 2026-12-22 · steps 6 to 8 done: hook decisions, held questions and answer card rules (hook.rs, hold.rs, card.rs), `Engine::snapshot`, the demo as an agent of its own, the view logic (view/). A hook run takes 93 ms, as before
- 2026-12-22 · step 9 done, compared with docs/fleet/relation.md. Open there, all for stage D4: one hook for both apps, stepping back for Fleet, copying settings. The abilities are three traits (`Host`, `hook::App`, `snapshot::Adds`), not one list. Servers and My tasks still read Claude's files themselves, as planned

</details>
