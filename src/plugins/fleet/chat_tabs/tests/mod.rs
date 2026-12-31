//! The open tabs: the rules alone, and the whole window with them.

mod door;
mod idle;
mod keys;
mod list;
mod pictures;
mod remembers;
mod rules;
mod store;
mod window;

use std::sync::Arc;

use deck_engine::engine::Engine;
use egui::{vec2, Event, Modifiers, PointerButton, Pos2};

use super::rules::Of;
use super::DeckUi;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::model::Chat;
use crate::plugins::fleet::tests::deck::{sample, Deck};
use crate::plugins::fleet::tests::screen::{Painted, Screen};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..CTRL
};

/// The right part shows, at the right of this.
const LIST: f32 = 361.0;

fn wide(chats: Vec<Chat>, width: f32) -> Deck {
    let mut deck = Deck::new(chats, Settings::default());
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 900.0));
    deck.settle();
    deck
}

fn scene() -> Deck {
    wide(sample(), 1463.0)
}

/// The chats picked one after another in the list, each kept with T.
fn with_tabs(ids: &[&str]) -> Deck {
    let mut deck = scene();
    for id in ids {
        pick(&mut deck, id);
        deck.key(egui::Key::T);
        deck.settle();
    }
    deck
}

fn pick(deck: &mut Deck, id: &str) -> Painted {
    deck.state.selected = Some(Pick::Chat(id.to_string()));
    deck.settle()
}

/// The tabs left to right: `>` before the picked one, `?` after the preview.
fn row(deck: &Deck) -> String {
    let row = &deck.state.chat_tabs.row;
    let names = row.all().map(|tab| {
        let (Of::Chat(id) | Of::Space(id)) = &tab.of;
        let picked = row.picked().is_some_and(|picked| picked.slot == tab.slot);
        let before = if picked { ">" } else { "" };
        let after = if row.is_preview(tab.slot) { "?" } else { "" };
        format!("{before}{id}{after}")
    });
    names.collect::<Vec<_>>().join(" ")
}

/// The picked tab, the page and the row of the list are about one chat.
fn agree(deck: &Deck) {
    let state: &DeckUi = &deck.state;
    let tab = state.chat_tabs.row.picked().map(|tab| match &tab.of {
        Of::Chat(id) | Of::Space(id) => id.clone(),
    });
    assert_eq!(tab, state.page.chat, "the tab and the page");
    let picked = match &state.selected {
        Some(Pick::Chat(id)) => Some(id.clone()),
        _ => None,
    };
    assert_eq!(tab, picked, "the tab and the list");
}

/// The name of the tab of this chat in the row.
fn on_tab(painted: &Painted, name: &str) -> Pos2 {
    let there = painted
        .rects
        .iter()
        .filter(|(text, rect)| text == name && rect.left() > LIST && rect.top() < 80.0);
    let mut there: Vec<Pos2> = there.map(|(_, rect)| rect.center()).collect();
    there.sort_by(|a, b| a.y.total_cmp(&b.y));
    *there.first().unwrap_or_else(|| {
        panic!("no tab {name:?}: {:?}", painted.texts);
    })
}

/// Ctrl+W asked to hide the window.
fn hides(deck: &Deck) -> bool {
    deck.asked.iter().any(|asked| asked.hide)
}

fn button(at: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn middle_click(deck: &mut Deck, at: Pos2) {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![button(at, PointerButton::Middle, true)]);
    deck.frame(vec![button(at, PointerButton::Middle, false)]);
    deck.settle();
}
