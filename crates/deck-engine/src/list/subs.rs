//! The sub-sessions of a chat: each has a thin line in the list as long as
//! its main chat has a row there. Fleet hides none by itself; only the user
//! does, and then the line "1 hidden by you" stays in its place. Here are the
//! user's choice and the whole family for the block at the right.
//!
//! A hidden one is kept in the set of the older mark "Not needed", so what
//! the user marked then stays hidden, and an older version knows it too.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::chat::{Archived, Chat};
use super::favorites::Badge;
use super::folded::{FoldedSub, Inside};
use super::mark::Mark;
use super::model::{ChatLine, Line, View};
use super::order::{sort_subs, Times};
use super::outside::{climb, is_sub};
use super::store::Saved;
use super::tree::Tree;

/// Whether the user hid a sub-session from the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Show,
    Hide,
}

impl Choice {
    pub const ALL: [Choice; 2] = [Choice::Show, Choice::Hide];

    /// The word an agent's command uses.
    pub fn word(self) -> &'static str {
        match self {
            Choice::Show => "show",
            Choice::Hide => "hide",
        }
    }

    /// "auto" is of the time when a rule could hide a sub-session. Old
    /// scripts still say it, and it gives the line back.
    pub fn of_word(word: &str) -> Option<Choice> {
        match word {
            "show" | "auto" => Some(Choice::Show),
            "hide" => Some(Choice::Hide),
            _ => None,
        }
    }
}

/// What is saved about one sub-session, to change it and to take a change
/// back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub hidden: bool,
    /// The user put it into the list while its main chat had no row, so it
    /// brings that one in (`listed::is_wanted`).
    pub shown: bool,
}

impl Marks {
    pub fn of(saved: &Saved, id: &str) -> Marks {
        Marks {
            hidden: saved.not_needed.contains(id),
            shown: saved.shown_subs.contains(id),
        }
    }

    pub fn save(self, saved: &mut Saved, id: &str) {
        let put = |set: &mut BTreeSet<String>, on: bool| {
            if on {
                set.insert(id.to_string());
            } else {
                set.remove(id);
            }
        };
        put(&mut saved.not_needed, self.hidden);
        put(&mut saved.shown_subs, self.shown);
    }

    pub fn choice(self) -> Choice {
        match self.hidden {
            true => Choice::Hide,
            false => Choice::Show,
        }
    }

    /// The marks after the user's choice. Showing one only takes the hide
    /// mark away: where the main chat has a row (`under_a_row`) that is all
    /// it needs, and a mark more would keep that chat in the list for ever.
    pub fn chosen(self, choice: Choice, under_a_row: bool) -> Marks {
        match choice {
            Choice::Hide => Marks {
                hidden: true,
                ..self
            },
            Choice::Show => Marks {
                hidden: false,
                shown: self.shown || !under_a_row,
            },
        }
    }
}

pub fn choice(saved: &Saved, id: &str) -> Choice {
    Marks::of(saved, id).choice()
}

/// The user hid this sub-session. The mark on a main chat says only that it
/// does not belong to a family of the page Sessions.
pub fn is_hidden(saved: &Saved, chat: &Chat) -> bool {
    is_sub(chat) && saved.not_needed.contains(chat.id.key())
}

pub fn hide(saved: &mut Saved, id: &str) {
    saved.not_needed.insert(id.to_string());
}

/// Something goes on in the sub-session: it works, asks, needs approval or
/// has a reply nobody saw. Such a one brings its main chat into the list.
pub fn automatic(mark: Mark, unseen: bool) -> bool {
    let works = matches!(
        mark,
        Mark::Working | Mark::WaitsOnServer | Mark::ServerJob(_) | Mark::Background
    );
    works || unseen || mark == Mark::DoneNotSeen || mark.asks_user()
}

/// "2 hidden by you", the last line under a chat while the user hides some of
/// its sub-sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiddenSubs {
    /// The id of the main chat.
    pub main: String,
    pub chats: usize,
    /// It stands in the Favorites group, so it keeps an empty place.
    pub badge: Option<Badge>,
}

/// The line that goes under the row of a main chat and its sub-sessions.
pub fn hidden_line(main: &ChatLine) -> Option<Line> {
    (main.subs.hidden > 0).then(|| {
        Line::HiddenSubs(HiddenSubs {
            main: main.chat.id.to_string(),
            chats: main.subs.hidden,
            badge: main.badge.map(|_| Badge::Empty),
        })
    })
}

/// How a chat's row stands in its family.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looks {
    /// A sub-session's name without that of its main chat.
    pub short: Option<String>,
    /// On a main chat: how many sub-sessions it has, hidden ones too.
    pub count: usize,
    /// How many of them have no line because the user hid them.
    pub hidden: usize,
    /// What goes on in all of them.
    pub inside: Inside,
    /// The user folded them: those that would have a line now.
    pub folded: Option<Vec<FoldedSub>>,
    /// In the block at the right only.
    pub eye: Option<Eye>,
}

/// The eye of a sub-session in the block at the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Eye {
    /// It has a line in the list.
    pub open: bool,
    /// The user hid it.
    pub hidden: bool,
}

/// The sub-sessions of one main chat, by id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub main: String,
    /// The main chat's name; empty for one nobody knows.
    pub name: String,
    /// It has a row in the list, so each of them that the user did not hide
    /// has its line.
    pub listed: bool,
    /// All of them, the newest message first.
    pub rows: Vec<String>,
}

/// The families by the id of their main chat.
pub type Blocks = HashMap<String, Block>;

/// The family a chat is in, as the main chat or as a sub-session.
pub fn block_of<'a>(blocks: &'a Blocks, id: &str) -> Option<&'a Block> {
    let has = |block: &&Block| block.rows.iter().any(|one| one == id);
    blocks.get(id).or_else(|| blocks.values().find(has))
}

/// Every main chat's sub-sessions. `stand_ins` are the missing chats that
/// have a row in the list, so their sub-sessions stand under that row.
pub(super) fn blocks(
    tree: &Tree,
    stand_ins: &HashSet<String>,
    view: &View,
    archived: &Archived,
    times: &Times,
) -> Blocks {
    let chats = tree.chats;
    let chat_at = |id: &str| tree.by_id.get(id).map(|at| &chats[*at]);
    let attic = &view.attic;
    let parent_of = |id: &str| match chat_at(id) {
        Some(chat) => chat.parent.as_deref(),
        None => attic.get(id).and_then(|record| record.parent.as_deref()),
    };
    let first_made = |id: &str| chat_at(id).map_or(u64::MAX, |chat| chat.created);
    let mut blocks = Blocks::new();
    let mut subs: Vec<&Chat> = chats.iter().filter(|chat| is_sub(chat)).collect();
    subs.sort_by(|a, b| a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id)));
    for sub in subs {
        let id = sub.id.key();
        let (above, turns) = climb(id, &parent_of);
        let main = match turns {
            Some(first) => above[first..]
                .iter()
                .copied()
                .min_by_key(|id| (first_made(id), *id)),
            None => {
                let row = above[1..].iter().find(|id| stand_ins.contains(**id));
                row.or(above.last()).copied()
            }
        };
        let Some(main) = main.filter(|main| *main != id) else {
            continue;
        };
        let block = blocks.entry(main.to_string()).or_insert_with(|| {
            let name = chat_at(main).map(|chat| &chat.title);
            let name = name.or_else(|| attic.get(main).map(|record| &record.title));
            Block {
                main: main.to_string(),
                name: name
                    .or_else(|| archived.get(main))
                    .cloned()
                    .unwrap_or_default(),
                listed: match tree.by_id.get(main) {
                    Some(at) => tree.kept[*at],
                    None => stand_ins.contains(main),
                },
                rows: Vec::new(),
            }
        });
        block.rows.push(id.to_string());
    }
    for block in blocks.values_mut() {
        sort_subs(&mut block.rows, times);
    }
    blocks
}

/// The rows of the block at the right, in the order of `ids`.
pub fn rows(ids: &[String], block: &Block, chats: &[Chat], saved: &Saved) -> Vec<ChatLine> {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    ids.iter()
        .filter_map(|id| by_id.get(id.as_str()))
        .map(|chat| {
            let id = chat.id.key();
            let hidden = is_hidden(saved, chat);
            ChatLine {
                kept: saved.kept.contains_key(id),
                note: saved.notes.get(id).cloned(),
                subs: Looks {
                    short: Some(short_name(&block.name, &chat.title)),
                    eye: Some(Eye {
                        open: block.listed && !hidden,
                        hidden,
                    }),
                    ..Looks::default()
                },
                ..ChatLine::of((*chat).clone())
            }
        })
        .collect()
}

/// Between the name of a main chat and that of its sub-session.
pub const UNDER: &str = " \u{203a} ";

/// What stands after the main chat's name: " \u{203a} Lab".
pub fn under(main: &str, sub: &str) -> String {
    format!("{UNDER}{}", short_name(main, sub))
}

const FORK: &str = "(fork)";

/// A word as it is compared: in lower case, without the marks around it.
fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// The sub-session's name without the words of its main chat's name and
/// without "(fork)": "Photo tagger: roadmap" and "Photo tagger Lab" give
/// "Lab". The words go from the start of the name, and elsewhere where two or
/// more of them follow one another; a single one in the middle belongs to the
/// name ("Search by number" under "Number theory"). When nothing is left, it
/// is the whole name.
pub fn short_name(main: &str, sub: &str) -> String {
    let main: HashSet<String> = main.split_whitespace().map(bare).collect();
    let is_fork = |part: &[u8]| part.eq_ignore_ascii_case(FORK.as_bytes());
    let forkless = match sub.as_bytes().windows(FORK.len()).position(is_fork) {
        Some(at) => format!("{} {}", &sub[..at], &sub[at + FORK.len()..]),
        None => sub.to_string(),
    };
    let words: Vec<&str> = forkless.split_whitespace().collect();
    let known = |word: &&str| {
        let bare = bare(word);
        // A dash between two of its words goes with them.
        bare.is_empty() || main.contains(&bare)
    };
    let mut left: Vec<&str> = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let run = words[at..].iter().take_while(|word| known(word)).count();
        let real = words[at..at + run]
            .iter()
            .filter(|word| !bare(word).is_empty())
            .count();
        if run == 0 {
            left.push(words[at]);
            at += 1;
        } else {
            if at > 0 && real < 2 {
                left.extend(&words[at..at + run]);
            }
            at += run;
        }
    }
    let name = left.join(" ");
    let joins = |c: char| c.is_whitespace() || "-\u{2013}\u{2014}:,/|&\u{b7}\u{203a}".contains(c);
    let name = name.trim_matches(joins);
    // A fork in a terminal is called "Fork of" and then its chat's name.
    let says_something = name.chars().any(char::is_alphanumeric);
    if says_something && !name.eq_ignore_ascii_case("fork of") {
        with_capital(name)
    } else {
        with_capital(sub.trim())
    }
}

/// "the design" gives "The design"; "iPhone" stays as it is.
fn with_capital(name: &str) -> String {
    let first = name.split_whitespace().next().unwrap_or_default();
    let mut letters = name.chars();
    match letters.next() {
        Some(letter) if first.chars().all(char::is_lowercase) => {
            letter.to_uppercase().chain(letters).collect()
        }
        _ => name.to_string(),
    }
}
