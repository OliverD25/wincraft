# Fleet: Project Constitution (draft)

> **Status: draft, not adopted.** Written on 2026-12-22 from the creator's
> answers, and changed the same day: "Fast" and "Yours to extend" are new. It
> counts only after the creator approves the text. Until then the
> WinCraft [Constitution](../../CONSTITUTION.md) also guides Fleet's code.

## Main goal

"One small app that shows all your coding agents, wherever they run, and which
one needs you now: fast, and yours to extend with plugins your own agent can
write."

Every feature, design and code decision must fit this goal and the principles
below. When two principles pull in different directions, the one with the lower
number wins.

## 1. Never surprise the user

Fleet watches sessions where they already run. It never starts, stops, answers
or changes a session that the user did not ask it to touch.

In practice:

- An answer goes to an agent only after the user's own click or key. This holds
  for plugins too: a plugin can show, sort, warn and prepare an answer, but it
  never approves, answers, starts or stops by itself.
- Connecting an agent tool changes that tool's settings only after a click. It
  makes a backup first, and it can be undone.
- When Fleet is closed or broken, the agents go on working as before.
- A message on screen always names Fleet.

## 2. Your data stays on your PC

Fleet reads your chats only on your own machines. It never uploads them and
sends no data home about you.

In practice:

- No account, no server of ours, no telemetry (data sent home about the user).
- Fleet itself uses the network only to check for a new version, and to read the
  user's own servers that the user added.
- Logs hold no chat texts.
- A plugin reads chat texts only when the user allowed it. When a plugin may
  also reach a website, Fleet says plainly that it could send those texts there.
- Screenshots on public pages show made-up chats.

## 3. Fast

Fleet answers at once. The user never waits for the list, a key press or a
click, no matter how many chats, servers or plugins there are.

In practice:

- The list shows what Fleet already knows, then fills in the rest. It never
  waits for a file, the network, a server or a plugin.
- Fleet does no work while nothing changes, and little while its window is
  hidden.
- The limits for time and memory are written down in one file. A test checks
  them before each release. A limit may only get stricter; making one looser
  needs the creator's yes.
- A feature that breaks a limit does not ship until it fits.

## 4. Yours to extend

A user can add to Fleet without waiting for us. A plugin is one text file that
the user's own coding agent can write from a short description.

In practice:

- No build tools and no restart: save the file, and Fleet loads it.
- A plugin can add an agent tool, a mark or a text on a row, a tab, a command
  with a hotkey, a warning, or a way to sort and filter.
- A plugin is walled: it runs cut off from the PC. It touches only the files,
  the programs and the sites that it names and the user allowed. When it wants
  more, Fleet asks again. A program that a plugin starts has no walls, and
  Fleet says so before the user allows it.
- A plugin that is slow or breaks is stopped, and Fleet says which one and why.
  The list goes on working.
- Switching a plugin off takes effect at once and leaves nothing behind.
- One guide, written for agents, holds all that a plugin can use, with a working
  example. One command checks a plugin and names each mistake.
- A new version of Fleet does not break a plugin without a warning and a way to
  repair it.

## 5. Every agent is equal

No agent tool is built into the core. Each one is an adapter, and anyone can add
one, as a part of Fleet or as a plugin.

In practice:

- The engine knows chats, statuses and waits. It does not know Claude Code or
  Codex by name.
- An adapter says what its tool can do. Fleet shows only what works, and never
  pretends.
- Public texts name the tools in plain words and use none of their logos. They
  say that Fleet belongs to none of these companies.

## 6. Free, open source, and easy to contribute to

Fleet is free and open source under the MIT licence, and stays that way.

In practice:

- A guide shows how to write an adapter, with a small made-up one as the
  example.
- One command runs every check that a change must pass.

## 7. Keyboard first

Every feature can be reached from the keyboard. The mouse is welcome but never
required.

In practice:

- One key brings the user to the agent that has waited longest.
- Every hotkey can be changed, and Fleet warns when another app holds it.

## 8. At home on each system

Fleet is one small program that looks and behaves like the system it runs on:
Windows, Linux or macOS.

In practice:

- It has its own icon where the system shows its apps: on Windows in the
  taskbar, in Alt+Tab and in the tray.
- What a system does not allow is left out and said plainly.
- Few dependencies (code written by others): a new one needs a reason.

## 9. Plain English

Labels and messages use common words and one idea per sentence. They say what
will happen, not how it works inside. No text in the app is smaller than 12 px.

## 10. Tested before it ships

A release must not break what worked before.

In practice:

- Formatting, tests, clippy (a tool that finds mistakes in Rust code) and the
  release build pass with no warnings.
- The engine's tests pass on every system Fleet supports.
- A bug that reached a user gets a test that would have caught it.
- Each release has a checksum, and a failed update puts the old version back.

## Fleet and WinCraft

They are two products on one engine. See [relation.md](relation.md).
