# Tasks on you: WinCraft

Updated: 2026-12-22
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 107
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

- **State:** Ready to test, on 0.26.0 (public, checked 2026-12-22).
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

### 102. Approve or change Fleet's constitution

- **State:** Waits for your answer. Fleet's work goes on without it.
- **Kind:** decision · **Added:** 2026-12-22 (PC)
- **Why:** you asked for a constitution for Fleet, the separate deck app. The
  draft is built from your answers. It counts only after you approve it.

**Steps**

1. Open [fleet/constitution-draft.md](fleet/constitution-draft.md) and read
   it (about 3 minutes). It has one main goal and 8 principles.
2. Check two things with care, because they are the agent's proposals:
   - the order of the principles. When two of them clash, the lower number
     wins. "Your data stays on your PC" is number 2, before "Every agent is
     equal";
   - Fleet starts no session by itself, but the goal does not forbid a
     **start** button later.
3. Open [fleet/relation.md](fleet/relation.md). It says how Fleet and WinCraft
   relate on Windows, Linux and macOS.
4. Write in the WinCraft chat: "102: approve", or say what to change.

**Recommendation:** approve it as it is. It can be changed later with your yes.

**Done when:** you approved the text. An agent then moves it to
`docs/fleet/CONSTITUTION.md` with the status "protected".

### 103. Check that Fleet (ClaudeDeck's new name) kept everything

- **State:** Ready to test, on 0.26.0 (public, checked 2026-12-22).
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
   pin it again.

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

- **State:** Wait: the first public Fleet pre-release (the service asks for one)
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
   - **Apply** (my recommendation, after the first pre-release): say it, and I
     write the policy text and every answer of the form for you to send.
   - **Stay unsigned:** people see the SmartScreen warning and click
     **More info**, then **Run anyway**.

**Report:** "106 apply" or "106 stay unsigned".

**Done when:** you said one of the two.
