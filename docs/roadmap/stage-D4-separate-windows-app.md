# Stage D4 'Separate Windows app'

> **Planned (draft)** · **0 of 3 points met** · `░░░░░░░░░░` 0%
> **Now:** waits for stage D3.
> **Blocked by:** stage D3
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ⬜ | the deck app installs, runs and updates on a PC with no WinCraft | not started |
| ⬜ | with both apps installed, only one runs the deck | not started |
| ⬜ | the page and the download repository are live | not started |

---

# Plan

Plan level: draft
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: not yet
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

1. (Started 2026-12-22, before stage D3 ended: it needs nothing from D3, and WinCraft does not change.) One "app identity" value (name, exe, mutex, window classes, data folder, update address, version, icon) that the host gets at start. WinCraft uses it first, with no visible change, and is released with it · M
2. Move the host, the look and the deck into shared crates. Move the two pieces that other plugins own but the deck needs (the hotkey dialog's check, the notice bar) · M
3. The Fleet exe: its own crate and icon; only the deck; Settings shows General, Themes, Hotkeys, About and the deck's own page; no palette and no store; one tray icon · M
4. Both apps on one PC: a marker that says "the deck runs here", and one shared owner of the hook. Fleet wins, and WinCraft's plugin steps back and says so · M
5. First start: offer to copy groups, favorites, icons and settings from WinCraft. It copies and never deletes · S
6. Install, update with checksum and rollback, uninstall, for Fleet's names · M
7. The public download repository (README, releases, licence), a release workflow with the tag `fleet-v*`, and the checks for both exes · M
8. Look and logo: today's deck look, a simple logo chosen by the agent, pictures of 2-3 options for the creator, who can change it · M
9. Test on a clean Windows (Windows Sandbox or a virtual machine), then the page gets its download button · S
10. The launch texts. The creator posts them · S

## Open questions

- Decided 2026-12-22: with both apps installed Fleet runs the deck. The Servers and My tasks tabs show in Fleet from the start. The agent may create the public repository OliverD25/fleet (README and downloads, no code) and publish a first pre-release there. The launch posts stay with the creator.
- Windows shows a warning for unsigned programs, and Defender already removed wincraft.exe three times by mistake. A signing certificate costs money. Is there a free way for an open source project? To research at the refresh (default: launch unsigned, with the steps on the page)
- Who may use the name Fleet? To check before the public launch.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as draft

</details>
