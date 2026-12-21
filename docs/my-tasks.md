# Tasks on you: WinCraft

Updated: 2026-12-22
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 101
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
