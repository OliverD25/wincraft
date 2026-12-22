# Test task: agents in a terminal, and Codex

For `docs/my-tasks.md`, once a version with this is installed. Roadmap stage
D3 'Terminal sessions and Codex'.

- **State:** Wait: not released yet.
- **Kind:** test
- **Time:** about 15 minutes. Part B costs a few cents of your Codex plan.
- **Why:** made-up events passed. A real session, a real approval and a real
  terminal window were not tried, because Codex runs a hook only after you
  trust it, and the `claude` command in the terminal is signed out.

## Before you start

1. Press `Alt+Space`, type `update`, pick **Update WinCraft** and press
   `Enter`. You see: WinCraft restarts with the new version.
2. Press `Win+Alt+X`. You see: the Fleet window.

## Part A. Claude Code in a terminal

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

## Part B. Codex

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

**Report:** "Codex test done", or the number of the step that looked wrong
and what you saw.

**Done when:** steps A6, A7, B9, B11, B12 and B13 work. They are the proof
for the three done-when points of stage D3.
