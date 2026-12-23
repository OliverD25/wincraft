//! The search in the list: which chats match what is typed, and the list cut
//! down to them. Case does not matter and the text may sit anywhere in a
//! word. Groups and the cold area keep their fold state and shrink to their
//! matches; their counts count the matches. Hidden chats are not searched.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::list::emit::most_urgent;
use crate::list::icons;
use crate::list::model::{self, ChatLine, ColdLine, Fold, GroupLine, Line, View, DAY_MS};
use crate::list::outside::{OutsideLine, Place, SubLine};
use crate::list::store::Saved;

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

/// A part of the list: a group, the cold area, or chats outside both.
pub enum Head<'a> {
    Group(&'a GroupLine),
    Cold,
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
            Line::Cold(_) => {
                hidden = false;
                parts.push((Head::Cold, Vec::new()));
            }
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => hidden = true,
            Line::Space(_) | Line::Outside(_) | Line::Sub(_) => {}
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
/// be searched, each under its group or the cold area.
pub fn unfolded(saved: &Saved) -> Saved {
    let mut saved = saved.clone();
    for group in &mut saved.groups {
        group.folded = false;
    }
    saved.folded_chats.clear();
    saved.cold_open = true;
    saved
}

/// What filtering found.
pub struct Filtered {
    pub lines: Vec<Line>,
    pub matched: usize,
    pub total: usize,
}

/// The lines of `all` (built from `unfolded`) that match `needle`. A group
/// whose name matches shows whole. Groups and the cold area take their
/// fold state from `saved`; a part with no match is left out.
pub fn filter(all: &[Line], needle: &str, saved: &Saved, now: u64) -> Filtered {
    let wanted = |head: &Head, chat: &ChatLine| in_group(head, needle) || chat_hits(chat, needle);
    filter_where(all, &wanted, saved, now)
}

/// The sub-sessions under each main chat, from lines where all are open.
fn subs_of(all: &[Line]) -> HashMap<&str, Vec<&SubLine>> {
    let mut subs: HashMap<&str, Vec<&SubLine>> = HashMap::new();
    let mut main = None;
    for line in all {
        match line {
            Line::Outside(line) => main = Some(line.main.as_str()),
            Line::Sub(sub) => {
                if let Some(main) = main {
                    subs.entry(main).or_default().push(sub);
                }
            }
            _ => main = None,
        }
    }
    subs
}

/// The part is a group whose name matches.
pub fn in_group(head: &Head, needle: &str) -> bool {
    matches!(head, Head::Group(group) if hits(&group.name, needle))
}

/// The lines of `all` (built from `unfolded`) with the chats that `wanted`
/// picks, in the same shape as `filter`.
pub fn filter_where(
    all: &[Line],
    wanted: &dyn Fn(&Head, &ChatLine) -> bool,
    saved: &Saved,
    now: u64,
) -> Filtered {
    let mut lines = Vec::new();
    let subs = subs_of(all);
    let (mut matched, mut total) = (0, 0);
    for (head, chats) in parts(all) {
        total += chats.iter().filter(|chat| !chat.stand_in).count();
        // A main chat is found by a sub-session that is not in the list too,
        // and then its line shows the found ones, open.
        let mut under: HashMap<&str, Under> = HashMap::new();
        let mut found: Vec<&ChatLine> = Vec::new();
        for chat in chats {
            let id = chat.chat.id.key();
            let own = subs.get(id).map_or(&[][..], Vec::as_slice);
            let hits = own.iter().copied().filter(|sub| wanted(&head, &sub.line));
            let hits: Vec<&SubLine> = hits.collect();
            let itself = wanted(&head, chat);
            if itself || !hits.is_empty() {
                found.push(chat);
            }
            let open = !hits.is_empty() && !itself;
            let subs = if itself { own.to_vec() } else { hits };
            if !subs.is_empty() {
                under.insert(id, Under { subs, open });
            }
        }
        let real: Vec<&model::Chat> = found
            .iter()
            .filter(|chat| !chat.stand_in)
            .map(|chat| &chat.chat)
            .collect();
        if found.is_empty() {
            continue;
        }
        matched += real.len();
        let open = match head {
            Head::Group(group) => {
                let folded = saved
                    .groups
                    .iter()
                    .find(|g| g.id == group.key)
                    .is_some_and(|g| g.folded);
                let urgent = most_urgent(real.iter().copied());
                lines.push(Line::Group(GroupLine {
                    chats: real.len(),
                    folded,
                    roll: urgent.map_or(model::Mark::Unknown, |chat| chat.mark),
                    roll_since: urgent.and_then(|chat| chat.since),
                    ..group.clone()
                }));
                !folded
            }
            Head::Cold => {
                let days: Vec<u64> = real
                    .iter()
                    .map(|chat| chat.since.map_or(0, |at| now.saturating_sub(at) / DAY_MS))
                    .collect();
                lines.push(Line::Cold(ColdLine {
                    chats: real.len(),
                    days: (
                        days.iter().copied().min().unwrap_or(0),
                        days.iter().copied().max().unwrap_or(0),
                    ),
                    open: saved.cold_open,
                }));
                saved.cold_open
            }
            Head::Loose => true,
        };
        if open {
            with_subs(&mut lines, tree(&found), &under, saved, now);
        }
    }
    Filtered {
        lines,
        matched,
        total,
    }
}

/// The sub-sessions a found chat shows, and whether a match opens them.
struct Under<'a> {
    subs: Vec<&'a SubLine>,
    open: bool,
}

/// The rows, and under each main chat and its forks the line of its other
/// sub-sessions.
fn with_subs(
    lines: &mut Vec<Line>,
    rows: Vec<ChatLine>,
    under: &HashMap<&str, Under>,
    saved: &Saved,
    now: u64,
) {
    if under.is_empty() {
        lines.extend(rows.into_iter().map(|row| Line::Chat(Box::new(row))));
        return;
    }
    let add = |lines: &mut Vec<Line>, main: &str, place: Place| {
        let Some(Under { subs, open }) = under.get(main) else {
            return;
        };
        let open = *open || saved.outside_open.contains(main);
        let chats = subs.iter().map(|sub| &sub.line.chat);
        lines.push(Line::Outside(OutsideLine::new(
            main,
            chats,
            (open, place.clone()),
            now,
        )));
        for sub in subs.iter().filter(|_| open) {
            lines.push(Line::Sub(Box::new(SubLine {
                place: place.clone(),
                ..(*sub).clone()
            })));
        }
    };
    // The chats whose forks may still follow, the nearest last.
    let mut above: Vec<(String, Place)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for row in rows {
        while above.last().is_some_and(|(_, p)| p.depth > row.depth) {
            if let Some((main, place)) = above.pop() {
                add(lines, &main, place);
            }
        }
        let mut rails = row.rails.clone();
        if row.depth > 0 {
            rails.push(!row.last);
        }
        let place = Place {
            depth: row.depth + 1,
            rails,
            badge: row.badge.is_some(),
        };
        if seen.insert(row.chat.id.to_string()) {
            above.push((row.chat.id.to_string(), place));
        }
        lines.push(Line::Chat(Box::new(row)));
    }
    while let Some((main, place)) = above.pop() {
        add(lines, &main, place);
    }
}

/// The tree lines of the rows left: a fork whose chat is not shown moves
/// to the top level, and the rails and ends follow the rows that are left.
fn tree(found: &[&ChatLine]) -> Vec<ChatLine> {
    let mut depth_of: HashMap<&str, usize> = HashMap::new();
    let mut depths = Vec::with_capacity(found.len());
    for line in found {
        let depth = match line.chat.parent.as_deref().and_then(|p| depth_of.get(p)) {
            Some(parent) if line.depth > 0 => parent + 1,
            _ => 0,
        };
        depth_of.insert(&line.chat.id, depth);
        depths.push(depth);
    }
    let mut out = Vec::with_capacity(found.len());
    for (at, line) in found.iter().enumerate() {
        let depth = depths[at];
        let later = &depths[at + 1..];
        let goes_on = |level: usize| {
            later
                .iter()
                .take_while(|d| **d > level)
                .any(|d| *d == level + 1)
        };
        let mut line = (*line).clone();
        line.rails = (0..depth.saturating_sub(1)).map(goes_on).collect();
        line.last = depth == 0
            || !later
                .iter()
                .take_while(|d| **d >= depth)
                .any(|d| *d == depth);
        line.depth = depth;
        let has_forks = found[at + 1..]
            .iter()
            .any(|other| other.chat.parent.as_deref() == Some(line.chat.id.key()));
        if line.fold != Fold::None {
            line.fold = if has_forks { Fold::Open } else { Fold::None };
        }
        out.push(line);
    }
    out
}

/// The view with every chat in it that is not hidden: nothing folded, and
/// the chats without a window too.
pub fn everything(view: &View) -> View {
    View {
        only_open: false,
        hidden_open: false,
        saved: unfolded(&view.saved),
        ..view.clone()
    }
}
