//! The notice after a change an agent made (Principle 1: the user sees it
//! and can undo it). Changes within `JOIN_MS` of each other join into one
//! notice, and its Undo puts all of them back. It is the shared notice of
//! `core::notice`; its mouse messages and its timer come to the host window.

use crate::core::agent_door::Change;
use crate::core::app::{app, Name};
use crate::core::notice::{Clock, Glyph, Message, Notice};

use super::Undo;

/// Changes closer together than this share one notice.
pub(in crate::core::host) const JOIN_MS: u64 = 3_000;
/// How often the host checks whether the notice is due to go.
pub(in crate::core::host) const TICK_MS: u32 = 250;
/// A notice of an agent's change is not urgent: while the user types it
/// waits until they rested for `REST_MS`, but no longer than `LONGEST_MS`.
const REST_MS: u64 = 2_000;
const LONGEST_MS: u64 = 10_000;
pub(crate) static CLASS_NAME: Name = Name::new(|app| app.class("AgentNotice"));

/// The clock of an agent notice: a notice of a change stays until the
/// user presses Undo or clicks it away, so it is not missed (decided
/// 2026-12-16: the creator looked after it had gone); "Undone" goes after
/// the plain time.
pub(in crate::core::host) fn clock_for(now: u64, undone: bool) -> Clock {
    if undone {
        Clock::new(now, false)
    } else {
        Clock::until_closed(now)
    }
}

/// Whether the notice that waits since `since` may show: the user's last
/// key or mouse move was `idle_ms` ago.
pub(in crate::core::host) fn may_show(now: u64, since: u64, idle_ms: u64) -> bool {
    idle_ms >= REST_MS || now.saturating_sub(since) >= LONGEST_MS
}

/// The changes the notice on screen tells of.
#[derive(Default)]
pub(in crate::core::host) struct Batch {
    items: Vec<Item>,
    last_ms: u64,
}

struct Item {
    /// "set Bitwarden: Lock the vault to After a week".
    what: String,
    /// "setting", "hotkey", "plugin" or "command".
    entity: String,
    changes: Vec<Change>,
    undo: Option<Undo>,
}

impl Batch {
    /// The notice of these changes still waits: the next change joins it
    /// however late it comes, or the user would never see these.
    pub fn keep_open(&mut self, now_ms: u64) {
        self.last_ms = now_ms;
    }

    /// Adds a change; one more than `JOIN_MS` after the last starts a new
    /// batch.
    pub fn add(&mut self, now_ms: u64, what: String, changes: Vec<Change>, undo: Option<Undo>) {
        if now_ms.saturating_sub(self.last_ms) > JOIN_MS {
            self.items.clear();
        }
        let entity = changes
            .first()
            .map_or_else(|| "command".to_string(), |change| change.entity.clone());
        self.items.push(Item {
            what,
            entity,
            changes,
            undo,
        });
        self.last_ms = now_ms;
    }

    /// "An agent set …" for one change; "An agent changed 3 settings" or
    /// "An agent made 3 changes" for more.
    pub fn text(&self) -> String {
        match self.items.as_slice() {
            [] => String::new(),
            [one] => format!("An agent {}", one.what),
            many => {
                let count = many.len();
                let first = &many[0].entity;
                if many.iter().all(|item| item.entity == *first) && first != "command" {
                    format!("An agent changed {count} {first}s")
                } else {
                    format!("An agent made {count} changes")
                }
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        self.items.iter().any(|item| item.undo.is_some())
    }

    pub fn message(&self) -> Message {
        let message = Message::new(app().name, Glyph::Settings, self.text());
        let message = if self.items.len() > 1 && self.can_undo() {
            message.detail(format!("Undo puts all {} back.", self.items.len()))
        } else {
            message
        };
        if self.can_undo() {
            message.with_undo()
        } else {
            message
        }
    }

    /// Takes the batch for Undo: the steps newest first, and the changes
    /// they reverse.
    pub fn take_undo(&mut self) -> (Vec<Undo>, Vec<Change>, String) {
        let text = self.text();
        let items = std::mem::take(&mut self.items);
        let mut undos = Vec::new();
        let mut changes = Vec::new();
        for item in items.into_iter().rev() {
            if let Some(undo) = item.undo {
                undos.push(undo);
                changes.extend(item.changes.into_iter().map(|change| Change {
                    from: change.to,
                    to: change.from,
                    ..change
                }));
            }
        }
        (undos, changes, text)
    }
}

/// The notice on screen and its clock.
#[derive(Default)]
pub(in crate::core::host) struct AgentNotice {
    pub batch: Batch,
    pub shown: Option<(Notice, Clock)>,
    /// Since when a notice of a change waits for the user to rest.
    pub waits: Option<u64>,
}

pub(in crate::core::host) fn undone(text: &str) -> Message {
    Message::new(app().name, Glyph::Info, "Undone".to_string()).detail(text.to_string())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_change_notice_stays_until_closed_and_undone_goes_by_itself() {
        let day = 24 * 60 * 60 * 1000;
        assert!(!clock_for(0, false).expired(day), "the change notice stays");
        assert!(clock_for(0, true).expired(day), "Undone goes");
        assert!(!clock_for(0, true).expired(1000));
    }

    #[test]
    fn a_change_notice_waits_while_the_user_types_but_not_for_long() {
        assert!(may_show(5_000, 5_000, REST_MS), "the user rests");
        assert!(!may_show(5_000, 5_000, 300));
        assert!(!may_show(14_999, 5_000, 300));
        assert!(may_show(15_000, 5_000, 300), "ten seconds are enough");
    }

    #[test]
    fn a_change_joins_a_notice_that_still_waits() {
        let mut batch = Batch::default();
        batch.add(0, "set A".to_string(), change("setting"), setting("a"));
        batch.keep_open(9_000);
        batch.add(9_000, "set B".to_string(), change("setting"), setting("b"));
        assert_eq!(batch.text(), "An agent changed 2 settings");
        batch.add(18_000, "set C".to_string(), change("setting"), setting("c"));
        assert_eq!(batch.text(), "An agent set C");
    }

    fn change(entity: &str) -> Vec<Change> {
        vec![Change::new(entity, "x.y", "value", json!(1), json!(2))]
    }

    fn setting(name: &str) -> Option<Undo> {
        Some(Undo::Setting {
            name: name.to_string(),
            from: json!(1),
        })
    }

    #[test]
    fn one_change_is_named_and_can_be_undone() {
        let mut batch = Batch::default();
        batch.add(
            10_000,
            "set the Bitwarden: Search hotkey to Win+Alt+Q".into(),
            change("hotkey"),
            setting("a"),
        );
        let message = batch.message();
        assert_eq!(message.app, "WinCraft");
        assert_eq!(
            message.text,
            "An agent set the Bitwarden: Search hotkey to Win+Alt+Q"
        );
        assert_eq!(message.button, Some("Undo"));
    }

    #[test]
    fn changes_within_three_seconds_join_into_one_notice() {
        let mut batch = Batch::default();
        batch.add(10_000, "a".into(), change("setting"), setting("a"));
        batch.add(12_000, "b".into(), change("setting"), setting("b"));
        batch.add(14_900, "c".into(), change("setting"), setting("c"));
        assert_eq!(batch.text(), "An agent changed 3 settings");
        assert_eq!(
            batch.message().detail.as_deref(),
            Some("Undo puts all 3 back.")
        );
        batch.add(14_950, "d".into(), change("hotkey"), setting("d"));
        assert_eq!(batch.text(), "An agent made 4 changes");
        batch.add(30_000, "ran X".into(), Vec::new(), None);
        assert_eq!(
            batch.text(),
            "An agent ran X",
            "a later change starts afresh"
        );
        assert!(!batch.can_undo());
        assert_eq!(batch.message().button, None, "a command has no Undo");
    }

    #[test]
    fn undo_takes_the_steps_newest_first_and_reverses_the_changes() {
        let mut batch = Batch::default();
        batch.add(1_000, "a".into(), change("setting"), setting("a"));
        batch.add(1_500, "ran X".into(), Vec::new(), None);
        batch.add(2_000, "b".into(), change("setting"), setting("b"));
        let (undos, changes, text) = batch.take_undo();
        assert_eq!(undos, vec![setting("b").unwrap(), setting("a").unwrap()]);
        assert_eq!(changes[0].from, json!(2));
        assert_eq!(changes[0].to, json!(1));
        assert_eq!(text, "An agent made 3 changes");
        assert!(batch.text().is_empty());
        assert_eq!(undone(&text).text, "Undone");
    }
}
