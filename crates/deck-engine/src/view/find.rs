//! The search in the list: which chats match what is typed, and the list cut
//! down to them. Case does not matter and the text may sit anywhere in a
//! word. Groups keep their fold state and shrink to their
//! matches; their counts count the matches. Hidden chats are not searched.

use std::ops::Range;

use crate::list::emit::most_urgent;
use crate::list::icons;
use crate::list::model::{self, ChatLine, GroupLine, Line, View};
use crate::list::order::ALL_ID;
use crate::list::store::Saved;
use crate::list::subs::{hidden_line, Looks};

/// The text as it is matched: trimmed and in lower case.
pub fn needle(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Where `needle` (in lower case) sits in `hay`, as byte ranges of `hay`,
/// ignoring case. Empty when it is not there or the needle is empty.
pub fn ranges(hay: &str, needle: &str) -> Vec<Range<usize>> {
    let wanted: Vec<String> = needle.chars().map(|c| c.to_lowercase().collect()).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let chars: Vec<(usize, String)> = hay
        .char_indices()
        .map(|(at, c)| (at, c.to_lowercase().collect()))
        .collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at + wanted.len() <= chars.len() {
        let same = (0..wanted.len()).all(|k| chars[at + k].1 == wanted[k]);
        if !same {
            at += 1;
            continue;
        }
        let start = chars[at].0;
        let end = chars.get(at + wanted.len()).map_or(hay.len(), |c| c.0);
        found.push(start..end);
        at += wanted.len();
    }
    found
}

pub fn hits(hay: &str, needle: &str) -> bool {
    !ranges(hay, needle).is_empty()
}

/// The name of the project a chat belongs to: the last part of its folder.
pub fn project_of(line: &ChatLine) -> Option<String> {
    line.chat.folder.as_deref().map(model::group_name)
}

/// The chat itself matches: by its name, its note, its project or the
/// emoji it shows.
pub fn chat_hits(line: &ChatLine, needle: &str) -> bool {
    !line.stand_in
        && (hits(&line.chat.title, needle)
            || line.note.as_deref().is_some_and(|note| hits(note, needle))
            || project_of(line).is_some_and(|project| hits(&project, needle))
            || line
                .icon
                .emoji()
                .is_some_and(|emoji| icons::hits(emoji, needle)))
}

/// What a chat line's tag shows while searching: the project name when the
/// chat matches by its project and not by its name, else None (the tag
/// stays as it is).
pub fn project_tag(line: &ChatLine, needle: &str) -> Option<String> {
    if needle.is_empty() || hits(&line.chat.title, needle) {
        return None;
    }
    project_of(line).filter(|project| hits(project, needle))
}

/// A part of the list: a group ("All chats" too), or chats before the first.
pub enum Head<'a> {
    Group(&'a GroupLine),
    Loose,
}

/// The lines cut into parts, each with its chat lines. The hidden chats'
/// line and everything under it are left out: they are not searched.
pub fn parts(lines: &[Line]) -> Vec<(Head<'_>, Vec<&ChatLine>)> {
    let mut parts: Vec<(Head, Vec<&ChatLine>)> = Vec::new();
    let mut hidden = false;
    for line in lines {
        match line {
            Line::Group(group) => {
                hidden = false;
                parts.push((Head::Group(group), Vec::new()));
            }
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => hidden = true,
            Line::Space(_) | Line::HiddenSubs(_) | Line::Sub(_) => {}
            Line::Chat(_) if hidden => {}
            Line::Chat(chat) if chat.hidden => {}
            Line::Chat(chat) => {
                if parts.is_empty() {
                    parts.push((Head::Loose, Vec::new()));
                }
                if let Some((_, chats)) = parts.last_mut() {
                    chats.push(chat);
                }
            }
        }
    }
    parts
}

/// The list with nothing folded, nothing hidden shown: every chat that can
/// be searched, each under its group.
pub fn unfolded(saved: &Saved) -> Saved {
    let mut saved = saved.clone();
    for group in &mut saved.groups {
        group.folded = false;
    }
    saved.all_folded = false;
    saved.folded_subs_list.clear();
    saved
}

/// What filtering found.
pub struct Filtered {
    pub lines: Vec<Line>,
    pub matched: usize,
    pub total: usize,
}

/// The lines of `all` (built from `unfolded`) that match `needle`. A group
/// whose name matches shows whole. Groups take their
/// fold state from `saved`; a part with no match is left out.
pub fn filter(all: &[Line], needle: &str, saved: &Saved) -> Filtered {
    let wanted = |head: &Head, chat: &ChatLine| in_group(head, needle) || chat_hits(chat, needle);
    filter_where(all, &wanted, saved, None)
}

/// The part is a group of the user's whose name matches. "All chats" is no
/// name to find: it would match every chat in it.
pub fn in_group(head: &Head, needle: &str) -> bool {
    matches!(head, Head::Group(group) if group.key != ALL_ID && hits(&group.name, needle))
}

/// The lines of `all` (built from `unfolded`) with the chats that `wanted`
/// picks, in the same shape as `filter`. The group `named` stays also with
/// none of them.
pub fn filter_where(
    all: &[Line],
    wanted: &dyn Fn(&Head, &ChatLine) -> bool,
    saved: &Saved,
    named: Option<&str>,
) -> Filtered {
    let mut lines = Vec::new();
    let (mut matched, mut total) = (0, 0);
    for (head, chats) in parts(all) {
        total += chats.iter().filter(|chat| !chat.stand_in).count();
        let found = found(chats, |chat| wanted(&head, chat));
        let real: Vec<&model::Chat> = found
            .iter()
            .filter(|chat| !chat.stand_in)
            .map(|chat| &chat.chat)
            .collect();
        let is_named = matches!(&head, Head::Group(g) if named == Some(g.key.as_str()));
        if found.is_empty() && !is_named {
            continue;
        }
        matched += real.len();
        let open = match head {
            Head::Group(group) => {
                let folded = saved.is_folded(&group.key);
                let mains = found.iter().filter(|line| line.depth == 0);
                let urgent = most_urgent(real.iter().copied());
                lines.push(Line::Group(GroupLine {
                    chats: mains.count(),
                    folded,
                    roll: urgent.map_or(model::Mark::Unknown, |chat| chat.mark),
                    roll_since: urgent.and_then(|chat| chat.since),
                    ..group.clone()
                }));
                !folded
            }
            Head::Loose => true,
        };
        if open {
            let mut last = None;
            for row in found {
                if row.depth == 0 {
                    lines.extend(last.take());
                    last = hidden_line(&row);
                }
                lines.push(Line::Chat(Box::new(row)));
            }
            lines.extend(last);
        }
    }
    Filtered {
        lines,
        matched,
        total,
    }
}

/// The rows left. A sub-session whose main chat is not among them stands
/// alone, as a row like any other with its whole name.
fn found(chats: Vec<&ChatLine>, wanted: impl Fn(&ChatLine) -> bool) -> Vec<ChatLine> {
    let mut has_main = false;
    let mut rows = Vec::new();
    for chat in chats {
        let is_wanted = wanted(chat);
        if chat.depth == 0 {
            has_main = is_wanted;
        }
        if is_wanted {
            let mut row = chat.clone();
            if row.depth > 0 && !has_main {
                (row.depth, row.subs) = (0, Looks::default());
            }
            rows.push(row);
        }
    }
    rows
}

/// The view with every chat in it that is not hidden: nothing folded, and
/// the chats without a window too.
pub fn everything(view: &View) -> View {
    View {
        only_open: false,
        hidden_open: false,
        subs_open: true,
        saved: unfolded(&view.saved),
        ..view.clone()
    }
}
