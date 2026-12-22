//! The "Add a chat…" line of "Only open windows": a click or the keys
//! unfold it, and a click, Enter or K on a chat under it keeps the chat.

use egui::Key;

use super::deck::{sample, Deck};
use super::*;
use crate::plugins::claude_deck::window::Pick;
use crate::plugins::claude_deck::Settings;

fn deck() -> Deck {
    let mut deck = Deck::new(
        sample(),
        Settings {
            only_open: true,
            ..Settings::default()
        },
    );
    deck.settle();
    deck
}

/// The ids of the chats under the Add line, top to bottom.
fn adding(deck: &Deck) -> Vec<String> {
    deck.lines()
        .iter()
        .filter_map(|line| match line {
            Line::Chat(c) if c.adding => Some(c.chat.id.to_string()),
            _ => None,
        })
        .collect()
}

fn not_shown(deck: &Deck) -> usize {
    deck.lines()
        .iter()
        .find_map(|line| match line {
            Line::Add(add) => Some(add.chats),
            _ => None,
        })
        .expect("the Add line")
}

#[test]
fn a_click_unfolds_the_add_line_and_a_click_on_a_chat_keeps_it() {
    let mut deck = deck();
    let n = not_shown(&deck);
    let painted = deck.settle();
    let label = add_label(n);
    assert!(painted.has(&label), "{:?}", painted.texts);
    assert!(adding(&deck).is_empty(), "folded at first");
    let painted = deck.click(painted.at(&label));
    assert!(deck.state.add_open);
    let under = adding(&deck);
    assert_eq!(under.len(), n);
    let first = under[0].clone();
    deck.click(painted.at(&format!("Chat {first}")));
    assert!(deck.state.saved.kept.contains_key(&first), "kept");
    deck.build();
    assert!(
        !adding(&deck).contains(&first),
        "it moved up into its group"
    );
    assert_eq!(not_shown(&deck), n - 1);
}

#[test]
fn the_keys_reach_the_add_line_and_enter_or_k_keeps_a_chat() {
    let mut deck = deck();
    deck.key(Key::End);
    assert_eq!(deck.state.selected, Some(Pick::Add), "the last line");
    deck.key(Key::Enter);
    assert!(deck.state.add_open);
    deck.key(Key::Space);
    assert!(!deck.state.add_open, "Space folds it again");
    deck.key(Key::Enter);
    let under = adding(&deck);
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat(under[0].clone())));
    deck.key(Key::Enter);
    assert!(deck.state.saved.kept.contains_key(&under[0]));
    deck.build();
    deck.key(Key::End);
    let last = adding(&deck).last().cloned().expect("one more");
    assert_eq!(deck.state.selected, Some(Pick::Chat(last.clone())));
    deck.key(Key::K);
    assert!(deck.state.saved.kept.contains_key(&last));
}
