//! Ctrl+Right and Ctrl+Left: the keyboard goes to the right part and back.

use egui::{vec2, Event, Key, Modifiers};

use super::deck::Deck;
use super::pictures::{deck, walked};
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::model::Line;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::window::Pick;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn scene(width: f32) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([width, 1200.0]));
    deck.settle();
    deck
}

fn go(deck: &mut Deck, right: bool) {
    let key = if right {
        Key::ArrowRight
    } else {
        Key::ArrowLeft
    };
    deck.key_with(key, CTRL);
    deck.settle();
}

/// Picks the first group and gives its key.
fn pick_group(deck: &mut Deck) -> String {
    let group = deck.lines().iter().find_map(|line| match line {
        Line::Group(group) if !group.folded => Some(group.key.clone()),
        _ => None,
    });
    let group = group.expect("a group");
    deck.state.selected = Some(Pick::Group(group.clone()));
    deck.settle();
    group
}

fn is_folded(deck: &Deck, key: &str) -> bool {
    deck.lines()
        .iter()
        .any(|line| matches!(line, Line::Group(group) if group.key == key && group.folded))
}

#[test]
fn they_go_to_the_right_part_and_back_and_stay_at_the_end() {
    let mut deck = scene(1463.0);
    for (right, focused) in [
        (false, false),
        (true, true),
        (true, true),
        (false, false),
        (false, false),
    ] {
        go(&mut deck, right);
        assert_eq!(deck.state.page.focused, focused);
    }
    assert!(deck.clicked.is_empty(), "nothing is hidden or shown");
    go(&mut deck, true);
    deck.key(Key::F6);
    assert!(!deck.state.page.focused, "F6 goes on as before");
    deck.key(Key::F6);
    deck.key(Key::Escape);
    assert!(!deck.state.page.focused, "and so does Esc");
}

#[test]
fn they_do_not_do_what_the_plain_arrows_do() {
    let mut deck = scene(1463.0);
    let group = pick_group(&mut deck);
    go(&mut deck, false);
    assert!(!is_folded(&deck, &group), "Ctrl+Left folds nothing");
    deck.key(Key::ArrowLeft);
    deck.settle();
    assert!(is_folded(&deck, &group), "the plain key does");
    go(&mut deck, true);
    assert!(is_folded(&deck, &group), "Ctrl+Right unfolds nothing");
    assert_eq!(deck.state.page.page, Page::Stats);
    go(&mut deck, true);
    assert_eq!(deck.state.page.page, Page::Stats, "the page stays");
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.page.page, Page::Tasks, "the plain key turns it");
}

#[test]
fn they_work_from_every_tab_of_the_list() {
    for tab in [Tab::Waits, Tab::Tasks, Tab::News, Tab::Stats] {
        let mut deck = scene(1463.0);
        deck.state.news.tab = tab;
        deck.settle();
        go(&mut deck, true);
        assert!(deck.state.page.focused, "{tab:?}");
        go(&mut deck, false);
        assert!(!deck.state.page.focused, "{tab:?}");
        assert_eq!(deck.state.news.tab, tab);
    }
}

#[test]
fn a_hidden_right_part_shows_first_and_left_never_hides_it() {
    // Hidden by the setting, and too narrow a window.
    for (width, setting) in [(1100.0, false), (500.0, true)] {
        let mut deck = scene(width);
        deck.settings.right_part = setting;
        deck.settle();
        let group = pick_group(&mut deck);
        go(&mut deck, false);
        assert!(deck.clicked.is_empty(), "Ctrl+Left shows and hides nothing");
        assert!(!is_folded(&deck, &group), "and folds nothing");
        go(&mut deck, true);
        assert_eq!(deck.clicked, [Click::RightPart]);
        deck.settings.right_part = true;
        deck.screen.size = vec2(1100.0, 1200.0);
        deck.settle();
        assert!(deck.state.page.focused, "it has the keyboard once it shows");
        go(&mut deck, false);
        assert!(deck.state.page.shown && !deck.state.page.focused);
        assert_eq!(deck.clicked.len(), 1);
    }
}

#[test]
fn a_key_held_down_asks_for_the_right_part_once() {
    let mut deck = scene(500.0);
    let held = Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: CTRL,
    };
    // It never comes up, so egui sees that it repeats.
    for _ in 0..4 {
        deck.frame(vec![held.clone()]);
    }
    assert_eq!(deck.clicked, [Click::RightPart]);
}

#[test]
fn they_do_nothing_in_mini_mode() {
    let mut deck = scene(1100.0);
    let group = pick_group(&mut deck);
    deck.settings.mini = true;
    deck.settle();
    for right in [true, false] {
        go(&mut deck, right);
        assert!(!deck.state.page.focused && deck.clicked.is_empty());
        assert!(!is_folded(&deck, &group));
    }
}

#[test]
fn a_text_field_keeps_them_for_its_words() {
    let mut deck = scene(1463.0);
    deck.key_with(Key::F, CTRL);
    deck.settle();
    deck.frame(vec![Event::Text("plan map".to_string())]);
    go(&mut deck, false);
    go(&mut deck, true);
    assert!(!deck.state.page.focused, "the search box");
    go(&mut deck, false);
    deck.frame(vec![Event::Text("x".to_string())]);
    assert_eq!(deck.state.find.text, "plan xmap", "one word back");

    let mut deck = scene(1463.0);
    walked(&mut deck, "note");
    go(&mut deck, false);
    assert!(deck.state.page.focused, "the note about a step");
    assert!(deck.state.page.walk.typing());
}

#[test]
fn they_wait_while_something_is_open_over_the_list() {
    let mut deck = scene(1463.0);
    deck.key_with(Key::Comma, CTRL);
    deck.state.renaming = Some(crate::plugins::fleet::window::Rename {
        id: "none".to_string(),
        text: String::new(),
        fresh: false,
        focused: false,
    });
    go(&mut deck, true);
    assert!(!deck.state.page.focused);
}
