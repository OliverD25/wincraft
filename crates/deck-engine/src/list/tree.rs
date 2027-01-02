//! How the deck's chats hang together: which are listed (with "Only open
//! windows", a listed chat keeps the chats above it, and a main chat with a
//! row keeps every sub-session below it that the user did not hide), each
//! chat's forks in the order they were made, and the families a group is
//! made of.

use std::collections::{HashMap, HashSet};

use super::model::Chat;
use super::outside::{climb, is_sub, Attic};

/// The chats that are listed and how they hang together.
pub(super) struct Tree<'a> {
    pub chats: &'a [Chat],
    pub by_id: HashMap<&'a str, usize>,
    children: HashMap<String, Vec<usize>>,
    pub kept: Vec<bool>,
    /// The sub-sessions whose main chat (or the stand-in of a missing one)
    /// has a row, also those the user hid.
    pub under_a_row: Vec<bool>,
}

impl<'a> Tree<'a> {
    /// Every chat is listed.
    pub fn whole(chats: &'a [Chat]) -> Self {
        Tree::new(chats, &Attic::new(), |_| true, |_| false)
    }

    /// `listed` says which chats have a reason of their own to be shown
    /// (`listed::listed`), `hidden` which sub-sessions the user hid.
    pub fn new(
        chats: &'a [Chat],
        attic: &Attic,
        listed: impl Fn(&Chat) -> bool,
        hidden: impl Fn(&Chat) -> bool,
    ) -> Self {
        let by_id: HashMap<&str, usize> = chats
            .iter()
            .enumerate()
            .map(|(at, chat)| (chat.id.key(), at))
            .collect();
        let mut kept: Vec<bool> = chats.iter().map(&listed).collect();
        keep_above(chats, &by_id, &mut kept);
        let under_a_row = under_a_row(chats, &by_id, attic, &kept);
        for (at, chat) in chats.iter().enumerate() {
            kept[at] |= under_a_row[at] && !hidden(chat);
        }
        // One below a hidden one hangs in the tree only with that one.
        keep_above(chats, &by_id, &mut kept);
        let mut children: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, chat) in chats.iter().enumerate() {
            if !kept[at] {
                continue;
            }
            if let Some(parent) = chat.parent.as_deref() {
                if parent != chat.id && !parent.is_empty() {
                    children.entry(parent.to_string()).or_default().push(at);
                }
            }
        }
        for list in children.values_mut() {
            list.sort_by(|a, b| order(&chats[*a], &chats[*b]));
        }
        Tree {
            chats,
            by_id,
            children,
            kept,
            under_a_row,
        }
    }

    /// Whether following parents from `at` comes round to a chat seen
    /// before: such a chat is treated as a top.
    fn in_loop(&self, at: usize) -> bool {
        let mut seen = HashSet::from([at]);
        let mut now = at;
        while let Some(parent) = parent_of(self.chats, &self.by_id, now) {
            if !seen.insert(parent) {
                return true;
            }
            now = parent;
        }
        false
    }

    pub fn kids(&self, id: &str) -> &[usize] {
        self.children.get(id).map_or(&[], |list| list.as_slice())
    }

    /// Every chat below `id`, depth first, each once.
    pub fn below(&self, id: &str, seen: &mut HashSet<usize>, into: &mut Vec<usize>) {
        for &kid in self.kids(id) {
            if seen.insert(kid) {
                into.push(kid);
                self.below(&self.chats[kid].id, seen, into);
            }
        }
    }
}

/// The listed parent of the chat at `at`, if it has one.
fn parent_of(chats: &[Chat], by_id: &HashMap<&str, usize>, at: usize) -> Option<usize> {
    let parent = chats[at].parent.as_deref()?;
    by_id.get(parent).copied().filter(|p| *p != at)
}

/// The chats above a listed one stay, so its tree stays whole.
fn keep_above(chats: &[Chat], by_id: &HashMap<&str, usize>, kept: &mut [bool]) {
    for start in 0..chats.len() {
        if !kept[start] {
            continue;
        }
        let mut at = start;
        for _ in 0..chats.len() {
            let Some(parent) = parent_of(chats, by_id, at) else {
                break;
            };
            if kept[parent] {
                break;
            }
            kept[parent] = true;
            at = parent;
        }
    }
}

/// For each chat, whether it is a sub-session and a chat above it has a row.
/// A missing chat has one, as a stand-in, when one below it is kept.
fn under_a_row<'a>(
    chats: &'a [Chat],
    by_id: &HashMap<&'a str, usize>,
    attic: &'a Attic,
    kept: &[bool],
) -> Vec<bool> {
    let parent = |id: &str| match by_id.get(id) {
        Some(at) => chats[*at].parent.as_deref(),
        None => attic.get(id).and_then(|record| record.parent.as_deref()),
    };
    let stand_ins: HashSet<&str> = chats
        .iter()
        .zip(kept)
        .filter(|(chat, kept)| **kept && is_sub(chat))
        .filter_map(|(chat, _)| chat.parent.as_deref())
        .filter(|parent| !by_id.contains_key(parent))
        .collect();
    let has_row = |id: &str| match by_id.get(id) {
        Some(at) => kept[*at],
        None => stand_ins.contains(id),
    };
    let under = |chat: &'a Chat| {
        is_sub(chat)
            && climb(chat.id.key(), &parent).0[1..]
                .iter()
                .any(|id| has_row(id))
    };
    chats.iter().map(under).collect()
}

/// A family: a chat at the top (or a stand-in for its missing parent) and
/// everything below it.
pub(super) struct Family {
    /// The top chat, or None for a stand-in.
    pub top: Option<usize>,
    /// The missing parent's id, for a stand-in.
    pub missing: String,
    pub members: Vec<usize>,
    pub created: u64,
    pub folder: Option<String>,
}

fn order(a: &Chat, b: &Chat) -> std::cmp::Ordering {
    a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id))
}

pub(super) fn families(tree: &Tree) -> Vec<Family> {
    let mut families: Vec<Family> = Vec::new();
    let mut stand_ins: HashMap<String, usize> = HashMap::new();
    let mut placed: HashSet<usize> = HashSet::new();
    let mut tops: Vec<usize> = (0..tree.chats.len())
        .filter(|at| tree.kept[*at])
        .filter(|at| parent_of(tree.chats, &tree.by_id, *at).is_none() || tree.in_loop(*at))
        .collect();
    tops.sort_by(|a, b| order(&tree.chats[*a], &tree.chats[*b]));
    for top in tops {
        if !placed.insert(top) {
            continue;
        }
        let chat = &tree.chats[top];
        let missing = chat
            .parent
            .as_deref()
            .filter(|parent| !parent.is_empty() && *parent != chat.id)
            .filter(|parent| !tree.by_id.contains_key(parent))
            .map(str::to_string);
        let mut members = vec![top];
        tree.below(&chat.id, &mut placed, &mut members);
        match missing {
            Some(parent) => match stand_ins.get(&parent) {
                Some(&index) => families[index].members.extend(members),
                None => {
                    stand_ins.insert(parent.clone(), families.len());
                    families.push(Family {
                        top: None,
                        missing: parent,
                        members,
                        created: chat.created,
                        folder: chat.folder.clone(),
                    });
                }
            },
            None => families.push(Family {
                top: Some(top),
                missing: String::new(),
                members,
                created: chat.created,
                folder: chat.folder.clone(),
            }),
        }
    }
    families
}
