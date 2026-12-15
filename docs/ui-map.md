# UI map: WinCraft

Updated: 2026-12-15. Exact labels are in **bold**, copied from the code.
Before telling the user where to click, find the label here. A label that
is missing here: grep the code, then add it here in the same commit.

## Tray menu
Opened by: left-click or right-click the WinCraft icon in the tray (the
hidden-icons arrow `^` in the taskbar, if the icon is not shown).
- **Open palette**: opens the command palette.
- **Settings…**: opens the settings window.
- **Update to {version}**: only after an update check found a newer version. This is the only place in the tray menu that updates WinCraft; the **Update now** button is on Settings → About.
- One primary item per enabled plugin (see "Tray items of the plugins" below).
- **Detailed log**: a check mark; switches the detailed log on or off.
- **Quit WinCraft**: closes the app.

### Tray items of the plugins
Shown only while the plugin is switched on, between two separators.
- ScreenDimmer: **Wake all monitors**.
- LayoutKeeper: **Restore layout**.
- WindowDeck: **WindowDeck: Open**, and a check mark item **WindowDeck on taskbar hover**.
- QuickJump: **Open quick access**.
- ShortcutManager: **Shortcut manager**.
- ClaudeDeck: **ClaudeDeck**.
- QuickActions: a check mark item **Keep awake**; while keep awake is on with an end time it reads **Keep awake until {time}**.
- LanguageIndicator, WindowNamer and Bitwarden have no tray item.

### ClaudeDeck's own tray icon
Shown beside WinCraft's icon while ClaudeDeck is on and **Live in the tray (no taskbar button)** is on (ClaudeDeck's settings page). The icon is the amber ClaudeDeck tile; while **Show a count on the tray icon** is on, a red badge shows the number of chats that need approval or ask you ("9+" above 9).
- Left-click: shows ClaudeDeck at its last place and tab, or hides it when it is shown and in front.
- Right-click menu: **Show ClaudeDeck** (while hidden) or **Hide ClaudeDeck** (while shown), **Mini mode** (a check mark), a line, **Quick settings…** (opens ClaudeDeck with its quick settings menu), **All settings…** (Settings on ClaudeDeck's page). It has no **Quit WinCraft**; that stays on WinCraft's icon.
- Tooltip: "ClaudeDeck — {n} chats wait for you, {n} new replies" (only the parts that are not 0), or "ClaudeDeck" alone.

## Command palette
Opened by: the palette hotkey (default `Win+Alt+P`; changed in Settings → General → **Palette hotkey**), or Tray menu → **Open palette**.
- Search box: type to search; a prefix key at the start filters (`<` windows, `/` folders, `.` files, `'` bookmarks, `=` calculator, `>` terminal, `!` WinCraft commands, `?` prefix list and **Ask AI**). The word `bw` and a space searches the Bitwarden vault (see **Bitwarden** below); vault items never show without it. A full path typed or pasted with no prefix (`E:\...`, `C:/...`, `\\server\share`, quotes allowed) is browsed like `/`: `Enter` on the folder opens it in File Explorer. A path that is not there shows the nearest folder that exists, with “<name>” was not found. This is the nearest folder that exists.
- **Recent and suggested**: the group shown under an empty box.
- **Best match**: the top group while typing.
- **Update ready**: a row pinned at the top under an empty box, only after an update check found a newer version (and it was not hidden).
  - **Update now**: `Enter` on that row installs it.
  - **Release page**: `Ctrl+O` opens the release page.
  - **Hide until next version**: `Ctrl+Del` hides the row until a newer release.
- **Update WinCraft**: command (type it): checks now and installs a newer version at once. It carries a badge "{version} available" when one is known.
- **Ask AI**: row for a question; opens the site chosen in Settings → General → **Ask AI site**.
- **Nothing matches**: shown when the search finds nothing.
- **ClaudeDeck chats**: a group while ClaudeDeck is on: the chats whose name, note, project folder or group name holds the text (not hidden chats, not server chats), each with a second line "{group} · {status} · {time}" (**Cold chats** for a cold chat); a kept chat the Claude app archived is listed too, its second line ending with " · archived" (" · not found" for one the app no longer has). `Enter`: **Bring to front** for a chat with its own window (that window is then not listed again under **Windows**), **Opens the chat** for one without (the Claude app shows it, as a click in ClaudeDeck does). `Shift+Enter`: **Always keep**, or **Stop keeping** for a kept chat, as `K` in ClaudeDeck; the palette stays open (not on a fork that runs in a terminal).
- **Bitwarden**: the group behind `bw ` while Bitwarden is on (the hotkey **Bitwarden: Search**, `Win+Alt+Q`, opens the palette with `bw ` typed). While the vault cannot be searched it shows one row instead of items:
  - **Bitwarden CLI is not installed**, second line "Run: winget install Bitwarden.CLI"; `Enter` (**Copy command**) copies `winget install Bitwarden.CLI`.
  - **Sign in to Bitwarden first**, second line "Run: bw login in a terminal"; `Enter` (**Copy command**) copies `bw login`.
  - **Unlock Bitwarden**, second line "Type your master password in a WinCraft box"; `Enter` (**Unlock**) opens the box (see "Bitwarden: the unlock box").
  - **Checking Bitwarden...** and **Reading your vault...** while `bw` runs; **Bitwarden did not answer** with the reason as its second line, `Enter` (**Try again**) asks again.
  - Unlocked: one row per login, secure note and card (identities are not listed). Words typed after `bw ` match in any order, in the name, username, site, folder and notes; one typo is forgiven in words of 4 letters or more, and such rows sort last.
    - A login: its name, second line "{username} · {site}". `Enter`: **Copy password**, or **Copy notes** for a login that has notes and no password. `Shift+Enter`: **Copy username** (only with a username). `Ctrl+Enter`: **Copy 2FA code** (only on items with a 2FA code). `Tab`: **Open site** (only for an http or https address). In the inspector, after `→`: **Copy notes** (a login with a password and notes) and **Show** (any login with notes).
    - A secure note: its name, second line "Secure note" (and " · {folder}" when it is in one). `Enter`: **Copy notes**. In the inspector, after `→`: **Show**.
    - A login or a secure note whose notes hold a card number (13 to 19 digits, in groups or not, that pass the card check sum): the second line ends with "Card in notes · •••• {last 4 digits}" (after " · " when there is more before it). `Enter`: **Copy card number** for a secure note or a login with no password; a login with a password keeps **Copy password**, and **Copy card number** is first in the inspector. In the inspector, after `→`, also **Copy expiry** (MM/YYYY), **Copy security code** and **Copy cardholder name**, each only when the notes hold it, then **Copy notes** and **Show**. WinCraft finds an expiry written as MM/YY, MM/YYYY, MM-YY, MM.YY or MM-YYYY; a code after CVV, CVC, CVV2, CVC2, CID, CSC, "code", "security code" or "код" (not "PIN code"), or the only 3-digit group in the notes; a name only on a line that starts with Name, Holder, Cardholder, "Ім'я" or "Власник". The full number and the code are never shown in the palette.
    - A card: its name, second line "{brand} · •••• {last 4 digits}". `Enter`: **Copy card number**. In the inspector, after `→`: **Copy expiry** (MM/YYYY), **Copy security code**, **Copy cardholder name**, **Copy notes** when it has notes, and **Show** (see "Bitwarden: the Show window"). The full number and the code are never shown in the palette.
    - Everything copied except a username is kept out of clipboard history and cleared after **Clear the clipboard after (seconds)**; a balloon says "Password copied. WinCraft clears it in 30 seconds." (or "2FA code copied. …", "Notes copied. …", "Card number copied. …", "Expiry copied. …", "Security code copied. …", "Cardholder name copied. …"), "Username copied by WinCraft." for a username.
- Footer: a gear icon opens Settings (`Ctrl+,`); `Ctrl+P` opens Plugins. The footer also shows "WinCraft" and the installed version, "v{version}", in grey.
- Row actions in the inspector (the panel beside the list): **Switch to window**, **Move to next monitor**, **Close window**, **Forget this pick**, **Arrange marked in strip**, **Open release page**.

### Commands under WinCraft in the palette
- **Open settings**, **Plugin store**, **Saved window layout** (opens Settings → Layout), **About WinCraft** (opens Settings → About).
- **Open the config file**, **Open the log file**, **Update WinCraft**.
- **Detailed log**, **Detailed log: Mark this moment**, **Detailed log: Save a report**, **Detailed log: Delete the files**.
- **Palette: Move back to the centre**, **Mark all windows as seen**, **Quit WinCraft**.

### Commands of the plugins in the palette
- LanguageIndicator: **Show current input language**.
- LayoutKeeper: **Restore layout**, **Save layout now**, **Move window left in taskbar**, **Move window right in taskbar**.
- ScreenDimmer: **Test monitors again**, **Wake all monitors**.
- WindowDeck: **WindowDeck: Open**, **WindowDeck: Switch taskbar hover on or off**.
- WindowNamer: **Rename the active window**, **Clear all names**.
- QuickJump: **Jump to a pinned window**, **Pin this window…**.
- ShortcutManager: **Open shortcut manager**, **Show free combinations**.
- ClaudeDeck: **Open ClaudeDeck**, **ClaudeDeck mini mode**, **ClaudeDeck: Quick settings** (opens ClaudeDeck with the quick settings menu open), **ClaudeDeck: Show the picked chat in the Claude app** (the chat picked in ClaudeDeck; with none picked, a balloon says: ClaudeDeck: pick a chat first.), **ClaudeDeck: Token mark on or off** (as its hotkey, `Win+Alt+Shift+T`), **ClaudeDeck: Token mark, today or 7 days** (as its hotkey, which has no keys until you set some), **ClaudeDeck: Open the chat that needs you** (opens the newest chat that asks you or waits for approval, as `Enter` on its row does, and closes the card; with none, a balloon says: ClaudeDeck: no chat needs you now.), **ClaudeDeck: Answer on the card** (as its hotkey, `Win+Alt+U`: the keyboard goes to the question or approval on the card, see "ClaudeDeck: the card when a chat needs you"; with none held, a balloon says: ClaudeDeck: no question waits on the card.), **ClaudeDeck: Open a terminal on a server** (`Enter` lists the servers from **Servers (ssh names)** as **ClaudeDeck: Open a terminal on {server}**; `Enter` on one opens Windows Terminal with ssh in its home folder).
- Bitwarden: **Bitwarden: Search** (opens the palette with `bw ` typed), **Bitwarden: Lock** (forgets the session key and the items and runs `bw lock`; a balloon says "WinCraft locked your Bitwarden vault."), **Bitwarden: Sync vault** (runs `bw sync` and reads the items again, only while unlocked; a balloon says "WinCraft synced your Bitwarden vault.").
- QuickActions (named Area: Verb):
  - Window: **Window: Toggle Always on Top**, **Window: Center**, **Window: Resize to 1280 × 720**, **Window: Resize to 1920 × 1080**, **Window: Resize to 80 % of the Monitor**, **Window: Resize…**.
  - Display: **Display: Toggle Keep Awake**, **Display: Keep Awake for…**.
  - Switches: **Theme: Toggle Dark Mode**, **Desktop: Show Desktop Icons**, **Taskbar: Toggle Auto-Hide**, **File Explorer: Toggle Hidden Files**, **File Explorer: Toggle File Extensions**, **Audio: Toggle Microphone Mute**.
  - One-step: **Network: Copy Local IP**, **Network: Flush DNS Cache**, **Clipboard: Convert to Plain Text**, **Clipboard: Copy New UUID**, **System: Empty Recycle Bin**, **Settings: Open Environment Variables**, **Developer: Kill Process on Port**, **Audio: Switch Output Device**, **System: Eject USB Drive**.

## Settings window
Opened by: Tray menu → **Settings…**, or the palette command **Open settings**, or `Ctrl+,` in the palette.
The left list has these pages, in this order: **General**, **Themes**, **Plugins**, **Hotkeys**, **Layout**, **Bookmarks**, **Plugin Store**, **About**.

## Settings → General
Opened by: Settings window → **General** in the left list.
- **Start with Windows**: toggle; starts WinCraft when you sign in.
- **Palette hotkey**: the key that opens the palette.
- **Config file**, **Log file**: rows with an **Open** button.
- **Palette search** (section):
  - **Terminal shell**: the shell for the `>` prefix; **Custom command** shows when **Custom** is picked.
  - **Web search address**: where Search the web goes.
  - **File search: Everything, then Windows index**: toggle.
  - **Use the Windows index when Everything is not running**: toggle.
  - **Remember terminal history**: toggle.
  - **Ask AI site**: pick the AI site; **Custom AI address** shows for a custom one.
  - **Learn from my picks**: toggle.
  - **Usage history**: row with a **Clear usage history** button.
- **Show tips**: toggle. **Tips seen**: row with a **Show all tips again** button.
- **Detailed log**: toggle, same as the tray item.

## Settings → Themes
Opened by: Settings window → **Themes** in the left list.
- **Theme**: pick a theme (point at one to try it).
- **Mode**: Light, Dark, or System (follows the Windows app mode).

## Settings → Plugins
Opened by: Settings window → **Plugins** in the left list.
- **Search installed plugins**: filter box.
- A tile per plugin with an on/off toggle. Click the tile to open the plugin's page.
- **No plugins installed**, **No plugin matches**: empty states.

### Settings → Plugins → a plugin's page
Opened by: Settings → **Plugins** → click the plugin's tile.
- **‹ All plugins**: link back to the list.
- **Enabled**: toggle next to the title.
- A page button for plugins that have one (for example **WindowDeck: Open**).
- **Settings** (section): the plugin's own fields, listed per plugin below.
- **Hotkeys** (section): the plugin's hotkeys; click a row to change it.
- **Files** (section): **Plugin settings** row with **Open file** and **Reset to defaults** buttons.
- **About this plugin**: the plugin's README text.

### Fields of each plugin's Settings section
- LayoutKeeper: **Programs**, **Never touch**, **Restore on start**, **Wait for windows (seconds)**, **Wait for apps to open (minutes)**, **Save every (seconds)**, **Restore which window is in front**, **Restore monitors**, **Show restore progress**, **Offer to put windows back after an app restarts**. Also **Open state file** (a file button).
- ScreenDimmer: **Darkness**, **Darkness under the pointer**.
- WindowDeck: **Preview window on hover**, **Show key hints**, **Show the toolbar on other monitors**, **Group related windows**, **Open a group as** (**A row centred on the stack** or **A fan**; under the row a picture of each option, with its name, and a click on a picture also picks it), **Show WindowDeck instead of Windows' taskbar preview**, **Hover delay (seconds)**, **Open WindowDeck with Win+1…9**. Under the heading **Custom WindowDeck**: **Claude card style** (**Classic** or **Off**) and **Animate the Claude cards**.
- QuickJump: **Open Quick access in the middle of the screen**, **Point to a window on another monitor**.
- WindowNamer: **Keep names after restart**, **Title shows**.
- ShortcutManager: **Show free combinations**.
- ClaudeDeck: **Stay on top**, **Only open windows**, **Fade when the mouse is away**, **Fold idle chats**, **Cold after (hours)** (a number box, 1 to 720, 48 by default: a chat with no activity for this many hours goes to Cold chats; it also sets when the status mark turns blue and when it gets the snowflake, 2 days later), **Live in the tray (no taskbar button)** (on by default: ClaudeDeck's own tray icon, no taskbar button, no Alt+Tab entry, the close button hides it), **Show a count on the tray icon** (a badge and the tooltip of ClaudeDeck's own tray icon; with **Live in the tray (no taskbar button)** off, the tooltip of WinCraft's icon, while ClaudeDeck is open), **Notify when a chat needs you** (on by default; help: "A card above the taskbar when a chat asks you something or waits for your approval. A click opens the chat. Needs the Claude Code hook."; see "ClaudeDeck: the card when a chat needs you"), **Answer from the card** (on by default; help: "A question or an approval from a chat on this PC waits on the card, so you can answer it there or in Waits for you without opening the chat. After the hold time it goes to the chat as before. Needs Notify when a chat needs you and the Claude Code hook."), **Hold a question on the card (seconds)** (a number box, 10 to 600, 120 by default; help: "How long a question or an approval waits on the card before it goes to the chat. A longer time needs Connect to Claude Code again."). Under the heading **View** (was "On each row"): **Status mark** (**Shapes**, **Shapes and words** or **Off**), **Animate status marks** (a dropdown: **Follow Windows**, the default, **Always** or **Never**; help: "The marks of chats that work or wait for you move. Follow Windows: only when Windows animation effects are on."; on the settings page only, not in the gear's quick settings; it changes nothing while **Status mark** is **Off**, and the field is not greyed then), **A line of text (the question, or what it does)**, **Time in the status**, **Project and branch**, **Job count**, **Model name**, **Quick access numbers** (on by default: the number box on a chat's row), **Token mark** (was **Token bar**; a dropdown: **Line**, the default, a thin line at the bottom of each chat row as long as its share of the tokens; **Fill**, a grey fill behind the row from the left; **Signal bars**, four small bars left of the status mark; **Off**), **Token mark counts** (a dropdown: **Today** or **The last 7 days**, the default; with Today a chat that used no tokens today shows no mark). Under the heading **Homelab**: **Servers (ssh names)** (a comma list of ssh names; empty, the default, turns the server lines and the **Servers** tab off). Under the heading **Claude Code**: the row **Claude Code hook** with one button, **Connect to Claude Code** (or **Disconnect from Claude Code** while connected). The row's help starts with the status: "Connected to Claude Code", "Not connected", "Another hook already marks chats (claude-attention.py)", "Connected to Claude Code. Another hook also marks chats (claude-attention.py)", "Not connected: settings.json is not valid JSON", or "Connected, but the hook needs an update. Click Connect to Claude Code again, so a question can wait on the card" (the hook was connected by an older WinCraft, with a 5 s timeout, or the hold time grew; the button then says **Connect to Claude Code**, and a click updates the timeouts). After a click a ClaudeDeck balloon says: "WinCraft connected to Claude Code. New chats show when they ask you.", "WinCraft disconnected from Claude Code.", or "WinCraft did not change {path of settings.json}: {reason}."
- LanguageIndicator: **How long it stays**, **Where it appears**, **Show on focus change**, **Show the layout name**.
- QuickActions: no fields.
- Bitwarden: **Path to bw.exe** (empty, the default: WinCraft looks in PATH and where npm, winget, Scoop and Chocolatey put the CLI), **Clear the clipboard after (seconds)** (5 to 600, 30 by default).

## Settings → Hotkeys
Opened by: Settings window → **Hotkeys** in the left list.
- **Search by name, plugin or keys**: filter box.
- **Search by keys**: button; then press keys to find what uses them (**Press keys to find what uses them**).
- Columns: **Command**, **Hotkey**.
- Click a row to record a new hotkey: **Change hotkey**; `Enter` saves, `Esc` cancels, `Backspace` clears.
  - **Remove hotkey**, **Reset to default**, **Cancel**.
  - **Move here**: shown when another WinCraft command holds the keys; moves them to this command.
  - **Taken by another app**, **Windows shortcut: {name}**: warnings.
- **Reset all…**: asks **Reset all hotkeys?** and then **Reset all**.
- **What is a chord?**: a short help text.

## Settings → Layout
Opened by: Settings window → **Layout** in the left list, or the palette command **Saved window layout**.
- **Restore now**: puts the saved layout back now (same as `Win+Alt+L`).
- **Save now**: saves the layout now (same as `Win+Alt+J`).
- **Last saved {time}**, **Not saved yet this session**: the state line.
- A list of saved windows per app; per window **Rename…** and **Forget**.
- **Nothing is saved yet**, **No saved layout to show**: empty states.
- **Recent activity** (section): the LayoutKeeper log, with **Refresh** and **Open log file**.

## Settings → Bookmarks
Opened by: Settings window → **Bookmarks** in the left list.
- **Add a bookmark** (section): **Phrase**, **Place**, **Add**.
- **Add bookmark…**: opens the form.
- Each bookmark row: **Open**, **Edit**, **Delete**; while editing **Save** and **Cancel**.
- **No bookmarks yet**: empty state.

## Settings → Plugin Store
Opened by: Settings window → **Plugin Store** in the left list, or the palette command **Plugin store**.
- **Search the store**: filter box.
- **Refresh**: loads the index again.
- A tile per plugin; **Installed** marks one you have; **Open on GitHub** opens its page.
- **The plugin index could not be loaded**: error state.

## Settings → About
Opened by: Settings window → **About** in the left list, or the palette command **About WinCraft**.
- **Version**: the installed version.
- **Updates** (section):
  - **Check for updates**: shown when no newer version is known.
  - **Update now**: shown instead, once a newer version is known.
  - **Cancel**: shown while a download runs.
  - **Release page**: link to the release.
  - **Check for updates automatically**: toggle. **Download updates ahead**: toggle.
  - Status lines: **Not checked yet**, **Checking…**, **Update failed**.
- **What's new in {version}**: the release notes.
- **Links**: **Repository**, **Report an issue**. **Fonts**. **For plugin authors**.

## WindowDeck strip
Opened by: the hotkey `Win+Alt+A` and then a taskbar number, or Tray menu → **WindowDeck: Open**, or by hovering a taskbar button when **Show WindowDeck instead of Windows' taskbar preview** is on (an app with two or more windows), or with that setting on by a left click on such a button (at once, and Windows' own window list does not show; a click while the strip is open keeps it open, a click on another such app's button moves it there), or `Win+1…9` when **Open WindowDeck with Win+1…9** is on.
- Toolbar: the app list, and the view switch **By monitor** and **Flat**.
- **No windows to arrange**: shown when nothing is open.
- **+ {n} other desktops**: link that shows windows of other desktops (`D`).
- **Hide other desktops**: the same link while they are shown.
- **Hide hints**: `Ctrl+H`; hides the key hints (**Show key hints** in the plugin settings brings them back).
- **Mark all as seen**: `Ctrl+M`; clears the orange marks. **Undo**: `Ctrl+Z`, for a few seconds after.
- The orange mark: a window whose taskbar button flashed. When 4 or more windows flash within 3 seconds (an app starting, or a restore moving its windows), none of them gets the mark.
- **No windows on this desktop**.

### Custom WindowDeck: the Claude desktop app's cards
Shown when WindowDeck is on the Claude desktop app and **Claude card style** is **Classic** (the default). Other apps look as before.
- Each Claude card: a status chip in the top left corner of the picture (**Waiting** with the wait time, **Working** with the run time and a turning ring, **Background** with the time of the oldest job, "· 1 job" or "· 2 jobs" and a still empty ring, **Job** with the run time of the chat's oldest job on a homelab server and the server, "Job 1 h 48 m · home2" or "· 2 servers", with ClaudeDeck's outlined server mark that pulses while the job is busy (only while ClaudeDeck reads the servers), or **Idle**), and the chat's age at the end of the title line ("now", "12 min", "5 h", "2 days"; a snowflake from 3 days).
- Toolbar, after **By monitor** and **Flat**: the counters **Waiting**, **Working** (also counts the **Background** and **Job** chats), **Idle**, **Cold**. A click on one, or `S`, lights up its cards in place and dims the others; `S` steps Waiting → Working → Idle → Cold → none. While one is lit the arrows move only between lit cards, and the toolbar says "Showing: Waiting · S next · Esc clears" (with the lit status). `Esc` clears it.
- **Board** button (`B`): opens **Claude board** over the deck, with the columns **Waiting for you**, **Working** (the **Background** chats come after the working ones, then the **Job** chats), **Idle** and **Cold**. Arrows move between rows and columns, `Enter` or a click opens the chat, `Esc` goes back to the deck as it was.

### WindowDeck card, right-click menu
Opened by: right-click a window card in the strip.
- **Rename…**: only with WindowNamer on. **Clear name**: only for a window that has a name.
- **Close window**.
- **Taskbar place**: submenu; only when the app has more than one window in the row.
- **Move to desktop**: submenu with the desktops.
- **Show on all desktops**: a check item; checked while the window shows on every desktop (Windows' own "Show this window on all desktops"). Click it to turn it on or off.
- **Add to group**: submenu with the app's groups and their open window counts, then **New group…**; only with **Group related windows** on and when the app has a group.
- **New group…  (Ctrl + G)**: the name box for this card and the picked ones (Ctrl + click picks).

### WindowDeck stack, right-click menu
Opened by: right-click a stack card (a closed group), with **Group related windows** on.
- **Open the group** (`Enter`), **Rename the group** (`F2`), **Ungroup** (`Ctrl+G`).
- **Close {n} windows…** (`Ctrl+W`, or a middle click on the stack): asks first.

### WindowDeck open group
Opened by: a click on a stack, its number, or **Open the group** (`Enter`).
- It opens on a layer over the row, on the stack's place; no card moves. The setting **Open a group as** picks a row centred on the stack or a fan.
- Frame header: **{group} · 1 – {n} opens a window · Esc closes the group** (row), or **{group} · 1 – {n} or ← → · Esc closes** (fan).
- Footer hints: **Window in the group** (`1 – 9`), **Close the group** (`Esc`), **Take out of the group** (`Ctrl + G`), **Move in the group** (`Alt + ← →`).
- Drag a window's card to a new place in the group (row and fan): a blue line shows where it lands, and the header reads **Drop between windows to move it, outside to take it out**. The new order is the taskbar order too. `Alt + ←` and `Alt + →` move the selected window one place.
- Drag a window's card out of the group's frame: the header reads **Release to take it out of the group**; releasing takes it out, like `Ctrl + G`.
- A click outside the frame closes the group; WindowDeck stays open.
- Right-click on a window in the group: the card menu (**Rename…** and **Clear name** with WindowNamer on, **Close window**, **Taskbar place**, **Move to desktop**), then the group items.

### WindowDeck group dialogs
- Name box for a new group: title **Group {n} windows**, buttons **Cancel** and **Make the group**. Enter makes it, Esc cancels.
- After `F2` on a stack: **Rename the group**, buttons **Cancel** and **Rename**.
- Before closing a group's windows: title **Close {n} windows in {group}?**, buttons **Cancel** and **Close {n} windows**. Esc is Cancel.
- While a card is dragged over the middle of another card: **Drop to group**.

### WindowDeck compact popup
Opened by: the hover popup on a taskbar button, when **Show WindowDeck instead of Windows' taskbar preview** is on (an app with two or more windows).
- **Open**, **More** (`→`), **Mark all as seen**, **Back to this desktop**, **This desktop**, **Switch to {desktop}**.
- **Close**: the window close button on a card. **Back**: `Esc` goes back.

## QuickJump Quick access
Opened by: `` Win+` `` twice, or Tray menu → **Open quick access**.
- Title bar: **QuickJump · Quick access**.
- Per window: **Unpin** (`Del`), and a details area **How QuickJump finds this window**: **App**, **Title contains**, **Label (optional)**.
- **Done**: closes the details.
- Key hints at the top right: **Close** (`Esc`), **Unpin** (`Del`), **Details** (`F2`), **Switch** (`1–0`), and **Re-pin** (`R`) only while the picked card is not open.
- A card's second line: the app and its place; **not open** when its window is closed; **opens the chat** for a pin of a Claude chat whose window is closed (a jump opens the chat by its link in the Claude app). The palette row says the same.
- ClaudeDeck can give a Claude chat a number too: right-click the chat in ClaudeDeck → **Give a Quick access number** (see "ClaudeDeck").
- Card right-click menu (also the Menu key or `Shift+F10`): **Jump to it**, **Put at number** (submenu 1 to 10), **Re-pin the window I was in** (`R`; only while the window is not open: the window in front before Quick access opened takes this number), **Edit details** (`F2`), **Unpin** (`Del`), **Close the window** (only while the window is open). A middle click on a card unpins it too.
- **Add a window to Quick access**: opens the picker **QuickJump · Add a window** with **Search open windows**; **No open window matches** when empty.
- The chord tip after `` Win+` `` shows: **Add this window**, **Put this window at a number**, **Unpin this window**, **Open quick access**.
- Notices: **Not in Quick access**, **There is no window to pin**, **Re-pinned {name} as number {n}** (with Undo), **Opening {name} in the Claude app**.

## Shortcut manager
Opened by: `Win+Alt+S`, Tray menu → **Shortcut manager**, or the palette command **Open shortcut manager**.
- Title bar: **WinCraft · Shortcut manager**.
- **Search shortcuts, meaning or owner**: filter box.
- **Check a shortcut**: press keys to see what holds them (**Click, then press keys**, **Press keys…**).
- **Show free**: lists free combinations. **Free close to it**: free combinations near a taken one.
- **Copy list**, **Refresh** (`F5`).
- Answer panel: **Press it for real**, **Change**, **Remove key**, **Save**, **Cancel**, **Back to the full list**.
- **No shortcuts match.**, **Scanning…**.

## ClaudeDeck
Opened by: `Win+Alt+X`, Tray menu → **ClaudeDeck**, a click on ClaudeDeck's own tray icon (or its menu → **Show ClaudeDeck**), or the palette command **Open ClaudeDeck**. `Win+Alt+X` again while it is in front hides it to the tray (closes it, with **Live in the tray (no taskbar button)** off); while it is hidden or minimized, `Win+Alt+X` brings it back at its last place.
- The window has no Windows title bar. Drag its header to move it; drag an edge or a corner to resize it. It opens again at the same place and size.
- Quick settings (the header's gear, `Ctrl+,` in the window, or the palette command **ClaudeDeck: Quick settings**): a menu under the gear with a check mark on each setting that is on: **Fade when the mouse is away**, **Only open windows**, **Stay on top**, **Mini mode**, the fold toggle, whose text says the time of **Cold after (hours)**: "Fold chats idle for over 2 days" by default (whole days when the hours make whole days, else hours: "Fold chats idle for over 36 h"), **Show a count on the tray icon**, a line, the submenu **View** (the grey heading "Status mark" with **Shapes**, **Shapes and words** and **Off**, a line, then **A line of text (the question, or what it does)**, **Time in the status**, **Project and branch**, **Job count**, **Model name**, **Quick access numbers**, then **Token mark** (a check mark while it is on, the keys of the hotkey **ClaudeDeck: Token mark on or off** at the right, "Win+Alt+Shift+T" unless changed; nothing when it has none), under it, indented, **Line**, **Fill** and **Signal bars** (a dot on the one in use), a line, **Count today** and **Count the last 7 days** (a dot on the one in use), and, only when the hotkey **ClaudeDeck: Token mark, today or 7 days** has keys, the grey note "{keys} switches the two."), a line, **All settings…** (opens Settings on ClaudeDeck's page). A click or `Enter` turns a row on or off and saves it; the menu stays open. `Enter` on **View** opens it with the keyboard on its first item; a mouse rest on **View** opens it too. `↑` `↓` move between rows (`Ctrl+,` puts the keyboard on the first row), `Esc` closes it. While any menu is open the window does not fade. In mini mode `Ctrl+,` opens the same menu in a small window beside the column, where the **View** items open under the **View** row instead of to the side; it closes on `Esc`, on **All settings…**, or when you click elsewhere.
- Taskbar: with **Live in the tray (no taskbar button)** on (the default), ClaudeDeck's window has no taskbar button and no Alt+Tab entry, in mini mode too; it has its own tray icon instead (see "ClaudeDeck's own tray icon" under the tray menu). With it off, the window has a taskbar button of its own (the ClaudeDeck icon: an amber tile with three list rows), apart from WinCraft's other windows such as Settings; the same button stays in mini mode; mini mode's hover panel has none.
- Header, left to right: a status mark and a count for the chats that need approval, ask you, work, or are done (only the statuses that have chats); the gear (**Only open windows** is in its menu) (tooltip **Quick settings** (Ctrl+,)); the pin (tooltip **Stay on top**), filled while the window stays on top; the mini mode button (tooltip **Mini mode**); the minimize button (tooltip **Minimize**; the window hides to the tray, or goes to its taskbar button with **Live in the tray (no taskbar button)** off); the close button (tooltip **Close**; it hides the window to the tray, or closes it with that setting off).
- Tabs, under the header: **Chats** (the chat list, below), **Waits for you** (only the chats that wait for you, see "ClaudeDeck: the Waits for you tab"), **News** (the replies, see "ClaudeDeck: the News tab") and, only while **Servers (ssh names)** lists servers, **Servers** (see "ClaudeDeck: the Servers tab"), and last **Stats** (see "ClaudeDeck: the Stats tab"). **Waits for you** shows an amber count of the chats it lists; **News** shows an amber count of the replies you have not seen; **Servers** shows a red count of problems. Click a tab, or press `Ctrl+Tab` (next) or `Ctrl+Shift+Tab` (back) to go round them. While a chat has a reply you have not seen, its row on **Chats** has an amber dot after its name. The window opens on **Chats**.
- Search, on the **Chats** tab only: a small magnifier at the right end of the tab bar (tooltip **Search chats (Ctrl+F)**; amber while the box is open). A click on it, `Ctrl+F`, or typing a letter other than `N` or `K` opens a box under the tabs, with the letter already in it (`N` still adds a note, `K` still keeps the chat and `1`–`9` still jump; on another tab `Ctrl+F` goes to **Chats** first). The empty box shows **Search chats** in grey and, at its right, **N and 1–9 keep their keys**; once something is typed, "{n} of {total}" and a × (tooltip **Clear the search (Esc)**). The list then shows only the chats whose name, note, project folder or group name holds the text (any case, anywhere in a word); a matching group shows whole; groups and **Cold chats** keep their fold and count only their matches; the matching letters get an amber background; a chat found by its project shows the project name in place of its branch. Hidden chats and the server lines and chats are not searched (the server lines are left out while you search). In the box every key types; `↑` `↓` move over the matches (the first match is picked whenever the text changes), `Enter` opens the picked chat, `Ctrl+F` selects the text, and `Esc` (or the ×, or a second click on the magnifier) clears and closes the box with the same chat still picked. With nothing found: No chat matches “{text}”. / **Esc clears the search.** / **Hidden chats and server chats are not searched.** In mini mode `Ctrl+F` or a letter opens the full list with the box; `Enter` or `Esc` goes back to mini mode. The search is not kept after a restart.
- Mini mode (the header's mini mode button, `Ctrl+M` in the window, or the hotkey command **ClaudeDeck mini mode**, which has no keys until you set some): the window becomes a 30 px column of status marks, one per chat in list order, with a thin line between groups (a folded group shows one mark; cold and hidden chats are left out). Click a mark to bring its chat's window to the front; rest the mouse on it for the hover panel beside the column. The button at the top (tooltip **Full list**) brings the full list back at its old place and size. Drag the strip at the top to move the column. Mini mode is remembered after a restart.
- Mini mode, the unseen count: while the News tab has unseen replies, an amber count sits under the **Full list** button (tooltip "{n} unseen replies: a click opens the News tab"). A click on it brings the full window back on the **News** tab. The column itself lists chats only.
- Keyboard: `Win+Alt+X` brings ClaudeDeck to the front with the chat that waits longest selected (else the row used last). `↑` `↓` move, `Home` `End` go to the first and the last line, `1`–`9` pick the chat with that digit (the digits show in small boxes before the marks while you use the keyboard), `←` folds and `→` unfolds the picked group or chat's forks, `Enter` opens the chat, `N` opens the picked chat's note box, and `Esc` gives the keyboard back to the window that was in front before `Win+Alt+X` (it first ends a rename, a note box, a drag or a menu). The hotkeys **ClaudeDeck: Token mark on or off** (`Win+Alt+Shift+T`) and **ClaudeDeck: Token mark, today or 7 days** (no keys until you set some) turn the token mark off and on again in the style it had, and switch it between today and the last 7 days; they work from anywhere. `Ctrl+W` does what the minimize button does: it hides ClaudeDeck to the tray with **Live in the tray (no taskbar button)** on, and minimizes the window with it off; on every tab and in mini mode, but not while a rename, a drag or a menu is open.
- Fading (when **Fade when the mouse is away** is on): 3 seconds after the mouse leaves, the window turns half see-through. It is solid again when the mouse comes back, when it has the keyboard, or when a chat starts to wait.
- The tray tooltip (when **Show a count on the tray icon** is on): on ClaudeDeck's own tray icon, "ClaudeDeck — {n} chats wait for you" (or "1 chat waits for you") while chats need approval or ask you, then ", {n} new replies" (or "1 new reply") while the News tab has unseen replies, with a red badge of the waiting count on the icon. WinCraft's icon then keeps its plain tooltip. With **Live in the tray (no taskbar button)** off, WinCraft's icon says it instead while ClaudeDeck is open: "WinCraft — {n} chats wait for you", "WinCraft — {n} new replies".
- A group header (30 px): the fold arrow, the group's colour dot (when it has a colour), the name in larger bold text, and the count in small grey text at the right. Every group but the first has a thin line across the list above its header. Click it to fold or unfold the group; folded, it shows the most urgent mark and **{n} chats**. The first time, there is one group per project folder; after that the groups are yours. **New**: the group at the top for chats of a project no group holds yet; it unfolds when such a chat arrives. Renamed, it becomes an ordinary group, and the next such chat makes a fresh **New**. Double-click a header (or pick it and press `F2`) to rename it in place: `Enter` saves, `Esc` puts the old name back.
- A chat with a QuickJump Quick access number shows its digit in a small accent-outlined box after the mark, before the name (tooltip "Win+` then {n} jumps here", with the jump keys as set). `` Win+` `` then that digit opens the chat from anywhere, also when its window is closed. Mini mode does not show the number. The setting **Quick access numbers** (Settings → ClaudeDeck → **View**, or the gear → **View**) hides the box; the numbers still work.
- With **Status mark** set to "Shapes and words", each row shows a short word after its shape: **Approve** (needs approval), **Asks** (asks you), **Done**, **Working**, **Waits** (waits on a server), **Job** (a job on a server), **Bg** (background jobs), **Idle**, **Stopped**, **Failed**, **Unknown**.
- The marked row (the one with the frame) follows the window in front: when you work in a chat's window, that chat's row is the marked one.
- Drag a group header to move the group, or a chat to move it with its forks; a blue line shows where it lands. A drag that starts on a fork moves its whole family, so a fork stays under its chat. `Alt+↑` and `Alt+↓` move the picked chat or group one place (a chat at the edge of a group moves into the next group). `Esc` stops a drag.
- Right-click a chat (or pick it and press the Menu key or `Shift+F10`): **Open the chat** (`Enter`), **Show in the Claude app** (`Ctrl+Enter`; the main Claude window shows this chat, also when the chat has a window of its own; only for a chat of the Claude app on this PC; if it fails, a WinCraft balloon says: ClaudeDeck could not show "{chat name}" in the Claude app.), **Pin to the top** (or **Unpin**), **Always keep** (`K`; or **Stop keeping** (`K`) on a kept chat; not for a stand-in or a terminal fork; also on a hidden chat), **Add a note…** (`N`; or, for a chat with a note, **Edit the note…** (`N`) and **Remove the note**; not for a hidden chat, a stand-in or a terminal fork), **Give a Quick access number** (only for a chat of the Claude app on this PC while QuickJump is on; a submenu with **First free number** on top while one is free, then the numbers 1 to 9 and 0, each with what holds it now, "3 · {name}" or "4 · free"; any number can be picked, and a taken number moves its pin down one; QuickJump shows its usual notice with Undo), or, for a chat that has a number, **Quick access number {n}** (the same submenu, to move it) and **Remove the Quick access number**, **Hide this chat**, **Copy the name** (`Ctrl+C`), **Rename the chat…** (`F2`; it opens WinCraft's rename box with the chat's name now, then renames the chat in the Claude app, also for a chat with no window of its own), **Fork in a terminal** (opens a new terminal that starts a fork of the chat; only for a chat whose session and folder are known), then **Fold its forks** (or **Unfold its forks**, only for a chat with forks), **Move to group** (a list of the other groups) and **New group with this chat**. A fork has no pin and no move. A stand-in has no open and no copy.
- **Always keep** (`K` on the picked chat, or the chat's menu; no notice): a kept chat shows a small grey outline bookmark right after its name (tooltip **Always kept**) and never goes into **Cold chats**, however long it is idle (its status mark and time stay real); **Stop keeping** an old chat and it goes cold at the next refresh. Its note, group, pin, Quick access number and hidden state are never dropped by the 30-day clean-up. When the Claude app archives a kept chat, it stays in its group with a small grey **archived** tag after the bookmark, and the hover panel adds **Always kept · archived in the Claude app** after the project line; a click or `Enter` opens it through the app's link, and if Windows cannot open the link a WinCraft balloon says: ClaudeDeck could not open "{chat name}": the Claude app archived it. Open it from the app's archive. When the app no longer has a kept chat at all, its row stays with its last name and a grey **not found** tag (hover: **Always kept · not found in the Claude app**); a click shows the balloon: ClaudeDeck cannot find "{chat name}" in the Claude app. **Stop keeping** removes that row. An archived or not found chat has no **Show in the Claude app**, no Quick access number items and no **Rename the chat…**. Mini mode shows no bookmark and no tag.
- A note on a chat: a third line under the row, only for a chat with a note, with a small note icon and the text on an amber tint, cut with "…" when too long (the hover panel shows all of it, after the project line). Add or edit it with **Add a note…** or **Edit the note…** in the chat's menu, `N` on the picked chat, or a double-click on the note. A one-line box opens on the row (empty: "A note for this chat"), with **Enter saves · Esc cancels** at its right, then a count such as "34 / 120" once you type; typing stops at 120 characters. `Enter` saves, `Esc` keeps the old note, and `Enter` on an empty box closes it with no change. While the mouse is on the row, a small × at the end of the note removes it; **Remove the note** in the menu does the same. A single click on the note only picks the row. One note per chat (forks too); it stays when the chat goes cold or moves. Mini mode, the Board, News and Stats do not show notes.
- A fork started with **Fork in a terminal** shows as a row while its Windows Terminal window is open: a small terminal icon (a box with `>_`) before its name, under the chat it came from (on its own when that chat is not listed; a server chat's fork has no parent row and sits in **New**). Its name is **Fork of {chat name}**, then the transcript's own title once Claude gives one; a fork of a server chat reads **Runs on {server} in a terminal**. Hover: the second line reads **Fork in a terminal · {folder}**. Click it or press `Enter` to bring the terminal window forward. Right-click: **Open the chat** (brings the terminal forward) and **Copy the name** only. The row goes when the terminal window is closed.
- **Open the chat**, a double-click, a click in the small list and `Enter` on a PC chat that has no window of its own (with **Only open windows** off, or a kept or waiting chat with it on; the chat shows only inside the main Claude window): ClaudeDeck opens the Claude app's own link for the chat, so the main Claude window shows it (and leaves the Chat view for the Code view), then brings that window forward. It presses no button in the app: no sidebar, no folded section, no chat button. If Claude is not running, the link starts it. While it opens, the row's line of text reads: Opening in the Claude app… A second click on the same chat within two seconds is ignored. A chat the app has no link for (one that runs only in a terminal, with no session in the Claude app) is not opened, and a WinCraft balloon says the words: ClaudeDeck cannot open "{chat name}" in the Claude app: it has no chat there. Open it where it runs. If Windows cannot open the link, the balloon says: ClaudeDeck could not show "{chat name}" in the Claude app.
- **Rename the chat…**: a chat with a window of its own is renamed in that window, through the rename button of its header. Any other chat is first shown in the main Claude window with the app's link (the same as **Open the chat**), then renamed through its menu in the app's list. ClaudeDeck presses or types nothing until each check passes: the chat's button in the list is the only one with its exact name (or the selected one) and has the keyboard focus, with the Claude window in front; the menu has an item named exactly Rename; the edit box with the focus holds the chat's name now. When a check fails, ClaudeDeck presses `Esc` once if a menu or box opened, stops, and a WinCraft balloon says the words: ClaudeDeck could not rename "{chat name}" in the Claude app. Rename it there. The name inside WinCraft is set either way. A rename also clears a WindowNamer name the window had, so the Claude app's name is the only one. A chat row of a server or a terminal fork has no rename.
- The submenus of these menus (**Give a Quick access number**, **Move to group**, **Colour**) open to the side when there is room. In a narrow window there is not, so the row shows a `⏵` arrow, and a click opens its items under the row (`⏷`); a second click folds them. Only a picked item closes the menu.
- Right-click a group header: **Rename the group** (`F2`), **Fold the group** (or **Unfold the group**), **Fold all groups**, **Unfold all groups**, **Colour** (**No colour**, **Blue**, **Green**, **Yellow**, **Red**, **Grey**), then **New group**, **Move up** (`Alt+↑`), **Move down** (`Alt+↓`), then **Ungroup (chats go back to their folder)**. A new group is called **New group** and opens for renaming.
- A chat row: the status mark, the name, the branch, **{n} jobs** while background jobs run, the context ring, and the time in the status at the right edge. The context ring (12 px, just before the time; the rings of all rows line up in one column) shows how full the chat's context is, where full is the point where Claude Code compacts the chat: grey under 15%, green to 45%, amber to 75%, red above. A chat whose size is not known yet shows the faint track only. Mini mode has no ring. With **Token mark** on (Settings → ClaudeDeck → **View**, or the gear → **View**), each PC chat that used tokens shows its share: a thin line at the bottom of the row (**Line**), a grey fill behind it (**Fill**), or four small bars at the row's left edge, more lit for a bigger share (**Signal bars**: 1 under 6%, 2 under 12%, 3 under 25%, 4 from 25%). Mini mode shows no mark. Click the row (or pick it with `↑` `↓` and press `Enter`) to bring the chat's window to the front; a chat with no open window does nothing. `↑` `↓` also pick group headers and the **Cold chats** header; `Enter` or `Space` on one folds or unfolds it.
- The line of text under the name (when **A line of text (the question, or what it does)** is on): the question when the chat asks you; **Waits for your OK to {run a command, read a file, edit a file, …}** (or **Waits for your OK**) when it needs approval; what it does while it works (**Running a command**, **Reading a file**, **Editing a file**, **Searching the files**, **Running a subagent**, **Looking on the web**, **Updating its plan**, **Using a skill**, **Using a connector**, **Asking you**, **Using {tool}**, **Using a tool** for a tool with an odd name, or **Thinking**); the first sentence of its last reply when done, or **Last: {sentence}** when idle or running background jobs; **You stopped it**; the error, or **The last request failed**; **WinCraft cannot read this chat's state** for an unknown status. A folded chat whose fork is the most urgent reads **A fork needs approval** and the fork's own line after a colon (also **A fork asks you**, **A fork is done**, **A fork works**, **A fork runs jobs**, **A fork is idle**, **A fork was stopped**, **A fork failed**).
- Rest the mouse on a chat for half a second: a panel shows **{name} · {status} · {time}** (status words: **needs approval**, **asks you**, **done, not seen**, **working**, **background**, **idle**, **stopped**, **failed**, **unknown**), then **{project} · {branch}**, then the ring and **Context {n}k of {n}k ({n}%)** (with **· compacted 1 time** or **· compacted {n} times** after a compaction; **Context size not known yet** before the size is known), then, while **Token mark** is on and the chat used tokens in that time, **{n}% of the last 7 days** or **{n}% of today**, then the full question or last reply, and **No open window** when the chat has no window.
- Forks hang under their chat with tree lines. The small arrow before a chat folds its forks; folded, the row shows the most urgent mark of the family and **{n} forks**. A grey dashed stand-in **{title} · archived** (or **Chat not found**) holds forks whose chat is gone; click it to fold them.
- The cold area at the end holds the chats idle for longer than **Cold after (hours)**, 48 hours by default (when **Fold idle chats** is on; off, there is no cold area). It starts after a thicker line and has a darker background. Its header: the fold arrow, the snowflake mark, **Cold chats** in blue, and at the right the count and how long they have been idle, "3 chats · 2 – 4 days" ("1 chat · 3 days" for one, "4 chats · 2 days" when all are idle as long; the days are whole days, so with 48 hours the smallest is 2). The cold chats' names are grey. Click the header to list them under it or fold them away; or pick it with `↑` `↓`: `←` folds, `→` opens, `Space` or `Enter` does either. It is folded the first time and stays as you left it after a restart. Drag a chat from under it onto a group to put it there; it shows in that group for the **Cold after (hours)** time.
- **Only open windows** on: the list shows the chats with a window of their own, the chats marked **Always keep**, and the chats that ask you or need approval (they leave once answered). The header's counts and the tray count follow the same rule. A listed PC chat with no window of its own shows a small grey crossed-out window after its name (and after the bookmark), with the tooltip "No window of its own. A click opens it in the main Claude window."; not in mini mode, not on server chats or forks in a terminal, and not while **Only open windows** is off.
- The line **Add a chat… ({n} not shown)** at the end, right before the hidden chats' line (only while **Only open windows** is on and some chats are not shown): a click, or `Enter` or `Space` while it is picked (`↑` `↓` reach it), lists under it, dimmed and newest first, the chats that are not shown now (not hidden chats, not forks in a terminal, not server chats). A click, `Enter` or `K` on one marks it **Always keep**, so it moves up into its group; it does not open the chat. The line is folded again each time the window opens.
- The line **{n} hidden chats** at the very end (only when a chat is hidden): click it to list the hidden chats under it, dimmed. Right-click one for **Show this chat**. Hiding changes only ClaudeDeck's list, never the chat itself.
- Server lines (only when **Servers (ssh names)** lists servers), under the PC chats, one short line per server in the setting's order: a server icon (grey when the server answers, lighter when not), the name without a leading `rde` (`rdehome2` is **home2**), a round dot (green online, grey offline), and at the right the counts of its chats: **1 waits for you** (or **{n} wait for you**, in the colour of the Asks mark) and **{n} working**; **No chat working** when none waits or works, **No Claude chats**, **Checking…** before the first answer, or **Offline · last seen {time} ago**. While PC chats wait on an online server, **1 PC chat waits** (or **{n} PC chats wait**) comes first, in the blue of the Waits mark. While jobs that PC chats started run on an online server, **{n} jobs from {m} PC chats · CPU {n}%** (**1 job from 1 PC chat**) takes the place of **No chat working** or **No Claude chats**, or comes after the counts with " · ". It has no fold arrow, no colour and no menu: its name comes from the setting. Click it, or press `Enter` on it, to open the **Servers** tab at that server's card (unfolded). Rest the mouse on it: **{server} · online · checked {time} ago**, how many chats in each status, CPU and RAM with the GB used, the health lines **Up {time}** (with **Restart needed** when the server asks for one), **Disk {n} GB free of {n} GB** and **Busiest: {name} {n}%**, and **{n} PC chat waits on {server}:** (or **{n} PC chats wait**) with each waiting PC chat and its time, then **Work from the PC:** with one line per job: {chat's name or "{repo} chats"} · {job} · {run time}. Under the line, only the server's chats that wait for you (they need approval or ask a question) are ordinary rows; hidden ones stay hidden. All its chats are on the **Servers** tab. Offline, the rows keep their last state, drawn see-through. Click a server chat to open Windows Terminal with ssh in its folder (a console window when Windows Terminal is missing). The arrow keys reach the server lines and chats after the PC chats: `Enter` on a server chat opens a terminal in its folder, and `Ctrl+C` copies the name. Right-click a server chat: **Open a terminal there** (`Enter`), **Pin to the top** (or **Unpin**), **Always keep** (or **Stop keeping**; `K` on the picked server chat does the same), **Hide this chat** (or **Show this chat**), **Copy the name** (`Ctrl+C`), then **Copy the folder path**. A kept server chat shows the bookmark, is read from its server however long ago it was written, and never folds into the server's cold chats. **Fork in a terminal** comes right after **Open a terminal there**; it opens ssh with a fork of the chat and Remote Control on, and is missing for a Remote Control service with no chat yet.
- The status **waits on a server** (the server icon, in the working colour) for a PC chat whose open tool call is a foreground ssh command to a listed server. Its line: **Waits on {server}** and what the command runs there; its hover panel: {name} · waits on a server · {time}, **The chat is blocked until this command ends.** and the command (at most 120 characters). With **Shapes and words** the word is **Waits**.
- The status **job on a server** (the same server icon as a thin outline with hollow dots, in the working colour; it pulses slowly while the job uses over 5% CPU and animations are on) for a PC chat whose turn is over while a job it started still runs on a listed server. It takes the place of **Idle** only. Its line: **Runs on {server}: {job} · {run time}** ("Runs on home2: tools.archive write · 1 h 48 m"), or **Runs {n} jobs on {server}, {server}**; its hover panel: {name} · job on {server} · {time}, then each job: {server} · {job} · {run time} · CPU {n}% · RAM {n} GB and its command (at most 120 characters). With **Shapes and words** the word is **Job**. A job linked only by its folder (no ssh call of a chat named it) marks no chat: it shows on the server line and the **Servers** tab only.
- Same repo in two places: when two chats that work (or wait on a server) have folders of the same repo, on this PC or on servers, each row's line starts with **Also busy on {place}** (a server's name, or **this PC**), and its hover panel starts with **Two chats work on this repo at the same time. Their changes can conflict.**
- Empty: **No Claude chats yet.** **Chats show here when Claude Code runs.** With **Only open windows** on and no chat window open (for example after the Claude app restarted), the Chats tab shows all chats under a slim blue line with an info icon and no button: **No chat windows are open. Showing all chats.** The list goes back to only open windows by itself as soon as a chat window opens; the setting stays on, and the header shows no sign. In mini mode the same note is a small blue info icon under the arrow to the full list, with that text as its tooltip. **No chat has a window open.** shows only when chats exist but none of them is listed (all hidden).

## ClaudeDeck: the Waits for you tab
Opened by: the **Waits for you** tab under ClaudeDeck's header (the second tab, right after **Chats**), or `Ctrl+Tab` in the window. The window still opens on **Chats**, and `Ctrl+F` still goes to **Chats** first.
- What it lists: every PC chat that needs approval, asks you, or has a reply you have not opened (**Done**), wherever it sits on **Chats**: in a folded group, under **Cold chats**, or as a fork under a folded chat. Hidden chats are left out. It ignores **Only open windows**: a waiting chat whose window you closed still shows here, and a click opens it again. After them, the server chats that need approval or ask you (only when **Servers (ssh names)** lists servers), without the server lines.
- Order: needs approval first, then asks you, then done; in each, the chat that has waited longest first. Server chats come after the PC chats, in the same order.
- The count on the tab: how many chats it lists, in the amber colour of the **Asks** mark; no count at 0.
- One flat list: no group headers, no fold arrows, no tree lines, and no drag (`Alt+↑` and `Alt+↓` move nothing here). Each row is the row of **Chats** (mark, text line, time, project and branch, token mark, Quick access number, note), with the same click, right-click menu and keys (`↑` `↓` `Home` `End` `Enter` `1`–`9` `N` `K` `Ctrl+C`). A server chat shows its server first in the grey tag after its name, "home2 · main" (only while **Project and branch** is on), and a click opens a terminal there, as on **Chats**. Opening a **Done** chat makes it seen, so it leaves the list.
- **Recently handled**, at the bottom of the tab under a header with the line across its top and a count at the right (shown only while it has chats): every chat that left the waiting list since WinCraft started, for any reason (you opened or answered it, or it changed), newest first; PC and server chats; never hidden chats. At most 10; the oldest drops off. A chat that waits again goes back up to the waiting list. Its rows are the rows of **Chats** with their live mark and time, and the same click, right-click menu and keys. `↑` `↓` `Home` `End` go on from the waiting chats into it.
- Take a chat out of **Recently handled**: rest the mouse on its row and click the × at the right of the row (tooltip **Remove from Recently handled**), or pick the row with the keys and press `Delete`. The chat itself is not changed. The count on the tab never counts these chats.
- A chat whose question or approval WinCraft holds (**Answer from the card**): its row unfolds to the same answer controls as the card, right under the row: the question and **1 of 3** for several, the options (check boxes when you may tick several; what each one means shows in grey under it, or only while the mouse rests on it when the window is very narrow), the field **Other: type your own answer**, **Back**, **Next**, **Send** or **Send all**, the countdown "Goes to the app in 1:40" and the link **Answer in the app**. An approval shows the tool, the command (red, with "This command can delete or overwrite things." for a risky one), **Deny** and **Allow once** (a risky one asks **Allow anyway?** first). A held chat ClaudeDeck does not list gets its controls at the top, under "{chat name} asks you". While you type in **Other**, the list's keys wait. An answer here closes the card, and the row folds again.
- Empty: **Nothing waits for you.** **Chats that ask you, need your OK or have a reply you have not opened show here.** When nothing waits but **Recently handled** has chats, only **Nothing waits for you.** shows, as a line above it.

## ClaudeDeck: the card when a chat needs you
Shown by itself (only while **Notify when a chat needs you** is on, Settings → ClaudeDeck) when a chat gets **Asks you** or **Needs approval**: Claude app, terminal and server chats. It sits above the taskbar at the bottom right of the main monitor, 360 px wide, and never takes the keyboard.
- First line: the amber WinCraft tile, "WinCraft · ClaudeDeck", and a × at the right.
- Then the chat's status mark and, in semibold, "{chat name} asks you" or "{chat name} needs your approval"; under it the question or the command to approve, cut after two lines.
- Bottom right: the amber button **Open**. Bottom left, only while other chats also wait: "1 more chat needs you" or "{n} more chats need you".
- A click on **Open** or anywhere else on the card: opens the chat as `Enter` on its row does (its own window, else the main Claude window shows it; a server chat opens a terminal on its server), and the card closes.
- A click on the "more" words: opens ClaudeDeck with the chat that has waited longest of the others picked; the card closes.
- ×: closes the card; the chat keeps its mark and the tray count.
- The card stays until it is clicked or closed, until the chat no longer waits, or until the chat's own window comes to the front. While the mouse rests on it, it gets an amber rim and nothing changes under it.
- No card: when the chat's own window is in front, for a question that already had a card, while Windows asks for quiet (a full-screen app or game, presentation mode, quiet time, or Settings → System → Notifications off), for a wait that began before WinCraft started (or in its first 10 seconds), and while ClaudeDeck reads no chats (its window closed with **Live in the tray (no taskbar button)** off).
- Keyboard: the palette command and hotkey **ClaudeDeck: Open the chat that needs you** (no keys until you set some, Settings → Hotkeys).

### The answer card (a held question or approval)
Shown instead of the card above, only for a chat on this PC, while **Answer from the card** is on, the hook is connected with a long enough timeout, and neither the chat's own window nor any window of the Claude app is in front (the app greys a held question out, so with the app in front the question goes to it as before). WinCraft's hook keeps the chat waiting for up to **Hold a question on the card (seconds)**; then the question goes to the app as before. Same place, 560 px wide; it gets taller with the question, up to 70% of the screen's height above the taskbar. Past that, the question and its options (or the command) scroll inside the card: the mouse wheel scrolls them, the keys scroll to the option they are on, and a thin bar at the right shows where you are. The header and the buttons stay in place.
- First line: the amber WinCraft tile, "WinCraft · ClaudeDeck", and a ×. Then the status mark, "{chat name} asks you" or "{chat name} needs your approval", and **1 of 3** at the right for several questions.
- A question: its text, one row per option, and the row **Other: type your own answer**. One question with one choice: a click on an option sends it at once. Check boxes (several allowed): tick them, then **Send**. Several questions: a pick moves to the next one; **Back** goes back; the last one has **Send all**, which sends every answer at once. A click on **Other** gives the card the keyboard: type, then `Enter`. Each option shows what it means in grey under its label, always; long questions, labels and meanings wrap.
- An approval: the tool ("Bash"), the command (red, with "This command can delete or overwrite things." under it for `rm`, `del`, `Remove-Item`, `rmdir`, `git push --force`, `git reset --hard`, `git clean`, `DROP`, `TRUNCATE`, `format`, `mkfs`, `dd` and the like), **Deny** and **Allow once**. On a risky command the first click on **Allow once** turns it red: **Allow anyway?**; a second click allows. There is no "always allow".
- Bottom: "Goes to the app in 1:40" (counts down each second) and the link **Answer in the app** (the question goes to the app now, and the chat opens as `Enter` on its row does). The Claude app shows the question at the same time but greys it out until the question goes to it.
- × : the question goes to the app now; the card closes.
- Switching to the Claude app (any of its windows comes to the front) while a question waits: the question goes to the app at once, so the app's own form can be used, and the card closes with nothing else shown. Every question WinCraft holds goes to the app then. The card taking the keyboard (`Win+Alt+U` or a click on **Other**) does not count.
- When it ends another way: the time ran out (the card closes and the normal card **Open** may follow), the question was answered in the app ("Answered in the app", 3 seconds), or an answer came too late ("Too late: the question went to the app", 3 seconds).
- Keyboard: `Win+Alt+U` (**ClaudeDeck: Answer on the card**) gives the card the keyboard; the card gets an amber rim, numbers before the options and the line "Keys: 1-3 pick, 4 your own words, Tab moves, Enter sends, Esc gives the keyboard back" ("tick" for check boxes; "Keys: 1 Allow once, 2 Deny, Tab moves, Enter presses, Esc gives the keyboard back" for an approval). `1`–`9` pick or tick, the number after the options starts **Other**, a letter starts **Other** too, `Space` ticks, `Tab` / `↓` and `Shift+Tab` / `↑` move, `Enter` presses or sends, `Esc` gives the keyboard back to the window that had it.

## ClaudeDeck: the News tab
Opened by: the **News** tab under ClaudeDeck's header, `Ctrl+Tab` in the window, or the count under **Full list** in mini mode.
- What it lists, top to bottom: **Waits for you** (the chats that need approval or ask you, each with its question and its replies of the day); **Last 24 hours** (the replies the other chats finished in the last 24 hours); **Older** (each chat's latest reply older than 24 hours; folded at first). In each group, one block per chat, the chat with the newest reply first. Each group line has a fold arrow and a count of its chats; click it to fold or unfold. Server chats are in it too, with the server icon and the server's name.
- A block line: a fold arrow, the chat's status mark, its name in bold, the project, the server, and at the right an amber count of its unseen replies (none when 0). Click the arrow to collapse the chat to its block line, read or unread (the count stays, nothing counts as seen); click it again to bring its replies back. The arrow points down while any reply shows and right while the chat is collapsed. Click anywhere else on the block line to open the chat, the same as **Open the chat**; all its replies then count as seen.
- Under it, the replies: an amber dot while a reply is unseen (its tooltip: **Not seen yet**), one or two lines of text, and the time at the right. A reply is unseen when it finished after you last opened the chat in the Claude app and you have not opened it here. A server chat's reply is unseen until you open it here.
- A folded chat lists its unseen replies, or only its newest reply when all are seen. The others fold into an amber line **{n} earlier replies** (**1 earlier reply**); click it to show them all. A chat stays unfolded or collapsed until it gets a new reply; then it shows its unseen replies again.
- Click a reply to open it in place: it shows the whole reply and counts as seen. A long reply is cut after 11 lines with **Show all · {n} lines**; click it for the rest. **Open the chat** (or `Enter`, or a double-click) opens the chat the way the Chats tab does: its window, the chat in the Claude app, or a terminal on its server. A second click on the reply closes it.
- At the right of the **Last 24 hours** line: the switch **Only unseen** (hides the replies you have seen, and a chat left with none; the chats that wait stay) and **Mark all seen** (every reply counts as seen, without opening the chats).
- Keyboard: `↑` `↓` move over the group lines, the block lines and the replies (not the **{n} earlier replies** line), `Home` `End` go to the first and the last, `Esc` gives the keyboard back as on the Chats tab. On a group line: `→` unfolds, `←` folds, `Enter` or `Space` does both. On a block line: `→` opens the chat one step (collapsed, then its unseen replies, then all replies), `←` collapses it, `Space` does what the arrow does, `Enter` opens the chat. Collapsing a chat closes its open reply and moves the keyboard to its block line. On a reply: `Space` or `→` opens it in place, `←` closes it, `Enter` opens the chat. The digits `1`–`9` work only on the **Chats** tab.
- Empty: "No replies in the last 24 hours. Each reply a chat finishes shows here." The chats that wait still show.
- Which replies were read here is kept for 7 days in `claude_deck.news.json`, next to ClaudeDeck's list file.

## ClaudeDeck: the Servers tab
Opened by: the **Servers** tab under ClaudeDeck's header (only while **Servers (ssh names)** lists servers), `Ctrl+Tab` in the window, or a click (or `Enter`) on a server line of the **Chats** tab. It only reads the servers every 30 s, while ClaudeDeck's window is open or hidden in the tray; nothing on a server is changed.
- The tab's red count: one per offline server, per failed or restarting service or container (not a unit a PC chat started: a failed job is no server problem), and per `claude` process with no chat. No count when there is no problem. Rest the mouse on the tab for the list ("home2 is offline", "home2: nginx.service failed", "home2: a claude process with no chat (PID 1234)").
- One card per server, in the setting's order. The header: a fold arrow, the server icon, the name (**home2**), the online dot, and at the right **CPU {n}% · RAM {n}% · Disk {n} GB free · Up {time}**, then **Restart needed** in amber when the server asks for one. Before the first answer **Checking…**; offline **Offline · last seen {time} ago**, and the card's rows keep their last data, drawn see-through. Click the header to fold or unfold the card. Rest the mouse on it for the same panel as on the server line. Right-click it: **Open a terminal there** (`Enter`, in the server's home folder) and **Copy the name** (`Ctrl+C`, the ssh name).
- Under the header, the sections, each left out when it has nothing to show:
  - **Work from the PC** (first): the jobs PC chats started on the server that still run, then, greyed, those that ended in the last 24 h. A row: the chat's name (or **{repo} chats** when only the job's `~/projects/<repo>` folder names its chats), the job's name (its unit without `.service`, or what it runs, like "tools.archive write"), and at the right the run time, CPU % and RAM ("1 h 48 m · 2.4% · 2.6 GB"); an ended one **ran {time} · ended well**, **ran {time} · failed (exit {n})**, **stopped** or **ended**. Rest the mouse for the command, the folder and the PID. Click it, or press `Enter` on it, to go to its chat on the **Chats** tab (picked). Right-click: **Show the chat** (`Enter`), **Copy the command line** (`Ctrl+C`) and **Copy the PID** (not for a background ssh command).
  - **Chats**: all the server's chats as on the Chats tab before: Remote Control chats and chats active in the last 24 h, or in the last **Cold after (hours)** when that is longer; idle for longer than **Cold after (hours)** fold under a **Cold chats** header that looks like the one on the **Chats** tab ("2 chats · 2 – 4 days"), hidden ones into **{n} hidden chats**. The same click (a terminal in its folder) and the same right-click menu as a server chat on the **Chats** tab.
  - **Claude processes**: every running `claude` process: the name of the chat in the same folder, or **No chat (orphan)** in red; the folder's last part; at the right CPU %, RAM and run time ("12.5% · 200 MB · 1 h").
  - **Busiest**: the five processes with the most CPU, any kind: the name, **PID {n}**, CPU % and RAM.
  - **Services**: failed systemd services (system or user), the user's own services (from `~/.config/systemd/user`, and system services that run as the user), and every Docker container. A stopped systemd service is left out (most are timer jobs that finished). A dot (green running, grey stopped, red failed, amber restarting), the name, **system**, **user** or **Docker**, and at the right **running**, **stopped**, **failed** or **restarting** (a container adds its Docker status, like "Up 3 days"). Problems come first.
- Rest the mouse on a process for its PID, folder and command line. Right-click a process: **Copy the command line** (`Ctrl+C`) and **Copy the PID**. Right-click a service: **Copy the name** (`Ctrl+C`).
- Keyboard: `↑` `↓` move over the card headers and the rows (not the section titles), `Home` `End` go to the first and the last, `Esc` gives the keyboard back. On a header: `←` folds the card, `→` unfolds it, `Space` does either, `Enter` opens a terminal in the server's home folder. On a row, `←` goes to its card's header. On a chat, `Enter` opens a terminal in its folder; on the **Cold chats** header or the hidden chats' line, `Enter` or `Space` folds and unfolds it; on a job from the PC, `Enter` goes to its chat on the **Chats** tab. `Ctrl+C` copies the name: the server's, the chat's or the service's, or a process's or a job's command line.

## ClaudeDeck: the Stats tab
Opened by: the **Stats** tab under ClaudeDeck's header (always the last tab), or `Ctrl+Tab` in the window. Two buttons at the top: **Today** and **7 days** (the default); `Left` picks **Today**, `Right` picks **7 days**. Under them the line "Bars weigh each token by its model's API price.", then the sections **Top chats** (10 bars: the chat's name, at the right its tokens and share, such as 41.2M tokens · 31%; each bar is cut into its models in the colours of **Models** (Opus the accent colour, Sonnet green, Haiku amber), with one line under the list naming the models; a click opens the chat; the tooltip has the raw counts, **Subagents: {n}%**, **Cache read: {n}% of the tokens**, **Context now: {n}**, and for an unknown model **Other model: counted at the Sonnet price**), **Groups** (bars by ClaudeDeck group; chats in none are **Not in a group**), **Days** (7 days only: a column per day, labelled **Mon** … **Sun** and **Today**), **Models** (one bar cut by model, then a line per model: its name, such as Opus 5.5, and its share) and **Busiest hours** (24 columns, labelled 0, 6, 12, 18; the tooltip says the hour and its share, such as 14:00–15:00: 12%). A chat not in ClaudeDeck's list shows as **{project folder} (not listed)**. While the first count runs: **Counting… {n} of {m} files**. With nothing in the time: **No Claude Code chats in this time yet.**

## Bitwarden: the unlock box
Opened by: `Enter` on **Unlock Bitwarden** in the palette (behind `bw `). A small window titled **WinCraft · Unlock Bitwarden**, on top of other windows.
- **Master password**: the label over a masked box; typing goes there at once.
- **Unlock** (or `Enter`): runs `bw unlock`; the line under the box says **Unlocking...** meanwhile. A wrong password keeps the box open with **Wrong master password.** in red. When it works, the box closes and the palette opens again on `bw `.
- **Cancel** (or `Esc`, or the close button): closes the box. Both buttons are greyed while `bw unlock` runs.
- The vault locks again when Windows locks, when WinCraft quits, when Bitwarden is switched off, and with **Bitwarden: Lock**.

## Bitwarden: the Show window
Opened by: **Show** in the inspector of a card, a secure note or a login with notes, in the palette behind `bw ` (select the row, press `→`, pick **Show**, press `Enter`). A small window titled **WinCraft · {item name}**, on top of other windows.
- A card shows **Card number**, **Expiry**, **Security code**, **Cardholder name** and, when it has them, **Notes**; a note or a login shows **Notes**, after the card fields found in its notes (as in the palette) when it has a card number there. Empty fields are left out. Each value can be selected with the mouse.
- **Copy** beside each field copies it like the palette does: kept out of clipboard history, cleared after **Clear the clipboard after (seconds)**, with the same balloon ("Card number copied. WinCraft clears it in 30 seconds.").
- The line at the bottom counts down, **Closes in {n} seconds**, from 60; the window closes by itself at 0.
- **Close** (or `Esc`, or the close button) closes it at once. It also closes when the vault locks.
- Keys: the first **Copy** is chosen when the window opens. `↓` or `Tab` moves to the next button, `↑` or `Shift+Tab` to the one before (**Close** is the last); a ring shows the chosen button once you move. `Enter` or `Space` presses it.

## Notices
Opened by: they show by themselves above the taskbar after a change. They take the mouse but never the keyboard.
- **Undo**: the button on QuickJump and QuickActions notices (`Ctrl+Z` works while the notice shows).
- **Put back**: the button on the LayoutKeeper offer "{app} restarted. Put its {n} windows back in order?" (apps that restart together share one notice: "{app} and {app} restarted. Put their {n} windows back in order?"); only when **Offer to put windows back after an app restarts** is on.
- **Put back**: also the button on the LayoutKeeper offer "WinCraft started after you signed in. Put your windows back where they were?" (with "Or press Win+Alt+L"). It shows for 60 s, longer while the mouse is on it, when the first WinCraft start since sign-in did not come from the sign-in task right after sign-in (started by hand, or the task ran more than 15 minutes late); only when **Restore on start** is on and a layout is saved. Put back restores the whole saved layout, as after sign-in; nothing moves until the click. Only the start by the sign-in task within 15 minutes of sign-in restores by itself.
- **Layout saved: {n} windows in {m} apps.**: LayoutKeeper, after `Win+Alt+J` or Settings → Layout → **Save now**.
- **WinCraft · Putting your windows back — please wait**: the restore progress notice, when **Show restore progress** is on.

## Hotkeys
Defaults. Every one can be changed in Settings → Hotkeys.

| Action | Default | Change it in |
|---|---|---|
| **Open palette** | `Win+Alt+P` | Settings → General → **Palette hotkey** |
| **Restore layout** | `Win+Alt+L` | Settings → Hotkeys |
| **Save layout now** | `Win+Alt+J` | Settings → Hotkeys |
| **Move window left in taskbar** | `Win+Alt+[` | Settings → Hotkeys |
| **Move window right in taskbar** | `Win+Alt+]` | Settings → Hotkeys |
| **WindowDeck: Open** | `Win+Alt+A` | Settings → Hotkeys |
| **Jump to a pinned window** | `` Win+` `` | Settings → Hotkeys |
| **Pin this window…** | none | Settings → Hotkeys |
| **Rename the active window** | `Win+Alt+E` | Settings → Hotkeys |
| **Open shortcut manager** | `Win+Alt+S` | Settings → Hotkeys |
| **Open ClaudeDeck** | `Win+Alt+X` | Settings → Hotkeys |
| **ClaudeDeck mini mode** | none | Settings → Hotkeys |
| **ClaudeDeck: Token mark on or off** | `Win+Alt+Shift+T` | Settings → Hotkeys |
| **ClaudeDeck: Token mark, today or 7 days** | none | Settings → Hotkeys |
| **ClaudeDeck: Open the chat that needs you** | none | Settings → Hotkeys |
| **ClaudeDeck: Answer on the card** | `Win+Alt+U` | Settings → Hotkeys |
| **Cover the monitor** (also **Cover left monitor**, **Cover right monitor**, **Cover monitor 2**, **Cover monitor 3**) | `Win+Alt+F1`, `F2`, `F3` | Settings → Hotkeys |
| **Turn the monitor off** (also **Turn left monitor off**, **Turn right monitor off**, **Turn monitor 2 off**, **Turn monitor 3 off**) | `Win+Alt+Shift+F1`, `F2`, `F3` | Settings → Hotkeys |
| **Wake all monitors** | `Win+Alt+F12` | Settings → Hotkeys |
| **Bitwarden: Search** | `Win+Alt+Q` | Settings → Hotkeys |
| QuickActions, LanguageIndicator | none | Settings → Hotkeys |
