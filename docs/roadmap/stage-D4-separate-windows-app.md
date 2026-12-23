# Stage D4 'Separate Windows app'

> **Done 2026-12-23** · **3 of 3 points met**
> **Now:** the public launch is still to come; it waits until Defender leaves new versions alone.
> **Blocked by:** nothing
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ✅ | the deck app installs, runs and updates on a PC with no WinCraft | on GitHub's clean Windows the published exe installs, runs, updates, rolls back and uninstalls ([run](https://github.com/OliverD25/wincraft/actions/runs/51042827337), 2026-12-22); its windows could not be drawn there, so the creator looked at them on the laptop (my-task 111, 2026-12-23) |
| ✅ | with both apps installed, only one runs the deck | tools/two-apps-test.ps1 passes; my-task 109, the creator's word (2026-12-22) |
| ✅ | the page and the download repository are live | https://fleet.intellekt.dev/ with its download button, https://github.com/OliverD25/fleet with Fleet 0.1.1 (2026-12-22) |

---

# Plan

Plan level: draft
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: 2026-12-22, steps 1 to 3 only; the rest after D3
Roadmap: docs/roadmap.md, stage D4. Rules: the `projects-roadmap` skill.

**Before the first task: adjust this plan** (the creator's rule, 2026-12-22:
"adjust each stage after previous development ends"). When stage D3 is done,
an agent re-reads the code, the finished stage and the open questions, corrects
the steps, writes the date in `Refreshed:` and adds a History line. A change of
the goal, the scope or a done-when point waits for the creator's yes.

## Goal

People install Fleet without WinCraft.

## Assumes

- D2's engine is its own crate, and D3's adapters work in WinCraft.

## Traps found in the code

- **WinCraft's updater reads this repository's "latest" release** (src/core/release_cache.rs, src/store/github.rs, src/store/release_lookup.rs). A Fleet release here could become "latest" and break WinCraft's updates. So Fleet's releases go only to its own download repository.
- The name "wincraft" is fixed in many places: the exe, the mutex, about 25 window classes, the data folder, the autostart entry, the updater and the texts.
- The existing `WINCRAFT_INSTANCE` suffix is for test copies and makes them read-only. Fleet must not use it.
- Each app would add its own Claude Code hook, because the check for "our hook" looks for the word "wincraft". Then each question would be held twice.
- The version number comes from the crate that is compiled, so shared code would show the wrong version.

## Steps

1. ✅ One "app identity" value (src/core/app.rs): name, exe, mutex, window classes, data folder, update address, version, icon. WinCraft uses it with no visible change; a test holds 85 of its names (2026-12-22, released in 0.26.0) · M
2. ✅ One library, two small exes: the code stays where it is, and `wincraft.exe` and `fleet.exe` each give their own value. (Changed 2026-12-22: the plan was to move the host, the look and the deck into shared crates. The value from step 1 makes that unnecessary, and nothing moves.) The names still fixed in the deck's files come from the value too · M
3. ✅ The Fleet exe: its own icon (design/fleet/logo-rows.svg, my-task 104); only the deck; Settings shows General, Themes, Hotkeys, About and the deck's own page; no palette and no store; one tray icon, the deck's, with Settings and Quit in its menu · M
4. ✅ Both apps on one PC: each finds the other by its host window, and one entry in Claude Code's settings serves both. Fleet wins, and WinCraft's plugin steps back and says so. `tools/two-apps-test.ps1` runs both (2026-12-22, not released yet) · M
5. ✅ First start: a page in the window offers to copy groups, favorites, icons, notes, hidden chats, settings, hotkeys and the theme from WinCraft. It copies and never deletes (2026-12-22, not released yet) · S
6. ✅ Install, update with checksum and rollback, uninstall, for Fleet's names · M
7. ✅ The public download repository (README, releases, licence), a release workflow with the tag `fleet-v*`, and the checks for both exes · M
8. ✅ Look and logo: today's deck look, a simple logo chosen by the agent, pictures of 2-3 options for the creator, who can change it · M
9. ✅ Test on a clean Windows (Windows Sandbox or a virtual machine), then the page gets its download button · S
10. ✅ The launch texts, as drafts (marketing/posts/2026-12-22-fleet-launch.md). The creator posts them · S

**To publish the next version:** raise the version in Cargo.toml, write docs/fleet/release-notes/<version>.md, push, push the tag `fleet-v<version>`, wait for "Release Fleet", run "Fleet on a clean PC" with that run's id, then `tools\release-fleet.ps1` in a worktree at the tag.

## Open questions

- Decided 2026-12-22: with both apps installed Fleet runs the deck. The Servers and My tasks tabs show in Fleet from the start. The agent may create the public repository OliverD25/fleet (README and downloads, no code) and publish a first pre-release there. The launch posts stay with the creator.
- Is there a free way to sign the exe? Answered 2026-12-22: yes, SignPath Foundation, after a first release and only by the creator (docs/fleet/facts-name-and-signing.md, my-task 106). The first pre-release is unsigned.
- Who may use the name Fleet? Looked up 2026-12-22: several tools for coding agents have the same or a near name; trademark registers were not searched (same file, my-task 105).

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as draft
- 2026-12-22 · step 1 done. Steps 2 and 3 adjusted: one library with two exes instead of shared crates
- 2026-12-22 · step 4 done on the branch feat/two-apps. The hook writes to the folder of the app that owns the entry, and both apps read both folders, not only the owner's: a session that was open while the entry changed goes on with the old one
- 2026-12-22 · step 5 done on the same branch. The creator's test for a PC with both apps is my-task 109
- 2026-12-22 · steps 7 and 9 done. The clean Windows found that `--uninstall` failed where Windows has no Run list, and that a PC without OpenGL showed nothing at all; both fixed. The first public version is 0.1.1, because the tag of 0.1.0 was public already

</details>
