# Tasks on you: WinCraft

Updated: 2026-12-22. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 120
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Time | Next |
|---|---|---|---|
| [117](#t117) | The Alt+Tab switch in Fleet | 1 min | Part D, step 1 |
| [111](#t111) | Open Fleet on a PC without WinCraft | 3 min | step 1, on the laptop |

## Waiting

| # | Task | Waits for |
|---|---|---|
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

<a id="t111"></a>
### 111. Open Fleet once on a PC without WinCraft (about 3 minutes)

- **State:** Ready to test, on Fleet 0.8.0. Checked 2026-12-22, 23:41: 0.8.0 is public, and 0.7.1 found a chat in a made-up copy of the laptop's new Claude folder.
- **You do:** start Fleet on another Windows 11 PC, for example the Omen laptop.
- **Next:** step 1, on the laptop
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. On the laptop open Windows Terminal from the Start menu, paste this line and press
   `Enter`. It stops the old Fleet, deletes its file from Downloads, then gets the newest
   Fleet and starts it.

   ```powershell
   Get-Process fleet -ErrorAction Ignore | Stop-Process; Start-Sleep 2; Remove-Item "$HOME\Downloads\fleet*.exe" -ErrorAction Ignore; $d="$env:TEMP\fleet-111"; mkdir -Force $d | Out-Null; Invoke-WebRequest https://fleet.intellekt.dev/download -OutFile "$d\fleet.exe" -UseBasicParsing; & "$d\fleet.exe" --open
   ```

- [ ] 2. Expect: Fleet's window opens by itself. At the top left it says **Fleet**.
- [ ] 3. Look next to the clock. Expect: Fleet's icon (maybe behind the small arrow).
- [ ] 4. Look at the window. Expect: it lists the Claude chats of that PC, for example "Test session".
- [ ] 5. Right-click the tray icon and click **Settings…**. Expect: the Settings
   window opens and the texts are readable.
- [ ] 6. Right-click the tray icon and click **Quit Fleet**. Nothing to delete: the file is
   only in the Temp folder.

**Report:** "111 done", or the step that looked wrong.

**Done when:** steps 2 to 5 work.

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

<a id="t117"></a>
### 117. Update Fleet from its own window (about 1 minute left)

- **State:** Ready to test, on Fleet 0.8.0. Checked 2026-12-23, 01:51: Fleet 0.8.0 is installed and runs on this PC.
- **You do:** try the new Alt+Tab switch, and say which button you used for the update.
- **Next:** Part D, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: Fleet updated from WinCraft's palette (2026-12-22; your word)
- [x] Part B: one click and the task times (2026-12-22; your word)

- [x] Part C: Fleet updated to 0.6.1 from its own window (2026-12-22, 21:54; the log and your screenshot)

**Part D: the Alt+Tab switch.** State: Ready to test.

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
