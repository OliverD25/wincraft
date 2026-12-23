//! Ctrl+1 and Ctrl+2: the Stats and the Tasks page of the right part from
//! anywhere in the window.

use egui::{vec2, Event, Key, Modifiers};

use super::deck::Deck;
use super::pictures::{deck, walked};
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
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

fn number(deck: &mut Deck, key: Key) {
    deck.key_with(key, CTRL);
    deck.settle();
}

/// The page that shows, and whether it has the keyboard.
fn at(deck: &Deck) -> (bool, bool) {
    (deck.state.page.page == Page::Tasks, deck.state.page.focused)
}

#[test]
fn ctrl_2_opens_tasks_and_gives_it_the_keyboard() {
    let mut deck = scene(1100.0);
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (true, true));
    deck.key(Key::ArrowDown);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(
        painted.has("All tasks"),
        "the arrows and Enter work at once"
    );
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (false, false), "again: back to the chats");
    let picked = deck.state.selected.clone();
    deck.key(Key::ArrowDown);
    assert_ne!(deck.state.selected, picked, "the list has the keyboard");
}

#[test]
fn ctrl_2_only_moves_the_keyboard_when_tasks_shows() {
    let mut deck = scene(1100.0);
    walked(&mut deck, "task");
    deck.key(Key::F6);
    assert_eq!(at(&deck), (true, false));
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (true, true));
    let painted = deck.settle();
    assert!(painted.has("4 of 9 done"), "the task is still open");
    deck.key(Key::Space);
    assert!(deck.settle().has("5 of 9 done"), "at the step it kept");
}

#[test]
fn ctrl_1_opens_stats_and_gives_the_keyboard_to_the_list() {
    let mut deck = scene(1100.0);
    number(&mut deck, Key::Num2);
    number(&mut deck, Key::Num1);
    assert_eq!(at(&deck), (false, false));
    number(&mut deck, Key::Num1);
    assert_eq!(at(&deck), (false, false), "it stays");
    deck.key(Key::F6);
    assert_eq!(at(&deck), (false, true));
    number(&mut deck, Key::Num1);
    assert_eq!(at(&deck), (false, false));
}

#[test]
fn a_part_that_does_not_show_is_shown_first() {
    // Too narrow: the window gets wider, as for Ctrl+E.
    let mut deck = scene(500.0);
    number(&mut deck, Key::Num2);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.screen.size = vec2(1100.0, 1200.0);
    deck.settle();
    assert_eq!(at(&deck), (true, true));
    // Hidden by the setting.
    let mut deck = scene(1100.0);
    deck.settings.right_part = false;
    deck.settle();
    number(&mut deck, Key::Num1);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.settings.right_part = true;
    deck.settle();
    assert_eq!(at(&deck), (false, false));
    number(&mut deck, Key::Num2);
    assert_eq!(deck.clicked.len(), 1, "it shows, so nothing opens it");
}

#[test]
fn the_keys_do_nothing_in_mini_mode() {
    let mut deck = scene(1100.0);
    deck.settings.mini = true;
    deck.settle();
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (false, false));
    assert!(deck.clicked.is_empty());
}

#[test]
fn a_field_keeps_the_keyboard_and_its_text() {
    let mut deck = scene(1100.0);
    deck.key_with(Key::F, CTRL);
    deck.settle();
    deck.frame(vec![Event::Text("map".to_string())]);
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (false, false), "the search box");
    assert!(deck.settle().has("map"));

    let mut deck = scene(1100.0);
    walked(&mut deck, "note");
    for key in [Key::Num1, Key::Num2] {
        number(&mut deck, key);
        assert_eq!(at(&deck), (true, true), "the note about a step");
    }
    assert!(deck.settle().has("the last one is empty"));

    let mut deck = scene(1100.0);
    deck.state.selected = deck.lines().iter().find_map(|line| match line {
        super::Line::Chat(chat) => Some(Pick::Chat(chat.chat.id.to_string())),
        _ => None,
    });
    deck.key(Key::N);
    deck.settle();
    assert!(deck.state.noting.is_some());
    number(&mut deck, Key::Num2);
    assert_eq!(at(&deck), (false, false), "the note of a chat");
    assert!(deck.state.noting.is_some());
}

#[test]
fn the_other_keys_with_digits_stay_as_they_are() {
    let mut deck = scene(1100.0);
    deck.key(Key::Num2);
    deck.key_with(Key::Num0, CTRL);
    deck.key_with(Key::Num2, CTRL | Modifiers::SHIFT);
    assert_eq!(at(&deck), (false, false));
    let sizes = deck
        .state
        .sizes
        .factor(crate::plugins::fleet::sizes::Part::Page);
    number(&mut deck, Key::Num2);
    let after = deck
        .state
        .sizes
        .factor(crate::plugins::fleet::sizes::Part::Page);
    assert_eq!(sizes, after);
}
