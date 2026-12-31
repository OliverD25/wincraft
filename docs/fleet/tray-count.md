# Fleet: the number on its icons

Built on 2026-12-31 (stage D15, the Inbox). It replaces the older proposal
that stood here; that text is in the git history of this file.

- The number and its colour: `src/plugins/fleet/inbox/icons.rs`. Orange
  counts the chats that ask you or need approval. Only when none does, blue
  counts the chats with new replies. The Inbox tab uses the same counts.
- The tray icon: `src/core/plugin_tray.rs` and `plugin_tray/badge.rs`.
- The taskbar button: `src/plugins/fleet/taskbar/overlay.rs`.
- The setting **Show a count on Fleet's icons** switches both
  (`fleet.tray_count`).

Labels and tooltips are in `docs/ui-map.md`.
