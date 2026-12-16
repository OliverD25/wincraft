# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 90
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 86. Watch an agent change WinCraft, and press Undo (0.20.171)

- **State:** Ready to test. 0.20.171 is released (checked 2026-12-16); skip 0.20.170.
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** stage A1 'Agent door' (docs/roadmap.md): agents and AI chats
  now change WinCraft with the `wincraft` command. Each change shows a
  WinCraft notice with Undo (Principle 1, Never surprise the user).
- **Agent can check:** the command's JSON answer and the line in
  `%LOCALAPPDATA%\WinCraft\agent-audit.jsonl`.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Tell this chat "updated". The agent then runs
   `wincraft setting set bitwarden.lock_after week` on your PC.
3. A notice above the taskbar says "An agent set Bitwarden: Lock the vault
   to After a week". Press **Undo** on it: it says "Undone".
4. Tell this chat what you saw; the agent sets "After a week" again.
5. Open Settings (tray icon → **Settings…**) → **General**, click
   **Add wincraft to PATH**. Open a new terminal and type
   `wincraft describe`: JSON text appears.

**Done when:** the notice showed, Undo put the old value back, and
`wincraft` works in a new terminal.
