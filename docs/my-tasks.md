# Tasks on you: WinCraft

Updated: 2026-12-22. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 117
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Time | Next |
|---|---|---|---|
| [109](#t109) | Quit Fleet once, then install 0.5.0 | 5 min | Part 7, step 1 |
| [113](#t113) | See Fleet in the taskbar and in Alt+Tab | 2 min | step 1, right after part 2 of 109 |
| [114](#t114) | Fleet full screen: the maximize button | 2 min | step 1, right after 113 |
| [115](#t115) | Nothing of yours is lost after the rename | 3 min | step 1, after part 7 of 109 |
| [116](#t116) | The two-part window: the picked chat at the right | 5 min | step 1, right after 115 |
| [103](#t103) | See that the old name still finds Fleet | 1 min | Part B, right after part 7 of 109 |
| [101](#t101) | A Fleet card closed with × stays closed | 3 min | Part A, step 1 |
| [107](#t107) | Real terminal sessions and a Codex approval | 15 min | Part A, step 1 |
| [111](#t111) | Open Fleet on a PC without WinCraft | 3 min | step 1 |

## Waiting

| # | Task | Waits for |
|---|---|---|
| [100](#t100) | Clear the red Chrome icons with Ctrl+M | the next red Chrome icon, after a Chrome restart |
| [106](#t106) | Free signing of the exe: apply again | until 2027-02-15 |

## Open

<a id="t100"></a>
### 100. Clear the red Chrome icons with Ctrl+M (about 5 minutes)

- **State:** Wait: the next red Chrome icon. Checked 2026-12-22: Chrome was not restarted since 2026-12-21.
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

<a id="t101"></a>
### 101. See that a Fleet card closed with × stays closed (about 3 minutes)

- **State:** Ready to test, on any version from Fleet 0.1.1 on. Checked 2026-12-22: still open; the log shows cards, but not who closed them.
- **You do:** close two cards with × and see that they do not come back.
- **Next:** Part A, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

Use any Claude chat on this PC. After you send each message, click another
program at once, so the chat is not in front.

**Part A. The big card, with the answers on it** (Ready to test)

- [ ] 1. Send the chat: "Wait 10 seconds, then ask me one test question with
   buttons."
- [ ] 2. Expect: a card at the bottom right with the question and its answers.
- [ ] 3. Click the × at the top right of the card.
- [ ] 4. Wait 30 seconds and do not open the chat.
- [ ] 5. Expect: no card comes back. In Fleet the chat still has its amber
   mark, and the question waits in the chat.

**Part B. A new question still shows a card** (Ready to test)

- [ ] 1. Open the chat, answer the question, and send the message of Part A
   again. Click another program.
- [ ] 2. Expect: a new card shows. Close it or answer it.

**Part C. The small card, with only the Open button** (Ready to test)

It comes when a chat ends its message with a question in plain text, or
when a server chat asks something. You can wait for the next one.

- [ ] 1. When a small card shows, click its ×.
- [ ] 2. Wait 1 minute and do not open the chat.
- [ ] 3. Expect: no card comes back, and the chat still has its amber mark.

**Report:** tell this chat "101 done", or which part and step looked
wrong.

**Done when:** all three parts work.

<details><summary>Why and history</summary>

- **Why:** you could not hide a card of Fleet (called ClaudeDeck before 0.25.0): after a click on × it came
  back a few seconds later. 0.24.5 fixes that. You chose no extra **Hide**
  button. The fix passed its tests, but nobody tried it on a real chat yet.
- **History:** 2026-12-22: the update is done. While the Fleet app runs, the cards come from it; it has the same fix. Its log shows no card that came back within seconds, as before the fix.

</details>

<a id="t103"></a>
### 103. See that the old name still finds Fleet (about 1 minute)

- **State:** Partly ready: part B, after Fleet is quit. Checked 2026-12-22: parts A, C and D done.
- **You do:** type the old name in the palette.
- **Next:** Part B, right after part 7 of task 109
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part A: groups, favorites, icons and order are kept (2026-12-22; you said parts 1-5 of task 109 are done, and the log shows 40 groups, 7 favorites and 5 icons)
- [x] Part C: the taskbar pin (2026-12-22; nothing to do, Fleet is not pinned on this PC)
- [x] Part D: the old web address leads to the Fleet page (2026-12-22; checked by an agent)

**Part B. The old name still finds it** (Ready to test, while the Fleet app is quit)

- [ ] 1. Press `Alt+Space` and type "claudedeck". Expect: **Open Fleet** is in the
   list.

**Report:** "103 done", or which part looked wrong.

**Done when:** Parts A, B and D work.

<details><summary>Why and history</summary>

- **Why:** ClaudeDeck is called Fleet from 0.25.0 on. Only the shown name
  changed. This test shows that nothing of yours was lost. It is the last
  open point of the rename (roadmap stage D1).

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
### 107. Try real terminal sessions and a real Codex approval (about 15 minutes)

- **State:** Ready to test, on any version from Fleet 0.1.1 on. Checked 2026-12-22: still open, Codex is not connected yet.
- **You do:** start Claude Code and Codex in a terminal and look at their rows in Fleet.
- **Next:** Part A, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Before you start: the update (2026-12-22; WinCraft 0.27.0 and Fleet 0.1.1 run)

Open Fleet with `Win+Alt+X` first.

**Part A. Claude Code in a terminal** (Ready to test)

- [ ] 1. Press the Windows key, type `Terminal` and press `Enter`. You see: a
   Windows Terminal window.
- [ ] 2. Type `claude auth login` and press `Enter`. You see: a sign-in page in
   your browser.
- [ ] 3. Finish the sign-in in the browser. You see: the terminal says that you
   are signed in.
- [ ] 4. Type `mkdir $env:TEMP\fleet-test; cd $env:TEMP\fleet-test` and press
   `Enter`. You see: the prompt ends with `fleet-test`.
- [ ] 5. Type `claude` and press `Enter`. If it asks whether you trust the folder,
   say yes. You see: Claude Code waits for your text.
- [ ] 6. Type `Say hello in one line` and press `Enter`. You see: a new row in
   Fleet with a small terminal icon. It turns while Claude works, then it
   shows that it is done.
- [ ] 7. Click the Fleet window, pick that row with `↓` and press `Enter`. You
   see: the terminal comes to the front.
- [ ] 8. In the terminal type `/exit` and press `Enter`. You see: the row leaves
   Fleet within a few seconds.

**Part B. Codex** (Ready to test)

Connect:

- [ ] 1. Click the Fleet window and press `Ctrl+,`. You see: the quick settings
   menu.
- [ ] 2. Click **All settings…** at its end. You see: the settings window on
   the page **Chats** (in WinCraft: on Fleet's page).
- [ ] 3. Scroll to the heading **Codex**. You see: the row **Codex hook**, and
   under it "Not connected".
- [ ] 4. Click **Connect to Codex**. You see: a balloon "Fleet connected to
   Codex. Now type /hooks in Codex and trust the hook. Codex asks this
   once.", and the button now says **Disconnect from Codex**.

Trust the hook:

- [ ] 5. In the terminal of Part A (still in the folder `fleet-test`) type `codex`
   and press `Enter`. You see: Codex starts. It may ask whether you trust the
   folder: say yes. It may also show the new hooks by itself.
- [ ] 6. Type `/hooks` and press `Enter`. You see: a list with the Fleet or
   WinCraft entries.
- [ ] 7. Trust each entry whose command ends with `--codex-hook | Write-Output`.
   You see: they no longer say that they need a review.
- [ ] 8. Press `Esc` until you are back at Codex's text box.

Try it:

- [ ] 9. Type `Say hello in one line` and press `Enter`. You see: a new row in
   Fleet, with **Codex** in grey after its name. The other rows now show
   **Claude Code** in grey.
- [ ] 10. Click another window (not the terminal), then click back once and type
    in Codex: `Create the file C:\Users\Public\fleet-test.txt with the word
    hi in it. Ask me for approval.` Press `Enter` and at once click the Fleet
    window. You see: the answer card with the command, **Allow once** and
    **Deny**.
- [ ] 11. Press **Deny** on the card. You see: the card closes, and Codex says
    that it was not allowed.
- [ ] 12. Repeat step 10, and press **Allow once** this time. You see: Codex goes on and
    writes the file.
- [ ] 13. In Fleet pick the Codex row and press `Enter`. You see: its terminal
    comes to the front.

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

**Done when:** steps A6, A7, B9, B11, B12 and B13 work.

<details><summary>Why and history</summary>

- **Why:** Fleet now shows Claude Code and Codex sessions that run in a
  terminal. Tests with made-up events pass. A real session and a real approval
  need you: the `claude` command in the terminal is signed out, and Codex asks
  a person once to trust a new hook. These are the three open points of the
  roadmap stage "Terminal sessions and Codex" (D3).
- **History:** 2026-12-22: the texts are for the Fleet app. When it is quit, the same steps work in WinCraft, and the balloon says WinCraft.

</details>

<a id="t109"></a>
### 109. Try the Fleet app next to WinCraft (about 5 minutes left)

- **State:** Ready to test: parts 7, 6 and 2. Checked 2026-12-22: parts 1, 3, 4 and 5 done; this PC still runs WinCraft 0.27.0 and Fleet 0.1.1.
- **You do:** quit Fleet once, then install it so that it can update itself.
- **Next:** Part 7, step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [x] Part 1: WinCraft is updated (2026-12-22; 0.27.0 runs)
- [x] Part 3: your list is copied (2026-12-22; 40 groups, 7 favorites, 5 icons, 1 note)
- [x] Part 4: the connection (2026-12-22; you said so)
- [x] Part 5: a question answered on the card (2026-12-22; the log shows your answers sent back)

**Part 7. Quit Fleet** (Ready to test)

- [ ] 1. Right-click Fleet's tray icon.
- [ ] 2. Click **Quit Fleet**. Expect: within three seconds WinCraft's Fleet icon is
   in the tray again.
- [ ] 3. Press `Win+Alt+X`. Expect: WinCraft's list opens, with your groups as before.

**Part 2. Install Fleet** (Ready to test, after part 7; it brings version 0.5.0)

Fleet runs, but it is not installed: its log says that updates need
`fleet.exe --install` once. So it would stay on 0.1.1.
It runs from `E:\my-software\fleet.exe`; you can delete that file after this part.

- [ ] 1. Open Windows Terminal from the Start menu.
- [ ] 2. Paste this line and press `Enter`. It downloads Fleet 0.5.0, checks that
   the file is whole, and installs it:

   ```powershell
   $f="$env:USERPROFILE\Downloads\fleet.exe"; [Net.ServicePointManager]::SecurityProtocol='Tls12'; $ProgressPreference='SilentlyContinue'; Invoke-WebRequest https://github.com/OliverD25/fleet/releases/download/v0.5.0/fleet.exe -OutFile $f -UseBasicParsing; if((Get-FileHash $f).Hash -eq '71de45c6510af83ebafa4212fe2bf6d4ed1bb0df0a9a7c177be7f2323e7d6986'){ & $f --install } else { 'The file is not complete. Nothing was installed.' }
   ```

   Expect: after some seconds a line starts with "done: Fleet is installed in".
   Fleet's tray icon is next to the clock.
   (2026-12-22: the first try failed, because `fleet.exe` was not in the Downloads folder.)

**Part 6. WinCraft says who runs the list** (Ready to test, on 0.28.0)

You could not find the sentence in 0.27.0. In 0.28.0 it is in a clear box at
the top of the page.

- [ ] 1. Press `Alt+Space`, type "update", pick **Update WinCraft**, press `Enter`.
- [ ] 2. While Fleet runs, press `Alt+Space`, type "open settings", press `Enter`.
- [ ] 3. Click **Plugins**, then the tile **Fleet**. Expect: at the top "Fleet runs
   the chat list now. Quit Fleet to use it here." The switch is on.
- [ ] 4. Press `Ctrl+F` and type "token". Expect: only the settings about tokens
   are left. Press `Esc`. Expect: the whole page is back.

**Part 8. Remove Fleet** (only if you do not want to keep it)

- [ ] 1. Open Windows Terminal from the Start menu.
- [ ] 2. Paste this line and press `Enter`:

   ```powershell
   & "$env:LOCALAPPDATA\Programs\Fleet\fleet.exe" --uninstall
   ```

   Expect: Fleet's tray icon is gone, and WinCraft's Fleet icon comes back.
- [ ] 3. Press `Win+R`, type `%LOCALAPPDATA%\Programs` and press `Enter`. Delete the
   folder **Fleet**.
- [ ] 4. Press `Win+R`, type `%LOCALAPPDATA%` and press `Enter`. Delete the folder
   **Fleet**. These are Fleet's settings; WinCraft's are in the folder
   **WinCraft** and stay.
- [ ] 5. Press `Alt+Space`, type "open settings", press `Enter`, click **Plugins**,
   then the tile **Fleet**, and scroll to **Claude Code**. Expect: the row says
   "Connected to Claude Code".
   If it says "The connection is broken", click **Connect to Claude Code**: the
   connection was Fleet's. Expect: "Connected to Claude Code".

**Report:** "109 done", or the part and step that looked wrong.

**Done when:** parts 2 to 7 show what they should.

<details><summary>Why and history</summary>

- **Why:** on a PC with both apps, Fleet runs the chat list and WinCraft's
  plugin steps back. Scripts tested it with made-up questions; this tests it
  with your real chats. It is part of the roadmap stage "Separate Windows app"
  (D4).
- **History:** 2026-12-22: you wrote "task 109 parts 1-5 is done". Part 2 is open again only because the folder `%LOCALAPPDATA%\Programs\Fleet` does not exist.

</details>

<a id="t111"></a>
### 111. Open Fleet once on a PC without WinCraft (about 3 minutes)

- **State:** Ready to test, on Fleet 0.5.0. Checked 2026-12-22: not checked, only the other PC can show it.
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
- [ ] 6. Right-click the tray icon and quit Fleet. You can delete `fleet.exe` then.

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
### 113. See Fleet in the taskbar and in Alt+Tab (about 2 minutes)

- **State:** Ready to test, on Fleet 0.5.0. Checked 2026-12-22: 0.5.0 is public and works on a test copy; your PC still runs 0.1.1.
- **You do:** open and minimise Fleet's window once.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. Do part 2 of task 109 (install Fleet), if it is not done yet. It brings
   version 0.5.0. If Fleet is installed already: right-click its tray icon, click
   **Check for updates** and install the update there.
- [ ] 2. Press `Win+Alt+X`. Expect: Fleet's window opens, and Fleet's icon is in
   the taskbar.
- [ ] 3. Hold `Alt` and press `Tab`. Expect: Fleet is there with its icon and name.
- [ ] 4. Click the minimise button of Fleet's window. Expect: the window goes away,
   and its button stays in the taskbar. A click on the button brings it back.
- [ ] 5. Click the close button. Expect: the taskbar button is gone, and the tray
   icon is still there.

**Report:** "113 done", or the step that looked wrong.

**Done when:** steps 2 to 5 work.

<details><summary>Why and history</summary>

- **Why:** you asked that Fleet has its own icon in the taskbar and in Alt+Tab.

</details>

<a id="t114"></a>
### 114. Fleet full screen: the maximize button (about 2 minutes)

- **State:** Ready to test, on Fleet 0.5.0. Checked 2026-12-22: 0.5.0 is public and works on a test copy; this PC still runs 0.1.1.
- **You do:** make Fleet full screen and small again, in four ways.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. Update Fleet: right-click its tray icon and click "Update to v0.5.0". The
   entry says **Check for updates** while Fleet has not seen the new version yet;
   that opens a page that finds it, and you install it there. If Fleet is not installed yet, do part 2 of task 109
   first; it brings the newest version.
- [ ] 2. Press `Win+Alt+X`. Fleet's window opens. Click the square button at its top
   right, between minimise and close. Expect: Fleet fills the screen, and the
   taskbar stays in view.
- [ ] 3. Click the same button again. Expect: the old size at the old place.
- [ ] 4. Double-click an empty spot of Fleet's top line. Expect: full screen.
   Double-click it again. Expect: the old size.
- [ ] 5. Press `Win+Up`, then `Win+Down`. Expect: full screen, then the old size.
- [ ] 6. Press `Win+Up`, then `Win+Shift+Left` or `Win+Shift+Right`. Expect: Fleet
   goes to your other monitor and fills that one.

**Report:** "114 done", or the step that looked wrong.

**Done when:** steps 2 to 6 work.

<details><summary>Why and history</summary>

- **Why:** you asked for a maximize button, so that Fleet can be a full screen
  app. It is the first step of the two-part window (roadmap stage D8).
- **Checked by the agent:** the button, a restart, the tray and mini mode. Not
  tried: the double-click and the keys, because agents do not press keys on your PC.

</details>
<a id="t115"></a>
### 115. Nothing of yours is lost after the rename (about 3 minutes)

- **State:** Ready to test, on WinCraft 0.31.0 and Fleet 0.5.0. Checked 2026-12-22: still open, this PC runs the versions before the rename; a trial with copies of your files kept everything.
- **You do:** update both apps and look at your list.
- **Next:** step 1, right after part 7 of task 109
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. Press `Alt+Space`, type "update", pick **Update WinCraft** and press `Enter`.
   Expect: WinCraft starts again as 0.31.0.
- [ ] 2. While the Fleet app is quit, press `Win+Alt+X`. Expect: WinCraft's list
   opens at its old place, with the same groups, icons, notes and favorites.
- [ ] 3. Do part 2 of task 109 (install Fleet), if it is not done yet. It brings
   version 0.5.0.
- [ ] 4. Press `Win+Alt+X`. Expect: Fleet's window opens at its old place, with the
   same groups, icons, notes and favorites.
- [x] 5. A pin on the taskbar: nothing to do, Fleet is not pinned on this PC (2026-12-22; checked by an agent)

**Report:** "115 done", or what is missing. Nothing is deleted: the old files stay.

**Done when:** steps 2 and 4 show what you had before.

<details><summary>Why and history</summary>

- **Why:** you asked that the old name ClaudeDeck is gone from everything in use.
  Your saved files moved to new names. This is the last open point of roadmap
  stage D9 (one name: Fleet).
- **Agent can check:** `fleet.moved.json` in the `plugins` folder of WinCraft and
  of Fleet, and the number of groups in `fleet.list.json` (40 on 2026-12-22).

</details>

<a id="t116"></a>
### 116. The two-part window: the picked chat at the right (about 5 minutes)

- **State:** Ready to test, on Fleet 0.5.0 and WinCraft 0.31.0. Checked 2026-12-22: still open, this PC runs Fleet 0.1.1; a test copy showed your real chats right.
- **You do:** pick a few chats and say whether the page at the right is what you want.
- **Next:** step 1, right after task 115
- **Kind:** test · **Added:** 2026-12-22 (PC)

**Steps**

- [ ] 1. Press `Win+Alt+X`. Drag the window's edge until it is about half a screen
   wide. Expect: your list at the left, and at the right "Pick a chat at the left
   to see its stats here." or a chat.
- [ ] 2. Click a chat once. Expect: the chat does not open. Its page shows at the
   right: its last words, what the session works on, your tasks, its context, its
   tokens with a cost, and its activity.
- [ ] 3. Press `Down` a few times. Expect: the page follows the list at once. For a
   very long chat some numbers say **counting…** for a few seconds.
- [ ] 4. Double-click a chat, or press `Enter`. Expect: it opens in Claude.
- [ ] 5. In the page, click one of your tasks. Expect: the task list opens at it.
- [ ] 6. Press `Ctrl+E` twice. Expect: the right part goes away and comes back.
- [ ] 7. Drag the line between the parts. Expect: the list gets wider, and it stays so
   after you close and open Fleet.
- [ ] 8. Look at one chat you know well. Are the numbers believable? Which of them do
   you not need, and what do you miss?

**Report:** "116 done", or the step that looked wrong, and your answer to step 8.

**Done when:** steps 2 to 7 work, and you say the page is right.

<details><summary>Why and history</summary>

- **Why:** you chose layout C, "work first", for a Fleet that fills the screen
  (roadmap stage D8, the two-part window). Your word closes the stage.
- **Checked by the agent:** opening, picking with the keys, a narrow and a wide window,
  and a chat of 1,020 MB (read in under 4 seconds). Not tried on a real window: the
  mouse, `Ctrl+E` and dragging the line, because agents do not use your mouse.

</details>

