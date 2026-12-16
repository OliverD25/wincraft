# Bitwarden

Search your Bitwarden vault in the WinCraft palette, and copy a password, a
username, a 2FA code, a note or a card's number without opening the
Bitwarden app.

WinCraft talks to the official Bitwarden CLI, `bw`. Install it and sign in
once yourself; WinCraft never installs it and never signs in for you:

1. `winget install Bitwarden.CLI` (or `npm install -g @bitwarden/cli`).
2. `bw login` in a terminal.

## Searching

Press `Win+Alt+Q` (**Bitwarden: Search**), or type `bw` and a space in the
palette. Only text after `bw ` searches the vault; vault items never show
in a normal search. Logins, secure notes and cards are listed; identities
are not.

- Type several words in any order: every word must match somewhere in the
  name, the username, the site's address, the folder or the notes.
  `bw ann github` finds the GitHub login of ann.
- A word of 4 letters or more may have one typo (a wrong, missing, extra or
  swapped letter). Such rows sort below rows that matched without one.
- A match in the name ranks first, then the username and the site, then
  the folder, then the notes. In the notes a word must appear whole, not as
  scattered letters.

### Logins

Each row shows the item's name, and under it the username and the site.

| Key | What it does |
|---|---|
| `Enter` | **Copy password** (**Copy notes** for a login with notes and no password) |
| `Shift+Enter` | **Copy username** |
| `Ctrl+Enter` | **Copy 2FA code** (only on items with a 2FA code) |
| `Tab` | **Open site** in your browser (only http and https addresses) |
| `Ctrl+O` | **Show** (only on logins with notes) |
| `→`, then pick | **Copy notes** (only on logins with a password and notes) |

### Secure notes

The second line reads "Secure note". `Enter` is **Copy notes**; `Ctrl+O`
is **Show**, which opens the note in a small window.

### Cards

The second line is the brand and the last four digits, for example
"Visa · •••• 4242". The full number and the code never show in the
palette.

| Key | What it does |
|---|---|
| `Enter` | **Copy card number** |
| `Ctrl+O` | **Show** |
| `→`, then pick | **Copy expiry** (MM/YYYY), **Copy security code**, **Copy cardholder name**, **Copy notes** (with notes) |

### A card kept in notes

A login or a secure note whose notes hold a card number (13 to 19 digits,
with spaces or dashes or none, that pass the card check sum) gets "Card in
notes · •••• 4242" at the end of its second line. `Enter` is **Copy card
number** on a secure note or a login with no password; a login with a
password keeps **Copy password** on `Enter` and puts **Copy card number**
first after `→`. After `→` come **Copy expiry**, **Copy security code** and
**Copy cardholder name**, each only when the notes hold it, then **Copy
notes**. `Ctrl+O` is **Show**. The Show window lists the same fields
before the notes.

What WinCraft reads in the notes:

- the expiry: MM/YY, MM/YYYY, MM-YY, MM.YY or MM-YYYY, copied as MM/YYYY;
  a full date such as 12.05.2024 is not an expiry;
- the security code: 3 or 4 digits after CVV, CVC, CVV2, CVC2, CID, CSC,
  "code", "security code" or "код" (any case, with or without `:`), but
  not after "PIN code"; with no label, the only 3-digit group outside the
  number and the expiry;
- the cardholder's name: the rest of a line that starts with Name, Holder,
  Cardholder, "Ім'я" or "Власник".

Nothing of this is kept: WinCraft reads the notes again when it draws the
row, copies a field or opens the Show window.

### Copies

Everything copied except a username is kept out of Windows clipboard
history and cloud sync, and WinCraft clears it after 30 seconds (the
setting **Clear the clipboard after (seconds)**). It clears it only if it
is still on the clipboard: anything you copied since stays.

### The Show window

**Show** opens a small window titled "WinCraft · {item name}" with a
card's number, expiry, security code and cardholder name, or the notes
(after the card fields found in them, see "A card kept in notes").
Each value can be selected, and each has a **Copy** button that copies it
the same way. The window counts down and closes by itself after 60
seconds; `Esc` or **Close** closes it at once, and it closes when the
vault locks. The keyboard reaches every button: `↓`/`Tab` and
`↑`/`Shift+Tab` move between them (the first **Copy** is chosen at the
start), and `Enter` or `Space` presses the chosen one.

## Locked, signed out or not installed

Instead of items, the palette shows one row:

- **Bitwarden CLI is not installed**: `Enter` copies
  `winget install Bitwarden.CLI`. If `bw` is in an unusual place, set
  **Path to bw.exe**.
- **Sign in to Bitwarden first**: `Enter` copies `bw login`; run it in a
  terminal.
- **Unlock Bitwarden**: `Enter` opens a small WinCraft box for your master
  password. A wrong password keeps the box open with "Wrong master
  password."

## Locking

The setting **Lock the vault** says when WinCraft locks Bitwarden again:

- **After a day** (the default) or **After a week**: the vault stays
  unlocked through Windows locks and through WinCraft restarts and
  updates. It locks when that time has passed since you unlocked it.
  WinCraft checks when you open the palette and about once an hour, and
  says so in a notice.
- **When Windows locks**: the old way. The vault locks when Windows locks
  (`Win+L`, or the screen locks by itself) and when WinCraft quits.

With every choice, the vault also locks with the palette command
**Bitwarden: Lock** and when you switch this plugin off. Locking forgets the
session key and the items and runs `bw lock`.

### The session file

With **After a day** or **After a week**, WinCraft saves the session key and
the time you unlocked in
`%LOCALAPPDATA%\WinCraft\plugins\bitwarden.session`, so the vault is still
unlocked after a restart. The file is encrypted with Windows (DPAPI): only
your Windows user on this PC can read it. It never holds your master
password. At start, WinCraft asks `bw status` whether the saved key still
unlocks the vault before it reads any item; if not, it deletes the file.
WinCraft deletes the file when you lock, when the time runs out, when you
switch this plugin off, and when you choose **When Windows locks**.

**Bitwarden: Sync vault** asks Bitwarden for changes and reads the items
again (only while unlocked).

## What WinCraft keeps

- The session key `bw unlock` gives, in memory, and in the encrypted
  session file with **After a day** or **After a week** (see "The session
  file"). It reaches `bw` through the `BW_SESSION` variable of that one
  run, never as an argument.
- The master password goes to `bw unlock` through a variable set only for
  that run, and is overwritten in memory right after.
- From the vault list: each item's id, name, kind, folder name, notes,
  and for a login its username, first address and whether it has a
  password and a 2FA code; for a card only its brand and last four digits.
  Never a password, a 2FA secret, a full card number, an expiry or a
  security code. The notes are kept so the search can read them, and are
  overwritten when the vault locks.
- A card's full number, expiry, code and name are read with
  `bw get item` only when you copy or show one, and overwritten in memory
  right after (or when the Show window closes).
- Nothing else in a file, and nothing in a setting or the log. Vault searches are left out of
  the detailed log.
