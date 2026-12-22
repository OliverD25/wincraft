# Launch: Fleet 0.1

Date: 2026-12-22
Channels: Reddit (r/ClaudeAI, later one for Codex), Hacker News (Show HN), X
Built from: features/fleet.md, docs/fleet/repo/README.md with its sources in
docs/fleet/repo-sources.md, voice.md (draft)
Status: draft. The creator approves and posts by hand.
Before posting: my-task 105 (the name), 107 and 109 (tried with real chats),
108 (the download is public). Without 107, take the lines about Codex out.
Rules of each channel: not checked, the creator reads them (self-promotion, flair).
Posted: no

---

## Reddit

Title: I made a small Windows app that shows which of my coding agents needs me

I run many Claude Code chats at once. Too often one of them sat waiting for my
approval, and I noticed it much later. So I built Fleet by intellekt: one small
window that lists every chat and what it is doing.

- A mark on every chat: needs approval, asks you, working, or done while you
  were away.
- When a chat asks something, a card shows above the taskbar, and you can answer
  on it.
- `Win+Alt+X` opens the list with the chat that has waited longest. `Enter` goes
  to it.
- It shows chats of the Claude desktop app and sessions in a terminal, and
  Codex sessions too.
- Your own groups and order. Rows never move by themselves.

Honest limits: Windows 11 only. It is version 0.1, and Codex support is new. The
file is not signed yet, so Windows shows a warning. "Needs approval" works after
one click that adds a hook to your Claude Code settings; one more click takes it
out.

Free, open source (MIT), no account, no telemetry:
https://fleet.intellekt.dev/

What would you want to see in a list like this?

## Hacker News

Title: Show HN: Fleet – a Windows list of your coding agents and which one waits for you

Text: I run several Claude Code and Codex sessions at once, and I kept missing
the one that waited for my approval. Fleet is a small native Windows 11 app
(Rust, egui, one exe) that reads the session files on the PC and a hook, and
shows one list: who waits, who works, who is done. You can answer a question or an
approval on a card, or jump to the chat with one key. Nothing about your chats
leaves the PC. The logic is a separate crate with no Windows code, because Linux
and macOS are planned. Early version, MIT, not signed yet.
Code: https://github.com/OliverD25/wincraft
Download: https://github.com/OliverD25/fleet/releases

## X

I kept missing the coding agent that waited for my OK. So I made Fleet: one small
Windows window with every Claude Code and Codex chat, and which one needs you.
Free, open source, early version. https://fleet.intellekt.dev/

---

Sources: status marks, card, keys, no telemetry: features/fleet.md, "Proof
points". Terminal and Codex: docs/fleet/repo-sources.md. Rust, egui, one exe:
Cargo.toml. The crate with no Windows code: crates/deck-engine/tests/neutral.rs.
Linux and macOS: docs/roadmap.md, stage D5 (planned, nothing built).
