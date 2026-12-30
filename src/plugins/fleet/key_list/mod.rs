//! The list of all keys: F1 opens a box over the window with every key that
//! works in Fleet, in groups. Open are the keys of the page or the part that
//! has the keyboard, those of the tabs and those that work everywhere; every
//! other page or part is one line that unfolds. At the end are the hotkeys
//! that work from any app, with the keys the user gave them. What is typed
//! leaves only the lines that have all its words, in the keys, the words or
//! the name of the group, and nothing is folded then. Esc or F1 closes the
//! box. Its frame is in `overlay`.
//!
//! - `table`: the keys.
//! - `folds`: which groups are folded, and the keyboard on their lines.
//! - `draw`: the groups in one column or two.

mod draw;
mod folds;
mod table;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use egui::{Key, Ui, Vec2};

use super::chat_tabs;
use super::news::Tab;
use super::overlay::{Act, Content};
use super::page::{self, walk, Page};
use super::projects;
use super::rows::Look;
use super::subs;
use super::switcher;
use super::window::DeckUi;
use draw::Item;
use folds::Folds;
use table::{Place, TABLE};

pub const HINT: &str = "Search the keys";
pub const KEYS: &str =
    "\u{2191} \u{2193} choose \u{b7} Enter unfold or fold \u{b7} PgUp PgDn scroll \u{b7} Esc or F1 close";
/// The same while something is typed: nothing is folded then.
pub const KEYS_TYPED: &str = "\u{2191} \u{2193} PgUp PgDn scroll \u{b7} Esc or F1 close";

/// Room for two columns.
const WIDTH: f32 = 1040.0;
/// How far an arrow key scrolls when it has no line to go to.
const STEP: f32 = 60.0;

/// The hotkeys of Fleet that have keys: what each does, and its keys as the
/// user set them.
pub type Hotkeys = Arc<[(String, String)]>;

/// A line of the box.
struct Row {
    place: Place,
    keys: Vec<String>,
    does: String,
}

impl Row {
    fn has(&self, word: &str) -> bool {
        let texts = [self.place.title(), &self.does];
        let mut texts = texts
            .into_iter()
            .chain(self.keys.iter().map(String::as_str));
        texts.any(|text| text.to_lowercase().contains(word))
    }
}

pub struct KeyList {
    /// In the order of the box.
    rows: Vec<Row>,
    /// The places the keyboard is in now: their keys are at the top.
    here: Vec<Place>,
    text: String,
    folds: Folds,
    /// Where all stands, from `height`.
    items: Vec<Item>,
    /// The height of it all, and of the part that shows.
    total: f32,
    shown: f32,
    scrolled: f32,
}

impl KeyList {
    pub fn new(state: &DeckUi) -> Self {
        let here = here(state);
        let others = Place::ALL.into_iter().filter(|place| !here.contains(place));
        let is_open = |place: &Place| {
            here.contains(place) || matches!(place, Place::Everywhere | Place::OpenTabs)
        };
        let folds = Folds::new(others.clone().filter(|place| !is_open(place)));
        let mut rows = Vec::new();
        let of_table = |place: Place| {
            let of_place = TABLE.iter().filter(move |entry| entry.place == place);
            of_place.map(move |entry| Row {
                place,
                keys: entry.keys.iter().map(|key| key.to_string()).collect(),
                does: entry.does.to_string(),
            })
        };
        let inside = here.iter().copied().chain(others);
        for place in inside.filter(|place| *place != Place::Outside) {
            rows.extend(of_table(place));
        }
        rows.extend(state.hotkeys.iter().map(|(does, keys)| Row {
            place: Place::Outside,
            keys: vec![keys.clone()],
            does: does.clone(),
        }));
        let mut hotkeys = state.hotkeys.iter();
        if hotkeys.any(|(does, _)| does == switcher::LABEL) {
            rows.extend(of_table(Place::Outside));
        }
        KeyList {
            rows,
            here,
            text: String::new(),
            folds,
            items: Vec::new(),
            total: 0.0,
            shown: 0.0,
            scrolled: 0.0,
        }
    }

    /// Something is typed: only what matches shows, and nothing is folded.
    fn is_searched(&self) -> bool {
        !self.text.trim().is_empty()
    }

    fn is_folded(&self, place: Place) -> bool {
        !self.is_searched() && self.folds.is_folded(place)
    }

    fn scroll(&mut self, by: f32) {
        let most = (self.total - self.shown).max(0.0);
        self.scrolled = (self.scrolled + by).clamp(0.0, most);
    }

    /// Brings a group into view: all of it, or its top when it is too long.
    fn reveal(&mut self, place: Place) {
        let Some((top, bottom)) = draw::span(&self.items, place) else {
            return;
        };
        let to = self.scrolled.max(bottom - self.shown).min(top);
        self.scrolled = to.max(0.0);
    }

    /// The places in `rows` of what the typed words leave.
    fn found(&self) -> Vec<usize> {
        let text = self.text.to_lowercase();
        let words: Vec<&str> = text.split_whitespace().collect();
        let rows = self.rows.iter().enumerate();
        rows.filter(|(_, row)| words.iter().all(|word| row.has(word)))
            .map(|(at, _)| at)
            .collect()
    }
}

/// The places that have the keyboard, the nearest first.
fn here(state: &DeckUi) -> Vec<Place> {
    let mut here = Vec::new();
    if state.page.shown && state.page.focused {
        here.push(match page::on(state) {
            _ if projects::page::is_on(state) => Place::StatsPage,
            Page::Stats => Place::StatsPage,
            Page::Tasks if walk::has_open(state) => Place::Task,
            Page::Tasks => Place::TasksPage,
            Page::Sessions => Place::SessionsPage,
            Page::Roadmap => Place::RoadmapPage,
        });
        if chat_tabs::shows(state) {
            here.push(Place::OpenTabs);
        }
        return here;
    }
    if subs::has_keys(state) {
        return vec![Place::Subs, Place::List];
    }
    match state.news.tab {
        Tab::Chats if state.find.open => here.extend([Place::Search, Place::List]),
        Tab::Chats => here.push(Place::List),
        Tab::Inbox => here.extend([Place::InboxTab, Place::List]),
        Tab::Tasks if walk::over(state) => here.push(Place::Task),
        Tab::Tasks => here.push(Place::TasksTab),
        Tab::Projects => here.push(Place::ProjectsTab),
        Tab::Servers => here.push(Place::ServersTab),
        Tab::Stats => here.push(Place::StatsTab),
    }
    here
}

impl Content for KeyList {
    fn hint(&self) -> &'static str {
        HINT
    }

    fn width(&self) -> f32 {
        WIDTH
    }

    fn typed(&mut self, text: &str) {
        self.text = text.to_string();
        self.scrolled = 0.0;
    }

    fn key(&mut self, key: Key, _ctrl: bool) -> Option<Act> {
        let page = (self.shown - STEP).max(STEP);
        let searched = self.is_searched();
        match key {
            Key::ArrowUp | Key::ArrowDown => {
                let up = key == Key::ArrowUp;
                // Past the last line: on to what is only read.
                if searched || !self.folds.step(up) {
                    self.scroll(if up { -STEP } else { STEP });
                }
            }
            Key::ArrowRight if !searched => self.folds.fold_marked(Some(false)),
            Key::ArrowLeft if !searched => self.folds.fold_marked(Some(true)),
            Key::Enter if !searched => self.folds.fold_marked(None),
            Key::PageUp => self.scroll(-page),
            Key::PageDown => self.scroll(page),
            Key::Home => self.scroll(-self.total),
            Key::End => self.scroll(self.total),
            _ => {}
        }
        None
    }

    fn height(&mut self, ui: &Ui, look: &Look, room: Vec2) -> f32 {
        (self.items, self.total) = draw::placed(ui.painter(), look, self, room);
        self.shown = self.total.min(room.y);
        if let Some(place) = self.folds.take_reveal() {
            self.reveal(place);
        }
        // A folded group can leave less to scroll.
        self.scroll(0.0);
        self.shown
    }

    fn show(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        if let Some(place) = draw::show(ui, look, self) {
            self.folds.click(place);
            ui.ctx().request_repaint();
        }
        None
    }

    fn foot(&self) -> &'static str {
        if self.is_searched() {
            KEYS_TYPED
        } else {
            KEYS
        }
    }
}
