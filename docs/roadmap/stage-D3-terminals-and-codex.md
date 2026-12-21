# Stage D3 'Terminal sessions and Codex'

> **Planned (draft)** · **0 of 3 points met** · `░░░░░░░░░░` 0%
> **Now:** waits for stage D2.
> **Blocked by:** stage D2
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ⬜ | a terminal session shows working, needs you or done | not started |
| ⬜ | a Codex approval request shows as "needs approval" | not started |
| ⬜ | `Enter` on a terminal session brings its terminal to the front | not started |

---

# Plan

Plan level: draft
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: not yet
Roadmap: docs/roadmap.md, stage D3. Rules: the `projects-roadmap` skill.

**Before the first task: adjust this plan** (the creator's rule, 2026-12-22:
"adjust each stage after previous development ends"). When stage D2 is done,
an agent re-reads the code, the finished stage and the open questions, corrects
the steps, writes the date in `Refreshed:` and adds a History line. A change of
the goal, the scope or a done-when point waits for the creator's yes.

## Goal

One list shows Claude Code and Codex chats, in apps and in terminals.

## Assumes

- D2's adapter trait exists, and no engine type needs a window or a desktop app file.

## Facts today

- Terminal sessions are not listed. The list comes only from the Claude desktop app's files. Only forks that WinCraft started in a terminal show.
- The hook already reports terminal sessions, but WinCraft drops them, because no app file has their id.
- Nothing finds the terminal's window. The hook knows only its own process.
- Codex hooks have what is needed: `SessionStart`, `UserPromptSubmit`, `PermissionRequest`, `Stop` and `SessionEnd`, with the session id and the folder. `PermissionRequest` can also take an allow or deny answer.
- Codex warns that its transcript format may change. So the status comes from hooks first, and the transcript only adds the title and texts.
- Codex runs a new hook only after the person trusts it once with `/hooks`.

## Steps

1. A test on this PC: which processes stand above the hook in Windows Terminal, in the VS Code terminal and in WSL, and whether they lead to the right window and tab. Do this first: the third done-when point depends on it · S
2. Terminal sessions of Claude Code as rows: found through the hook and the transcript folder, with title, folder and status, and they leave the list when the session ends · M
3. The hook records the processes above it; `Enter` brings that terminal window to the front, and says so when it cannot find it · M
4. The Codex adapter: a **Connect to Codex** button (its own backup and undo, as for Claude Code), the events, and the sessions as rows · M
5. A Codex approval on the answer card, with Allow and Deny · M
6. A small mark for the agent on each row and a filter. The agent picks one of 2-3 options and saves pictures for the creator, who can change it (decided 2026-12-22) · S
7. Docs, a user story, and a test task for the creator · S

## Open questions

- Can one exact tab of Windows Terminal be brought to the front, or only its window? (default: the window is enough for this stage)
- The Codex app's folder is on this PC, but no Codex command and no saved Codex sessions were found. Decided 2026-12-22: install the official Codex command for this user and run a few tiny test sessions in an empty folder, with the sign-in that is there. The terminal comes first.
- Does the Codex app run the same hooks as the command? To check in step 4.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as draft

</details>
