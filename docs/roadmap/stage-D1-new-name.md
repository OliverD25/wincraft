# Stage D1 'New name'

> **Running** · **2 of 3 points met** · `▓▓▓▓▓▓░░░░` 67%
> **Now:** WinCraft 0.25.0 and the page are live; the creator's test is left.
> **Blocked by:** [my-task 103](../my-tasks.md)
> **Goal plans:** none
> Updated 2026-12-22 · board: none

## Done when

| | Point | Proof or what is missing |
|---|---|---|
| ✅ | the app, the README, the web page and the post draft use the new name | 0.25.0, https://fleet.intellekt.dev/ (2026-12-22) |
| ✅ | the old page address leads to the new one | 301, `npm run verify` in the site repository (2026-12-22) |
| 🟡 | the creator's settings, groups and hotkeys still work after the update | the ids are unchanged, checked by tests; the creator's test 103 is left |

---

# Plan

Plan level: detailed
Planned: 2026-12-22 · Based on: b0459bd · Refreshed: not yet
Roadmap: docs/roadmap.md, stage D1. Rules: the `projects-roadmap` skill.

## Goal

No public text uses "Claude" as the name of our product. The deck is called Fleet.

## Facts

- About 180 lines of code outside the tests hold the text "ClaudeDeck", and docs/ui-map.md about 60.
- The inner id is `claude_deck`. It names the settings, the saved files (`claude_deck.list.json` and others), the hotkeys and the agent commands.

## Decisions (confirmed by the creator, 2026-12-22)

- (Replaced on 2026-12-22 by [stage D9](stage-D9-one-name.md): the id becomes `fleet`.) **The inner id `claude_deck` does not change.** People do not see it, and a rename could lose groups and hotkeys. So nothing has to be moved.
- **The plugin inside WinCraft is called Fleet too.** Anthropic's rule covers feature names as well.
- "ClaudeDeck" stays a hidden search word in the palette and in Settings, so the old name still finds the plugin.
- Old release notes, done tasks and design copies keep the old name: they are history.
- Plain sentences such as "works with Claude Code" and "Connect to Claude Code" stay.

## Steps

1. The app: every label, message, notice and window title; the search words; tests · src/plugins/claude_deck, src/core/agent_describe.rs, src/search · M
2. The taskbar and tray name, and a check that the taskbar pin survives (the AppUserModelID `WinCraft.ClaudeDeck` stays) · src/plugins/claude_deck/taskbar.rs, tray_home · S
3. Docs: README, the plugin README, docs/ui-map.md, CONTRIBUTING.md, docs/agent-first.md, marketing/features, the Reddit draft; a line in marketing/CHANGES.md and in design/claude-design/CODE-CHANGES.md · S
4. Release (middle number), then a test task for the creator: groups, icons, favorites, hotkeys and the pin are still there · S
5. The site (repository intellekt.dev): the page at `fleet.intellekt.dev` in English and Ukrainian, `/claudedeck/` and `/uk/claudedeck/` forward to it, new screenshots, sitemap, and "Fleet by intellekt" at first use. The creator allowed the deploy on 2026-12-22 · M
6. The design artifact: rename the pages through the design session (a row in CODE-CHANGES.md is written) · S

The app is released before the page, so the page never shows a name that the app does not have.

## Open questions

None. The page is `fleet.intellekt.dev`, public texts say "Fleet by intellekt" at first use, and the release and the page may go live in the run of 2026-12-22.

<details>
<summary>History (click to open)</summary>

- 2026-12-22 · planned as detailed

</details>
