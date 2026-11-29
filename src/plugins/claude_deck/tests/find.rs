//! The search box in a headless window frame: what opens it, the keys in
//! it, the count and the no-match lines, the icon, and mini mode.

use egui::{pos2, Event, Key, Modifiers};

use super::deck::{sample, Deck};
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::claude_deck::find::{
    count_text, no_match_line, ESC_CLEARS, KEEP_KEYS, NOT_SEARCHED, PLACEHOLDER,
};
use crate::plugins::claude_deck::header;
use crate::plugins::claude_deck::keys::Asked;
use crate::plugins::claude_deck::news::draw::TABS;
use crate::plugins::claude_deck::window::Pick;
use crate::plugins::claude_deck::Settings;

fn deck() -> Deck {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    deck
}

fn ctrl_f(deck: &mut Deck) {
    deck.key_with(Key::F, Modifiers::COMMAND);
    deck.settle();
}

fn typed(deck: &mut Deck, words: &str) {
    deck.frame(vec![Event::Text(words.into())]);
    deck.settle();
}

#[test]
fn ctrl_f_or_a_letter_opens_the_box_but_n_and_the_digits_keep_their_keys() {
    let mut deck = deck();
    ctrl_f(&mut deck);
    assert!(deck.state.find.open);
    assert_eq!(deck.state.find.text, "");
    let painted = deck.settle();
    assert!(painted.has(PLACEHOLDER), "{:?}", painted.texts);
    assert!(painted.has(KEEP_KEYS));
    deck.key(Key::Escape);
    assert!(!deck.state.find.open);
    deck.frame(vec![Event::Text("n".into())]);
    deck.key(Key::Num1);
    deck.frame(vec![Event::Text("1".into())]);
    assert!(!deck.state.find.open, "N and the digits do not open it");
    deck.state.noting = None;
    deck.settle();
    deck.frame(vec![Event::Text("b".into())]);
    assert!(deck.state.find.open);
    assert_eq!(
        deck.state.find.text, "b",
        "the letter is the first of the text"
    );
}

#[test]
fn typing_filters_the_list_picks_the_first_match_and_counts() {
    let mut deck = deck();
    deck.state.selected = Some(Pick::Chat("n".into()));
    ctrl_f(&mut deck);
    typed(&mut deck, "beta");
    let painted = deck.settle();
    assert!(painted.has("Chat b1"), "{:?}", painted.texts);
    assert!(!painted.has("Chat a1"));
    assert_eq!(deck.state.selected, Some(Pick::Chat("b1".into())));
    let (matched, total) = deck.state.find.counts();
    assert!(matched >= 1 && total > matched, "{matched} of {total}");
    assert!(painted.has(&count_text(matched, total)));
}

#[test]
fn arrows_move_over_the_matches_enter_opens_and_esc_keeps_the_pick() {
    let mut deck = deck();
    ctrl_f(&mut deck);
    typed(&mut deck, "chat a");
    assert_eq!(deck.state.selected, Some(Pick::Chat("a1".into())));
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
    deck.key(Key::ArrowUp);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a1".into())));
    assert_eq!(deck.state.find.text, "chat a", "the arrows do not type");
    ctrl_f(&mut deck);
    typed(&mut deck, "b1");
    assert_eq!(deck.state.find.text, "b1", "Ctrl+F selected the text");
    deck.requests();
    deck.key(Key::Enter);
    let sent = deck.requests();
    assert!(sent.iter().any(|r| matches!(
        r,
        HostRequest::Arrange {
            action: ArrangeAction::Activate(1234),
            ..
        }
    )));
    deck.key(Key::Escape);
    assert!(!deck.state.find.open);
    assert_eq!(deck.state.find.text, "");
    assert_eq!(deck.state.selected, Some(Pick::Chat("b1".into())));
    assert!(
        !deck.asked.iter().any(|asked| asked.give_back),
        "Esc in the box does not give the keyboard back"
    );
    assert!(deck.settle().has("Chat a1"), "the full list is back");
}

#[test]
fn nothing_found_says_so_in_three_lines() {
    let mut deck = deck();
    ctrl_f(&mut deck);
    typed(&mut deck, "zeta");
    let painted = deck.settle();
    for words in [no_match_line("zeta").as_str(), ESC_CLEARS, NOT_SEARCHED] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert!(painted.has(&count_text(0, deck.state.find.counts().1)));
}

#[test]
fn the_icon_opens_the_box_and_a_second_click_closes_it() {
    let mut deck = deck();
    let at = pos2(
        super::screen::WIDTH - 6.0 - 13.0,
        header::HEIGHT + TABS / 2.0,
    );
    deck.click(at);
    assert!(deck.state.find.open);
    typed(&mut deck, "x");
    deck.click(at);
    assert!(!deck.state.find.open);
    assert_eq!(deck.state.find.text, "");
}

#[test]
fn in_mini_mode_ctrl_f_opens_the_full_list_and_esc_goes_back() {
    let settings = Settings {
        mini: true,
        ..Settings::default()
    };
    let mut deck = Deck::new(sample(), settings);
    deck.settle();
    deck.key_with(Key::F, Modifiers::COMMAND);
    assert!(deck.state.find.open);
    let mini = Asked {
        mini: true,
        ..Asked::default()
    };
    assert_eq!(deck.asked.last(), Some(&mini), "asks for the full list");
    deck.settings.mini = false;
    deck.settle();
    deck.asked.clear();
    deck.key(Key::Escape);
    assert!(!deck.state.find.open);
    assert_eq!(deck.asked.last(), Some(&mini), "goes back to mini mode");
}
