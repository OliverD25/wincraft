//! The sub-sessions of a chat, folded by the user: in the list its row stays
//! alone, and it knows what stands under it. Only the user folds, and nothing
//! unfolds by itself. The list and the block at the right are folded apart.

use std::collections::BTreeSet;

use super::chat::Chat;
use super::mark::Mark;
use super::model::Line;
use super::store::Saved;

/// What goes on in the sub-sessions of a chat, hidden ones too. One that
/// waits for the user is not counted as new as well.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inside {
    pub approvals: usize,
    pub asks: usize,
    /// With a reply nobody saw.
    pub new: usize,
}

impl Inside {
    pub fn of<'a>(subs: impl Iterator<Item = &'a Chat>) -> Inside {
        let mut inside = Inside::default();
        for chat in subs {
            match chat.mark {
                Mark::NeedsApproval => inside.approvals += 1,
                Mark::AsksYou => inside.asks += 1,
                Mark::DoneNotSeen => inside.new += 1,
                _ if chat.news => inside.new += 1,
                _ => {}
            }
        }
        inside
    }

    /// One of them asks the user or needs approval.
    pub fn waits(self) -> bool {
        self.approvals + self.asks > 0
    }
}

/// A sub-session that has no line because its chat is folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldedSub {
    pub id: String,
    pub mark: Mark,
    pub since: Option<u64>,
}

/// The two places a chat is folded in, each on its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Folds {
    pub list: bool,
    pub right: bool,
}

impl Folds {
    pub fn of(saved: &Saved, main: &str) -> Folds {
        Folds {
            list: saved.folded_subs_list.contains(main),
            right: saved.folded_subs_right.contains(main),
        }
    }

    pub fn save(self, saved: &mut Saved, main: &str) {
        let put = |set: &mut BTreeSet<String>, on: bool| {
            if on {
                set.insert(main.to_string());
            } else {
                set.remove(main);
            }
        };
        put(&mut saved.folded_subs_list, self.list);
        put(&mut saved.folded_subs_right, self.right);
    }
}

/// The lines without the sub-sessions of the chats the user folded in the
/// list.
pub fn fold(lines: Vec<Line>, saved: &Saved) -> Vec<Line> {
    if saved.folded_subs_list.is_empty() {
        return lines;
    }
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    let mut inside = false;
    for mut line in lines {
        match &mut line {
            Line::Chat(row) if row.depth > 0 && inside => {
                if let Some(Line::Chat(main)) = out.last_mut() {
                    main.subs.folded.get_or_insert_default().push(FoldedSub {
                        id: row.chat.id.to_string(),
                        mark: row.chat.mark,
                        since: row.chat.since,
                    });
                }
                continue;
            }
            Line::HiddenSubs(_) if inside => continue,
            Line::Chat(row) => {
                inside = row.subs.count > 0 && saved.folded_subs_list.contains(row.chat.id.key());
                row.subs.folded = inside.then(Vec::new);
            }
            _ => inside = false,
        }
        out.push(line);
    }
    out
}
