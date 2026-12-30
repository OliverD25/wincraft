//! The sub-sessions that are not in the list (design section 32). A
//! sub-session is a chat that was forked from another one or started by it.
//! One that is open, but that the list does not show, stands behind a line
//! under its main chat, the nearest chat above it that the list does show:
//! "3 more, not in Fleet". Those that were quiet for `QUIET_MS` stand behind
//! one more line at the end of the list, also when their main chat is not
//! listed. They are in no count until the user adds them, which does what
//! "Always keep" does.

use std::collections::{HashMap, HashSet};

use super::chat::{Archived, Chat};
use super::emit::Emit;
use super::listed::in_list;
use super::mark::Mark;
use super::model::{ChatLine, Fold, Line, View, DAY_MS};
use super::status::LAST;
use super::store::Saved;
use super::tree::Tree;
use crate::chats::ChatRecord;

/// The archived chats that came from another chat, by id. A sub-session can
/// hang under its main chat through one of them.
pub type Attic = HashMap<String, ChatRecord>;

/// A sub-session is forgotten when nothing happened in it for this long.
pub const QUIET_MS: u64 = 3 * DAY_MS;

/// Where a line of the sub-sessions stands under its main chat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The depth a listed fork of the main chat has.
    pub depth: usize,
    /// The tree lines that go on past it, as in `ChatLine::rails`.
    pub rails: Vec<bool>,
    /// It stands in the Favorites group, after the room of the badges.
    pub badge: bool,
}

/// "3 more, not in Fleet", under a main chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideLine {
    /// The id of the main chat.
    pub main: String,
    pub chats: usize,
    /// How many of them are forgotten, and for how many whole days the one
    /// that was left alone longest is quiet.
    pub quiet: usize,
    pub days: u64,
    pub open: bool,
    pub place: Place,
}

/// "2 forgotten sub-sessions", at the end of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgottenLine {
    pub chats: usize,
    pub open: bool,
}

/// A sub-session under one of the two lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubLine {
    /// The chat as any row holds it. Under the line of the forgotten ones
    /// its text starts with the name of its main chat.
    pub line: ChatLine,
    pub place: Place,
    pub forgotten: bool,
}

/// A chat that was forked from another one or started by it.
pub fn is_sub(chat: &Chat) -> bool {
    let parent = chat.parent.as_deref();
    parent.is_some_and(|parent| !parent.is_empty() && parent != chat.id.key())
}

/// The sub-sessions that are not in the list. Until the user adds them they
/// are in no count and give no news.
pub fn left_out(chats: &[Chat], view: &View) -> HashSet<String> {
    if !view.only_open {
        return HashSet::new();
    }
    let listed = in_list(chats, view);
    let subs = chats.iter().filter(|chat| is_sub(chat));
    subs.filter(|chat| chat.terminal.is_none())
        .map(|chat| chat.id.to_string())
        .filter(|id| !listed.contains(id))
        .collect()
}

/// For how many whole days nothing happened in the chat, once that is long
/// enough to call it forgotten. A chat that works or waits is not quiet,
/// and of one with no known status nobody can tell.
pub fn quiet_days(chat: &Chat, now: u64) -> Option<u64> {
    let rests = matches!(
        chat.mark,
        Mark::Idle(_) | Mark::DoneNotSeen | Mark::Stopped | Mark::Failed
    );
    let quiet = now.saturating_sub(chat.since.filter(|_| rests)?);
    (quiet >= QUIET_MS).then_some(quiet / DAY_MS)
}

/// When something last happened in the chat, as far as is known.
pub(super) fn newest(chat: &Chat) -> u64 {
    chat.since.unwrap_or(chat.created)
}

/// The chat itself and the chats above it, nearest first. With the place of
/// the first one of a loop, when following parents never ends.
pub(super) fn climb<'a>(
    from: &'a str,
    parent_of: &dyn Fn(&str) -> Option<&'a str>,
) -> (Vec<&'a str>, Option<usize>) {
    let mut seen = vec![from];
    let mut at = from;
    while let Some(parent) = parent_of(at).filter(|parent| !parent.is_empty() && *parent != at) {
        if let Some(first) = seen.iter().position(|id| *id == parent) {
            return (seen, Some(first));
        }
        seen.push(parent);
        at = parent;
    }
    (seen, None)
}

/// The sub-sessions the list does not show, newest activity first.
#[derive(Default)]
pub(super) struct Outside<'a> {
    under: HashMap<String, Vec<&'a Chat>>,
    /// Each with the name of its main chat, when that is known.
    forgotten: Vec<(&'a Chat, Option<String>)>,
}

impl<'a> Outside<'a> {
    /// `stand_ins`: the missing chats that a listed fork hangs under, so
    /// they have a row in the list.
    pub fn new(
        tree: &Tree<'a>,
        stand_ins: &HashSet<String>,
        (view, saved): (&View, &Saved),
        archived: &Archived,
        now: u64,
    ) -> Outside<'a> {
        let mut out = Outside::default();
        if tree.kept.iter().all(|kept| *kept) {
            return out;
        }
        let chats = tree.chats;
        let mut subs: Vec<&'a Chat> = chats
            .iter()
            .enumerate()
            .filter(|(at, chat)| !tree.kept[*at] && is_sub(chat) && chat.terminal.is_none())
            .map(|(_, chat)| chat)
            .filter(|chat| !saved.not_needed.contains(chat.id.key()))
            .collect();
        subs.sort_by(|a, b| newest(b).cmp(&newest(a)).then_with(|| a.id.cmp(&b.id)));
        let chat_at = |id: &str| tree.by_id.get(id).map(|at| &chats[*at]);
        let attic = &view.attic;
        for sub in subs {
            let parent_of = |id: &str| match chat_at(id) {
                Some(chat) => chat.parent.as_deref(),
                None => attic.get(id).and_then(|record| record.parent.as_deref()),
            };
            let (above, _) = climb(sub.id.key(), &parent_of);
            let above = &above[1..];
            let listed = above.iter().copied().find(|id| {
                let kept = tree.by_id.get(id).is_some_and(|at| tree.kept[*at]);
                kept || stand_ins.contains(*id)
            });
            if quiet_days(sub, now).is_some() {
                let name = |id: &str| {
                    let title = chat_at(id).map(|chat| &chat.title);
                    let title = title.or_else(|| attic.get(id).map(|record| &record.title));
                    title.or_else(|| archived.get(id)).cloned()
                };
                let from = match listed {
                    Some(id) => name(id),
                    None => above.iter().rev().find_map(|id| name(id)),
                };
                let from = from.filter(|name| !name.is_empty());
                out.forgotten.push((sub, from));
            }
            if let Some(id) = listed {
                out.under.entry(id.to_string()).or_default().push(sub);
            }
        }
        out
    }

    /// The line of the forgotten ones and, while it is open, a row for each.
    pub fn forgotten_lines(&self, lines: &mut Vec<Line>, saved: &Saved) {
        if self.forgotten.is_empty() {
            return;
        }
        lines.push(Line::Forgotten(ForgottenLine {
            chats: self.forgotten.len(),
            open: saved.forgotten_open,
        }));
        if !saved.forgotten_open {
            return;
        }
        for (chat, from) in &self.forgotten {
            let mut line = row(chat);
            line.chat.text = from_words(from.as_deref(), chat.text.as_deref());
            lines.push(Line::Sub(Box::new(SubLine {
                line,
                place: Place::default(),
                forgotten: true,
            })));
        }
    }
}

/// "From Garden shop · Two ways are compared."
fn from_words(from: Option<&str>, text: Option<&str>) -> Option<String> {
    let text = text.map(|text| text.strip_prefix(LAST).unwrap_or(text));
    let from = from.map(|from| format!("From {from}"));
    match (from, text) {
        (Some(from), Some(text)) => Some(format!("{from} \u{b7} {text}")),
        (from, text) => from.or_else(|| text.map(str::to_string)),
    }
}

/// The chat as the row of a chat that a click can add.
fn row(chat: &Chat) -> ChatLine {
    ChatLine {
        chat: chat.clone(),
        stand_in: false,
        depth: 0,
        rails: Vec::new(),
        last: false,
        fold: Fold::None,
        favorite: false,
        badge: None,
        kept: false,
        hidden: false,
        adding: true,
        icon: Default::default(),
        inbox: None,
        no_window: false,
        note: None,
    }
}

impl OutsideLine {
    pub fn new<'a>(
        main: &str,
        chats: impl Iterator<Item = &'a Chat>,
        (open, place): (bool, Place),
        now: u64,
    ) -> OutsideLine {
        let mut line = OutsideLine {
            main: main.to_string(),
            chats: 0,
            quiet: 0,
            days: 0,
            open,
            place,
        };
        for chat in chats {
            line.chats += 1;
            if let Some(days) = quiet_days(chat, now) {
                line.quiet += 1;
                line.days = line.days.max(days);
            }
        }
        line
    }
}

impl Emit<'_> {
    /// The line of the sub-sessions of the chat `main` that the list does
    /// not show and, while it is open, a row for each of them.
    pub(super) fn outside_lines(&mut self, main: &str, depth: usize, rails: &[bool]) {
        let outside = self.outside;
        let Some(chats) = outside.under.get(main) else {
            return;
        };
        let place = Place {
            depth,
            rails: rails.to_vec(),
            badge: self.badge.is_some(),
        };
        let open = self.subs_open || self.outside_open.contains(main);
        let subs = chats.iter().copied();
        self.lines.push(Line::Outside(OutsideLine::new(
            main,
            subs,
            (open, place.clone()),
            self.now,
        )));
        if !open {
            return;
        }
        for chat in chats {
            self.lines.push(Line::Sub(Box::new(SubLine {
                line: row(chat),
                place: place.clone(),
                forgotten: false,
            })));
        }
    }
}
