# Tasks on you: WinCraft

Updated: 2026-12-27. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 134
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Kind | Time |
|---|---|---|---|
| [133](#t133) | Update Fleet, then try the five new keys | test | about 5 min |
| [132](#t132) | After the update: try the large button **All tasks** and look at a moved chat | test | about 3 min |
| [131](#t131) | Try the tabs, the right-click menu and four small things (the update is done) | test | about 14 min |
| [128](#t128) | Connect Claude to Fleet itself, with one click | click | about 1 min |
| [127](#t127) | Report the false alarm on WinCraft to Microsoft (step 5) | click | about 3 min |
| [125](#t125) | Run **Update all** once more, then clear a picked option (step 6) | test | about 3 min |
| [130](#t130) | The palette opens on the main monitor | test | about 1 min |
| [126](#t126) | One task with the keyboard alone, one with the mouse alone | test | about 8 min |
| [121](#t121) | Your answers stay when you click into the chat (step 15) | test | about 2 min |

## Waiting

| # | Task | Waits for |
|---|---|---|
| [100](#t100) | Clear the red Chrome icons with Ctrl+M | the next red Chrome icon, after a Chrome restart |
| [106](#t106) | Free signing of the exe: apply again | until 2027-02-15 |

## Open

<a id="t133"></a>
### 133. Try the five new keys of Fleet (about 5 minutes)

- **State:** Ready to test. Checked 2026-12-27: Fleet 0.22.0 is public; this PC has Fleet 0.21.0. WinCraft 0.39.0 is the newest and needs nothing.
- **You do:** update Fleet, then try each new key once.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-27 (PC)

**Steps**

- [ ] 1. Press `Alt+Space`, type "update", pick **Update all**, press `Enter`.
  **You see:** one notice at the bottom right, "Updated: Fleet 0.22.0. WinCraft is up to date."
- [ ] 2. Press `Win+Alt+X`, then `Ctrl+→`, then `Ctrl+←`.
  **You see:** the keyboard goes to the right part of Fleet, then back to the list of chats.
- [ ] 3. Press `Ctrl+P`, type a few letters of a session's name, press `Enter`.
  **You see:** a box with matching sessions. `Enter` shows the picked session at the right.
- [ ] 4. Press `Ctrl+P`, then `Enter` with nothing typed.
  **You see:** the session you looked at before.
- [ ] 5. Press `F1`, then type "tab".
  **You see:** the list of all keys, first those for the place where you are. Typing leaves only the keys that match. Press `Esc` until the list is closed.
- [ ] 6. Press `F8`.
  **You see:** the next session that waits for you. When none waits, "No session waits for you" shows at the top right for a moment.
- [ ] 7. Press `F11`, then `F11` again.
  **You see:** Fleet covers the whole monitor, the taskbar too. Then it is back at its old size and place.

**Report:** "133 done", or which step looked wrong.

**Done when:** all 7 steps look right.

<details><summary>Background</summary>

- **Why:** you asked for a better key than `F6`, for a quick jump as in VS Code, and for a good use of the F keys.
- **Also new:** the gear menu of Fleet has the rows **Find a session (Ctrl+P)** and **All keys (F1)**.
- **Good to know:** `F6` still works. For a session on a server, `Enter` in the quick jump opens a terminal there.

</details>

<a id="t132"></a>
### 132. Update Fleet, then try the large button "All tasks" (about 3 minutes)

- **State:** Ready to test, after step 1 of task 133. Checked 2026-12-27: Fleet 0.22.0 is public and holds all of this; this PC has Fleet 0.21.0.
- **You do:** update Fleet, go back from a task with the new button, and look at one chat in the list.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-27 (PC)

**Steps**

- [ ] 1. Do step 1 of [task 133](#t133), the update. It brings this button too.
  **You see:** the notice names Fleet 0.22.0.
- [ ] 2. In Fleet open this task 132. Look at the top left of the task.
  **You see:** a large button with an orange border, **‹ All tasks**, with `Esc` in it. **Next task ›** at the right is as high, but plain.
- [ ] 3. Open a longer task, for example task 131, and scroll down with the mouse wheel.
  **You see:** both buttons stay at the top, with a thin line under them.
- [ ] 4. Click **‹ All tasks**.
  **You see:** the list of your tasks.
- [ ] 5. In the list at the left look for the chat that you moved to the top level in the Claude app.
  **You see:** it stands on its own, and no longer under the other chat.

**Report:** "132 done", or which step looked wrong.

**Done when:** all 5 steps look right.

<details><summary>Background</summary>

- **Why:** you wrote on 2026-12-26 that the link back to all tasks was too small. The moved chat was a fault that you found.
- **Came with Fleet 0.21.1.** The new keys of Fleet 0.22.0 are in task 133.

</details>

<a id="t131"></a>
### 131. Try the tabs for chats, update both apps, then try five small things (about 15 minutes)

- **State:** Ready to test. Checked 2026-12-27: this PC has WinCraft 0.39.0 and Fleet 0.21.0, so step 4 is done.
- **You do:** open three tabs in Fleet, update both apps in one go, then try five more new things.
- **Next:** Part A, step 1
- **Kind:** test · **Added:** 2026-12-26 (PC)

**Steps**

**Part A. Tabs for chats, with the keyboard alone**

- [ ] 1. Press `Win+Alt+X`. Move to a chat with the arrow keys and press `T`. Do this for three chats.
  **You see:** three tabs over the right part of Fleet, one for each chat.
- [ ] 2. Hold `Ctrl` and press `Tab` a few times. Then let go of `Ctrl`.
  **You see:** the list "Open tabs, last used first". Letting go opens the marked chat.
- [ ] 3. Press `Ctrl+W`, then `Ctrl+Shift+T`.
  **You see:** the tab closes, then it comes back.

**Part B. The update**

- [x] 4. The update ran on 2026-12-26 21:14: one notice, "Updated: WinCraft 0.39.0, Fleet 0.21.0" (the log).
- [ ] 5. Do step 1 of [task 133](#t133), the update to Fleet 0.22.0. Then look at Fleet.
  **You see:** your three tabs are back, and the list of chats is there at once.

**Part C. Win+Alt+Z goes to the question**

- [ ] 6. Copy this line, send it in any chat of the Claude app, then click into another program at once: `Test: ask me 2 short questions in one AskUserQuestion call: color and size.`
  **You see:** after some seconds Fleet's card, with the line "Win+Alt+Z: answer with the keyboard".
- [ ] 7. Press `Win+Alt+Z`. Pick an answer with a number key and press `Enter`. Do the same for the second question.
  **You see:** Claude gets both answers, and you did not touch the mouse.
- [ ] 8. When no card shows, press `Win+Alt+Z` again.
  **You see:** Fleet opens on **Waits for you**. If no chat waits, a message says "no chat needs you now".

**Part D. The order of the tasks**

- [ ] 9. In Fleet click a WinCraft chat and press `Ctrl+2`. If one task is open, press `Esc` to see all tasks. Press `S` three times.
  **You see:** the button at the right goes to **Oldest first**, then **Newest first**, then **As in the file**, and the tasks change their order.

**Part E. The blue line of a window that stays on top**

- [ ] 10. In Fleet press `Ctrl+T`. Press it again to switch it off.
  **You see:** a blue line round Fleet's window, then no blue line.
- [ ] 11. Click into any other window, for example Notepad. Press `Alt+Space`, type "always on top", pick **Window: Toggle Always on Top**, press `Enter`. Do the same again to switch it off.
  **You see:** a blue line round that window. You can tell at a glance which window stays on top.

**Part F. A right-click on a file**

- [ ] 12. Right-click the name `target/practice-film.mp4` in this step and click **Open the containing folder**.
  **You see:** File Explorer opens the folder, and the film is selected in it.
- [ ] 13. Right-click `target/practice-film.mp4` in this step and pick KMPlayer under **Open with**.
  **You see:** KMPlayer plays a short test picture with a tone, 8 seconds.
- [ ] 14. Right-click `target/practice-film.mp4` in this step and click **Add an app to this list…**. Pick the program file of your film editor.
  **You see:** the film opens in your editor.
- [ ] 15. Right-click `target/practice-film.mp4` in this step once more. Then press `Esc`.
  **You see:** your editor is the first app under **Open with**. A normal click on a film still opens your player.
- [ ] 16. Right-click `target/practice-film.mp4` in this step and click **Choose another app…**. Pick any app and open the film once.
  **You see:** Windows' own window with a list of apps, then the film in the app you picked. Your default player did not change.

**Report:** "131 done", or the step that looked wrong and what you saw.

**Done when:** all 16 steps look right.

<details><summary>Background</summary>

- **Why:** two points of roadmap stage D14 'Tabs for chats' need your own try: three or more tabs with the keyboard alone, and seeing at a glance which window is on top.
- **After the test:** leave Fleet running for about a day. An agent records its memory. Hiding its window is fine.
- **Changed 2026-12-26:** you chose to update once, when WinCraft 0.39.0 and Fleet 0.21.0 are both ready. Part F came with them.
- **After the test:** an agent deletes the practice film.

</details>

<a id="t128"></a>
### 128. Connect Claude to Fleet itself, with one click (about 1 minute)

- **State:** Ready. Checked 2026-12-26: Claude's six lines still start WinCraft's file.
- **You do:** one click in Fleet's settings.
- **Next:** step 1
- **Kind:** click · **Added:** 2026-12-25 (PC)

**Steps**

- [ ] 1. Right-click Fleet's icon in the tray (next to the clock), click **Settings…**.
  **You see:** a window with the title "Fleet settings".
- [ ] 2. Click **Chats** in the side menu. Find the row **Connection through WinCraft**.
  **You see:** its button is **Move to Fleet**.
- [ ] 3. Click **Move to Fleet**.
  **You see:** a message that starts with "Claude Code starts Fleet itself now." The row goes away.
- [ ] 4. Write "128 done" in the chat.

**Done when:** the agent sees fleet.exe in all six lines, and the next question shows its card.

<details><summary>Background</summary>

- **Why:** you connected Claude in WinCraft before Fleet was an app of its own.
  When Defender removed WinCraft on 2026-12-25, Fleet's answer cards stopped too.
  One connection still serves both apps after this.
- **Changed 2026-12-26:** Fleet 0.19.0 does it with one click; before, it was Disconnect and then Connect.
- **Agent can check:** the hook lines in the user's Claude settings.json.

</details>

<a id="t127"></a>
### 127. Report the false alarm on WinCraft to Microsoft (about 3 minutes)

- **State:** Partly ready: step 5. Checked 2026-12-25: WinCraft is restored and runs.
- **You do:** one report to Microsoft.
- **Next:** step 5
- **Kind:** click · **Added:** 2026-12-25 (PC)

**Steps**

- [x] 1-4. WinCraft restored (2026-12-25 14:13; the file matches the release, WinCraft runs, the sign-in task ran without an error).
- [ ] 5. Open https://www.microsoft.com/wdsi/filesubmission, choose
  **Home customer** and sign in. Pick the file
  `%LOCALAPPDATA%\Programs\WinCraft\wincraft.exe`, choose **Incorrectly
  detected as malware/malicious**, paste the text below, send it.
  **You see:** a page with a submission number.

```text
False positive: Trojan:Win32/Bearfoos.A!ml on wincraft.exe 0.36.0.
WinCraft is a free, open source (MIT) Windows tray app: https://github.com/OliverD25/wincraft
The file is the public release v0.36.0, built by GitHub Actions from the public source.
SHA-256: 9bae566b6281a6d49f7abf80c785f88a85917dad90e013d63f0a2c03c1ba3d70
Detected 2026-12-25 with security intelligence 1.467.162.0, engine 1.1.26110.10.
The app uses a keyboard hook for its hotkeys, updates itself and starts at sign-in. It records no typing and sends no user data.
```

**Done when:** WinCraft runs again, its sign-in task works, and the report is sent.

<details><summary>Background</summary>

- **Why:** Defender's machine-learning check took WinCraft 0.36.0 for malware
  at 09:56, 45 minutes after new Defender signatures arrived (1.467.162.0).
  Only you may restore it: it is a security setting.
- **Agent can check:** the file's SHA-256, the Start menu shortcut, and the
  sign-in task with its last run time.

</details>

<a id="t121"></a>
### 121. Try Fleet 0.14.2: more chats, sub-sessions, the roadmap (about 12 minutes)

- **State:** Ready to test on Fleet 0.18.2 or 0.19.0. Checked 2026-12-24: only step 15 is left.
- **You do:** update Fleet, then try the new top bar, one line for each chat, the Notion link, the cursor after the speech bubble, the page **Sessions**, the page **Roadmap** and the answers you give on the card.
- **Next:** Part E, step 15
- **Kind:** test · **Added:** 2026-12-24 (PC)

**Steps**

**Part A. Update, and the new list**

- [x] 1. In Fleet click **Update to 0.14.2** at the top, left of the gear. If it is not there yet,
   press `Alt+Space`, type "update fleet", pick **Update Fleet**, press `Enter`. You see: Fleet opens again.
- [x] 2. Look at the top of the window. You see: the tabs stand in the top bar. Drag the window by an empty part
   of this bar, then double-click there. You see: the window moves, then fills the screen. Double-click again.
- [x] 3. Click the gear, put the mouse on **View** and click **One line for each chat**. You see: each chat takes
   one line, and more chats fit. To go back to two lines, click it again.
- [x] 4. Click a WinCraft chat and press `Ctrl+1`. Look at the far right column, at its last heading, **About**.
   The last line there is **Notion**, with **Open the desk** in orange. Click it. You see: the project's Notion desk in your browser.

**Part B. The cursor after the speech bubble**

- [x] 5. Press `Ctrl+2`, open this task and click the small speech bubble at the right of this step. Do not
   click in the chat. Press `Ctrl+V`. You see: the line with "task 121" in the chat's text box. Delete it there.

**Part C. Sub-sessions that are not in Fleet**

- [x] 6. Look for a thin line such as **3 more, not in Fleet** under a main chat, and click it.
   You see: the sessions that this chat started and your list did not show.
- [x] 7. Click the main chat and press `Ctrl+3`. You see: the page **Sessions**, with the parts **Not in Fleet** and **In Fleet**.
- [x] 8. At a session you want to keep, click **Add to Fleet**. You see: it stands in the list. No other session joined the list.
- [x] 9. At a session you do not need, click **Not needed**. You see: it leaves the part **Not in Fleet**. The
   session itself is not closed or deleted. To undo, open the line **1 marked "Not needed"** and click **Take back**.

**Part D. The page Roadmap**

- [x] 10. Click a WinCraft chat and press `Ctrl+4`. You see: the stages of WinCraft as a map, with the tasks under it.
- [x] 11. Click another stage. You see: the points of this stage.
- [x] 12. Click an F1OS chat, press `Ctrl+4` and click **Open the board**. You see: the F1OS roadmap board in your browser.

**Part E. Your answers stay when you go from the card to the chat**

Both apps are updated (2026-12-24, 13:05), so this part can start.

- [x] 13. In any chat of the Claude app send this line: `Test: ask me 4 short questions in one AskUserQuestion call: color, size, shape, taste. Then list my 4 answers.`
   Then click into another program at once and leave the mouse there. You see: after some seconds, Fleet's card with **1 of 4**.
- [x] 14. Answer two questions on the card, then click **Answer in the app**. You see: the chat asks only the two
   open questions. Answer them. You see: Claude lists all 4 answers, the two from the card too.
- [ ] 15. Send the same line again and go to another program. Answer two questions on the card, then click into the
   chat yourself. You see: the chat asks only the two open questions, and they start with "Question 3 of 4:" and "Question 4 of 4:".

**Report:** "121 done", or the step that looked wrong and what you saw.

**Done when:** all 15 steps look right, or the wrong ones are reported here.

<details><summary>Background</summary>

- **Why:** the last open points of roadmap stage D13 'More in one view' need these tests: the Notion link and a sub-session added with one click.
- **Why part E:** on 2026-12-24 you answered two questions on the card, went to the chat, and it asked all of them again. 0.14.1 fixes this. The fix was tested with Claude Code, but nobody has seen it in the Claude app yet.
- **Found 2026-12-24:** you reported step 14 as wrong: the chat asked all 4 questions again. The question hook in the Claude settings runs `wincraft.exe` 0.35.1, which does not have the fix; only Fleet 0.14.2 has it. So step 15 needs a new try too, and its tick was taken away. WinCraft 0.35.2 and Fleet 0.15.0 have the fix; step 13 starts the test again.
- **Proven 2026-12-24, about 13:16:** your two answers from the card reached Claude, and the Claude app asked only the other two. Its counter said "1 of 2", which confused. You chose that each open question starts with its real number.

</details>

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

<a id="t125"></a>
### 125. Try Update all, then clear a picked option (about 4 minutes)

- **State:** Ready to test, after step 1 of task 133. Checked 2026-12-27: this PC has WinCraft 0.39.0 and Fleet 0.21.0.
- **You do:** run **Update all** once more, then clear a picked option in Fleet.
- **Next:** step 6
- **Kind:** test · **Added:** 2026-12-24 (PC)

**Steps**

- [x] 1. WinCraft is updated to 0.36.0 (2026-12-24 23:12; the log).
- [x] 2-4. **Update all** ran on 2026-12-25 14:30: Fleet is 0.18.2, and one notice said "Updated: Fleet 0.18.2. WinCraft is up to date." (both logs).
- [x] 5. The update ran on 2026-12-26 18:25: one step brought WinCraft 0.37.0 and Fleet 0.20.0 (both logs).
- [ ] 6. Press `Alt+Space`, type "update", pick **Update all**, press `Enter`. You see: a notice, "WinCraft and Fleet are up to date", with both version numbers. If a newer version is out, it installs that first; then do this step once more.
- [ ] 7. Press `Win+Alt+X`, open the tab **Tasks** at the right and this task 125. Click "Option A" below the steps. You see: its circle is filled.
- [ ] 8. Click "Option A" again. You see: the circle is empty again. Leave both options empty.

**Options**

- **Option A.** Only for practice in steps 7 and 8.
- **Option B.** Only for practice.

**Report:** tell this chat "125 done", or which step looked wrong.

**Done when:** all 8 steps look right.

<details><summary>Background</summary>

- **Not in this test:** both apps updated in one step. You see that with the next version of both apps. A script already tried it with test copies.
- **Changed 2026-12-26:** step 5 was split in two, because WinCraft 0.37.0 came out.
- **Why:** you want to update both apps at once (2026-12-24). You chose the palette command, one row **Update ready** for both, one notice for both, and to keep the two single commands.

</details>

<a id="t130"></a>
### 130. See the palette open on the main monitor (about 1 minute)

- **State:** Ready to test. Checked 2026-12-26: this PC has WinCraft 0.37.0, and an agent turned the switch on at 18:26.
- **You do:** check one switch, then open the palette with the mouse on the other monitor.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-26 (PC)

**Steps**

- [ ] 1. Right-click WinCraft's icon in the tray (next to the clock), click **Settings…**, then **General**. Look at the row **Open on the main monitor**, under **Palette hotkey**.
  **You see:** the switch is on. If it is off, click it.
- [ ] 2. Move the mouse to the left monitor and press `Alt+Space`.
  **You see:** the palette opens on the big monitor in the middle, not on the left one. Press `Esc`.

**Report:** "130 done", or where the palette opened.

**Done when:** the palette opens on the main monitor while the mouse is on the other one.

<details><summary>Background</summary>

- **Why:** you wanted WinCraft's windows on the main monitor. Until 0.37.0 they opened where the mouse was.
- **Not changed:** a strip that you open from a taskbar button still opens at that button. Fleet has no such switch.
- **An agent may turn the switch on** right after your update.

</details>

<a id="t126"></a>
### 126. Do one task with the keyboard alone, and one with the mouse alone (about 8 minutes)

- **State:** Ready to test on Fleet 0.18.2 or 0.19.0, best after task 125. Checked 2026-12-24: all keys and buttons below are in it.
- **You do:** go through two short practice parts in Fleet: Part A without the mouse, Part B without the keyboard.
- **Next:** Part A, step 5
- **Kind:** test · **Added:** 2026-12-24 (PC)

**Steps**

**Part A. Only the keyboard**

- [x] 1. Press `Win+Alt+X`, move to a WinCraft chat with the arrow keys, press `Ctrl+2`. You see: your WinCraft tasks at the right.
- [x] 2. Move to this task with the arrow keys and press `Enter`. You see: this task, with a frame around the first step.
- [x] 3. Press `Space` until steps 1, 2 and 3 have a tick. You see: after each press the frame goes to the next open step.
- [x] 4. Move back to step 3 with `Arrow up` and press `Space`. You see: the tick is gone. Press `Space` again. You see: it is back.
- [ ] 5. Copy this text with a key: `practice text`. Press the letter `C` on the keyboard once, without `Ctrl`. You see: the button **Copy** beside "practice text" says **Copied** for a moment. Nothing else happens.
- [ ] 6. Press `W`, type "only a test", press `Esc`. You see: the field closes, and the step is not marked as wrong.

**Part B. Only the mouse**

- [ ] 7. Click the box of this step. You see: the step gets a tick.
- [ ] 8. Click **All tasks** at the top, then click this task again. You see: it opens at the step you were at.
- [ ] 9. Click **Done** in the frame. You see: this step gets a tick, and the frame goes to step 10.
- [ ] 10. Click **Done**. You see: the card **You went through every step.** Click **Copy the report and open the chat** on it. You see: the chat opens. Now you may use the keyboard: press `Ctrl+V` and `Enter`.

**Report:** the text that Fleet copied, "126 done", or which step looked wrong.

**Done when:** all 10 steps look right.

<details><summary>Background</summary>

- **Why:** this is the last open point of roadmap stage D10 'Work through your tasks in Fleet', and it belongs to goal plan G1 'Fleet is fast and stays fast'.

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
