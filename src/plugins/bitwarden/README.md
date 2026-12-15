# Bitwarden

Search your Bitwarden vault in the WinCraft palette, and copy a password, a
username or a 2FA code without opening the Bitwarden app.

WinCraft talks to the official Bitwarden CLI, `bw`. Install it and sign in
once yourself; WinCraft never installs it and never signs in for you:

1. `winget install Bitwarden.CLI` (or `npm install -g @bitwarden/cli`).
2. `bw login` in a terminal.

## Searching

Press `Win+Alt+V` (**Bitwarden: Search**), or type `bw` and a space in the
palette. Only text after `bw ` searches the vault; vault items never show
in a normal search. The palette matches the name, the username and the
site's address. Each row shows the item's name, and under it the username
and the site.

| Key | What it does |
|---|---|
| `Enter` | **Copy password** |
| `Shift+Enter` | **Copy username** |
| `Ctrl+Enter` | **Copy 2FA code** (only on items with a 2FA code) |
| `Tab` | **Open site** in your browser (only http and https addresses) |

A copied password or 2FA code is kept out of Windows clipboard history and
cloud sync, and WinCraft clears it after 30 seconds (the setting **Clear
the clipboard after (seconds)**). It clears it only if it is still on the
clipboard: anything you copied since stays.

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

WinCraft keeps the vault unlocked until one of these, and then forgets the
session key and the items and runs `bw lock`:

- Windows locks (`Win+L`, or the screen locks by itself).
- WinCraft quits, or this plugin is switched off.
- The palette command **Bitwarden: Lock**.

**Bitwarden: Sync vault** asks Bitwarden for changes and reads the items
again (only while unlocked).

## What WinCraft keeps

- The session key `bw unlock` gives, in memory only. It reaches `bw`
  through the `BW_SESSION` variable of that one run, never as an argument.
- The master password goes to `bw unlock` through a variable set only for
  that run, and is overwritten in memory right after.
- From the vault list: each login's id, name, username, first address and
  whether it has a 2FA code. Never a password, a note or a 2FA secret.
- Nothing in a file, a setting or the log. Vault searches are left out of
  the detailed log.
