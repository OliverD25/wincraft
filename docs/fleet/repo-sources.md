# Where the claims of Fleet's public page come from

The files in [repo/](repo/) are copied into the public repository
OliverD25/fleet. Every claim in its README.md and in
[release-notes/](release-notes/) needs a source here. When the code changes,
change the text in the same commit. "Deck readme" is
[src/plugins/fleet/README.md](../../src/plugins/fleet/README.md).

| Claim | Source |
|---|---|
| the status marks, the newest message on top, the groups and when a sub-session shows | deck readme, "Status marks", the list at the top and "Sub-sessions" |
| Projects, a beta that is off at first | deck readme, "Claude Projects (beta)"; src/plugins/fleet/projects/tab.rs |
| Inbox, Tasks, Stats, The picked chat, Servers, Mini mode | the deck readme's sections of these names |
| servers are off until names are entered, and nothing on them is changed | deck readme, "Homelab servers" |
| "needs approval" and "asks you" after **Connect to Claude Code**; what the button writes, the copy of the file, and that Disconnect takes it out | src/plugins/fleet/hook_link.rs; src/core/claude_hook/settings.rs and its tests |
| Codex: the list, **Connect to Codex**, `/hooks`, what is read and written | src/core/codex_hook/settings.rs and its tests; crates/deck-engine/src/codex/store.rs; docs/fleet/facts-terminals-and-codex.md |
| the card with the question, answered there | deck readme, "Answer from the card" |
| no questions from chats on servers | deck readme, "Answer from the card" ("and for server chats") |
| the chats of the Claude desktop app and the sessions in a terminal | deck readme, "Sessions in a terminal"; src/core/agents.rs, `places` |
| with WinCraft: who runs the list, one connection | deck readme, "With the Fleet app on the same PC"; tools/two-apps-test.ps1 |
| WinCraft's list is off from 0.35.0 and `Win+Alt+X` there opens Fleet | src/core/host/list_off.rs and its tests |
| a chat in Fleet gets a number or a letter while WinCraft runs | src/core/quick_pins/link.rs; tools/two-apps-test.ps1, step numbers |
| **Copy from WinCraft**, and that WinCraft's files are only read | src/plugins/fleet/copy.rs and its tests |
| starts in the tray, `Win+Alt+X` | docs/ui-map.md, "The Fleet app" |
| what `--install` and `--uninstall` do | src/core/install.rs; tools/update-test.ps1 -App fleet |
| updates only for the installed copy, checksum, rollback | src/core/update.rs; tools/update-test.ps1 -App fleet |
| asks GitHub every hour, downloads ahead, not on a metered connection, two switches | src/core/update_timing.rs; src/core/host/updates.rs; src/ui/settings/about.rs |
| what it reads | src/core/agents.rs, `places`; src/core/claude_hook/settings.rs, `settings_path`; deck readme, "Privacy", "The context ring" and "Tasks" |
| no message to a chat, three menu entries that change something | deck readme, "What Fleet never does" and "Privacy" |
| no account, no telemetry | CONSTITUTION.md, principle 5; the only addresses in the code are in src/store/ |
| does not start with Windows by itself | src/core/config.rs, `start_with_windows` is false by default |
| not signed | README.md, "Code Signing Policy" |
