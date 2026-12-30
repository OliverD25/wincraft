//! F8 and Shift+F8 in a whole window: the next or the one before of the
//! sessions that wait, from every tab and from both parts.

use egui::{Key, Modifiers};

use super::deck::{sample, Deck};
use super::*;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::next_wait::NONE;
use crate::plugins::fleet::window::{Pick, Rename};
use crate::plugins::fleet::Settings;

const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::NONE
};

/// The sample, with a chat that needs approval in a second project: the
/// tab lists "w" first, then "a2".
fn two_waiting() -> Deck {
    let mut chats = sample();
    let mut approve = chat("w", Some(r"E:\b\Beta"), 8);
    approve.mark = Mark::NeedsApproval;
    chats.push(approve);
    let mut deck = Deck::new(chats, Settings::default());
    deck.settle();
    deck
}

fn picked(deck: &Deck) -> Option<&str> {
    match &deck.state.selected {
        Some(Pick::Chat(id)) => Some(id),
        _ => None,
    }
}

#[test]
fn f8_goes_round_the_waiting_sessions_in_the_tabs_order() {
    let mut deck = two_waiting();
    deck.state.selected = Some(Pick::Chat("b1".into()));
    deck.key(Key::F8);
    assert_eq!(picked(&deck), Some("w"), "from a chat that does not wait");
    deck.key(Key::F8);
    assert_eq!(picked(&deck), Some("a2"));
    deck.key(Key::F8);
    assert_eq!(picked(&deck), Some("w"), "round at the end");
    deck.key_with(Key::F8, SHIFT);
    assert_eq!(picked(&deck), Some("a2"), "round at the start");
    deck.state.selected = None;
    deck.key_with(Key::F8, SHIFT);
    assert_eq!(picked(&deck), Some("a2"), "the last");
    assert!(deck.requests().is_empty(), "nothing is opened");
}

#[test]
fn it_works_from_every_tab_and_keeps_the_tab() {
    let mut deck = two_waiting();
    for tab in [Tab::Chats, Tab::Inbox, Tab::Tasks, Tab::Stats] {
        deck.state.news.tab = tab;
        deck.state.selected = None;
        deck.settle();
        deck.state.selected = None;
        deck.key(Key::F8);
        assert_eq!(picked(&deck), Some("w"), "{tab:?}");
        assert_eq!(deck.state.news.tab, tab);
    }
}

#[test]
fn a_folded_group_stays_folded() {
    let mut deck = two_waiting();
    for group in &mut deck.state.saved.groups {
        group.folded = true;
    }
    deck.settle();
    let before = deck.state.saved.clone();
    deck.key(Key::F8);
    deck.settle();
    assert_eq!(picked(&deck), Some("w"));
    assert_eq!(deck.state.saved, before);
}

#[test]
fn a_menu_or_a_box_keeps_the_key() {
    let mut deck = two_waiting();
    deck.state.renaming = Some(Rename {
        id: deck.state.saved.groups[0].id.clone(),
        text: "name".into(),
        fresh: true,
        focused: false,
    });
    deck.settle();
    let before = deck.state.selected.clone();
    deck.key(Key::F8);
    assert_eq!(deck.state.selected, before);
}

#[test]
fn with_none_waiting_the_window_says_so_for_a_moment() {
    let chats: Vec<Chat> = sample()
        .into_iter()
        .filter(|chat| chat.mark != Mark::AsksYou)
        .collect();
    let mut deck = Deck::new(chats, Settings::default());
    assert!(!deck.settle().has(NONE));
    deck.key(Key::F8);
    let painted = deck.settle();
    assert!(painted.has(NONE), "{:?}", painted.texts);
    assert_eq!(deck.state.selected, None);
}

#[test]
fn a_text_field_keeps_the_key() {
    let mut deck = two_waiting();
    deck.key_with(
        Key::F,
        Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        },
    );
    deck.settle();
    let before = deck.state.selected.clone();
    deck.key(Key::F8);
    assert_eq!(deck.state.selected, before);
}
