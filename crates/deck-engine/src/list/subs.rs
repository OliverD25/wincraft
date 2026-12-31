//! The sub-sessions of a chat: which of them have a thin line in the list,
//! and the whole family for the block at the right. The rule is `automatic`:
//! a sub-session is listed while something goes on in it. The user's own
//! choice is stronger and stays until the user takes it back.
//!
//! The choice **Hide** is kept in the set of the older mark "Not needed", so
//! what the user marked then stays hidden, and an older version knows it too.

use std::collections::{HashMap, HashSet};

use super::chat::{Archived, Chat};
use super::mark::Mark;
use super::model::{ChatLine, View};
use super::order::{sort_subs, Times};
use super::outside::{climb, is_sub};
use super::store::Saved;
use super::tree::Tree;

/// How the user wants a sub-session in the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    Show,
    Hide,
    /// The rule decides (`automatic`).
    #[default]
    Auto,
}

impl Choice {
    pub const ALL: [Choice; 3] = [Choice::Show, Choice::Hide, Choice::Auto];

    /// The word an agent's command uses.
    pub fn word(self) -> &'static str {
        match self {
            Choice::Show => "show",
            Choice::Hide => "hide",
            Choice::Auto => "auto",
        }
    }

    pub fn of_word(word: &str) -> Option<Choice> {
        Choice::ALL.into_iter().find(|one| one.word() == word)
    }
}

/// What the user chose for the chat. One marked "Always keep" is to be shown.
pub fn choice(saved: &Saved, id: &str) -> Choice {
    if saved.not_needed.contains(id) {
        Choice::Hide
    } else if saved.shown_subs.contains(id) || saved.kept.contains_key(id) {
        Choice::Show
    } else {
        Choice::Auto
    }
}

/// Saves the user's choice. "Always keep" says the same as Show, so it ends
/// with Automatic. A hidden one keeps the mark: it counts again as soon as
/// the chat is shown.
pub fn choose(saved: &mut Saved, id: &str, choice: Choice) {
    saved.not_needed.remove(id);
    saved.shown_subs.remove(id);
    match choice {
        // The keep mark says it already, and one key ends that.
        Choice::Show if saved.kept.contains_key(id) => {}
        Choice::Show => {
            saved.shown_subs.insert(id.to_string());
        }
        Choice::Hide => {
            saved.not_needed.insert(id.to_string());
        }
        Choice::Auto => {}
    }
    if choice == Choice::Auto {
        saved.kept.remove(id);
    }
}

/// The rule for a sub-session the user chose nothing for: it is listed while
/// it works, asks, needs approval or has a reply nobody saw.
pub fn automatic(mark: Mark, unseen: bool) -> bool {
    let works = matches!(
        mark,
        Mark::Working | Mark::WaitsOnServer | Mark::ServerJob(_) | Mark::Background
    );
    works || unseen || mark == Mark::DoneNotSeen || mark.asks_user()
}

/// Whether the sub-session has a line now, by the choice and the rule.
pub fn wants_line(chat: &Chat, saved: &Saved) -> bool {
    match choice(saved, chat.id.key()) {
        Choice::Show => true,
        Choice::Hide => false,
        Choice::Auto => automatic(chat.mark, chat.news),
    }
}

/// How a chat's row stands in its family.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Looks {
    /// A sub-session's name without that of its main chat.
    pub short: Option<String>,
    /// On a main chat: how many sub-sessions it has.
    pub count: usize,
    /// In the block at the right only.
    pub eye: Option<Eye>,
}

/// The eye of a sub-session in the block at the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Eye {
    /// It has a line in the list.
    pub open: bool,
    /// The user's own choice made it so.
    pub own: bool,
}

/// The sub-sessions of one main chat, by id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub main: String,
    /// The main chat's name; empty for one nobody knows.
    pub name: String,
    /// Those in Fleet, and those the user chose something for, the newest
    /// message first.
    pub rows: Vec<String>,
    /// The others, in the same order.
    pub more: Vec<String>,
}

/// The families by the id of their main chat.
pub type Blocks = HashMap<String, Block>;

/// The family a chat is in, as the main chat or as a sub-session.
pub fn block_of<'a>(blocks: &'a Blocks, id: &str) -> Option<&'a Block> {
    let has = |block: &&Block| block.rows.iter().chain(&block.more).any(|one| one == id);
    blocks.get(id).or_else(|| blocks.values().find(has))
}

/// Every main chat's sub-sessions. `stand_ins` are the missing chats that
/// have a row in the list, so their sub-sessions stand under that row.
pub(super) fn blocks(
    tree: &Tree,
    stand_ins: &HashSet<String>,
    (view, saved): (&View, &Saved),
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
    let mut subs: Vec<(usize, &Chat)> = chats.iter().enumerate().collect();
    subs.retain(|(_, chat)| is_sub(chat));
    subs.sort_by(|(_, a), (_, b)| a.created.cmp(&b.created).then_with(|| a.id.cmp(&b.id)));
    for (at, sub) in subs {
        let id = sub.id.key();
        let own = choice(saved, id) != Choice::Auto;
        if sub.terminal.is_some() && !tree.kept[at] && !own {
            continue;
        }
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
                ..Block::default()
            }
        });
        let part = if tree.kept[at] || own {
            &mut block.rows
        } else {
            &mut block.more
        };
        part.push(id.to_string());
    }
    for block in blocks.values_mut() {
        sort_subs(&mut block.rows, times);
        sort_subs(&mut block.more, times);
    }
    blocks
}

/// The rows of the block at the right. `lines` are those of the list, which
/// say which sub-sessions have one.
pub fn rows(
    ids: &[String],
    block: &Block,
    chats: &[Chat],
    saved: &Saved,
    lines: &HashSet<&str>,
) -> Vec<ChatLine> {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    ids.iter()
        .filter_map(|id| by_id.get(id.as_str()))
        .map(|chat| {
            let id = chat.id.key();
            ChatLine {
                kept: saved.kept.contains_key(id),
                note: saved.notes.get(id).cloned(),
                subs: Looks {
                    short: Some(short_name(&block.name, &chat.title)),
                    count: 0,
                    eye: Some(Eye {
                        open: lines.contains(id),
                        own: choice(saved, id) != Choice::Auto,
                    }),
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
