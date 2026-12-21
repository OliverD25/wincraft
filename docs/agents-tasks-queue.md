# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q8 | Rename the deck to Fleet in the app, with "ClaudeDeck" as a hidden search word | D1 | M | src/plugins/claude_deck, src/core/agent_describe.rs, src/search | no label says ClaudeDeck, tests pass, the id `claude_deck` is unchanged | held: main session, 2026-12-22 |
| Q9 | Rename in the docs, the marketing files and the ui-map; release; add the test task | D1 | S | README.md, docs, marketing, CONTRIBUTING.md | a release is public and checked, the test task is saved; after Q8 | held: main session, 2026-12-22 |
| Q10 | The Fleet page at fleet.intellekt.dev, with the old address forwarded | D1 | M | repository intellekt.dev | the live check passes; after Q9; the creator allowed the deploy | free |
| Q11 | Adjust the plan of stage D2 to the finished stage D1 | D2 | S | docs/roadmap/stage-D2-deck-engine.md | `Refreshed:` has a date; after stage D1 | free |
| Q12 | A workspace with the crate deck-engine, checks for all crates, engine tests on Linux | D2 | M | Cargo.toml, tools, crates/deck-engine | the checks pass on Windows and the engine tests on Linux; after Q11 | free |

_Stage D2's later tasks are added when its plan is adjusted (Q11). Stages D3 to D5 have draft plans: each gets its tasks after the stage before it is done._

_Stage A1's tasks Q2-Q7 are done (0.20.170). Next: stage A2 'MCP tools' waits for "plan stage A2"._
