# US-009: See and answer Codex next to Claude Code

Status: active
Area: fleet
Source: proposed by Claude from roadmap stage D3 'Terminal sessions and Codex', 2026-12-22 (not the user's own draft)

**Story:** As a person who runs Claude Code and Codex, I want both in one list with what each chat does, and to answer an approval of either on the card, so that no agent waits for me without my knowing.

## Acceptance criteria

- [ ] One click on "Connect to Codex" adds the hook; everything else in Codex's config.toml stays the same, and "Disconnect from Codex" gives the file back as it was.
  Test: src/core/codex_hook/settings/tests.rs::every_byte_of_the_users_file_stays_and_undo_gives_it_back
- [ ] A Codex session in a terminal is a row with its name and what it does, and it leaves when the terminal closes.
  Test: crates/deck-engine/src/codex/terminals/tests.rs
- [ ] A Codex approval shows as "Needs approval" and can be allowed or denied on the card; without an answer Codex asks in its terminal.
- [ ] Ctrl+Enter on a Codex row brings its terminal to the front, or says in plain words how to go on with the chat.
- [ ] The agent's name and the filter "Chats of" show only while the list has chats of more than one agent; typing the agent's name in the search finds its chats.
  Test: src/plugins/fleet/tests/by_agent.rs
- [ ] A person with only Claude Code sees nothing new.
  Test: src/plugins/fleet/tests/by_agent.rs::the_name_shows_only_with_more_than_one_agent

## History

- 2026-12-22 — created as draft from the features built — approved by user: no
- 2026-12-22 — approved by the user by a click in chat (task 110) — Status: active
- 2026-12-30 — the Enter criterion now says Ctrl+Enter: Enter goes to the right part for every agent — approved by the user by a click in chat
