# Stage A1 'Agent door'

> **🟡 Running** · **0 of 4 points met** · `░░░░░░░░░░` 0%
> **Now:** all six steps are released in 0.20.170; the live check on the creator's WinCraft (task 86) ticks the points.
> **Blocked by:** nothing
> **Goal plans:** none
> Updated 2026-12-15 · roadmap v1 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ⬜ | `wincraft hotkey set bitwarden.search Win+Alt+Q` works on the running WinCraft and answers in JSON | steps 2-3 |
| ⬜ | every palette command and setting field is reachable by `cmd run` / `setting set`, checked by a test | steps 1, 6 |
| ⬜ | `wincraft describe` lists every command with its risk level | steps 1, 3 |
| ⬜ | each change through the door writes one audit line | step 4 |

## Blockers

None.

## Numbers

- Started: 2026-12-15 · Work left: about 28 h in 7 queue tasks
- Rough finish: 2026-12-20, if nothing new blocks it

## Next tasks

See [agents-tasks-queue.md](../agents-tasks-queue.md), Q1 to Q7.

---

# Plan

Plan level: detailed
Planned: 2026-12-15 · Based on: d2ea9f8 · Refreshed: not yet
Roadmap: docs/roadmap.md, stage A1. Rules: the `projects-roadmap` skill.

## Goal

An agent changes any setting, hotkey or plugin and runs any command of the running WinCraft from a terminal, with no restart and a JSON answer.

## Decisions (Q&A 2026-12-15)

- Risky actions (quit, close windows, uninstall, forget a layout, any command with `confirm`) are refused through the door until stage A4: exit code 2.
- A short WinCraft notice after each change by an agent, with Undo where possible; changes within about 3 s join into one notice (Principle 1).
- The door is on by default, with the switch "Let agents change WinCraft" in Settings → General.
- The installer adds the WinCraft folder to the user PATH; uninstall removes it.

## Steps

0. Bitwarden stays unlocked (not part of A1, asked by the creator the same day): setting "Lock the vault" (When Windows locks / After a day / After a week); the session key kept across restarts, encrypted with Windows DPAPI · about 3 h · release 0.20.169.
1. Command names and risk: `name` and `risk` on `PaletteCommand` and host commands; a test for unique names · src/core/traits.rs, every plugin · about 4 h.
2. The door: one `WM_COPYDATA` with a new code from the CLI's message-only window, JSON request and reply, run through the existing `HostRequest` handlers; no thread, no port (Principle 5) · src/core/agent_door.rs, src/core/host/agent.rs, wndproc.rs · about 6 h.
3. The CLI: `describe`, `cmd list/run`, `setting get/set`, `hotkey get/set` (with the hotkey verdict), `plugin list/on/off`, `help`; JSON, exit codes 0/1/2; no Bitwarden secret through any command · src/main.rs, src/core/agent_cli.rs · about 5 h.
4. Dry-run, verify, audit log (`agent-audit.jsonl`), the notice with Undo · src/core/host/agent.rs, src/core/agent_audit.rs · about 4 h.
5. The Settings switch and PATH · src/ui/settings, src/core/config.rs, src/core/install.rs · about 2 h.
6. Tests (parity: every command and field reachable and described; door tests on a test copy) and docs · about 4 h.

## Open questions

None.

<details>
<summary>History (click to open)</summary>

- 2026-12-15 · planned as detailed (the creator's words "Plan stage A1")

</details>
