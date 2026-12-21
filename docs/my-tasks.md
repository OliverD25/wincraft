# Tasks on you: WinCraft

Updated: 2026-12-21
list; say "done 1" to close task 1. Secret values never go here, only names.

Next number: 101
Done tasks: [my-tasks-done.md](my-tasks-done.md)

## Open

### 100. Clear the red Chrome icons with Ctrl+M

- **State:** Ready to test, on 0.24.4 (public, checked 2026-12-21).
- **Kind:** test · **Added:** 2026-12-21 (PC)
- **Why:** on 2026-12-21 the Chrome and Gemini taskbar icons stayed red
  after a Chrome restart, while WindowDeck showed no orange card. You
  chose that `Ctrl+M` clears the red, and that WinCraft never does it by
  itself. It was not yet tried on real Chrome windows.

**Steps**

Update first: press `Alt+Space`, type "update", pick **Update WinCraft**,
press `Enter`.

**Part A. Clear the icons that are red now** (Ready to test)

If neither icon is red any more, skip to Part B.

1. Rest the mouse on the red Chrome taskbar button. WindowDeck opens.
2. Press `Ctrl+M`.
3. Expect: a line that starts with "No orange cards." or "Marked", and
   the Chrome icon is not red after about 2 seconds.
4. Do the same on the red Gemini button. Each red icon needs its own
   `Ctrl+M` this time, because the old version saved no marks.

**Part B. After a new Chrome restart** (Ready to test)

1. Save what you are typing in Chrome. Then type `chrome://restart` in
   the address bar and press `Enter`.
2. Wait about 30 seconds after the windows stop opening.
3. Expect: the icons may be red, and WindowDeck on Chrome shows no
   orange cards. If no icon is red, stop here and tell this chat.
4. In WindowDeck on Chrome, press `Ctrl+M`.
5. Expect: the Chrome and Gemini icons both lose the red after about
   2 seconds.

**Part C. WinCraft remembers after its own restart** (Ready to test)

1. Do steps 1-2 of Part B again, so the icons are red.
2. Press `Alt+Space`, type "quit", pick **Quit WinCraft**, press `Enter`.
3. Open the Start menu, type "WinCraft", press `Enter`.
4. Press `Alt+Space`, type "seen", pick **Mark all windows as seen**,
   press `Enter`.
5. Expect: the icons lose the red after about 2 seconds.

**Report:** tell this chat "100 done", or which part and step looked
wrong.

**Done when:** all three parts work.
