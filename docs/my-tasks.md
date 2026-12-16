# Tasks on you: WinCraft

Updated: 2026-11-29. Kept by the my-tasks skill. `/my-tasks` shows this
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 91
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 90. Try the ClaudeDeck submenu window, the answer card for another chat, and the cc search (0.20.178)

- **State:** Partly ready: steps 4-5. Steps 2-3 failed on 0.20.179
  (2026-12-16: the submenu opens nowhere); Wait: deploy the submenu fix.
- **Kind:** test · **Added:** 2026-12-16 (PC)
- **Why:** three things you asked for on 2026-12-16: submenus that open
  to the side like Windows menus ("Own small window"), the answer card that
  did not show for a question from another chat, and a short command to
  search ClaudeDeck chats ("cc").
- **Agent can check:** nothing; only you can see the screen.

**Steps**

1. Update WinCraft: press `Alt+Space`, type "update", pick
   **Update WinCraft**, press `Enter`.
2. Wait: deploy the submenu fix (failed on 0.20.179). Submenu: in ClaudeDeck, right-click a chat and rest the mouse on
   **Give a Quick access number**. The list opens in its own small window
   to the right of the menu, past ClaudeDeck's edge if needed, with no
   white flash. Move ClaudeDeck to the right edge of the screen and do it
   again: now it opens to the left. It never opens under the row and
   never covers the menu.
3. Wait: deploy the submenu fix. Keys in the submenu: open the menu, move to the row with `↓`, press
   `→`. `↑` and `↓` move, `Enter` picks and both menus close; `Esc` or `←`
   closes only the submenu.
4. Ready to test. Answer card: open chat B in the Claude app. Let chat A ask you a
   question (AskUserQuestion). The answer card with the options appears,
   not only "needs you". Open chat A in the app: the card closes and the
   question waits in chat A.
5. Ready to test. cc search: press `Alt+Space`, type `cc` and a space. A "ClaudeDeck"
   chip shows, and the list shows your chats newest first. Type part of a
   chat name: the matching chats show, server chats too while the
   ClaudeDeck window is open. `Enter` opens a chat; `Backspace` on the
   empty box removes the chip.
6. Tell this chat "done 90", or which step looked wrong.

**Done when:** the submenu opens at the side in its own window, the card
shows for a question from another chat, and `cc` finds your chats.

### 86. Watch an agent change WinCraft, and press Undo (0.20.180)

- **State:** Ready to test: only step 5 is left. 0.20.180 is released
  (checked 2026-12-16) and makes `wincraft` print in a terminal. Steps
  1-4 and the PATH button are done (checked 2026-12-16).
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
   to After a week". It stays on screen until you act, however long you
   wait. Press **Undo** on it: it says "Undone", and that goes by itself.
4. Tell this chat what you saw; the agent sets "After a week" again.
5. Open Settings (tray icon → **Settings…**) → **General**, click
   **Add wincraft to PATH** (done 2026-12-16). Then open a new
   PowerShell window and type `wincraft describe`: the answer appears
   under your command. PowerShell shows its next prompt first, so the
   text comes after it; press `Enter` to get a fresh prompt. (Update to
   0.20.180 first, as in step 1.)
   In WSL the command is `wincraft.exe describe`, and it works only
   after `wsl --shutdown` in PowerShell, because WSL reads the Windows
   PATH when WSL starts.

**Done when:** the notice showed, Undo put the old value back, and
`wincraft` works in a new terminal.
