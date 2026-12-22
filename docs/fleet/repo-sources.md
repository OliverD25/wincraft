# Where the claims of Fleet's public page come from

The files in [repo/](repo/) are copied into the public repository
OliverD25/fleet. Every claim in its README.md and in
[release-notes/](release-notes/) needs a source here. When the code changes,
change the text in the same commit. "Deck readme" is
[src/plugins/claude_deck/README.md](../../src/plugins/claude_deck/README.md).

| Claim | Source |
|---|---|
| the status marks, and that rows do not move | deck readme, "Status marks" and the list at the top |
| News, Tasks, Stats, Servers, Mini mode | the deck readme's sections of these names |
| servers are off until names are entered, and nothing on them is changed | deck readme, "Homelab servers" |
| no "needs approval" and "asks you" yet, the button changes nothing | src/plugins/claude_deck/hook_link.rs, `HELP_ALONE` |
| only the Claude desktop app's chats | deck readme, "Privacy"; src/core/agents.rs, `places` |
| starts in the tray, `Win+Alt+X` | docs/ui-map.md, "The Fleet app" |
| what `--install` and `--uninstall` do | src/core/install.rs; tools/update-test.ps1 -App fleet |
| updates only for the installed copy, checksum, rollback | src/core/update.rs; tools/update-test.ps1 -App fleet |
| asks GitHub every hour, downloads ahead, not on a metered connection, two switches | src/core/update_timing.rs; src/core/host/updates.rs; src/ui/settings/about.rs |
| what it reads | src/core/agents.rs, `places`; src/core/claude_hook/settings.rs, `settings_path`; deck readme, "Privacy", "The context ring" and "Tasks" |
| no message to a chat, three menu entries that change something | deck readme, "What Fleet never does" and "Privacy" |
| no account, no telemetry | CONSTITUTION.md, principle 5; the only addresses in the code are in src/store/ |
| does not start with Windows by itself | src/core/config.rs, `start_with_windows` is false by default |
| not signed | README.md, "Code Signing Policy" |

The sentence "It never sends a message to a chat" and the part "Not in this
version" change once Fleet can connect to Claude Code (stage D4, step 4).
