# Stage D5 'Linux and macOS'

> **Planned (draft)** · **0 of 1 points met** · `░░░░░░░░░░` 0%
> **Now:** waits for stage D4 and for users.
> **Blocked by:** stage D4, and the decision that D4 brought users
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ⬜ | the same list and statuses work on both systems | not started |

---

# Plan

Plan level: draft
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: not yet
Roadmap: docs/roadmap.md, stage D5. Rules: the `projects-roadmap` skill.

**Before the first task: adjust this plan** (the creator's rule, 2026-12-22:
"adjust each stage after previous development ends"). When stage D4 is done,
an agent re-reads the code, the finished stage and the open questions, corrects
the steps, writes the date in `Refreshed:` and adds a History line. A change of
the goal, the scope or a done-when point waits for the creator's yes.

**A second condition:** this stage starts only if stage D4 brings users. The
creator decides it. A proposed measure: 20 downloads by other people in the first
month, or 5 people who write to us.

## Goal

Fleet works on Linux, then on macOS.

## Assumes

- The engine's tests pass on Linux since D2.
- Fleet is its own crate since D4, so the Windows parts are in one place.

## Facts today

- About two thirds of WinCraft's shared code (host and look) is in files that touch Windows. This is the expensive part.
- The deck's main window is drawn with egui, which also runs on Linux and macOS. The cards, the tray and the taskbar signs are drawn with Windows calls.

## Steps

1. A list of every Windows part that Fleet uses, each with its Linux and macOS counterpart, or "leave out" · S
2. A small "system" trait: window, tray, notice, hotkey, open a chat, bring a terminal to the front, start at sign-in · M
3. Linux first: the main window and the statuses, then the tray and the notices as plain system notifications · M
4. Hotkeys and bringing windows to the front on Linux. On Wayland (the newer Linux display system) apps may not do this freely, so some parts may be missing · M
5. Packages, updates and checks for Linux, and a small public test version · M
6. macOS: a Mac for testing, signing, the menu bar, the permission dialogs, then the package · M
7. The page and docs for each system · S

## Open questions

- Which Linux systems first? (default: Ubuntu 24.04)
- Is a Mac available, and is the Apple developer account worth its yearly price? The creator decides before step 6 (default: Linux only)
- Does the Claude desktop app exist on the target system? If not, only terminal sessions show there.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as draft

</details>
