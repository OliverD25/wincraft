# Tasks on you: WinCraft

Updated: 2026-12-22. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 119
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Time | Next |
|---|---|---|---|
| [115](#t115) | Nothing of yours is lost after the rename | 1 min | step 2; do this first, WinCraft's own list is open now |
| [118](#t118) | Install Fleet 0.6.0 again, Defender removed 0.6.1 | 1 min | Way 1, step 1; it frees 113, 114 and 116 |
| [111](#t111) | Open Fleet on a PC without WinCraft | 3 min | step 1, on the other PC |

## Waiting

| # | Task | Waits for |
|---|---|---|
| [100](#t100) | Clear the red Chrome icons with Ctrl+M | the next red Chrome icon, after a Chrome restart |
| [107](#t107) | A real Codex chat and approval | the next Fleet version, with the card fix |
| [117](#t117) | The Alt+Tab switch in Fleet | the next Fleet version |
| [113](#t113) | See Fleet in the taskbar and in Alt+Tab | task 118 |
| [114](#t114) | Fleet full screen: the maximize button | task 118 |
| [116](#t116) | The two-part window: the picked chat at the right | task 118 |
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

- **State:** Wait: deploy of the first Fleet version after 0.6.1. Checked 2026-12-22, 22:52: not public yet; 0.6.0 shows no Codex row.
- **You do:** start Codex in a terminal and answer one approval on Fleet's card.
- **Next:** Part B, step 11, on the next Fleet version
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: Claude Code in a terminal (2026-12-22; you said it is done: the row shows, `Enter` brings the terminal to the front, and the row leaves after `/exit`)

**Part B. Codex** (Wait: the next Fleet version)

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
- [ ] 11. (Wait: the next Fleet version) Start as in step 12. Press **Deny** on the card. You see: the card closes, and Codex says
    that it was not allowed.
- [ ] 12. (Wait: the next Fleet version) Type in Codex again: `Create the file C:\Users\Public\fleet-test.txt with the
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

- **State:** Ready to test, on Fleet 0.6.0. Checked 2026-12-22, 22:52: 0.6.0 is the newest public version; only the other PC can show the result.
- **You do:** start Fleet on another Windows 11 PC, for example the Omen laptop.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. On that PC open https://github.com/OliverD25/fleet/releases
- [ ] 2. Click `fleet.exe` under the newest release. Expect: it is in your Downloads
   folder.
- [ ] 3. Double-click it. If Windows shows a blue warning, click **More info**, then
   **Run anyway**. Expect: Fleet's window opens by itself, and its amber icon is
   next to the clock (maybe behind the small arrow).
- [ ] 4. Look at the window. Expect: it lists the Claude chats of that PC, or is empty
   when there are none.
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

</details>

<a id="t113"></a>
### 113. See Fleet in the taskbar and in Alt+Tab (about 1 minute)

- **State:** Wait: task 118. Checked 2026-12-22, 22:52: Fleet is not installed on this PC, and this test needs it.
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

<a id="t114"></a>
### 114. Fleet full screen: the maximize button (about 1 minute left)

- **State:** Wait: task 118. Checked 2026-12-22, 22:52: Fleet is not installed on this PC, and this test needs it.
- **You do:** make Fleet full screen and small again, in four ways.
- **Next:** step 2
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] 1. The square button fills the screen (2026-12-22; your screenshot of 20:16 and Fleet's saved place)
- [ ] 2. Look at the taskbar while Fleet fills the screen. Expect: it is in view. Click
   the button again. Expect: the old size at the old place.
- [ ] 3. Double-click an empty spot of Fleet's top line. Expect: full screen.
   Double-click it again. Expect: the old size.
- [ ] 4. Press `Win+Up`, then `Win+Down`. Expect: full screen, then the old size.
- [ ] 5. Press `Win+Up`, then `Win+Shift+Left` or `Win+Shift+Right`. Expect: Fleet
   goes to your other monitor and fills that one.

**Report:** "114 done", or the step that looked wrong.

**Done when:** steps 2 to 5 work.

<details><summary>Why and history</summary>

- **Why:** you asked for a maximize button, so that Fleet can be a full screen
  app. It is the first step of the two-part window (roadmap stage D8).
- **Checked by the agent:** the button, a restart, the tray and mini mode. Not
  tried: the double-click and the keys, because agents do not press keys on your PC.

</details>
<a id="t115"></a>
### 115. Nothing of yours is lost after the rename (about 1 minute left)

- **State:** Ready to test now, before task 118. Checked 2026-12-22, 22:52: Fleet is not installed, so the list on your screen is WinCraft's own; its file has 40 groups, 5 icons and 1 note.
- **You do:** look at WinCraft's own list.
- **Next:** step 2
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] 1. Fleet has your list as before (2026-12-22; your word, task 117 part A)
- [ ] 2. Press `Win+Alt+X`. If Fleet is installed again already, first right-click its
   tray icon and click **Quit Fleet**. Expect: WinCraft's list opens with your groups,
   icons, notes and favorites. Icons you added only in Fleet are not in it (Fleet has 7,
   WinCraft has 5).

**Report:** "115 done", or what is missing. Nothing is deleted: the old files stay.

**Done when:** step 2 shows what you had before.

<details><summary>Why and history</summary>

- **Why:** you asked that the old name ClaudeDeck is gone from everything in use.
  Your saved files moved to new names. This is your last check for roadmap
  stage D9 (one name: Fleet).
- **Agent can check:** `fleet.moved.json` in the `plugins` folder of WinCraft and
  of Fleet, and the number of groups in `fleet.list.json` (40 on 2026-12-22).

</details>

<a id="t116"></a>
### 116. The two-part window: the picked chat at the right (about 3 minutes left)

- **State:** Wait: task 118. Checked 2026-12-22, 22:52: Fleet is not installed on this PC, and this test needs it.
- **You do:** try three things, and say whether the page at the right is what you want.
- **Next:** step 3
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] 1-2. The list at the left, the picked chat's page at the right (2026-12-22; your screenshot)
- [ ] 3. Press `Down` a few times. Expect: the page follows the list at once. For a
   very long chat some numbers say **counting…** for a few seconds.
- [x] 4. One click opens a chat (2026-12-22; your word, task 117 part B)
- [ ] 5. In the page, click one of your tasks. Expect: the task list opens at it.
- [ ] 6. Press `Ctrl+E` twice. Expect: the right part goes away and comes back.
- [x] 7. The line between the parts moves, and Fleet keeps it (2026-12-22; the saved width is 470, it starts at 360)
- [ ] 8. Look at one chat you know well. Are the numbers believable? Which of them do
   you not need, and what do you miss?

**Report:** "116 done", or the step that looked wrong, and your answer to step 8.

**Done when:** steps 3, 5 and 6 work, and you say the page is right.

<details><summary>Why and history</summary>

- **Why:** you chose layout C, "work first", for a Fleet that fills the screen
  (roadmap stage D8, the two-part window). Your word closes the stage.
- **Checked by the agent:** on a test copy: opening, picking with the keys, a narrow and
  a wide window, and a chat of 1,020 MB (read in under 4 seconds).

</details>

<a id="t117"></a>
### 117. Update Fleet from its own window (about 1 minute left)

- **State:** Wait: deploy of the first Fleet version after 0.6.1. Checked 2026-12-22, 22:52: not public yet; 0.6.0 has no such switch.
- **You do:** try the new Alt+Tab switch, and say which button you used for the update.
- **Next:** Part D, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: Fleet updated from WinCraft's palette (2026-12-22; your word)
- [x] Part B: one click and the task times (2026-12-22; your word)

- [x] Part C: Fleet updated to 0.6.1 from its own window (2026-12-22, 21:54; the log and your screenshot)

**Part D: the Alt+Tab switch.** State: Wait: the next Fleet version.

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
### 118. Install Fleet 0.6.0 again, Defender removed 0.6.1 (about 1 minute)

- **State:** Ready. Checked 2026-12-22, 22:52: Fleet is not installed; 0.6.0 is the public version and scans clean.
- **You do:** paste one line into Windows Terminal.
- **Next:** Way 1, step 1
- **Kind:** click · **Added:** 2026-12-22 (PC)
- **Check first:** if `%LOCALAPPDATA%\Programs\Fleet` holds `fleet.exe`, this is done.

**Steps**

**Way 1 (recommended): install 0.6.0.** No change in Windows Security. Until the next
version you miss two things: the row of a Codex chat, and the Alt+Tab quick switch.

- [ ] 1. Open Windows Terminal from the Start menu, paste this line and press `Enter`:

   ```powershell
   $d="$env:TEMP\fleet-060"; mkdir -Force $d | Out-Null; $u="https://github.com/OliverD25/fleet/releases/download/v0.6.0/fleet.exe"; Invoke-WebRequest $u -OutFile "$d\fleet.exe" -UseBasicParsing; if ((Get-FileHash "$d\fleet.exe").Hash -eq "ec59e706003667c3839e4b3c5bd46bbd8b6bb50c96b8b5d35456cec63bcc3a41") { & "$d\fleet.exe" --install } else { "Wrong file, not installed" }
   ```

- [ ] 2. Expect: after a few seconds Fleet's window opens, or its amber icon is next to
   the clock. Press `Win+Alt+X`. Expect: your list as before.

**Way 2: restore 0.6.1.** Only if you need the Codex row before the next version.
Defender may remove it again.

- [ ] 1. Open the Start menu, type "Windows Security", press `Enter`. Click **Virus &
   threat protection**, then **Protection history**.
- [ ] 2. Click the entry of 2026-12-22, 22:36 that names
   `AppData\Local\Programs\Fleet\fleet.exe`, not one with `Temp` in its path.
- [ ] 3. Click **Actions**, then **Restore** (or **Allow on device**). Answer **Yes**.
- [ ] 4. Open the Start menu, type "Fleet", press `Enter`. Expect: Fleet runs.

**Report:** "118 done", or what the terminal says.

**Done when:** Fleet runs again.

<details><summary>Why and history</summary>

- **Why:** Defender guesses with machine learning that an unsigned, new program with
  hotkeys and an own updater is bad. It removed WinCraft three times the same way. An
  agent does not change security settings, so the restore is yours.
- **History:** 2026-12-22: Defender got new rules at 22:29 (1.467.125.0). Six minutes later it removed
  Fleet, and at 22:39 also a fresh download of the same release.
- **Agent can check:** the file is there and its SHA-256 equals the one above.

- **History:** 2026-12-22: you chose "Go back to 0.6.0" for the public download; 0.6.1 is hidden on GitHub.
- A report to Microsoft is not needed for 0.6.1 any more. If Defender hits the next version, an agent
  prepares the report for that one.

</details>
