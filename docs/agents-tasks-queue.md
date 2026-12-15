# Agents' task queue: WinCraft

The next tasks in order. Every finished or dropped task moves to
[agents-tasks-log/](agents-tasks-log/) with a full record. Rules: the
`agents-tasks-queue` skill.

| # | Task | Stage | Size | Files | Done when | Holder |
|---|---|---|---|---|---|---|
| Q1 | Bitwarden stays unlocked for a day or a week (step 0) | A1 | M | src/plugins/bitwarden/ | the setting works, the session survives a restart, tests pass, 0.20.169 released | coder (this session) |
| Q2 | Command names and risk on every command (step 1) | A1 | M | src/core/traits.rs, plugins | every command has a unique name and a risk; test passes | free |
| Q3 | The agent door in the running WinCraft (step 2) | A1 | L | src/core/agent_door.rs, host/agent.rs, wndproc.rs | a JSON request gets a JSON reply on a test copy | free (after Q2) |
| Q4 | The CLI commands (step 3) | A1 | L | src/main.rs, src/core/agent_cli.rs | describe, cmd, setting, hotkey, plugin work with JSON | free (after Q3) |
| Q5 | Dry-run, verify, audit log, notice (step 4) | A1 | M | host/agent.rs, src/core/agent_audit.rs | each change: dry-run, read back, audit line, notice | free (after Q4) |
| Q6 | Settings switch and PATH (step 5) | A1 | S | src/ui/settings, config.rs, install.rs | switch off refuses; install puts WinCraft on PATH | free (after Q3) |
| Q7 | Parity tests and docs (step 6) | A1 | M | tests, docs | parity test passes; docs updated | free (after Q5) |
