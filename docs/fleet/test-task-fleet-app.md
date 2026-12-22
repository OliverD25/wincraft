# Test task: the Fleet app

For [docs/my-tasks.md](../my-tasks.md), once both apps are released. One part
is written here: Fleet next to WinCraft on one PC.

- **State:** Wait: the first release of Fleet, and the WinCraft release with
  the shared connection (roadmap stage D4, steps 4 and 5).
- **Kind:** test
- **Why:** on a PC with both apps Fleet runs the chat list and WinCraft's
  plugin steps back. Scripts tested it with made-up questions; this tests it
  with your real chats.

## Part "both": Fleet next to WinCraft

**1. Update WinCraft** (it must know Fleet)

1. Press `Alt+Space`, type "update", pick **Update WinCraft**, press `Enter`.
   Expect: a notice above the taskbar says "WinCraft · Updated to" and the version.
2. Press `Alt+Space`, type "open settings", press `Enter`.
3. Click **Plugins** at the left.
4. Click the tile **Fleet**.
5. Scroll to **Claude Code**. Expect: the row **Claude Code hook** says
   "Connected to Claude Code". Leave this window open.

**2. Install Fleet**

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

**3. Copy your list**

1. Press `Win+Alt+X`. Expect: Fleet's window opens and asks "Take your list
   over from WinCraft?". No balloon says that a hotkey is taken.
2. Click **Copy from WinCraft**. Expect: a balloon says "Copied from WinCraft:"
   with the number of groups, favorites, icons, notes and hidden chats.
3. Look at the list. Expect: your groups, favorites, icons and order, in the
   colours WinCraft has.

**4. The connection**

1. Right-click Fleet's tray icon.
2. Click **Settings…**.
3. Click **Chats** at the left.
4. Scroll to **Claude Code**. Expect: the row **Claude Code hook** says
   "Connected to Claude Code by WinCraft" and that one connection serves both
   apps. There is nothing to click.
   If it says "Not connected", click **Connect to Claude Code**. Expect: the
   row says "Connected to Claude Code".

**5. Answer a question**

1. Open a chat in the Claude app.
2. Send: "Ask me with your question tool: red or blue?"
3. Click on another program at once, for example Notepad. Expect: one card
   above the taskbar, titled "Fleet", with the question. Not two cards.
4. Click **Blue** on the card. Expect: the card closes.
5. Open the chat. Expect: it goes on with "Blue".

**6. WinCraft says who runs the list**

1. Go to WinCraft's settings window from step 1 (Settings → **Plugins** →
   **Fleet**) and scroll up. Expect: under the title "Fleet runs the chat list
   now. Quit Fleet to use it here." The switch is on.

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

**Report:** "both works", or the number of the step that looked wrong.

**Done when:** steps 2 to 7 show what they should.
