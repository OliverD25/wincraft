# WinCraft

## The Constitution comes first

[CONSTITUTION.md](CONSTITUTION.md) is the highest authority in this project. It
is loaded into every session below. Every design, code and feature decision
must be consistent with it.

- **Never edit CONSTITUTION.md without explicit approval from the creator in
  chat.** This covers wording, formatting, order and content. Approval is per
  change. Propose the change as an exact before/after text, then wait for a
  clear yes.
- **If a request conflicts with a principle, stop and say so.** Name the
  principle by number and title (for example "Principle 1, Never surprise the
  user"), explain the conflict in one or two sentences, and ask how to
  proceed. Do not quietly work around a principle.
- **Cite principles when they drive a decision.** When a design choice follows
  from a principle, say which one.
- **When in doubt about scope, default to Principle 3.** A new tool is a
  plugin in its own folder, not a change to the core.

Agent-first: yes (see docs/agent-first.md)
Roadmap: [docs/roadmap.md](docs/roadmap.md)

## The other documents

- [docs/fleet/CONSTITUTION.md](docs/fleet/CONSTITUTION.md): the goal and the ten
  principles of the Fleet app. Read it before work on Fleet. It is protected in
  the same way: no edit without the creator's yes in chat.
- [CONTRIBUTING.md](CONTRIBUTING.md): how to write a plugin, the code rules,
  the checks, and how to test next to a running WinCraft without touching it.
  Read its "Rules" and "Testing next to your own WinCraft" sections before
  changing code.
- [CONTRIBUTING.md, "Version numbers"](CONTRIBUTING.md#version-numbers): the
  one rule for the versions of WinCraft and Fleet. Read it before you raise a
  number or push a tag.
- [docs/design-brief.md](docs/design-brief.md): the look of WinCraft and the
  hard visual limits.
- [docs/ui-map.md](docs/ui-map.md): where every menu, page and button is, with exact
  labels; read it before telling the user where to click.
- [README.md](README.md): what WinCraft does, for users.

@CONSTITUTION.md

## Working cheaply (rules for every session and coder agent)

Tokens go on what a session reads, and every later turn pays for it again.
Measured on 2026-10-27: test output and screenshots were a small part; whole
big files read into the context and long runs of turns were most of it.

- **Read with ranges, not whole files.** Find the place with `grep -n`, then
  read 40–150 lines around it with `sed -n 'a,bp'` or Read with offset and
  limit. Never read a whole file over 800 lines. A test module lives in its
  own `tests.rs`; read it only when you change tests.
- **Make a big mechanical edit with a small script**, not by printing the file
  and rewriting it.
- **Use the three check levels** of `tools\check.ps1`:
  - `-Fast` while you work (fmt and the tests of the changed modules);
  - `-Quick` once when the change is finished (all tests and clippy);
  - the full run only once, right before a release. The main session does
    it, so a coder agent does not run the full check.
- **Compile rarely, in big rounds** (decided 2026-12-23). A helper's job of 47
  minutes spent 27 on 22 compile rounds. All tests run in about 15 seconds, but
  each change builds the whole crate again first, about a minute.
  - Write all changes of a step first, its tests too, then compile once. Several
    compile errors are fixed in one round, not one by one.
  - While the code does not compile yet, use `cargo check --tests`; run tests
    only when it is clean.
  - Run the full tests once at the end of a step. In between, only the tests of
    the changed part. No test is left out.
  - Never start two cargo commands at once in one worktree: they share the build
    folder, and one waits for the other. While one runs, write the next change.
  - Test pictures are slow too: 110 of them took 7 minutes on 2026-12-23, and the
    job waited. Let tests check every size and page; paint only what a person must
    look at, about 12 pictures a round, and later only what changed.
  - Start no build while a picture run goes: it holds the test exe, and the link
    fails (`link.exe` error 1104). Use that time to write the next change.
  - A coder agent gets these rules in its brief.
- **Filter command output.** For example
  `cargo test 2>&1 | grep -E "^test result|FAILED|panicked|^error"`, or
  `| tail -20`. Never print a full build log.
- **Check a default hotkey before you put it into code** (decided 2026-11-12:
  ClaudeDeck shipped with `Win+Alt+C`, which another app held on the
  creator's PC). Run
  `target/release/wincraft.exe --hotkey-verdict=Win+Alt+X,Win+Alt+I`
  with your candidates. It prints one line per combination and touches
  nothing. Use only a combination it calls "Free". "App" means another app
  holds it now; the running WinCraft's own hotkeys also show as "App", so
  compare with `docs/ui-map.md`. "Windows" means Windows uses it. Name the
  verdict in the commit message. A coder agent gets this rule in its brief.
- **Three tries, then report.** If the same failure survives three different
  fixes, stop and report the error text instead of trying more.
