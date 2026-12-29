//! The notice after a change an agent made (Principle 1: the user sees it
//! and can undo it). Changes within `JOIN_MS` of each other join into one
//! notice, which says each changed thing once, from its first value to its
//! last; Undo puts all of them back. `told` finds the words. It is the
//! shared notice of `core::notice`; its mouse messages and its timer come to
//! the host window.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::core::agent_door::Change;
use crate::core::app::{app, Name};
use crate::core::notice::{Clock, Glyph, Line, Message, Notice};

use super::told::{chat_words, same, Item, Told};
use super::Undo;

/// The most changes the notice names.
const MOST_LINES: usize = 4;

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

/// One thing over the whole batch.
struct Thing {
    /// The change from the first value to the last one.
    told: Told,
    /// The name its last change left it with: a renamed bookmark is still
    /// the same one.
    id_now: String,
    /// The items that changed it, by their places in the batch.
    items: Vec<usize>,
}

impl Thing {
    fn is_back(&self) -> bool {
        let change = &self.told.change;
        !self.told.act && same(&change.entity, &change.from, &change.to)
    }

    fn is(&self, told: &Told) -> bool {
        let (mine, new) = (&self.told.change, &told.change);
        !self.told.act
            && !told.act
            && (&mine.entity, &mine.field) == (&new.entity, &new.field)
            && self.id_now == new.id
            // A pin has only its name, and two windows can have the same one.
            && (mine.entity != "pin" || mine.to == new.from)
    }

    fn line(&self) -> Line {
        if !self.told.act {
            return self.told.line();
        }
        let mut letters = self.told.name.chars();
        let first = letters.next().map(|c| c.to_uppercase().to_string());
        Line::from(format!("{}{}", first.unwrap_or_default(), letters.as_str()))
    }
}

/// The things whose changes put each other in the way: two hotkeys can
/// swap their keys, and a saved layout holds every window.
fn group(change: &Change) -> (&str, &str) {
    match change.entity.as_str() {
        "layout" | "saved window" => ("layout", ""),
        entity @ ("hotkey" | "bookmark") => (entity, ""),
        entity => (entity, &change.id),
    }
}

impl Batch {
    /// The notice of these changes still waits: the next change joins it
    /// however late it comes, or the user would never see these.
    pub fn keep_open(&mut self, now_ms: u64) {
        self.last_ms = now_ms;
    }

    /// Adds a change; one more than `JOIN_MS` after the last starts a new
    /// batch.
    pub fn add(&mut self, now_ms: u64, item: Item) {
        if now_ms.saturating_sub(self.last_ms) > JOIN_MS {
            self.items.clear();
        }
        self.items.push(item);
        self.last_ms = now_ms;
    }

    fn things(&self) -> Vec<Thing> {
        let mut things: Vec<Thing> = Vec::new();
        for (at, item) in self.items.iter().enumerate() {
            for told in &item.told {
                match things.iter_mut().find(|thing| thing.is(told)) {
                    Some(thing) => {
                        thing.told.change.to = told.change.to.clone();
                        thing.items.push(at);
                    }
                    None => things.push(Thing {
                        told: told.clone(),
                        id_now: told.change.id.clone(),
                        items: vec![at],
                    }),
                }
            }
            let renamed = item.told.iter().map(|told| &told.change);
            for change in renamed.filter(|c| c.entity == "bookmark" && c.field == "phrase") {
                for thing in &mut things {
                    let mine = thing.told.change.entity == "bookmark";
                    if mine && thing.id_now == change.id {
                        thing.id_now = change.to.as_str().unwrap_or_default().to_string();
                    }
                }
            }
        }
        things
    }

    /// Whether Undo needs each item. One whose things are all back at their
    /// first values is left out, but not when another step touches the same
    /// things: undoing only that one would stop halfway.
    fn needed(&self, things: &[Thing]) -> Vec<bool> {
        let mut needed = vec![false; self.items.len()];
        for thing in things.iter().filter(|thing| !thing.is_back()) {
            for at in &thing.items {
                needed[*at] = true;
            }
        }
        loop {
            let touched: BTreeSet<_> = self
                .items
                .iter()
                .zip(&needed)
                .filter(|(_, needed)| **needed)
                .flat_map(|(item, _)| item.told.iter().map(|told| group(&told.change)))
                .collect();
            let more: Vec<usize> = (0..needed.len())
                .filter(|at| !needed[*at])
                .filter(|at| {
                    let mut told = self.items[*at].told.iter();
                    told.any(|told| touched.contains(&group(&told.change)))
                })
                .collect();
            if more.is_empty() {
                return needed;
            }
            for at in more {
                needed[at] = true;
            }
        }
    }

    /// "An agent", or the chat when the same known one made every change.
    fn who(&self) -> String {
        let chat = self.items.first().and_then(|item| item.chat.as_deref());
        chat.filter(|_| self.items.iter().all(|item| item.chat.as_deref() == chat))
            .map_or_else(|| "An agent".to_string(), chat_words)
    }

    /// The title and a line per change, in the words of the notice.
    pub fn words(&self) -> (String, Vec<Line>) {
        let things = self.things();
        let differ: Vec<&Thing> = things.iter().filter(|thing| !thing.is_back()).collect();
        let who = self.who();
        if self.items.is_empty() {
            return (String::new(), Vec::new());
        }
        if differ.is_empty() {
            let nothing = "Nothing is different now.".to_string();
            return (
                format!("{who} {}.", put_back(&things)),
                vec![Line::from(nothing)],
            );
        }
        if let [only] = differ.as_slice() {
            let last = only.items.last().map(|at| &self.items[*at]);
            if let Some(last) = last.filter(|item| item.told.len() == 1) {
                let old = only.told.says_old().then(|| only.told.line());
                return (format!("{who} {}", last.what), old.into_iter().collect());
            }
        }
        let title = match self.items.as_slice() {
            [one] => format!("{who} {}", one.what),
            _ => format!("{who} {}", counted(&differ)),
        };
        (title, listed(&differ))
    }

    /// What the log and "Undone" call the batch.
    pub fn text(&self) -> String {
        self.words().0
    }

    pub fn can_undo(&self) -> bool {
        let needed = self.needed(&self.things());
        let mut items = self.items.iter().zip(needed);
        items.any(|(item, needed)| needed && item.undo.is_some())
    }

    pub fn message(&self) -> Message {
        let (title, lines) = self.words();
        let message = Message::new(app().name, Glyph::Settings, title).lines(lines);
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
        let needed = self.needed(&self.things());
        let items = std::mem::take(&mut self.items);
        let mut undos = Vec::new();
        let mut changes = Vec::new();
        for (item, _) in items.into_iter().zip(needed).rev().filter(|(_, n)| *n) {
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

/// "changed 3 settings", or "made 3 changes" for things of several kinds.
fn counted(things: &[&Thing]) -> String {
    let count = things.len();
    let entity = &things[0].told.change.entity;
    let plain = ["setting", "hotkey", "plugin", "pin", "bookmark"].contains(&entity.as_str());
    let all = things.iter().all(|t| t.told.change.entity == *entity);
    match (plain && all, count) {
        (true, 1) => format!("changed a {entity}"),
        (true, _) => format!("changed {count} {entity}s"),
        (false, 1) => "made a change".to_string(),
        (false, _) => format!("made {count} changes"),
    }
}

/// What to say when every thing is back at its first value.
fn put_back(things: &[Thing]) -> String {
    match things {
        [one] => match &one.told.change.from {
            Value::Bool(true) => format!("switched {} off and on again", one.told.full_name()),
            Value::Bool(false) => format!("switched {} on and off again", one.told.full_name()),
            _ => format!("changed {} and put it back", one.told.full_name()),
        },
        many => {
            let all: Vec<&Thing> = many.iter().collect();
            format!("{} and put them back", counted(&all))
        }
    }
}

/// A line per thing, the same line once, and "and 3 more" after the most.
fn listed(things: &[&Thing]) -> Vec<Line> {
    let mut lines: Vec<(Line, usize)> = Vec::new();
    for thing in things {
        let line = thing.line();
        match lines.iter_mut().find(|(known, _)| *known == line) {
            Some((_, times)) => *times += usize::from(thing.told.act),
            None => lines.push((line, 1)),
        }
    }
    let more = lines.len().saturating_sub(MOST_LINES);
    let mut lines: Vec<Line> = lines
        .into_iter()
        .take(MOST_LINES)
        .map(|(mut line, times)| {
            if times > 1 {
                line.rest += &format!(", {times} times");
            }
            line
        })
        .collect();
    if more > 0 {
        lines.push(Line::from(format!("and {more} more")));
    }
    lines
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
#[path = "notice_tests.rs"]
mod tests;
