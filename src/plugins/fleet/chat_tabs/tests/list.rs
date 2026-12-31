//! The list under the button at the end of the row: the open tabs with when
//! each was used, those closed lately, and the keyboard in it.

use egui::Key;

use super::super::{list, menu};
use super::*;

const HOUR: u64 = 60 * 60 * 1000;

/// a1 pinned, a2 used 2 hours ago, h picked now as the preview, and b1 closed
/// a day and a half ago.
fn mixed() -> Deck {
    let mut deck = with_tabs(&["b1", "a1", "a2"]);
    pick(&mut deck, "a1");
    deck.key_with(Key::P, CTRL_SHIFT);
    pick(&mut deck, "b1");
    deck.key_with(Key::W, CTRL);
    deck.settle();
    deck.now += 34 * HOUR;
    pick(&mut deck, "a2");
    deck.now += 2 * HOUR;
    pick(&mut deck, "h");
    assert_eq!(row(&deck), "a1 a2 >h?");
    deck
}

fn list(deck: &mut Deck) -> Painted {
    deck.key_with(Key::A, CTRL_SHIFT);
    deck.settle()
}

#[test]
fn the_list_says_when_each_was_used_and_what_closed() {
    let mut deck = mixed();
    let painted = list(&mut deck);
    for words in [
        list::OPEN,
        list::PINNED,
        "2 h ago",
        list::PREVIEW,
        list::CLOSED,
        "yesterday",
    ] {
        assert!(painted.has(words), "{words}: {:?}", painted.texts);
    }
    assert!(painted.smallest >= 12.0);
    deck.key(Key::Escape);
    assert!(!deck.settle().has(list::CLOSED));
    assert_eq!(row(&deck), "a1 a2 >h?");
}

#[test]
fn the_keyboard_opens_a_closed_tab_from_the_list() {
    let mut deck = mixed();
    list(&mut deck);
    // The first row has the keyboard; one up is the last, the closed one.
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(!painted.has(list::CLOSED), "the list is gone");
    assert_eq!(row(&deck), "a1 >b1 a2 h?");
    agree(&deck);

    list(&mut deck);
    deck.key(Key::Enter);
    deck.settle();
    assert_eq!(row(&deck), ">a1 b1 a2 h?");
}

#[test]
fn the_button_opens_the_list_and_closes_it() {
    let mut deck = mixed();
    let painted = deck.settle();
    let button = on_tab(&painted, "3");
    deck.click(button);
    let painted = deck.settle();
    assert!(painted.has(list::CLOSED));
    deck.click(button);
    assert!(!deck.settle().has(list::CLOSED));
    deck.click(button);
    let painted = deck.settle();
    deck.click(painted.at("Chat b1"));
    deck.settle();
    assert!(row(&deck).contains(">b1"));
}

#[test]
fn the_menu_pins_a_tab_and_takes_the_pin_off() {
    let mut deck = with_tabs(&["a1", "a2"]);
    let at = on_tab(&deck.settle(), "Chat a2");
    deck.right_click(at);
    let painted = deck.settle();
    deck.click(painted.at(menu::PIN));
    deck.settle();
    assert_eq!(row(&deck), ">a2 a1");
    let at = on_tab(&deck.settle(), "Chat a2");
    deck.right_click(at);
    let painted = deck.settle();
    assert!(!painted.texts.iter().any(|text| text == menu::PIN));
    deck.click(painted.at(menu::UNPIN));
    deck.settle();
    assert!(!deck.state.chat_tabs.row.kept()[0].pinned);
}

#[test]
fn a_click_at_the_right_end_of_a_pinned_tab_does_not_close_it() {
    let mut deck = with_tabs(&["a1", "a2"]);
    pick(&mut deck, "a1");
    let end = |deck: &mut Deck| {
        let painted = deck.settle();
        let next = on_tab(&painted, "Chat a2");
        let own = on_tab(&painted, "Chat a1");
        // The right end of a1: a little left of where a2 begins.
        egui::pos2(next.x - 50.0, own.y)
    };
    deck.key_with(Key::P, CTRL_SHIFT);
    let pinned = end(&mut deck);
    for left in 0..12 {
        deck.click(pinned - egui::vec2(left as f32 * 5.0, 0.0));
        deck.settle();
        assert!(row(&deck).contains("a1"), "{left}: {}", row(&deck));
    }
    deck.key_with(Key::W, CTRL);
    deck.settle();
    assert!(
        !row(&deck).contains("a1"),
        "Ctrl+W closes it: {}",
        row(&deck)
    );
}

#[test]
fn an_archived_chat_leaves_the_closed_ones() {
    let mut deck = mixed();
    deck.state.chats.retain(|chat| chat.id != *"b1");
    deck.settle();
    assert!(!list(&mut deck).has(list::CLOSED));
    assert!(!deck.state.chat_tabs.row.can_reopen());
}
