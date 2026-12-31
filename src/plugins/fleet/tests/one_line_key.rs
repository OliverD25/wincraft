//! Ctrl+L for "One line for each chat": where it works, its place in the
//! menu, and the picked chat that stays where it is.

use egui::{vec2, Event, Key, Modifiers, Rect};

use super::deck::{sample, Deck};
use super::inbox_moves::typing_deck;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{self, HostRequest};
use crate::plugins::fleet::header::{Click, ONE_LINE_KEYS};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::quick::{self, Pick as Row};
use crate::plugins::fleet::quick_view::{self, flip_one_line, TOGGLES};
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::{Settings, ONE_LINE_KEY};

const CTRL: Modifiers = Modifiers::COMMAND;

fn deck() -> Deck {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    deck
}

fn press(repeat: bool) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(CTRL),
        Event::Key {
            key: Key::L,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers: CTRL,
        },
    ]
}

#[test]
fn ctrl_l_works_on_every_tab_and_in_the_search_box() {
    for tab in [Tab::Chats, Tab::Inbox, Tab::Tasks, Tab::Servers, Tab::Stats] {
        let mut deck = deck();
        deck.state.news.tab = tab;
        deck.settle();
        deck.key_with(Key::L, CTRL);
        assert_eq!(deck.clicked, [Click::OneLine], "{tab:?}");
    }
    let mut deck = deck();
    deck.key_with(Key::F, CTRL);
    deck.settle();
    assert!(deck.state.find.open);
    deck.key_with(Key::L, CTRL);
    assert_eq!(deck.clicked, [Click::OneLine]);
    assert!(deck.state.find.open, "the box stays open");
}

#[test]
fn ctrl_l_works_on_the_right_parts_pages() {
    let settings = Settings {
        right_part: true,
        ..Settings::default()
    };
    let mut deck = Deck::new(sample(), settings);
    deck.screen.size = vec2(1200.0, 700.0);
    deck.state.selected = Some(Pick::Chat("a1".into()));
    deck.settle();
    deck.key(Key::F6);
    assert!(deck.state.page.focused);
    deck.key_with(Key::L, CTRL);
    assert_eq!(deck.clicked, [Click::OneLine]);
}

#[test]
fn a_key_held_down_counts_once_and_other_keys_do_nothing() {
    let mut deck = deck();
    // Ctrl+Shift+L is the key of the sub-sessions (`subs_views`).
    deck.key_with(Key::L, CTRL | Modifiers::SHIFT);
    deck.key_with(Key::L, CTRL | Modifiers::ALT);
    assert!(deck.clicked.is_empty());
    assert!(!deck.settings.one_line);
    deck.frame(press(false));
    for _ in 0..5 {
        deck.frame(press(true));
    }
    assert_eq!(deck.clicked, [Click::OneLine]);
}

#[test]
fn ctrl_l_does_nothing_while_the_row_is_grey_in_mini_mode_or_with_an_open_field() {
    let quiet = |change: &dyn Fn(&mut Deck)| {
        let mut deck = deck();
        change(&mut deck);
        deck.key_with(Key::L, CTRL);
        deck.clicked.is_empty()
    };
    assert!(quiet(&|deck| deck.settings.text = false), "grey");
    assert!(quiet(&|deck| deck.settings.mini = true), "mini mode");
    assert!(!quiet(&|_| ()), "else it does");
    let (mut deck, dir) = typing_deck("one-line");
    deck.key_with(Key::L, CTRL);
    assert!(deck.clicked.is_empty(), "an answer");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn it_switches_the_setting_on_and_off_and_saves_it() {
    let bridge = ui_bridge::create();
    let mut settings = Settings::default();
    let saved = || {
        let requests: Vec<HostRequest> = bridge.host_rx.try_iter().collect();
        let of = |request: &HostRequest| match request {
            HostRequest::SetSetting { key, value, .. } if key == ONE_LINE_KEY => value.as_bool(),
            _ => None,
        };
        requests.iter().map(of).collect::<Vec<_>>()
    };
    flip_one_line(&mut settings, &bridge.to_host);
    assert!(settings.one_line);
    assert_eq!(saved(), [Some(true)]);
    flip_one_line(&mut settings, &bridge.to_host);
    assert!(!settings.one_line);
    assert_eq!(saved(), [Some(false)]);
    settings.text = false;
    flip_one_line(&mut settings, &bridge.to_host);
    assert!(!settings.one_line && saved().is_empty(), "grey");
}

/// What Ctrl+L picks with the menu open, `mini` with its own window.
fn in_the_menu(settings: &Settings) -> Option<Row> {
    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(900.0, 900.0));
    let mut state = DeckUi::default();
    state.quick.by_key = true;
    let tokens = screen.tokens();
    let mut picked = Vec::new();
    screen.settle(&mut |ui: &mut egui::Ui| {
        quick::show(ui, &mut state, settings, &tokens);
    });
    screen.frame(press(false), |ui: &mut egui::Ui| {
        picked.extend(quick::show(ui, &mut state, settings, &tokens));
    });
    assert!(state.quick.is_open(&screen.ctx), "the menu stays open");
    assert!(picked.len() < 2, "once: {picked:?}");
    picked.pop()
}

#[test]
fn with_the_menu_open_the_key_picks_its_row() {
    let at = TOGGLES.iter().position(|row| row.key == ONE_LINE_KEY);
    let settings = Settings::default();
    assert_eq!(in_the_menu(&settings), at.map(Row::View));
    let grey = Settings {
        text: false,
        ..settings
    };
    assert_eq!(in_the_menu(&grey), None);
}

#[test]
fn the_view_items_take_the_key_and_show_it_at_the_right_of_the_row() {
    let settings = Settings::default();
    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(500.0, 700.0));
    let mut picked = None;
    let mut draw = |ui: &mut egui::Ui| {
        picked = quick_view::items(ui, &settings).or(picked);
    };
    let menu = screen.settle(&mut draw);
    screen.frame(press(false), &mut draw);
    let at = TOGGLES.iter().position(|row| row.key == ONE_LINE_KEY);
    assert_eq!(picked, at.map(Row::View));
    let place = |words: &str| {
        let found = menu.rects.iter().find(|(text, _)| text == words);
        found.unwrap_or_else(|| panic!("{words}")).1
    };
    let (label, keys) = (place("One line for each chat"), place(ONE_LINE_KEYS));
    assert!(keys.left() > label.right() + 8.0);
    assert!((keys.center().y - label.center().y).abs() < 2.0);
    let shown = menu.texts.iter().filter(|text| text.contains("Ctrl+"));
    assert_eq!(shown.count(), 1, "only this row has a key");
}

/// Sixty chats in a low window, with `picked` picked and in the middle.
fn long(picked: &str) -> Deck {
    let chats = (0..60)
        .map(|at| Chat {
            text: Some(format!("Text {at}")),
            ..chat(&format!("c{at}"), Some(r"E:\a\Alpha"), at + 1)
        })
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    deck.screen.size = vec2(500.0, 480.0);
    deck.settle();
    let wanted = Pick::Chat(picked.into());
    for _ in 0..200 {
        if deck.state.selected.as_ref() == Some(&wanted) {
            break;
        }
        deck.key(Key::ArrowDown);
    }
    assert_eq!(deck.state.selected, Some(wanted));
    for _ in 0..30 {
        deck.frame(Vec::new());
    }
    deck
}

fn name_at(painted: &Painted, title: &str) -> Option<Rect> {
    let found = painted.rects.iter().find(|(text, _)| text == title);
    found.map(|(_, rect)| *rect)
}

#[test]
fn the_picked_chat_stays_in_its_place_when_the_rows_change() {
    let mut deck = long("c40");
    let title = "Chat c40";
    let before = name_at(&deck.settle(), title).expect("in view");
    for one_line in [true, false, true, false] {
        deck.settings.one_line = one_line;
        // The very first picture after the key is right already.
        let after = name_at(&deck.frame(Vec::new()), title).expect("in view");
        let moved = (after.center().y - before.center().y).abs();
        assert!(moved < 10.0, "{before:?} to {after:?}");
        assert_eq!(deck.state.selected, Some(Pick::Chat("c40".into())));
        let later = name_at(&deck.settle(), title).expect("in view");
        assert!((later.center().y - after.center().y).abs() < 1.0);
    }
}

#[test]
fn the_last_chat_stays_wholly_in_view_when_the_rows_get_higher() {
    let mut deck = long("c59");
    deck.settings.one_line = true;
    deck.settle();
    deck.settings.one_line = false;
    let after = deck.settle();
    let text = name_at(&after, "Text 59").expect("its line of text");
    assert!(text.bottom() < 480.0, "{text:?}");
}

#[test]
fn a_picked_chat_out_of_view_does_not_pull_the_list_to_it() {
    let mut deck = long("c40");
    deck.state.selected = Some(Pick::Chat("c0".into()));
    let away = deck.settle();
    assert!(name_at(&away, "Chat c0").is_none());
    deck.settings.one_line = true;
    let after = deck.settle();
    assert!(name_at(&after, "Chat c0").is_none());
}
