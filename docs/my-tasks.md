# Tasks on you: WinCraft

Updated: 2026-12-24. Kept by the my-tasks skill. `/my-tasks` checks and shows
this list; say "done 2" to close task 2. Secret values never go here, only names.

Next number: 121
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Ready now

| # | Task | Kind | Time |
|---|---|---|---|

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
