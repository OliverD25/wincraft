# Tasks on you: WinCraft

Updated: 2026-12-22
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 114
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 100. Clear the red Chrome icons with Ctrl+M

- **State:** Wait: the next time a Chrome icon is red (after a Chrome
  restart). Nothing was red on 2026-12-22. 0.24.4 is installed.
- **Kind:** test · **Added:** 2026-12-21 (PC)
- **Why:** on 2026-12-21 the Chrome and Gemini taskbar icons stayed red
  after a Chrome restart, while WindowDeck showed no orange card. You
  chose that `Ctrl+M` clears the red, and that WinCraft never does it by
  itself. It was not yet tried on real Chrome windows.

**Steps**

**Part A. Clear the icons that were red** (looks done)

Checked 2026-12-22 in the log: on 2026-12-21 at 23:25, right after the
update, `Ctrl+M` told 3 Gemini windows and 10 Chrome windows to stop.
Chrome was not restarted after that, and no icon is red now.

**Part B. After a new Chrome restart** (Wait: the next red icon)

Do this when Chrome restarts anyway, for example for its own update. To
test sooner, start with step 1. If the icons are red already, start with
step 4.

1. Save what you are typing in Chrome. Then type `chrome://restart` in
   the address bar and press `Enter`.
2. Wait about 30 seconds after the windows stop opening.
3. Expect: the icons may be red, and WindowDeck on Chrome shows no
   orange cards. If no icon is red, stop here and tell this chat.
4. In WindowDeck on Chrome, press `Ctrl+M`.
5. Expect: the Chrome and Gemini icons both lose the red after about
   2 seconds.

**Part C. WinCraft remembers after its own restart** (Wait: the next red icon)

1. Do steps 1-2 of Part B again, so the icons are red.
2. Press `Alt+Space`, type "quit", pick **Quit WinCraft**, press `Enter`.
3. Open the Start menu, type "WinCraft", press `Enter`.
4. Press `Alt+Space`, type "seen", pick **Mark all windows as seen**,
   press `Enter`.
5. Expect: the icons lose the red after about 2 seconds.

**Report:** tell this chat "100 done", or which part and step looked
wrong.

**Done when:** Parts B and C work.

### 101. A Fleet card closed with × stays closed

- **State:** Ready to test, on 0.27.0 (public, checked 2026-12-22).
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** you could not hide a card of Fleet (called ClaudeDeck before 0.25.0): after a click on × it came
  back a few seconds later. 0.24.5 fixes that. You chose no extra **Hide**
  button. The fix passed its tests, but nobody tried it on a real chat yet.

**Steps**

Update first: press `Alt+Space`, type "update", pick **Update WinCraft**,
press `Enter`. Then use any Claude chat on this PC for the test. After you
send each message, click another program at once, so the chat is not in
front.

**Part A. The big card, with the answers on it** (Ready to test)

1. Send the chat: "Wait 10 seconds, then ask me one test question with
   buttons."
2. Expect: a card at the bottom right with the question and its answers.
3. Click the × at the top right of the card.
4. Wait 30 seconds and do not open the chat.
5. Expect: no card comes back. In Fleet the chat still has its amber
   mark, and the question waits in the chat.

**Part B. A new question still shows a card** (Ready to test)

1. Open the chat, answer the question, and send the message of Part A
   again. Click another program.
2. Expect: a new card shows. Close it or answer it.

**Part C. The small card, with only the Open button** (Ready to test)

It comes when a chat ends its message with a question in plain text, or
when a server chat asks something. You can wait for the next one.

1. When a small card shows, click its ×.
2. Wait 1 minute and do not open the chat.
3. Expect: no card comes back, and the chat still has its amber mark.

**Report:** tell this chat "101 done", or which part and step looked
wrong.

**Done when:** all three parts work.

### 103. Check that Fleet (ClaudeDeck's new name) kept everything

- **State:** Ready to test, on 0.27.0 (public, checked 2026-12-22).
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** ClaudeDeck is called Fleet from 0.25.0 on. Only the shown name
  changed. This test shows that nothing of yours was lost. It is the last
  open point of the rename (roadmap stage D1).

**Steps**

**Part A. Your things are still there** (Ready to test)

1. Update: press `Alt+Space`, type "update", pick **Update WinCraft**, press
   `Enter`.
2. Press `Win+Alt+X`. Expect: the window opens, now named Fleet.
3. Look at the list. Expect: the same groups, favorites, chat icons and
   order as before.

**Part B. The old name still finds it** (Ready to test)

1. Press `Alt+Space` and type "claudedeck". Expect: **Open Fleet** is in the
   list.

**Part C. The taskbar pin** (Ready to test; skip it when Fleet is not pinned)

1. Rest the mouse on the pinned icon. The pin itself may still show the old
   name. If so, right-click it, pick **Unpin from taskbar**, open Fleet and
   pin it again. Known fault: a click on the pin does nothing while the list
   has no window. It is on my list; `Win+Alt+X` works.

**Part D. The web page** (Ready to test)

1. Open https://intellekt.dev/uk/claudedeck/ . Expect: the address changes to
   https://fleet.intellekt.dev/uk/ and the page speaks of Fleet.

**Report:** "103 done", or which part looked wrong.

**Done when:** Parts A, B and D work.

### 104. Keep or change Fleet's logo and agent mark

- **State:** Ready, no hurry. The work goes on with my picks.
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Why:** You let the agent choose Fleet's logo and the small mark that
  shows which agent a chat belongs to, and said you may change them later.
  A change is cheap until the first Fleet release.

**Steps**

1. Open the logo picture: [logo-options.png](../design/fleet/logo-options.png).
   My pick is **2 Rows**: it is still clear at tray size (16 px), and the lit
   row says "this one needs you". **1 Formation** turns into three specks at
   that size. **3 Sails** is clear too, but it says "boats", not "agents".
2. Open the mark picture:
   [agent-mark-options.png](../design/fleet/agent-mark-options.png).
   My pick is **1 The word**: the agent's plain name in grey. It shows only
   when the list has chats of more than one agent.

**Report:** "104 keep", or for example "104 logo 3, mark 2".

**Done when:** you said keep or named another option.

### 105. Keep the name Fleet, or choose another

- **State:** Ready. Best before you post about Fleet anywhere.
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Why:** You chose the name Fleet. I looked it up on 2026-12-22: other tools
  for coding agents have the same or a near name (Fleet by fleetdm.com, Fleet
  Command, Fleetify, FleetCode). People may mix them up, and a search for
  "Fleet" will show the others first. Trademark registers were not searched.

**Steps**

1. Read the short table: [facts-name-and-signing.md](fleet/facts-name-and-signing.md).
2. Choose one:
   - **Keep Fleet, always written "Fleet by intellekt" at the first mention**
     (my recommendation while it is a free pre-release). Nothing changes.
   - **Another name.** Cheap now: the name is one value in the code, one page
     and one repository. After a public launch it costs much more.

**Report:** "105 keep", or "105 rename: <name>", or "105 give me new ideas".

**Done when:** you said one of the three.

### 106. Apply for free signing of the exe, or stay unsigned

- **State:** Ready, no hurry. The first Fleet pre-release is out (2026-12-22).
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Why:** Windows warns when somebody starts an exe without a signature (a
  proof of who made the file). Defender has also removed `wincraft.exe` three
  times by mistake. SignPath Foundation signs open source projects for free.
  It needs an account and an agreement in your name, so I cannot apply.

**Steps**

1. Read the part "Signing the exe for free":
   [facts-name-and-signing.md](fleet/facts-name-and-signing.md).
   Windows would show "SignPath Foundation" as the publisher, not you.
2. Choose one:
   - **Apply** (my recommendation): say it, and I
     write the policy text and every answer of the form for you to send.
   - **Stay unsigned:** people see the SmartScreen warning and click
     **More info**, then **Run anyway**.

**Report:** "106 apply" or "106 stay unsigned".

**Done when:** you said one of the two.

### 107. Try real terminal sessions and a real Codex approval

- **State:** Ready to test, on 0.27.0 (public, checked 2026-12-22).
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** Fleet now shows Claude Code and Codex sessions that run in a
  terminal. Tests with made-up events pass. A real session and a real approval
  need you: the `claude` command in the terminal is signed out, and Codex asks
  a person once to trust a new hook. These are the three open points of the
  roadmap stage "Terminal sessions and Codex" (D3).
- **Time:** about 15 minutes. Part B uses a little of your Codex plan.

**Steps**

**Before you start**

1. Press `Alt+Space`, type `update`, pick **Update WinCraft** and press
   `Enter`. You see: WinCraft restarts with the new version.
2. Press `Win+Alt+X`. You see: the Fleet window.

**Part A. Claude Code in a terminal** (Ready to test)

1. Press the Windows key, type `Terminal` and press `Enter`. You see: a
   Windows Terminal window.
2. Type `claude auth login` and press `Enter`. You see: a sign-in page in
   your browser.
3. Finish the sign-in in the browser. You see: the terminal says that you
   are signed in.
4. Type `mkdir $env:TEMP\fleet-test; cd $env:TEMP\fleet-test` and press
   `Enter`. You see: the prompt ends with `fleet-test`.
5. Type `claude` and press `Enter`. If it asks whether you trust the folder,
   say yes. You see: Claude Code waits for your text.
6. Type `Say hello in one line` and press `Enter`. You see: a new row in
   Fleet with a small terminal icon. It turns while Claude works, then it
   shows that it is done.
7. Click the Fleet window, pick that row with `↓` and press `Enter`. You
   see: the terminal comes to the front.
8. In the terminal type `/exit` and press `Enter`. You see: the row leaves
   Fleet within a few seconds.

**Part B. Codex** (Ready to test)

Connect:

1. Click the Fleet window and press `Ctrl+,`. You see: the quick settings
   menu.
2. Click **All settings…** at its end. You see: the settings window on
   Fleet's page.
3. Scroll to the heading **Codex**. You see: the row **Codex hook**, and
   under it "Not connected".
4. Click **Connect to Codex**. You see: a balloon "WinCraft connected to
   Codex. Now type /hooks in Codex and trust the hook. Codex asks this
   once.", and the button now says **Disconnect from Codex**.

Trust the hook:

5. In the terminal of Part A (still in the folder `fleet-test`) type `codex`
   and press `Enter`. You see: Codex starts. It may ask whether you trust the
   folder: say yes. It may also show the new hooks by itself.
6. Type `/hooks` and press `Enter`. You see: a list with the WinCraft
   entries.
7. Trust each entry whose command ends with `--codex-hook | Write-Output`.
   You see: they no longer say that they need a review.
8. Press `Esc` until you are back at Codex's text box.

Try it:

9. Type `Say hello in one line` and press `Enter`. You see: a new row in
   Fleet, with **Codex** in grey after its name. The other rows now show
   **Claude Code** in grey.
10. Click another window (not the terminal), then click back once and type
    in Codex: `Create the file C:\Users\Public\fleet-test.txt with the word
    hi in it. Ask me for approval.` Press `Enter` and at once click the Fleet
    window. You see: the answer card with the command, **Allow once** and
    **Deny**.
11. Press **Deny** on the card. You see: the card closes, and Codex says
    that it was not allowed.
12. Repeat step 10, and press **Allow once** this time. You see: Codex goes on and
    writes the file.
13. In Fleet pick the Codex row and press `Enter`. You see: its terminal
    comes to the front.

The name and the filter:

14. In Fleet press `Ctrl+F` and type `codex`. You see: only Codex chats.
15. Press `Esc`. You see: all chats.
16. Press `Ctrl+,`. You see: the quick settings menu, with the heading
    **Chats of** and under it **All agents**, **Claude Code** and **Codex**.
17. Pick **Codex** with `↓` and `Enter`, then press `Esc`. You see: only
    Codex chats, and a line on top "Only Codex chats" with **Show all**.
18. Click that line. You see: all chats.

Clean up:

19. In Codex type `/quit` and press `Enter`. You see: the row loses its
    terminal icon.
20. Delete the file `C:\Users\Public\fleet-test.txt` in File Explorer.

**Report:** "107 done", or the number of the step that looked wrong and what
you saw.

**Done when:** steps A6, A7, B9, B11, B12 and B13 work.

### 109. Try the Fleet app next to WinCraft

- **State:** Partly done: parts 1-5 passed on 2026-12-22 (WinCraft 0.27.0,
  Fleet 0.1.1). Parts 6 and 7 are ready to test on WinCraft 0.28.0 (public,
  checked 2026-12-22). Part 8 is only to remove Fleet.
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** on a PC with both apps, Fleet runs the chat list and WinCraft's
  plugin steps back. Scripts tested it with made-up questions; this tests it
  with your real chats. It is part of the roadmap stage "Separate Windows app"
  (D4).

**Steps**

✅ **1. Update WinCraft** (it must know Fleet)

1. Press `Alt+Space`, type "update", pick **Update WinCraft**, press `Enter`.
   Expect: a notice above the taskbar says "WinCraft · Updated to" and the version.
2. Press `Alt+Space`, type "open settings", press `Enter`.
3. Click **Plugins** at the left.
4. Click the tile **Fleet**.
5. Scroll to **Claude Code**. Expect: the row **Claude Code hook** says
   "Connected to Claude Code". Leave this window open.

✅ **2. Install Fleet**

1. Open https://github.com/OliverD25/fleet/releases in the browser.
2. Click `fleet.exe` under the newest release. Expect: it is in your Downloads
   folder.
3. Open Windows Terminal from the Start menu.
4. Paste this line and press `Enter`:

   ```powershell
   & "$env:USERPROFILE\Downloads\fleet.exe" --install
   ```

   If Windows shows a blue warning, click **More info**, then **Run anyway**.
   Expect: a line starts with "done: Fleet is installed in". Fleet's tray icon
   is next to the clock.
5. Look at the tray for three seconds. Expect: WinCraft's own icon stays. The
   second Fleet icon, which belonged to WinCraft, is gone. A WinCraft balloon
   says "Fleet runs the chat list now. Quit Fleet to use it here."

✅ **3. Copy your list**

1. Press `Win+Alt+X`. Expect: Fleet's window opens and asks "Take your list
   over from WinCraft?". No balloon says that a hotkey is taken.
2. Click **Copy from WinCraft**. Expect: a balloon says "Copied from WinCraft:"
   with the number of groups, favorites, icons, notes and hidden chats.
3. Look at the list. Expect: your groups, favorites, icons and order, in the
   colours WinCraft has.

✅ **4. The connection**

1. Right-click Fleet's tray icon.
2. Click **Settings…**.
3. Click **Chats** at the left.
4. Scroll to **Claude Code**. Expect: the row **Claude Code hook** says
   "Connected to Claude Code by WinCraft" and that one connection serves both
   apps. There is nothing to click.
   If it says "Not connected", click **Connect to Claude Code**. Expect: the
   row says "Connected to Claude Code".

✅ **5. Answer a question**

1. Open a chat in the Claude app.
2. Send: "Ask me with your question tool: red or blue?"
3. Click on another program at once, for example Notepad. Expect: one card
   above the taskbar, titled "Fleet", with the question. Not two cards.
4. Click **Blue** on the card. Expect: the card closes.
5. Open the chat. Expect: it goes on with "Blue".

**6. WinCraft says who runs the list**

1. Update WinCraft to 0.28.0: press `Alt+Space`, type "update", pick **Update
   WinCraft**, press `Enter`. Before 0.28.0 the sentence of step 3 was a small
   grey line that is easy to miss.
2. Press `Alt+Space`, type "open settings", press `Enter`. Click **Plugins**,
   then the tile **Fleet**.
3. Look at the top of the page. Expect: a tinted box says "Fleet runs the chat
   list now. Quit Fleet to use it here." It stays there while you scroll. The
   switch is on.
4. Press `Ctrl+F` and type "token". Expect: only the settings about tokens are
   left. Press `Esc`. Expect: the whole page is back.

**7. Quit Fleet**

1. Right-click Fleet's tray icon.
2. Click **Quit Fleet**. Expect: within three seconds WinCraft's Fleet icon is
   in the tray again.
3. Press `Win+Alt+X`. Expect: WinCraft's list opens, with your groups as before.

**8. Remove Fleet** (only if you do not want to keep it)

1. Open Windows Terminal from the Start menu.
2. Paste this line and press `Enter`:

   ```powershell
   & "$env:LOCALAPPDATA\Programs\Fleet\fleet.exe" --uninstall
   ```

   Expect: Fleet's tray icon is gone, and WinCraft's Fleet icon comes back.
3. Press `Win+R`, type `%LOCALAPPDATA%\Programs` and press `Enter`. Delete the
   folder **Fleet**.
4. Press `Win+R`, type `%LOCALAPPDATA%` and press `Enter`. Delete the folder
   **Fleet**. These are Fleet's settings; WinCraft's are in the folder
   **WinCraft** and stay.
5. Press `Alt+Space`, type "open settings", press `Enter`, click **Plugins**,
   then the tile **Fleet**, and scroll to **Claude Code**. Expect: the row says
   "Connected to Claude Code".
   If it says "The connection is broken", click **Connect to Claude Code**: the
   connection was Fleet's. Expect: "Connected to Claude Code".

**Report:** "109 done", or the number of the step that looked wrong.

**Done when:** steps 2 to 7 show what they should.

### 110. Check the small choices I made while you were away

- **State:** Ready, no hurry. Every choice can be undone.
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Why:** You asked me to decide small things myself during the run of
  2026-12-22 and to list them. Say only what you want changed.

**Steps**

1. Read the list. "Other" is the option I did not take.

| # | What I chose | Other | Undo |
|---|---|---|---|
| a | A terminal session is listed only after **Connect to Claude Code** | look for running `claude` programs all the time | a new task |
| b | Codex sessions of the last 14 days are listed, at most 200 | another number of days | one number in the code |
| c | The agent's name shows on a row only when the list has two agents | always show it | one line |
| d | A question that Fleet holds goes to the chat when you quit Fleet, and to WinCraft's card only after a crash | always hand it to WinCraft | a small change |
| e | After you quit Fleet, WinCraft's list comes back in the tray but does not open its window | open the window | one line |
| f | The first start of Fleet stays in the tray | open the window at once | one line |
| g | One place holds the code, and it makes two programs (`wincraft.exe`, `fleet.exe`), about 18 MB each | smaller parts, a smaller Fleet | later work |
| h | Fleet's versions start at 0.1 (the first public one is 0.1.1) and it is marked as an early version | 1.0.0 | a number |
| i | The official Codex command 0.179.0 is on your PC for your user | remove it | `npm uninstall -g @openai/codex` |
| j | I published WinCraft 0.25.0, 0.26.0 and 0.27.0 in this run | one release at the end | none needed |
| k | A GitHub check that you start by hand tries Fleet on a clean Windows | no such check | delete `.github/workflows/fleet-clean-pc.yml` |

2. Read the new user story draft:
   [US-009](user-stories/US-009-codex-next-to-claude-code.md). It says what
   Fleet promises to a person who uses Codex next to Claude Code.
3. Read the launch texts, if you like:
   [the drafts](../marketing/posts/2026-12-22-fleet-launch.md). Nothing is
   posted.

**Report:** "110 fine, story yes", or for example "110 f: open the window".

**Done when:** you said fine or named what to change, and said yes or no to the
story.

### 111. Open Fleet once on a PC without WinCraft

- **State:** Ready to test, on Fleet 0.1.1 (public, checked 2026-12-22).
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** GitHub's clean Windows installed, updated and removed Fleet, but it
  has no graphics driver, so Fleet's windows were never seen on a PC that has
  no WinCraft. This is the last open part of the point "installs, runs and
  updates on a PC with no WinCraft" of the roadmap stage "Separate Windows app"
  (D4).
- **Time:** about 3 minutes, on another Windows 11 PC, for example your Omen
  laptop, if WinCraft is not on it.

**Steps**

1. On that PC open https://github.com/OliverD25/fleet/releases
2. Click `fleet.exe` under the newest release. Expect: it is in your Downloads
   folder.
3. Double-click it. If Windows shows a blue warning, click **More info**, then
   **Run anyway**. Expect: Fleet's amber icon is next to the clock (maybe behind
   the small arrow).
4. Press `Win+Alt+X`. Expect: Fleet's window opens. It lists the Claude chats of
   that PC, or is empty when there are none.
5. Right-click the tray icon and click **Settings…**. Expect: the Settings
   window opens and the texts are readable.
6. Right-click the tray icon and quit Fleet. You can delete `fleet.exe` then.

**Report:** "111 done", or the step that looked wrong.

**Done when:** steps 3 to 5 work.

### 112. Say how I may publish new versions of Fleet

- **State:** Ready. Fleet 0.2.0 (your taskbar icon) waits only for this.
- **Kind:** approval · **Added:** 2026-12-22 (PC)
- **Why:** Fleet 0.2.0 is built by GitHub and tested. The GitHub key that my
  chats use may not publish in the repository `OliverD25/fleet`. Your PC's own
  GitHub login may. You allowed that login once, for Fleet 0.1.1, so I ask
  again.

**Steps**

Choose one:

1. **Always for Fleet releases** (my recommendation): write "112 always". I use
   the login only to publish finished Fleet versions in `OliverD25/fleet` and to
   start the test on a clean Windows. I do not ask for each version.
2. **Only this time:** write "112 once". I publish 0.2.0 and ask again for the
   next version.

**Report:** "112 always" or "112 once".

**Done when:** Fleet 0.2.0 is on https://github.com/OliverD25/fleet/releases

### 113. See Fleet in the taskbar and in Alt+Tab

- **State:** Wait: task 112
- **Kind:** test · **Added:** 2026-12-22 (PC)
- **Why:** You asked that Fleet has its own icon in the taskbar and in Alt+Tab.
  A test copy shows it; this checks it on your PC.
- **Time:** about 2 minutes.

**Steps**

1. Right-click Fleet's tray icon and click **Check for updates**. Expect: Fleet's
   settings window opens on **About** and offers version 0.2.0.
2. Install the update there. Expect: Fleet closes and starts again.
3. Press `Win+Alt+X`. Expect: Fleet's window opens, and Fleet's icon is in the
   taskbar.
4. Hold `Alt` and press `Tab`. Expect: Fleet is there with its icon and name.
5. Click the minimise button of Fleet's window. Expect: the window goes away, and
   its button stays in the taskbar. A click on the button brings it back.
6. Click the close button. Expect: the taskbar button is gone, and the tray icon
   is still there.

**Report:** "113 done", or the step that looked wrong.

**Done when:** steps 3 to 6 work.
