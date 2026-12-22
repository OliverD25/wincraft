# Stage D9 'One name: Fleet'

> **Done 2026-12-22** · **5 of 5 points met**
> **Now:** WinCraft 0.30.0 and Fleet 0.4.0 are public, the website is live (2026-12-22).
> **Blocked by:** nothing
> **Goal plans:** none
> Updated 2026-12-22 · board: none

# Plan

Plan level: detailed
Planned: 2026-12-22 · Based on: 889cb0d · Refreshed: not yet
Roadmap: docs/roadmap.md, stage D9. Rules: the `projects-roadmap` skill.

## Goal

The old name ClaudeDeck is gone from everything that is in use, and nobody loses
a group, a note, an icon or a hotkey.

## Facts (measured 2026-12-22)

- This repository: 1375 lines in 255 files. 582 lines are in the plugin's folder,
  about 120 in the rest of the app, 246 in the design copies.
- What people see says Fleet since 0.25.0. Left: one sentence on
  fleet.intellekt.dev, in README.md and in the plugin's description
  (`plugins.json`), and the names of three design pages.
- The hidden id `claude_deck` names ten saved files in each app's data folder:
  `claude_deck.json` and `.list`, `.usage`, `.news`, `.place`, `.forks`,
  `.monitors`, `.server_jobs`, `.copy`, `.started`.
- It is also in: the agent commands (`claude_deck.open`), three keys of
  `palette_usage.json`, the Windows app ids `WinCraft.ClaudeDeck` and
  `Fleet.ClaudeDeck`, three window classes, two start flags.
- Not affected: `config.json` holds no such key, and the Claude Code hook in
  `settings.json` does not use the name. The creator's PC has no taskbar pin of it.
- The website repository: 13 files with the name in the text, 17 files with it
  in the file name. The old addresses forward to the new page already.

## Decisions (the creator, 2026-12-22, by clicks)

- The hidden id becomes `fleet` too. This replaces the decision of stage D1.
- Old records stay as they are: done tasks, release notes, change logs, the task
  log, finished roadmap stages, dated design sections, old site copies.
- Hidden help stays: the search word "claudedeck" in the palette and in Settings,
  and the old web links. The sentences "called ClaudeDeck before" go.
- Order: after the maximize button, before the two-part window (stage D8).

## How the saved files move

Constitution, principle 1 (Never surprise the user): nothing is deleted.

1. At the start, before anything reads the files, each old file is copied to its
   new name. The copy is written next to it, compared byte by byte, then renamed.
2. The old files stay where they are, untouched.
3. A small file notes what each old file looked like when it was copied.
4. A copy that fails stops the move for all files: the app goes on with the old
   files in this run, tries again at the next start, and writes it to the log.

| Trap | What could happen | What the plan does |
|---|---|---|
| A failed update goes back to the old version, which writes the old files again | the next update would load outdated groups | the note of step 3 shows that an old file changed after the copy; then it is copied again, and the newer files so far go to a backup folder |
| WinCraft and Fleet have different versions | Fleet finds nothing to copy from WinCraft | Fleet looks for the new file name first, then for the old one |
| An agent or a script uses `claude_deck.open` | the command stops working | old command names are accepted for good; the lists show only the new ones |
| LayoutKeeper saved the window under `WinCraft.ClaudeDeck` | the window is not put back at its place | the old app id counts as the same window |
| Somebody pinned the old taskbar button | the pin opens a second icon | the pin's old start flag is still accepted; the release notes say to pin it again |
| An older WinCraft reads `plugins.json` from GitHub | it shows Fleet as a plugin it does not know | check on the last public version before the push; keep the old entry if it looks wrong |
| Another session changes the same folder | hard merges | one session does steps 1 to 3; nobody else touches `src/plugins/claude_deck` meanwhile |

## Steps

1. **The move of the saved files**, with tests for each trap above, before any
   rename · src/core/config.rs, a new src/core/renamed.rs, copy.rs, palette
   usage, window identity · M
2. **The id and the outside names:** `fleet.*` commands with the old ones
   accepted, app ids, window classes, flags (`--open-fleet`; task Q13 uses it),
   `plugins.json`, src/core/outside_names.rs · M
3. **The code:** `git mv` of `src/plugins/claude_deck` to `src/plugins/fleet` in a
   commit of its own, then the names in the code by script, the icon files, the
   tools and docs/test-map.md · M
4. **Documents in use:** README, CONTRIBUTING, CLAUDE.md, docs/agent-first.md,
   docs/ui-map.md, open roadmap stages, two docs files with the name in the file
   name, marketing/features and marketing/media. The page of the Fleet repository
   shows a picture from `marketing/media/claudedeck/`: copy, change that page,
   then remove the old folder · S
5. **A check that keeps it so:** `tools\check.ps1` fails when the old name appears
   outside a short list (the records, the move, the search word, the old command
   names) · S
6. **Release** WinCraft and Fleet on the same day, after a trial with a copy of
   real files: update, failed update, update again · S
7. **The website** (repository intellekt.dev): the sentence, the picture and
   script names; the forwarding rules stay; deploy and check · S
8. **The design** (the design session): the pages ClaudeDeck, ClaudeDeck Favorites
   and ClaudeDeck Chat Icons get the name Fleet, in the artifact and in the
   copies, with the links to them; the scripts `make_claudedeck_*` too · S
9. **The creator's global settings:** the examples in the `marketing` skill, two
   comments in hooks, one example in the `my-tasks` skill · S

Steps 7 to 9 touch no app code and can run while steps 1 to 3 are built. Step 7
goes live after step 6.

## Done when

- ✅ after the update, the creator's groups, icons, notes, favorites, hotkeys and
  window place are the same as before, in WinCraft and in Fleet (a test task)
- ✅ a failed update followed by a good one loses nothing (a test)
- ✅ an old agent command such as `claude_deck.open` still works (a test)
- ✅ the check of step 5 passes, and it runs before each release
- ✅ fleet.intellekt.dev, both GitHub pages and the design no longer show the old name

## Open questions

None.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as detailed, after a count of all places and four answers of the creator
- 2026-12-22 · done: the creator's word on my-task 115, and a live check that no public page shows the old name

</details>
