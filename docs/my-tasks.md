# Tasks on you: WinCraft

Updated: 2026-12-24. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 123
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Kind | Time |
|---|---|---|---|
| [122](#t122) | Update both apps, then try `Ctrl+L`, the Notion link and File Explorer | test | about 6 min |
| [121](#t121) | Your answers stay when you go from the card to the chat (steps 13 to 15) | test | about 3 min |

## Waiting

| # | Task | Waits for |
|---|---|---|
| [100](#t100) | Clear the red Chrome icons with Ctrl+M | the next red Chrome icon, after a Chrome restart |
| [106](#t106) | Free signing of the exe: apply again | until 2027-02-15 |

## Open

<a id="t121"></a>
### 121. Try Fleet 0.14.2: more chats, sub-sessions, the roadmap (about 12 minutes)

- **State:** Ready to test, after steps 1 and 2 of task 122. Checked 2026-12-24: only steps 13 to 15 are left.
- **You do:** update Fleet, then try the new top bar, one line for each chat, the Notion link, the cursor after the speech bubble, the page **Sessions**, the page **Roadmap** and the answers you give on the card.
- **Next:** Part E, step 13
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

First update both apps: steps 1 and 2 of task 122. With the old WinCraft the answers still get lost.

- [ ] 13. In any chat of the Claude app send this line: `Test: ask me 4 short questions in one AskUserQuestion call: color, size, shape, taste. Then list my 4 answers.`
   Then click into another program at once and leave the mouse there. You see: after some seconds, Fleet's card with **1 of 4**.
- [ ] 14. Answer two questions on the card, then click **Answer in the app**. You see: the chat asks only the two
   open questions. Answer them. You see: Claude lists all 4 answers, the two from the card too.
- [ ] 15. Send the same line again and go to another program. Answer two questions on the card, then click into the
   chat yourself. You see: the same as in step 14.

**Report:** "121 done", or the step that looked wrong and what you saw.

**Done when:** all 15 steps look right, or the wrong ones are reported here.

<details><summary>Background</summary>

- **Why:** the last open points of roadmap stage D13 'More in one view' need these tests: the Notion link and a sub-session added with one click.
- **Why part E:** on 2026-12-24 you answered two questions on the card, went to the chat, and it asked all of them again. 0.14.1 fixes this. The fix was tested with Claude Code, but nobody has seen it in the Claude app yet.
- **Found 2026-12-24:** you reported step 14 as wrong: the chat asked all 4 questions again. The question hook in the Claude settings runs `wincraft.exe` 0.35.1, which does not have the fix; only Fleet 0.14.2 has it. So step 15 needs a new try too, and its tick was taken away. WinCraft 0.35.2 and Fleet 0.15.0 have the fix; step 13 starts the test again.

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

<a id="t122"></a>
### 122. Update both apps, then try Ctrl+L, the Notion link and File Explorer (about 6 minutes)

- **State:** Ready to test. Checked 2026-12-24: WinCraft 0.35.2 and Fleet 0.15.0 are public. Both need the update.
- **You do:** update WinCraft and Fleet, then try the new key, the Notion link, the branch name and a click on File Explorer in the taskbar.
- **Next:** step 1
- **Kind:** test · **Added:** 2026-12-24 (PC)

**Steps**

- [ ] 1. Press `Alt+Space`, type "update wincraft", pick **Update WinCraft**, press `Enter`. You see: WinCraft starts again as 0.35.2.
- [ ] 2. Press `Alt+Space`, type "update fleet", pick **Update Fleet**, press `Enter`. You see: Fleet starts again as 0.15.0.
- [ ] 3. Press `Win+Alt+X` to open Fleet, then press `Ctrl+L`. You see: each chat takes one line. If it was one line before, it now takes two.
- [ ] 4. Press `Ctrl+L` again. You see: the list is as it was before.
- [ ] 5. Click the gear, put the mouse on **View**. You see: "Ctrl+L" in grey at the right of **One line for each chat**.
- [ ] 6. Click a WinCraft chat and press `Ctrl+1`. You see: **Notion: Open the desk** at the top, in the line with the branch name. Click it. You see: the project's Notion desk in your browser.
- [ ] 7. Click the chat "WinCraft-Fleet (fork) - Tasks&Design". You see: its branch is `work/design/fleet-constitution`.
- [ ] 8. Open two File Explorer windows. Click the File Explorer icon in the taskbar about five times, with a short pause after each click. You see: WindowDeck shows the Explorer windows every time. Close it with `Esc`.

**Report:** tell this chat "122 done", or which step looked wrong.

**Done when:** all 8 steps look right.

<details><summary>Background</summary>

- **Why:** you asked for a hotkey for this switch. You chose `Ctrl+L`, only while you are in Fleet, shown in the **View** menu, and no keys for the other rows (2026-12-24).
- **Steps 6 and 7:** you did not find the Notion link at the bottom of the page **Stats** and chose to move it to the top. Your screenshot also showed an old branch name (2026-12-24).
- **Step 8:** you reported that a left click on File Explorer in the taskbar sometimes opened nothing.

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
