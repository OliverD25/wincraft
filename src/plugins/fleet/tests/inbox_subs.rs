//! Sub-sessions on the Inbox: hidden from the list or not, each stands there
//! once, and the arrows go from its row to the list at the right and back.

use egui::Key;

use deck_engine::list::subs::{choice, Choice};

use super::deck::Deck;
use super::subs::{deck, on, picked};
use super::*;
use crate::plugins::fleet::inbox;
use crate::plugins::fleet::news::collect::{Item, News};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::subs::has_keys;
use crate::plugins::fleet::window::Pick;

/// "search" asks, "draft" has a reply nobody saw.
fn on_the_inbox() -> Deck {
    let mut deck = deck();
    deck.state.news.tab = Tab::Inbox;
    let reply = Item {
        key: "draft@1".into(),
        chat: "draft".into(),
        title: "First draft".into(),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - MIN,
        text: "The draft has four parts.".into(),
        unseen: true,
        mark: None,
        status: Mark::DoneNotSeen,
    };
    deck.state.news.take(News {
        recent: vec![reply],
        ..News::default()
    });
    deck.settle();
    deck
}

fn times(deck: &mut Deck, id: &str) -> usize {
    let now = &deck.state.inbox.now;
    let all = inbox::Part::ALL.iter().flat_map(|part| now.of(*part));
    all.filter(|one| *one == id).count()
}

#[test]
fn one_hidden_from_the_list_still_asks_in_the_inbox_once() {
    let mut deck = on_the_inbox();
    let count = inbox::count(&deck.state);
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "search"), Choice::Hide);
    deck.state.cache.built = None;
    let painted = deck.settle();
    assert!(on(&painted, "Try a new search", false).is_some());
    assert_eq!(times(&mut deck, "search"), 1);
    assert_eq!(inbox::count(&deck.state), count);
    assert_eq!(
        deck.state
            .cache
            .waiting_ids
            .iter()
            .filter(|id| *id == "search")
            .count(),
        1
    );
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "search"), Choice::Show);
}

#[test]
fn right_reads_the_reply_and_then_goes_to_the_sub_sessions() {
    let mut deck = on_the_inbox();
    deck.state.selected = Some(Pick::Chat("draft".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.news.open.as_deref(), Some("draft@1"));
    assert!(!has_keys(&deck.state));
    deck.key(Key::ArrowRight);
    assert!(has_keys(&deck.state), "already unfolded");
    deck.key(Key::ArrowUp);
    deck.key(Key::ArrowUp);
    assert_ne!(picked(&deck), "draft");
    deck.key(Key::ArrowLeft);
    assert!(!has_keys(&deck.state));
    assert_eq!(picked(&deck), "draft", "back to the row it came from");
    deck.key(Key::ArrowLeft);
    assert_eq!(deck.state.news.open, None, "then Left folds the reply");

    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    assert!(has_keys(&deck.state), "it has no reply to unfold");
}

#[test]
fn left_goes_back_to_the_row_the_mouse_came_from_too() {
    let mut deck = on_the_inbox();
    deck.state.selected = Some(Pick::Chat("draft".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    deck.key(Key::ArrowRight);
    assert!(has_keys(&deck.state));
    let painted = deck.settle();
    deck.click(
        on(&painted, "Try a new search", false)
            .expect("its row")
            .center(),
    );
    assert!(!has_keys(&deck.state));
    let painted = deck.settle();
    deck.click(
        on(&painted, "Price check", true)
            .expect("a line at the right")
            .center(),
    );
    assert!(has_keys(&deck.state));
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "search", "not the row of the last key");
}
