# Tasks on you: WinCraft

Updated: 2026-12-22. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 120
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Time | Next |
|---|---|---|---|
| [118](#t118) | Update WinCraft, install Fleet with the new button | 2 min | step 1; it frees 107, 113, 117 and 119 |
| [111](#t111) | Open Fleet on a PC without WinCraft | 3 min | step 1, on the laptop |

## Waiting

| # | Task | Waits for |
|---|---|---|
| [119](#t119) | Do your tasks inside Fleet | task 118 |
| [107](#t107) | A real Codex chat and approval | task 118 |
| [113](#t113) | See Fleet in the taskbar and in Alt+Tab | task 118 |
| [117](#t117) | The Alt+Tab switch in Fleet | task 118 |
| [100](#t100) | Clear the red Chrome icons with Ctrl+M | the next red Chrome icon, after a Chrome restart |
| [106](#t106) | Free signing of the exe: apply again | until 2027-02-15 |

## Open

<a id="t100"></a>
### 100. Clear the red Chrome icons with Ctrl+M (about 5 minutes)

- **State:** Wait: the next red Chrome icon. Checked 2026-12-22, 22:52: Chrome still runs since 2026-12-21, so no new red icon came.
- **You do:** after a Chrome restart, press `Ctrl+M` in WindowDeck and see that the red goes away.
- **Next:** Part B, step 1
- **Kind:** test · **Added:** 2026-12-21 (PC)

**Steps**

- [x] Part A: icons that were already red (2026-12-21; the log shows that `Ctrl+M` told 13 windows to stop)

**Part B. After a new Chrome restart** (Wait: the next red icon)

Do this when Chrome restarts anyway, for example for its own update. To
test sooner, start with step 1. If the icons are red already, start with
step 4.

- [ ] 1. Save what you are typing in Chrome. Then type `chrome://restart` in
   the address bar and press `Enter`.
- [ ] 2. Wait about 30 seconds after the windows stop opening.
- [ ] 3. Expect: the icons may be red, and WindowDeck on Chrome shows no
   orange cards. If no icon is red, stop here and tell this chat.
- [ ] 4. In WindowDeck on Chrome, press `Ctrl+M`.
- [ ] 5. Expect: the Chrome and Gemini icons both lose the red after about
   2 seconds.

**Part C. WinCraft remembers after its own restart** (Wait: the next red icon)

- [ ] 1. Do steps 1-2 of Part B again, so the icons are red.
- [ ] 2. Press `Alt+Space`, type "quit", pick **Quit WinCraft**, press `Enter`.
- [ ] 3. Open the Start menu, type "WinCraft", press `Enter`.
- [ ] 4. Press `Alt+Space`, type "seen", pick **Mark all windows as seen**,
   press `Enter`.
- [ ] 5. Expect: the icons lose the red after about 2 seconds.

**Report:** tell this chat "100 done", or which part and step looked
wrong.

**Done when:** Parts B and C work.

<details><summary>Why and history</summary>

- **Why:** on 2026-12-21 the Chrome and Gemini taskbar icons stayed red
  after a Chrome restart, while WindowDeck showed no orange card. You
  chose that `Ctrl+M` clears the red, and that WinCraft never does it by
  itself. It was not yet tried on real Chrome windows.

</details>

<a id="t106"></a>
### 106. Apply again for free signing of the exe (about 10 minutes)

- **State:** Wait: until 2027-02-15. Checked 2026-12-22: decided, apply again after Fleet's public launch.
- **You do:** send the application form of SignPath Foundation, which signs open source projects for free.
- **Next:** step 1, after the date
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Check first:** the README section "Code Signing Policy" says whether an application was sent already.

**Steps**

- [ ] 1. Ask any session of this project for the answers to the form. The agent first
   looks at the stars and downloads, and says whether a new try makes sense.
- [ ] 2. Open https://signpath.org/apply, fill in the answers and send the form.

**Done when:** the form is sent and an answer came, or you say to stop trying.

<details><summary>Why and history</summary>

- **Why:** Windows warns when somebody starts an exe without a signature (a
  proof of who made the file). Defender has also removed `wincraft.exe` three
  times by mistake. SignPath needs an account and an agreement in your name.
- **History:** 2026-12-22: you chose to wait until people know Fleet. The first
  application (October 2026) was refused because the project was too new.
- **History:** Windows would show "SignPath Foundation" as the publisher, and you
  approve each signed release by hand. See [facts-name-and-signing.md](fleet/facts-name-and-signing.md).

</details>

<a id="t107"></a>
### 107. Try a real Codex chat and approval in Fleet (about 6 minutes left)

- **State:** Wait: task 118. Checked 2026-12-22, 23:41: the card fix is in Fleet 0.7.1 and newer, which is public. This PC has no Fleet yet.
- **You do:** start Codex in a terminal and answer one approval on Fleet's card.
- **Next:** Part B, step 11
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: Claude Code in a terminal (2026-12-22; you said it is done: the row shows, `Enter` brings the terminal to the front, and the row leaves after `/exit`)

**Part B. Codex** (needs Fleet 0.7.1 or newer)

- [x] 1-4. Codex is connected (2026-12-22, 20:11; checked in the log. The balloon did not show, because Windows' **Do not disturb** was on)
- [x] 5-8. The 7 hooks are trusted (2026-12-22; checked in Codex's settings file)

Start: if Codex is open, type `/quit` in it first, because only a new start with
`-a on-request` makes Codex ask you. Then open Windows Terminal, paste this line and press `Enter`. Open Fleet with
`Win+Alt+X`.

```powershell
mkdir -Force $env:TEMP\fleet-test; cd $env:TEMP\fleet-test; codex -a on-request
```

Try it:

- [x] 9. The Codex chat has its row, and the others say **Claude Code** (2026-12-22; your screenshot)
- [x] 10. The answer card shows the command, **Allow once** and **Deny** (2026-12-22, 22:09; your picture)
- [ ] 11. Start as in step 12. Press **Deny** on the card. You see: the card closes, and Codex says
    that it was not allowed.
- [ ] 12. Type in Codex again: `Create the file C:\Users\Public\fleet-test.txt with the
    word hi in it. Ask me for approval.` Press `Enter`, click Fleet's window, and press **Allow once** this time. You see: Codex goes on and
    writes the file.
- [ ] 13. In Fleet pick the Codex row and press `Enter`. You see: its terminal
    comes to the front. If you like, open a second terminal with Codex too. You
    see: each of the two rows opens its own terminal.

The name and the filter:

- [ ] 14. In Fleet press `Ctrl+F` and type `codex`. You see: only Codex chats.
- [ ] 15. Press `Esc`. You see: all chats.
- [ ] 16. Press `Ctrl+,`. You see: the quick settings menu, with the heading
    **Chats of** and under it **All agents**, **Claude Code** and **Codex**.
- [ ] 17. Pick **Codex** with `↓` and `Enter`, then press `Esc`. You see: only
    Codex chats, and a line on top "Only Codex chats" with **Show all**.
- [ ] 18. Click that line. You see: all chats.

Clean up:

- [ ] 19. In Codex type `/quit` and press `Enter`. You see: the row loses its
    terminal icon.
- [ ] 20. Delete the file `C:\Users\Public\fleet-test.txt` in File Explorer.

**Report:** "107 done", or the number of the step that looked wrong and what
you saw.

**Done when:** steps 9, 11, 12 and 13 work.

<details><summary>Why and history</summary>

- **Why:** Fleet shows Codex chats that run in a terminal. Tests with made-up
  events pass, but a real approval needs you. It is the last open point of the
  roadmap stage "Terminal sessions and Codex" (D3).
- **History:** 2026-12-22: step 9 failed on Fleet 0.5.0. Codex 0.179 runs its chats in a background service and writes "vscode" where Fleet looks for "cli", so Fleet does not see that the chat is in a terminal. Fixed in Fleet 0.6.1 (54dfde3a).
- **History:** 2026-12-22: step 10 showed no card, because Codex did not ask: without
  `-a on-request` its chat had approval requests for blocked actions switched off. Not a fault of Fleet.
- **History:** 2026-12-22: on 0.6.1 the card went away after about 40 seconds, when Codex ended its turn, and
  nobody could answer any more. The fix is written, not released. Not known: whether Codex still runs the command after that.

</details>

<a id="t111"></a>
### 111. Open Fleet once on a PC without WinCraft (about 3 minutes)

- **State:** Ready to test, on Fleet 0.8.0. Checked 2026-12-22, 23:41: 0.8.0 is public, and 0.7.1 found a chat in a made-up copy of the laptop's new Claude folder.
- **You do:** start Fleet on another Windows 11 PC, for example the Omen laptop.
- **Next:** step 1, on the laptop
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. On the laptop close the old Fleet 0.1.1: right-click its icon next to the clock and
   click **Quit Fleet**. Then delete the old `fleet.exe` in the Downloads folder.
   (Else the new file only shows the window of the old one.)
- [ ] 2. In a browser there open https://fleet.intellekt.dev/download. Expect: `fleet.exe`,
   version 0.8.0, comes into your Downloads folder.
- [ ] 3. Double-click it. If Windows shows a blue warning, click **More info**, then
   **Run anyway**. Expect: Fleet's window opens by itself, and its amber icon is
   next to the clock (maybe behind the small arrow).
- [ ] 4. Look at the window. Expect: it lists the Claude chats of that PC, for example "Test session".
- [ ] 5. Right-click the tray icon and click **Settings…**. Expect: the Settings
   window opens and the texts are readable.
- [ ] 6. Right-click the tray icon and click **Quit Fleet**. You can delete `fleet.exe` then.

**Report:** "111 done", or the step that looked wrong.

**Done when:** steps 3 to 5 work.

<details><summary>Why and history</summary>

- **Why:** GitHub's clean Windows installed, updated and removed Fleet, but it
  has no graphics driver, so Fleet's windows were never seen on a PC that has
  no WinCraft. This is the last open part of the point "installs, runs and
  updates on a PC with no WinCraft" of the roadmap stage "Separate Windows app"
  (D4).
- **History:** 2026-12-22: tried on the Omen laptop with Fleet 0.1.1 (the oldest file on the page). The window
  opened, but it said "No Claude chats yet." The Claude app there keeps its chats in
  `%LOCALAPPDATA%\Claude-Data`, and every Fleet version looks only in `%APPDATA%\Claude`. Sent to WinCraft-Fleet.

</details>

<a id="t113"></a>
### 113. See Fleet in the taskbar and in Alt+Tab (about 1 minute)

- **State:** Wait: task 118. Checked 2026-12-22, 23:41: Fleet 0.8.0 is public, but this PC has no Fleet yet.
- **You do:** open and minimise Fleet's window once.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. Press `Win+Alt+X`. Expect: Fleet's window opens, and Fleet's icon is in
   the taskbar.
- [ ] 2. Hold `Alt` and press `Tab`. Expect: Fleet is there with its icon and name.
- [ ] 3. Click the minimise button of Fleet's window. Expect: the window goes away,
   and its button stays in the taskbar. A click on the button brings it back.
- [ ] 4. Click the close button. Expect: the taskbar button is gone, and the tray
   icon is still there.

**Report:** "113 done", or the step that looked wrong.

**Done when:** steps 1 to 4 work.

<details><summary>Why and history</summary>

- **Why:** you asked that Fleet has its own icon in the taskbar and in Alt+Tab.

</details>

<a id="t117"></a>
### 117. Update Fleet from its own window (about 1 minute left)

- **State:** Wait: task 118. Checked 2026-12-22, 23:41: the switch is in Fleet 0.7.1 and newer, which is public. This PC has no Fleet yet.
- **You do:** try the new Alt+Tab switch, and say which button you used for the update.
- **Next:** Part D, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: Fleet updated from WinCraft's palette (2026-12-22; your word)
- [x] Part B: one click and the task times (2026-12-22; your word)

- [x] Part C: Fleet updated to 0.6.1 from its own window (2026-12-22, 21:54; the log and your screenshot)

**Part D: the Alt+Tab switch.** State: Wait: task 118.

- [ ] 1. In Fleet press `Ctrl+,` and click **Show in the taskbar and Alt+Tab** (under
   **Stay on top**). Expect: Fleet's window stays where it is, its taskbar button goes
   away, and `Alt+Tab` does not list Fleet.
- [ ] 2. Click the same row again. Expect: the taskbar button and the `Alt+Tab` entry are
   back.

**Report:** "117 done", or the step that looked wrong.

**Done when:** all four parts work.

<details><summary>Why and history</summary>

- **Why:** you asked for three things on 2026-12-22: an update of Fleet as quick as the
  one of WinCraft, one click to open a chat again, and a time for each of your tasks.
- **Checked by the agent:** on test copies: the palette command with Fleet running,
  stopped and on 0.5.0; a damaged download and a version that hangs (the old version
  came back); the button in a wide and a narrow window; the clicks on every tab, for a
  server chat and in mini mode, with both settings; the times in each form your lists use.
- A click on the notice "Fleet … is available. Click here to update." does the same.
  WinCraft's notice works this way now too. Windows hides notices while **Do not
  disturb** is on; the button and the palette row show anyway. Nothing installs without your click.

- **History:** 2026-12-22: you saw no button. Fleet looks for a new version once an hour,
  and opening its window does not make it look. Sent to WinCraft-Fleet.

</details>

<a id="t118"></a>
### 118. Update WinCraft and install Fleet with the new button (about 2 minutes)

- **State:** Ready to test. Checked 2026-12-23, 01:11: WinCraft 0.34.0 and Fleet 0.8.0 are public, and Defender finds nothing in both files today. On this PC: WinCraft 0.32.0, no Fleet.
- **You do:** update WinCraft, then install Fleet with one click.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Check first:** if `%LOCALAPPDATA%\Programs\Fleet` holds `fleet.exe` 0.8.0, step 3 is done.

**Steps**

- [ ] 1. Press `Alt+Space`, type "update", pick **Update WinCraft** and press `Enter`.
   You see: WinCraft closes and starts again with version 0.34.0.
- [ ] 2. Press `Win+Alt+X`. You see: at the top left of the window WinCraft's icon and the
   name **WinCraft Chats**.
- [ ] 3. In this window press `Ctrl+,` and click **Install the Fleet app** (above
   **All settings…**). You see: a notice "Downloading Fleet. It opens by itself when it is
   ready." Then Fleet's window opens, and the list of WinCraft goes away.
- [ ] 4. Look at the top left of the new window. You see: Fleet's icon and the name **Fleet**,
   and your list as before.
- [ ] 5. Look next to the clock. You see: Fleet's icon with the three rows.

**Report:** "118 done", or the step that looked wrong and the text of the notice.

**Done when:** Fleet 0.8.0 runs, installed with the button, and both windows showed their name.

<details><summary>Why and history</summary>

- **Why:** Defender guesses with machine learning that an unsigned, new program with
  hotkeys and an own updater is bad. It removed WinCraft three times the same way. An
  agent does not change security settings, so the restore is yours.
- **History:** 2026-12-22: Defender got new rules at 22:29 (1.467.125.0). Six minutes later it removed
  Fleet, and at 22:39 also a fresh download of the same release.
- **Agent can check:** the file is there and its version is 0.8.0 or newer.

- **History:** 2026-12-22: you chose "Go back to 0.6.0" for the public download; 0.6.1 is hidden on GitHub.
- **History:** 2026-12-22, 23:41: the restore of 0.6.1 is not needed any more, because 0.7.1 is out.
- **History:** 2026-12-23, 01:11: 0.34.0 has the button **Install the Fleet app**, so the line for the terminal is
  gone. You asked on 2026-12-22 to see clearly which app is open; steps 2 and 4 test that.
- A report to Microsoft is not needed for 0.6.1 any more. If Defender hits the next version, an agent
  prepares the report for that one.

</details>

<a id="t119"></a>
### 119. Do your next tasks inside Fleet (about 3 minutes)

- **State:** Wait: task 118. Checked 2026-12-22, 23:41: the Tasks page is in Fleet 0.7.1 and newer, which is public. Checked with tests and pictures, not yet in a real window.
- **You do:** open task 113 on Fleet's new page Tasks and tick its steps there.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. In Fleet click a WinCraft chat once. In the right part click **Tasks**, next to
   **Stats**. You see: the tasks of WinCraft, and when the list was changed.
- [ ] 2. Click task 113. You see: its steps, with a frame around the first one.
- [ ] 3. Do that step, then click **Done** or press `Space`. You see: the step gets a
   green tick, and the frame moves on.
- [ ] 4. Close Fleet with **Quit Fleet** in the right-click menu of its tray icon. Start it again from the
   Start menu, click the same chat and **Tasks**. You see: **Continue 113** with your step.
- [ ] 5. Press **Continue** and tick the last steps. You see: **You went through every step.**
- [ ] 6. Click **Copy the report and open the chat**. In the chat press `Ctrl+V`, then `Enter`.
   You see: the report "113 done" arrives in the chat.

**Report:** "119 done", or the step that looked wrong. **Looks wrong** (`W`) on a step writes
that for you.

**Done when:** task 113 was done from the first step to the report inside Fleet.

<details><summary>Why and history</summary>

- **Why:** you asked for it on 2026-12-22: "often it is hard to remember on what step I left".
- After this, do 117 and 107 the same way. Three real tasks done there finish stage D10
  'Work through your tasks in Fleet'.
- A tick changes one box in this file and commits nothing. An agent commits it later.

</details>
