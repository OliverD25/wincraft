//! The handled chats in the last part of the Inbox, in a whole window: a
//! chat that stops waiting moves there, at most ten, back up when it waits
//! again, out by the × or Delete, and it is not counted.

use egui::{pos2, Key};

use super::deck::{sample, Deck};
use super::screen::WIDTH;
use super::*;
use crate::plugins::fleet::handled::MOST;
use crate::plugins::fleet::handled_rows::cross_rect;
use crate::plugins::fleet::inbox::draw::NOTHING;
use crate::plugins::fleet::inbox::{self, Part, EMPTY};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

/// Gives a chat a new mark, as a fresh read of the chats would.
fn mark(deck: &mut Deck, id: &str, mark: Mark) {
    let chat = deck.state.chats.iter_mut().find(|chat| chat.id == id);
    chat.expect("a chat of the deck").mark = mark;
    deck.state.built = Some(std::time::Instant::now());
}

fn handled(deck: &Deck) -> Vec<String> {
    deck.state.handled.ids().to_vec()
}

fn title() -> &'static str {
    Part::Older.name()
}

/// The Inbox with its last part unfolded.
fn open(deck: &mut Deck) {
    deck.state.news.tab = Tab::Inbox;
    let turned = &mut deck.state.saved.inbox_turned;
    turned.insert(Part::Older.key().to_string());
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
    assert_eq!(inbox::count(&deck.state), 2);
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    assert_eq!(handled(&deck), ["a2"], "caught while Chats is on");
    assert_eq!(inbox::count(&deck.state), 1, "the part is not counted");
    open(&mut deck);
    let painted = deck.settle();
    assert!(painted.has(title()), "{:?}", painted.texts);
    assert!(painted.has("Chat a2") && painted.has("Chat w"));
    assert!(
        painted.at("Chat w").y < painted.at(title()).y
            && painted.at(title()).y < painted.at("Chat a2").y,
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
    open(&mut deck);
    deck.settle();
    mark(&mut deck, "a2", Mark::Working);
    let painted = deck.settle();
    assert_eq!(inbox::count(&deck.state), 0);
    assert!(painted.has(NOTHING) && painted.has(title()) && painted.has("Chat a2"));
    let second = EMPTY.lines().nth(1).expect("two lines");
    assert!(!painted.has(second), "not the whole empty words");
    assert!(painted.at(NOTHING).y < painted.at(title()).y);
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
    open(&mut deck);
    let painted = deck.settle();
    assert!(painted.has(&format!("Chat c{MOST}")) && !painted.texts.iter().any(|t| t == "Chat c0"));
}

#[test]
fn a_chat_that_waits_again_goes_back_to_the_waiting_part() {
    let mut deck = two_waiting();
    open(&mut deck);
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    mark(&mut deck, "a2", Mark::NeedsApproval);
    let painted = deck.settle();
    assert!(handled(&deck).is_empty());
    assert!(!painted.has(title()), "no header with no handled chat");
    assert_eq!(inbox::count(&deck.state), 2);
    assert!(painted.has("Chat a2"));
}

#[test]
fn the_keys_reach_the_part_after_the_waiting_chats() {
    let mut deck = two_waiting();
    open(&mut deck);
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("w".into())));
    deck.key(Key::ArrowDown);
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
    deck.key(Key::Home);
    deck.key(Key::End);
    assert_eq!(deck.state.selected, Some(Pick::Chat("a2".into())));
}

#[test]
fn delete_takes_the_picked_row_out_and_changes_nothing_else() {
    let mut deck = two_waiting();
    open(&mut deck);
    mark(&mut deck, "a2", Mark::Working);
    deck.settle();
    let before = deck.state.saved.clone();
    deck.key(Key::Delete);
    assert_eq!(handled(&deck), ["a2"], "Delete with nothing picked");
    deck.key(Key::ArrowDown);
    deck.key(Key::Delete);
    assert_eq!(handled(&deck), ["a2"], "Delete on a waiting chat");
    deck.key(Key::ArrowDown);
    deck.key(Key::ArrowDown);
    deck.key(Key::Delete);
    assert!(handled(&deck).is_empty());
    assert_eq!(deck.state.saved, before, "the chat itself is not changed");
    let painted = deck.settle();
    assert!(!painted.has(title()) && painted.has("Chat w"));
    assert_eq!(inbox::count(&deck.state), 1);
}

#[test]
fn the_cross_on_the_row_under_the_mouse_takes_it_out() {
    let mut deck = two_waiting();
    open(&mut deck);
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
    assert!(!painted.has(title()));
    assert_eq!(inbox::count(&deck.state), 1);
}
