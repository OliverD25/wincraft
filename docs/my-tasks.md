# Tasks on you: WinCraft

Updated: 2027-01-02. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 139
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Kind | Time |
|---|---|---|---|
| [137](#t137) | Fleet: the new list, the Inbox, the Projects tab and the Enter keys | test | 21 min |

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

<a id="t137"></a>
### 137. Fleet: the new list, the Inbox, the Projects tab and the Enter keys (about 21 minutes)

- **State:** Partly ready: Parts A to H. Part I waits for Fleet 0.33.1. Checked 2027-01-02: your Fleet is 0.33.0, the same file as the public one, and the update reported healthy.
- **You do:** look at the new list and try its keys in your own Fleet.
- **Next:** Part A, step 1
- **Kind:** test · **Added:** 2026-12-31 (PC)

Your Fleet has everything this test needs. WinCraft needs nothing.

**Steps**

**Part A. The list and the Enter keys** (Ready to test)

- [ ] 1. Press `Win+Alt+X`, then `Alt+1`.
   You see: **Favorites** in your own order, then your own groups, then
   **All chats** with the newest message on top. **Cold chats** and the
   group **New** are gone.
- [ ] 2. Pick a chat with the arrow keys and press `Enter`.
   You see: the keyboard is in the right part. `Esc` goes back to the list.
- [ ] 3. Press `Ctrl+Enter`.
   You see: the chat opens. Come back to Fleet with `Win+Alt+X`.
- [ ] 4. Pick a chat and press `Ctrl+Shift+Enter`.
   You see: the main window of the Claude app shows this chat.

**Part B. Sub-sessions under the title** (Ready to test)

- [ ] 1. In Fleet, click a chat with a small grey sign and a number after its
   name.
   You see: at the right, its sub-sessions as small buttons, between the title
   and **Stats**. Nothing about sub-sessions stands at the bottom any more.
- [ ] 2. Click the three small icons at the right of these buttons, one after
   the other.
   You see: two lines for each sub-session, then one line, then buttons. The
   list at the left does not change.
- [ ] 3. Click the same chat in the list, then press `→`.
   You see: the keyboard is on the first sub-session; its button is filled and
   has a line at its bottom. `Esc` goes back to the list.
- [ ] 4. In the list, press `Ctrl+Shift+L` three times.
   You see: only the sub-sessions at the left change their view, and after the
   third time they look as before.
- [ ] 5. In the list, click a sub-session under its chat and press `H`.
   You see: its line is gone, and **1 hidden by you** stands under the chat.
- [ ] 6. Click **1 hidden by you**.
   You see: the sub-session has its line again.

**Part C. Inbox and Projects** (Ready to test)

- [ ] 1. In Fleet, press `Alt+2`.
   You see: the tab **Inbox** with **Asks you**, **New replies** and
   **Handled and older replies**. A part with no chats does not show.
- [ ] 2. Press `Alt+4`.
   You see: the tab **Projects** with your Claude Projects, the newest message
   on top.
- [ ] 3. Pick a project with the arrow keys and press `Enter`.
   You see: the keyboard is on the button **Open the project in the Claude
   app**. Nothing opens yet.

**Part D. A task page and the full screen** (Ready to test)

- [ ] 1. Open this task in Fleet and look at this name:
   `clips/fleet-test-not-there.mp4`.
   You see: the name is grey, with "(file not found)" after it. That is right,
   because this file does not exist.
- [ ] 2. Right-click on the words of this step, not on the name `docs/ui-map.md`.
   You see: a menu with **Open** and **Open the containing folder**. Close it
   with `Esc`.
- [ ] 3. In Fleet, press `F11`, wait a second, and press `F11` again. Do it
   three times.
   You see: no windows from behind flash for a moment.

**Part E. The session list on the main monitor** (Ready to test)

- [ ] 1. Click a window on a monitor that is not the main one. Hold `Alt` and
   press the key above `Tab`. Keep `Alt` down.
   You see: the list of sessions in the middle of the main monitor. Press
   `Esc` to close it and open nothing.

**Part F. The number on Fleet's icons** (Ready to test)

- [ ] 1. Look at Fleet's button in the taskbar and at its icon beside the clock.
   You see: the same number on both. Orange: so many chats ask you. Blue: no
   chat asks, and so many have new replies.
- [ ] 2. Click Fleet's icon beside the clock until its window is hidden, then
   click it once more.
   You see: the window is back, and its taskbar button still has the number.

**Part G. The arrows that fold sub-sessions** (Ready to test)

- [ ] 1. In Fleet's list, click the small arrow before a chat that has
   sub-sessions.
   You see: its sub-sessions fold away at the left. At the right they stay.
- [ ] 2. With that chat picked, press `Space` two times.
   You see: the sub-sessions come back, then fold away again.
- [ ] 3. At the right, click the arrow before the sub-sessions.
   You see: the line **Sub-sessions** with their number stays, the rest is
   folded. The list at the left does not change.
- [ ] 4. Press `Ctrl+M`.
   You see: a narrow column with one mark for each chat and each sub-session.
   The chat you folded has one mark; rest the mouse on it and the panel says
   how many sub-sessions are folded.
- [ ] 5. Click the button under the icon at the top of the column.
   You see: the full list is back, and the chat is still folded.

**Part H. Your own order in a group** (Ready to test)

- [ ] 1. In Fleet, drag a chat to another place in the same group of yours.
   Keep the mouse button down.
   You see: a small card at the mouse, and a line between the two chats where
   it will land.
- [ ] 2. Let go.
   You see: the chat stands where the line was.
- [ ] 3. With that chat picked, press `Alt+↑`, then `Alt+↓`.
   You see: it moves one place up, then back.
- [ ] 4. Send a message in a chat that is not the first in its group. Look at
   Fleet again.
   You see: the chat did not move to the top of its group.

**Part I. The list while Claude restarts** (Wait: deploy Fleet 0.33.1)

- [ ] 1. The next time the Claude app restarts, look at Fleet's list.
   You see: the same chats in the same order until their windows are back. The
   many old daily runs do not show. After about 2 seconds a blue line may stand
   on top: **No chat windows are open. This is your last list.**

**Report:** tell this chat "137 done", or which part and step looked wrong.

**Done when:** Parts A to I work.

<details><summary>Why and history</summary>

- **Why:** on 2026-12-30 you asked for the new Enter keys and the menu on the
  whole step, and reported the flash after `F11`. The same evening you approved
  the drawing of the new list.
- **New on purpose:** "Not needed" is now **Hide from the list**, so chats you
  marked before count as hidden by you. The number on the tray icon counts new
  replies too. A group of yours stays in the list while it is empty.
- **Part E:** on 2026-12-31 you asked for this list only on the main monitor.
  The agent turned on **Switch between sessions on the main monitor** for you.
- **Parts B and F:** on 2026-12-31 you moved the sub-sessions under the title
  and chose the number on both icons. The agent turned on **Show in the taskbar
  and Alt+Tab** for you.
- **History:** one task for Fleet 0.26.0 to 0.28.0 and 0.30.0 to 0.33.1. Task
  138 was about the tabs of 0.29.0.
- **Part B, steps 5 and 6:** on 2027-01-02 you lost sub-sessions that Fleet
  hid by itself. Since 0.31.0 only you can hide one.
- **Part G:** the arrow was lost in 0.31.0 by the agent's mistake. On
  2027-01-02 you asked for it back, on both sides, and for every sub-session
  in mini mode.
- **Part H:** the same day you asked that a chat stays where you put it in its
  group. **All chats** still has the newest message on top, as you chose.
- **Part I:** the same day you saw all old chats for some seconds when Claude or
  Fleet started. You chose "Keep my last list".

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
