# Stage D3 'Terminal sessions and Codex'

> **Running** · **2 of 3 points met** · `▓▓▓▓▓▓░░░░` 67%
> **Now:** all 8 steps are built; a real Codex chat shows no row yet: a bug, found by the creator on 2026-12-22.
> **Blocked by:** the fix for Codex 0.179 (its chats run in a background service)
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ✅ | a terminal session shows working, needs you or done | a real session showed working and done (my-task 107 part A, 2026-12-22); "needs you" passes with made-up sessions |
| 🟡 | a Codex approval request shows as "needs approval" | built, passes with made-up events; a real one is my-task 107, part B |
| ✅ | `Enter` on a terminal session brings its terminal to the front | my-task 107 part A, the creator's word (2026-12-22) |

---

# Plan

Plan level: draft
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: 2026-12-22, after D2's adapter (its steps 1 to 5)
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

Facts for every step: [facts-terminals-and-codex.md](../fleet/facts-terminals-and-codex.md).

1. ✅ The measurements (2026-12-22): a hook can find its Windows Terminal window, a Codex approval can be allowed or denied from outside, and a killed session sends no end · S
2. ✅ The Codex adapter in the engine (`crates/deck-engine/src/codex`): its session files, its hook events, its resume and fork commands (2026-12-22). Not connected to the app yet. It cannot read sessions that Codex packed (`.jsonl.zst`), and it does not count tokens · M
3. ✅ Terminal sessions of Claude Code as rows (2026-12-22). The hook writes a small file per session, with the agent's process; a row leaves the list when the session ends or that process is gone. Tested with made-up hook events, not yet with a real session · M
4. ✅ `Enter` brings the terminal's window to the front: from the agent's process to its console window, then to the window that owns it. The right tab is a best effort. When no window is found, Fleet says so (2026-12-22; the window and the tab are found and picked in a test, a real press is not tested yet) · M
5. ✅ **Connect to Codex** on the settings page, with its own backup and undo (2026-12-22). The command in Codex's file must not start with a quote, and it ends with `| Write-Output`, because PowerShell does not wait for a program without a console. The page says that Codex asks once to trust the hook (`/hooks`). Codex's sessions are now in the list: one look at the files takes about 0.8 ms longer (from 3.8 to 4.3 ms with 130 chats; the first look about 6 ms). Codex itself read the entries in a scratch folder; a trusted hook in a real session is not tried yet · M
6. ✅ A Codex approval on the answer card, with Allow and Deny (2026-12-22). It is held for 10 minutes at most, because Codex stops waiting for its hook after 630 seconds. Tried with made-up events through the exact command and PowerShell, not yet with a real approval · M
7. ✅ The agent's name in grey on a row, only when the list has more than one agent, a filter by agent and the search by its name (2026-12-22; options: design/fleet/agent-mark-options.png, my-task 104) · S
8. ✅ Docs, a user story draft (US-009), and a test task for the creator (my-task 107), 2026-12-22 · S

## Open questions

- Can one exact tab of Windows Terminal be brought to the front, or only its window? (Measured: yes, but only with a trick: a short marker in the tab's title. So the window is promised and the tab is a best effort.)
- The Codex app's folder is on this PC, but no Codex command and no saved Codex sessions were found. Decided 2026-12-22: install the official Codex command for this user and run a few tiny test sessions in an empty folder, with the sign-in that is there. The terminal comes first.
- Does the Codex app run the same hooks as the command? Still not measured: it needs a hook the creator trusted.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as draft
- 2026-12-22 · adjusted: the measured facts, the Codex adapter first, the end of a session by its process
- 2026-12-22 · step 2 done
- 2026-12-22 · steps 3 and 4 done; the points wait for a try with a real session
- 2026-12-22 · steps 5 and 6 done; a real approval waits for the creator, who has to trust the hook
- 2026-12-22 · steps 7 and 8 done; the points stay open until the creator's test

</details>
