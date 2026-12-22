//! Search in ClaudeDeck (design section 19): a magnifier at the right of
//! the tabs, a box under them, and the list cut down to the chats whose
//! name, note, project, group or emoji holds the typed text. Case does not
//! matter and the text may sit anywhere in a word. Hidden chats and server
//! chats are not searched. Groups and the cold area keep their fold state
//! and shrink to their matches; their counts count the matches. The search
//! lives only in memory: after a restart the box is closed.
//!
//! The keys: Ctrl+F, or a letter that is not N, opens the box (N and the
//! digits keep their jobs in the list). In the box every key types; Up and
//! Down move over the matches, Enter opens the picked chat, Esc clears and
//! closes the box. The palette's rows for the chats are in `palette`.

mod draw;
pub mod palette;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use egui::{Key, Ui};

use super::emit::most_urgent;
use super::keys::Asked;
use super::model::{self, ChatLine, ColdLine, Fold, GroupLine, Line, View, DAY_MS};
use super::store::Saved;
use super::window::{DeckUi, Pick};
use super::Settings;

pub(super) use draw::{field, icon, marked, no_match, ROOM};

pub const PLACEHOLDER: &str = "Search chats";
pub const TIP: &str = "Search chats (Ctrl+F)";
pub const CLEAR_TIP: &str = "Clear the search (Esc)";
pub const KEEP_KEYS: &str = "N and 0\u{2013}9 keep their keys";
pub const ESC_CLEARS: &str = "Esc clears the search.";
pub const NOT_SEARCHED: &str = "Hidden chats and server chats are not searched.";
/// The name of the cold area's chats in the palette's second line.
pub const COLD_GROUP: &str = "Cold chats";

/// "No chat matches “zeta”."
pub fn no_match_line(text: &str) -> String {
    format!("No chat matches \u{201c}{}\u{201d}.", text.trim())
}

/// "5 of 10" at the right of the box.
pub fn count_text(matched: usize, total: usize) -> String {
    format!("{matched} of {total}")
}

/// The box and what it found.
#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub text: String,
    /// Put the keyboard in the box on the next frame, the cursor at the end.
    pub(super) focus: bool,
    /// Select the whole text on the next frame (Ctrl+F with the box open).
    pub(super) select_all: bool,
    /// Opened from mini mode: Enter or Esc goes back to it.
    pub(super) from_mini: bool,
    /// The box asked to go back to mini mode; the keys pass it on.
    pub(super) back_to_mini: bool,
    found: Option<Found>,
}

/// The lines filtered for one text, and what they were made from.
struct Found {
    source: Arc<Vec<Line>>,
    needle: String,
    lines: Arc<Vec<Line>>,
    matched: usize,
    total: usize,
}

impl Find {
    /// The text as it is matched: trimmed and in lower case.
    pub fn needle(&self) -> String {
        needle(&self.text)
    }

    /// Something is typed: the list shows the matches only.
    pub fn active(&self) -> bool {
        self.open && !self.needle().is_empty()
    }

    /// The matches and the chats searched, for "5 of 10".
    pub fn counts(&self) -> (usize, usize) {
        self.found
            .as_ref()
            .map_or((0, 0), |found| (found.matched, found.total))
    }

    /// Opens the box with `text` in it and the keyboard in it.
    pub(super) fn start(&mut self, text: &str, from_mini: bool) {
        self.open = true;
        self.text = text.to_string();
        self.focus = true;
        self.from_mini = from_mini;
    }

    /// Esc, the × or a second click on the icon: the text goes and the box
    /// closes. Returns whether to go back to mini mode.
    pub(super) fn close(&mut self) -> bool {
        let back = std::mem::take(&mut self.from_mini);
        *self = Find::default();
        back
    }
}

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
                .is_some_and(|emoji| super::icons::hits(emoji, needle)))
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
            Line::Hidden(_) | Line::Add(_) => hidden = true,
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
    let mut lines = Vec::new();
    let (mut matched, mut total) = (0, 0);
    for (head, chats) in parts(all) {
        total += chats.iter().filter(|chat| !chat.stand_in).count();
        let whole = matches!(head, Head::Group(group) if hits(&group.name, needle));
        let found: Vec<&ChatLine> = chats
            .into_iter()
            .filter(|chat| whole || chat_hits(chat, needle))
            .collect();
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
            lines.extend(tree(&found).into_iter().map(|c| Line::Chat(Box::new(c))));
        }
    }
    Filtered {
        lines,
        matched,
        total,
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

/// The view the search builds its lines from: the user's, unfolded.
fn view(state: &DeckUi, settings: &Settings) -> View {
    View {
        only_open: super::no_windows::only_open(settings.only_open, state.cache.all_shown),
        fold_cold: settings.fold_cold,
        hidden_open: false,
        add_open: false,
        saved: unfolded(&state.saved),
        cold_ms: settings.cold_ms(),
        favorites: state.favorites.list.clone(),
    }
}

/// The lines the list shows this frame: the built lines, or while
/// something is typed, the matches. When the text changed, the first
/// match is picked.
pub(super) fn lines(state: &mut DeckUi, settings: &Settings, now: u64) -> Arc<Vec<Line>> {
    let source = Arc::clone(&state.cache.lines);
    let needle = state.find.needle();
    if !state.find.open || needle.is_empty() {
        state.find.found = None;
        return source;
    }
    let same = state
        .find
        .found
        .as_ref()
        .is_some_and(|found| Arc::ptr_eq(&found.source, &source) && found.needle == needle);
    if !same {
        let text_changed = state
            .find
            .found
            .as_ref()
            .is_none_or(|found| found.needle != needle);
        let all = model::lines(&state.chats, &state.archived, &view(state, settings), now);
        let filtered = filter(&all, &needle, &state.saved, now);
        let lines = Arc::new(filtered.lines);
        if text_changed {
            if let Some(first) = matches(&lines).into_iter().next() {
                state.selected = Some(first);
                state.scroll_to_selected = true;
            }
        }
        state.find.found = Some(Found {
            source,
            needle,
            lines,
            matched: filtered.matched,
            total: filtered.total,
        });
    }
    state
        .find
        .found
        .as_ref()
        .map_or_else(|| Arc::clone(&state.cache.lines), |f| Arc::clone(&f.lines))
}

/// The chats Up and Down move over in the box, top to bottom.
pub fn matches(lines: &[Line]) -> Vec<Pick> {
    lines
        .iter()
        .filter_map(|line| match line {
            Line::Chat(chat) if !chat.stand_in && !chat.hidden => {
                Some(Pick::Chat(chat.chat.id.to_string()))
            }
            _ => None,
        })
        .collect()
}

/// The letter that opens the box with itself in it: a letter typed with
/// no Ctrl or Alt, not N (which adds a note) and not K (which keeps the
/// chat).
pub fn opening_letter(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    let opens = first.is_alphabetic() && !matches!(first, 'n' | 'N' | 'k' | 'K');
    opens.then_some(first)
}

/// The keys that open the box, and with the box open, the keys the list
/// must not get. Returns None when the list's own keys should run.
/// `mini`: the window is in mini mode, so opening goes to the full list.
pub(super) fn keys(ui: &Ui, state: &mut DeckUi, busy: bool, mini: bool) -> Option<Asked> {
    if std::mem::take(&mut state.find.back_to_mini) {
        return Some(Asked {
            mini: true,
            ..Asked::default()
        });
    }
    if busy {
        return None;
    }
    let (ctrl_f, letter, ctrl_m, quick) = ui.ctx().input(|i| {
        let plain = !i.modifiers.command && !i.modifiers.alt;
        let letter = i.events.iter().find_map(|event| match event {
            egui::Event::Text(text) if plain => opening_letter(text),
            _ => None,
        });
        (
            i.modifiers.command && i.key_pressed(Key::F),
            letter,
            i.modifiers.command && i.key_pressed(Key::M),
            i.modifiers.command && i.key_pressed(Key::Comma),
        )
    });
    let chats_tab = state.news.tab == super::news::Tab::Chats;
    if !state.find.open {
        let letter = letter.filter(|_| chats_tab || mini);
        if !ctrl_f && letter.is_none() {
            return None;
        }
        state.news.tab = super::news::Tab::Chats;
        let text = letter.map(String::from).unwrap_or_default();
        state.find.start(&text, mini);
        return Some(Asked {
            mini,
            ..Asked::default()
        });
    }
    if !chats_tab {
        return None;
    }
    if ctrl_m {
        state.find.close();
        return Some(Asked {
            mini: true,
            ..Asked::default()
        });
    }
    if ctrl_f {
        state.find.select_all = true;
        state.find.focus = true;
    }
    Some(Asked {
        quick,
        ..Asked::default()
    })
}
