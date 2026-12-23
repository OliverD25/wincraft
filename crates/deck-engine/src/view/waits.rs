//! The chats that wait for the user: those that need approval, ask, or have
//! a reply the user has not opened, in one flat list. They come from every
//! part of the list (folded groups, the cold chats, folded forks), but not
//! from the hidden ones. Needs approval first, then Asks you, then Done; in
//! each, the chat that waits longest first.

use std::collections::HashMap;

use crate::list::model::{self, Archived, Chat, ChatLine, Fold, Line, Mark, View};
use crate::list::outside::{is_sub, left_out};

use super::find::everything;

/// The chats that wait, built with the list's lines.
#[derive(Debug, Default)]
pub struct Waits {
    pub lines: Vec<Line>,
    /// The group of each listed chat that heads its family in a group.
    pub groups: HashMap<String, String>,
    /// Every line of the list with nothing folded.
    pub open: Vec<Line>,
}

/// A mark this tab lists.
pub fn waits(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::NeedsApproval | Mark::AsksYou | Mark::DoneNotSeen
    )
}

/// Needs approval, then Asks you, then Done; the oldest wait first, and a
/// chat with no time last.
pub fn order(chat: &Chat) -> (u8, u64) {
    (chat.mark.rank(), chat.since.unwrap_or(u64::MAX))
}

/// The tab's PC chats from the chats as the Chats tab lists them, with
/// every group, fork and the cold chats unfolded. It ignores **Only open
/// windows**: a chat whose window is closed still waits for the user. But a
/// sub-session that is not in the list does not: nothing counts it.
pub fn build(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Waits {
    let all = model::lines(chats, archived, &everything(view), now);
    let mut waits = of_lines(&all);
    let sub = |line: &Line| matches!(line, Line::Chat(c) if is_sub(&c.chat));
    if waits.lines.iter().any(sub) {
        let out = left_out(chats, view);
        waits
            .lines
            .retain(|line| !matches!(line, Line::Chat(c) if out.contains(c.chat.id.key())));
    }
    waits.open = all;
    waits
}

/// A chat's row as this tab draws it: flat, with nothing folded, and no
/// Favorites badge (the box after the mark shows its number here).
pub fn flat(line: &ChatLine) -> ChatLine {
    ChatLine {
        depth: 0,
        rails: Vec::new(),
        last: false,
        fold: Fold::None,
        badge: None,
        ..line.clone()
    }
}

/// The waiting chats of the Chats tab's lines, flat and in order.
pub fn of_lines(all: &[Line]) -> Waits {
    let mut group: Option<&str> = None;
    let mut groups = HashMap::new();
    let mut lines: Vec<ChatLine> = Vec::new();
    for line in all {
        match line {
            Line::Group(g) => group = Some(&g.key),
            Line::Cold(_) | Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => group = None,
            Line::Chat(c) if !c.hidden && !c.stand_in => {
                // Every chat's group, for the rows of "Recently handled" too.
                if let (0, Some(group)) = (c.depth, group) {
                    groups.insert(c.chat.id.to_string(), group.to_string());
                }
                if waits(c.chat.mark) {
                    lines.push(flat(c));
                }
            }
            Line::Chat(_) | Line::Space(_) | Line::Outside(_) | Line::Sub(_) => {}
        }
    }
    lines.sort_by_key(|line| order(&line.chat));
    Waits {
        lines: lines
            .into_iter()
            .map(|line| Line::Chat(Box::new(line)))
            .collect(),
        groups,
        open: Vec::new(),
    }
}
