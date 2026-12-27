//! The list of all keys: F1 opens a box over the window with every key that
//! works in Fleet, in groups. The keys of the page or the part that has the
//! keyboard come first, then the others, and at the end the hotkeys that work
//! from any app, with the keys the user gave them. What is typed leaves only
//! the lines that have all its words, in the keys, the words or the name of
//! the group. Esc or F1 closes the box. Its frame is in `overlay`.
//!
//! - `table`: the keys.
//! - `draw`: the groups in one column or two.

mod draw;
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
use super::window::DeckUi;
use draw::Item;
use table::{Place, TABLE};

pub const HINT: &str = "Search the keys";
const KEYS: &str = "\u{2191} \u{2193} scroll \u{b7} Esc or F1 close";

/// Room for two columns.
const WIDTH: f32 = 1040.0;
/// How far an arrow key scrolls.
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
        let mut rows = Vec::new();
        for place in here.iter().copied().chain(others) {
            let of_place = TABLE.iter().filter(|entry| entry.place == place);
            rows.extend(of_place.map(|entry| Row {
                place,
                keys: entry.keys.iter().map(|key| key.to_string()).collect(),
                does: entry.does.to_string(),
            }));
        }
        rows.extend(state.hotkeys.iter().map(|(does, keys)| Row {
            place: Place::Outside,
            keys: vec![keys.clone()],
            does: does.clone(),
        }));
        KeyList {
            rows,
            here,
            text: String::new(),
            items: Vec::new(),
            total: 0.0,
            shown: 0.0,
            scrolled: 0.0,
        }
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
    match state.news.tab {
        Tab::Chats if state.find.open => here.extend([Place::Search, Place::List]),
        Tab::Chats | Tab::Waits => here.push(Place::List),
        Tab::Tasks if walk::over(state) => here.push(Place::Task),
        Tab::Tasks => here.push(Place::TasksTab),
        Tab::News => here.push(Place::NewsTab),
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
        let to = match key {
            Key::ArrowUp => self.scrolled - STEP,
            Key::ArrowDown => self.scrolled + STEP,
            Key::PageUp => self.scrolled - page,
            Key::PageDown => self.scrolled + page,
            Key::Home => 0.0,
            Key::End => self.total,
            _ => self.scrolled,
        };
        self.scrolled = to.clamp(0.0, (self.total - self.shown).max(0.0));
        None
    }

    fn height(&mut self, ui: &Ui, look: &Look, room: Vec2) -> f32 {
        (self.items, self.total) = draw::placed(ui.painter(), look, self, room.x);
        self.shown = self.total.min(room.y);
        self.shown
    }

    fn show(&mut self, ui: &mut Ui, look: &Look) -> Option<Act> {
        draw::show(ui, look, self);
        None
    }

    fn foot(&self) -> &'static str {
        KEYS
    }
}
