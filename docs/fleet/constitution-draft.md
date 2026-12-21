# Fleet: Project Constitution (draft)

> **Status: draft, not adopted.** Written on 2026-12-22 from the creator's
> answers. It counts only after the creator approves the text. Until then the
> WinCraft [Constitution](../../CONSTITUTION.md) also guides Fleet's code.

## Main goal

"One small app that shows all your coding agents, wherever they run, and which
one needs you now."

Every feature, design and code decision must fit this goal and the principles
below. When two principles pull in different directions, the one with the lower
number wins.

## 1. Never surprise the user

Fleet watches sessions where they already run. It never starts, stops, answers
or changes a session that the user did not ask it to touch.

In practice:

- An answer goes to an agent only after the user's own click or key.
- Connecting an agent tool changes that tool's settings only after a click. It
  makes a backup first, and it can be undone.
- When Fleet is closed or broken, the agents go on working as before.
- A message on screen always names Fleet.

## 2. Your data stays on your PC

Fleet reads your chats only on your own machines. It never uploads them and
sends no data home about you.

In practice:

- No account, no server of ours, no telemetry (data sent home about the user).
- Fleet uses the network only to check for a new version, and to read the
  user's own servers that the user added.
- Logs hold no chat texts.
- Screenshots on public pages show made-up chats.

## 3. Every agent is equal

No agent tool is built into the core. Each one is an adapter, and anyone can add
one.

In practice:

- The engine knows chats, statuses and waits. It does not know Claude Code or
  Codex by name.
- An adapter says what its tool can do. Fleet shows only what works, and never
  pretends.
- Public texts name the tools in plain words and use none of their logos. They
  say that Fleet belongs to none of these companies.

## 4. Free, open source, and easy to contribute to

Fleet is free and open source under the MIT licence, and stays that way.

In practice:

- A guide shows how to write an adapter, with a small made-up one as the
  example.
- One command runs every check that a change must pass.

## 5. Keyboard first

Every feature can be reached from the keyboard. The mouse is welcome but never
required.

In practice:

- One key brings the user to the agent that has waited longest.
- Every hotkey can be changed, and Fleet warns when another app holds it.

## 6. Light, and at home on each system

Fleet is one small program that starts fast and uses little while it waits.

In practice:

- It follows the look and the habits of the system it runs on: Windows, Linux or
  macOS.
- What a system does not allow is left out and said plainly.
- Few dependencies: a new one needs a reason.

## 7. Plain English

Labels and messages use common words and one idea per sentence. They say what
will happen, not how it works inside. No text in the app is smaller than 12 px.

## 8. Tested before it ships

A release must not break what worked before.

In practice:

- Formatting, tests, clippy (a tool that finds mistakes in Rust code) and the
  release build pass with no warnings.
- The engine's tests pass on every system Fleet supports.
- A bug that reached a user gets a test that would have caught it.
- Each release has a checksum, and a failed update puts the old version back.

## Fleet and WinCraft

They are two products on one engine. See [relation.md](relation.md).
