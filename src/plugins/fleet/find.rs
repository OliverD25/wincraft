//! Search in Fleet (design section 19): a magnifier at the right of
//! the tabs, a box under them, and the list cut down to the chats whose
//! name, note, project, group or emoji holds the typed text. Case does not
//! matter and the text may sit anywhere in a word. Hidden chats and server
//! chats are not searched. Groups keep their fold state
//! and shrink to their matches; their counts count the matches. The search
//! lives only in memory: after a restart the box is closed.
//!
//! The keys: Ctrl+F, or a letter that is not N, opens the box (N and the
//! digits keep their jobs in the list, and H while a sub-session is picked). In the box every key types; Up and
//! Down move over the matches, with Alt they move the picked chat in its group, Enter opens the picked chat, Esc clears and
//! closes the box. The palette's rows for the chats are in `palette`.

mod draw;
pub mod palette;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use deck_engine::list::folded::fold;
use deck_engine::spaces::Spaces;
use egui::{Key, Ui};

use super::keys::Asked;
use super::model::{self, Line, View};
use super::projects;
use super::subs;
use super::window::{DeckUi, Pick};
use super::Settings;

pub use deck_engine::view::find::*;
pub(super) use draw::{field, icon, loupe, marked, no_match, ICON_ROOM, ROOM};

pub const PLACEHOLDER: &str = "Search chats";
pub const TIP: &str = "Search chats (Ctrl+F)";
pub const CLEAR_TIP: &str = "Clear the search (Esc)";
pub const KEEP_KEYS: &str = "N and 0\u{2013}9 keep their keys";
pub const ESC_CLEARS: &str = "Esc clears the search.";
pub const NOT_SEARCHED: &str = "Hidden chats and server chats are not searched.";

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

/// The list with the chats of one agent only, when that filter is on. Built
/// like the matches of a search, so the hidden chats and "Add a chat…" are
/// not in it.
pub(super) fn of_agent(state: &DeckUi, settings: &Settings, now: u64) -> Option<Vec<Line>> {
    state.agents.only(settings.mini)?;
    let view = View {
        subs_open: false,
        ..view(state, settings)
    };
    let all = model::lines(&state.chats, &state.archived, &view, now);
    let wanted = |_: &Head, chat: &model::ChatLine| state.agents.shows(&chat.chat);
    let filtered = filter_where(&all, &wanted, &state.saved, state.named());
    Some(fold(filtered.lines, &state.saved))
}

/// The view the search builds its lines from: the user's, unfolded.
fn view(state: &DeckUi, settings: &Settings) -> View {
    View {
        only_open: super::no_windows::only_open(state, settings.only_open),
        stays: state.last_list.stays(),
        hidden_open: false,
        add_open: false,
        subs_open: true,
        attic: Arc::clone(&state.family.attic),
        saved: unfolded(&state.saved),
        times: (state.cache.sorted > 0).then(|| Arc::clone(&state.cache.times)),
        favorites: state.favorites.list.clone(),
        named: state.named().map(str::to_string),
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
        let agents = &state.agents;
        let wanted = |head: &Head, chat: &model::ChatLine| {
            agents.shows(&chat.chat)
                && (in_group(head, &needle)
                    || chat_hits(chat, &needle)
                    || agents.names.hits(chat, &needle))
        };
        let filtered = filter_where(&all, &wanted, &state.saved, state.named());
        let (mut lines, mut counts) = (filtered.lines, (filtered.matched, filtered.total));
        let projects = projects::shown(state, settings);
        if let Some(Spaces::Found(spaces)) = projects.as_deref() {
            let matched = projects::rows::found(&mut lines, spaces, &needle);
            counts = (counts.0 + matched, counts.1 + spaces.len());
        }
        let lines = Arc::new(lines);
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
            matched: counts.0,
            total: counts.1,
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
            Line::Space(space) => Some(projects::pick_of(space)),
            line => super::family::pick_of(line),
        })
        .collect()
}

/// The letter that opens the box with itself in it: a letter typed with
/// no Ctrl or Alt, not N (which adds a note), not K (which keeps the
/// chat) and not T (which keeps it in a tab).
pub fn opening_letter(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    let opens = first.is_alphabetic() && !matches!(first, 'n' | 'N' | 'k' | 'K' | 't' | 'T');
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
        let is_h = |letter: &char| matches!(letter, 'h' | 'H') && !mini && subs::takes_h(state);
        let letter = letter.filter(|letter| !is_h(letter));
        if !ctrl_f && letter.is_none() {
            return None;
        }
        super::news::turn_to(state, super::news::Tab::Chats);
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
