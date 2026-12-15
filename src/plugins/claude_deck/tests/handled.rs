//! "Recently handled" on the Waits for you tab, in a whole window: a chat
//! that stops waiting moves there, at most ten, back to the waiting part
//! when it waits again, out by the × or Delete, and the tab's count is
//! only the waiting chats.

use egui::{pos2, Key};

use super::deck::{sample, Deck};
use super::screen::WIDTH;
use super::*;
use crate::plugins::claude_deck::handled::{MOST, TITLE};
use crate::plugins::claude_deck::handled_rows::{cross_rect, NOTHING};
use crate::plugins::claude_deck::news::Tab;
use crate::plugins::claude_deck::waits::{self, EMPTY};
use crate::plugins::claude_deck::window::Pick;
use crate::plugins::claude_deck::Settings;

/// Gives a chat a new mark, as a fresh read of the chats would.
fn mark(deck: &mut Deck, id: &str, mark: Mark) {
    let chat = deck.state.chats.iter_mut().find(|chat| chat.id == id);
    chat.expect("a chat of the deck").mark = mark;
    deck.state.built = Some(std::time::Instant::now());
}

fn handled(deck: &Deck) -> Vec<String> {
    deck.state.handled.ids().to_vec()
}

/// The sample, with one more chat that asks: "a2" and "w".
fn two_waiting() -> Deck {
    let mut chats = sample();
    let mut asks = chat("w", Some(r"E:\b\Beta"), 8);
    asks.mark = Mark::AsksYou;
    chats.push(asks);
    let mut deck = Deck::new(chats, Settings::default());
    deck.settle();
    deck
}

#[test]
fn a_chat_that_stops_waiting_moves_to_the_part_even_from_another_tab() {
    let mut deck = two_waiting();
    assert_eq!(deck.state.news.tab, Tab::Chats);
    assert_eq!(waits::count(&deck.state), 2);
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    assert_eq!(handled(&deck), ["a2"], "caught while Chats is on");
    assert_eq!(waits::count(&deck.state), 1, "the part is not counted");
    deck.state.news.tab = Tab::Waits;
    let painted = deck.settle();
    assert!(painted.has(TITLE), "{:?}", painted.texts);
    assert!(painted.has("Chat a2") && painted.has("Chat w"));
    assert!(
        painted.at("Chat w").y < painted.at(TITLE).y
            && painted.at(TITLE).y < painted.at("Chat a2").y,
        "the waiting chat, then the header, then the handled chat"
    );
    assert!(!painted.has(NOTHING), "a chat still waits");
}

#[test]
fn a_hidden_chat_never_moves_to_the_part() {
    let mut deck = two_waiting();
    deck.state.saved.hidden.insert("w".into());
    deck.settle();
    assert!(handled(&deck).is_empty(), "{:?}", handled(&deck));
}

#[test]
fn with_only_handled_chats_the_tab_says_nothing_waits_above_them() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.news.tab = Tab::Waits;
    deck.settle();
    mark(&mut deck, "a2", Mark::Working);
    let painted = deck.settle();
    assert_eq!(waits::count(&deck.state), 0);
    assert!(painted.has(NOTHING) && painted.has(TITLE) && painted.has("Chat a2"));
    let second = EMPTY.lines().nth(1).expect("two lines");
    assert!(!painted.has(second), "not the whole empty words");
    assert!(painted.at(NOTHING).y < painted.at(TITLE).y);
}

#[test]
fn it_keeps_ten_and_the_oldest_drops_off() {
    let mut chats: Vec<Chat> = (0..=MOST)
        .map(|n| {
            let mut asks = chat(&format!("c{n}"), Some(r"E:\a\Alpha"), n as u64 + 1);
            asks.mark = Mark::AsksYou;
            asks
        })
        .collect();
    chats.push(chat("idle", Some(r"E:\a\Alpha"), 99));
    let mut deck = Deck::new(chats, Settings::default());
    deck.settle();
    for n in 0..=MOST {
        mark(&mut deck, &format!("c{n}"), Mark::Working);
        deck.settle();
    }
    let ids = handled(&deck);
    assert_eq!(ids.len(), MOST);
    assert_eq!(ids[0], format!("c{MOST}"), "the newest first");
    assert!(!ids.contains(&"c0".to_string()), "the oldest dropped off");
    deck.state.news.tab = Tab::Waits;
    let painted = deck.settle();
    assert!(painted.has(&format!("Chat c{MOST}")) && !painted.texts.iter().any(|t| t == "Chat c0"));
}

#[test]
fn a_chat_that_waits_again_goes_back_to_the_waiting_part() {
    let mut deck = two_waiting();
    deck.state.news.tab = Tab::Waits;
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    mark(&mut deck, "a2", Mark::NeedsApproval);
    let painted = deck.settle();
    assert!(handled(&deck).is_empty());
    assert!(!painted.has(TITLE), "no header with no handled chat");
    assert_eq!(waits::count(&deck.state), 2);
    assert!(painted.has("Chat a2"));
}

#[test]
fn the_keys_reach_the_part_after_the_waiting_chats() {
    let mut deck = two_waiting();
    deck.state.news.tab = Tab::Waits;
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("w".into())));
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
    deck.key(Key::Home);
    deck.key(Key::End);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
}

#[test]
fn delete_takes_the_picked_row_out_and_changes_nothing_else() {
    let mut deck = two_waiting();
    deck.state.news.tab = Tab::Waits;
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    let before = deck.state.saved.clone();
    deck.key(Key::Delete);
    assert_eq!(handled(&deck), ["a2"], "Delete with nothing picked");
    deck.key(Key::ArrowDown);
    deck.key(Key::Delete);
    assert_eq!(handled(&deck), ["a2"], "Delete on a waiting chat");
    deck.key(Key::ArrowDown);
    deck.key(Key::Delete);
    assert!(handled(&deck).is_empty());
    assert_eq!(deck.state.saved, before, "the chat itself is not changed");
    let painted = deck.settle();
    assert!(!painted.has(TITLE) && painted.has("Chat w"));
    assert_eq!(waits::count(&deck.state), 1);
}

#[test]
fn the_cross_on_the_row_under_the_mouse_takes_it_out() {
    let mut deck = two_waiting();
    deck.state.news.tab = Tab::Waits;
    mark(&mut deck, "a2", Mark::Working);
    let painted = deck.settle();
    let name = painted.at("Chat a2");
    let row = egui::Rect::from_min_max(pos2(0.0, name.y - 11.0), pos2(WIDTH, name.y + 11.0));
    let at = cross_rect(row).center();
    deck.rest(at, 2);
    assert_eq!(handled(&deck), ["a2"], "resting does not remove");
    let painted = deck.click(at);
    assert!(handled(&deck).is_empty(), "the × removed it");
    assert_ne!(
        deck.state.selected,
        Some(Pick::Chat("a2".into())),
        "the click was the ×'s, not the row's"
    );
    assert!(!painted.has(TITLE));
    assert_eq!(waits::count(&deck.state), 1);
}
