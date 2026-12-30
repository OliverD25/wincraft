//! The Inbox in a whole window: its parts, the replies read in place with the
//! mouse and the keys, opening a chat, "Mark all seen", the dot on chat rows
//! and the count in mini mode.

use egui::{pos2, Key, Modifiers, Pos2};

use super::deck::{sample, Deck};
use super::screen::{Painted, WIDTH};
use super::*;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::inbox::draw::NOTHING;
use crate::plugins::fleet::inbox::{self, Part, TAB};
use crate::plugins::fleet::news::collect::{Item, News};
use crate::plugins::fleet::news::{view, Marks, Tab};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{mini, rows, Settings};

fn item(key: &str, ago: u64, text: &str, unseen: bool) -> Item {
    Item {
        key: key.to_string(),
        chat: "b1".to_string(),
        title: format!("Title {key}"),
        project: Some("beta".into()),
        server: None,
        folder: None,
        window: Some(1234.into()),
        at: NOW - ago,
        text: text.to_string(),
        unseen,
        mark: None,
        status: Mark::Idle(Age::Fresh),
    }
}

fn long_reply() -> String {
    (1..=24)
        .map(|n| format!("Line {n} of the reply."))
        .collect::<Vec<_>>()
        .join("\n")
}

fn of(chat: &str, item: Item) -> Item {
    Item {
        chat: chat.to_string(),
        ..item
    }
}

/// "a2" asks, "b1" has two new replies and a seen one, "h" one new reply of
/// 24 lines, "n" an old seen one.
fn news() -> News {
    let mut asks = of("a2", item("wait:a2", MIN, "Which one, in full?", true));
    asks.mark = Some(Mark::AsksYou);
    News {
        pinned: vec![asks],
        recent: vec![
            item("r1", 4 * MIN, "The cart page is ready.", true),
            item("r2", 60 * MIN, "The lesson screen works.", false),
            item("r3", 90 * MIN, "The tests are green.", true),
            of("h", item("r4", 120 * MIN, &long_reply(), true)),
        ],
        older: vec![of(
            "n",
            item("o1", 2 * DAY_MS, "Published the gallery page.", false),
        )],
    }
}

fn news_deck(settings: Settings, name: &str) -> Deck {
    let mut deck = Deck::new(sample(), settings);
    let dir = std::env::temp_dir().join(format!("wincraft-news-ui-{}-{name}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("fleet.news.json");
    let _ = std::fs::remove_file(&file);
    deck.state.news.file = Some(file);
    deck.state.news.take(news());
    deck.settle();
    deck
}

fn activated(deck: &Deck, hwnd: isize) -> bool {
    deck.requests().iter().any(|r| {
        matches!(
            r,
            HostRequest::Arrange {
                action: ArrangeAction::Activate(h),
                ..
            } if *h == hwnd
        )
    })
}

fn on_inbox(name: &str) -> Deck {
    let mut deck = news_deck(Settings::default(), name);
    deck.state.news.tab = Tab::Inbox;
    deck.settle();
    deck
}

/// The arrow of the replies on the row of a chat.
fn arrow(painted: &Painted, name: &str) -> Pos2 {
    let top = painted.at(name).y - 11.5;
    let row = egui::Rect::from_min_max(pos2(0.0, top), pos2(WIDTH, top + rows::ROW_TWO));
    rows::more_rect(row).center()
}

/// So long after a click that rows may move again.
fn later(deck: &mut Deck) -> Painted {
    for _ in 0..8 {
        deck.frame(Vec::new());
    }
    deck.settle()
}

fn above(painted: &Painted, all: &[&str]) {
    for pair in all.windows(2) {
        let (high, low) = (painted.at(pair[0]).y, painted.at(pair[1]).y);
        assert!(high < low, "{pair:?}: {:?}", painted.texts);
    }
}

#[test]
fn every_chat_that_needs_the_user_stands_once_in_its_part() {
    let mut deck = on_inbox("parts");
    let painted = deck.settle();
    above(
        &painted,
        &[
            Part::Asks.name(),
            "Chat a2",
            Part::Replies.name(),
            "Chat b1",
            "Chat h",
            Part::Older.name(),
        ],
    );
    assert!(painted.has("The cart page is ready."), "its newest reply");
    assert!(painted.texts.iter().any(|t| t == "2"), "two new replies");
    assert!(
        !painted.has("Published the gallery page"),
        "the last part starts folded"
    );
    assert_eq!(inbox::count(&deck.state), 3, "each chat once");
    let chats = painted.texts.iter().filter(|t| *t == "Chat b1").count();
    assert_eq!(chats, 1);
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
}

#[test]
fn a_part_folds_with_a_click_and_stays_so() {
    let mut deck = on_inbox("fold");
    let painted = deck.settle();
    deck.click(painted.at(Part::Older.name()));
    let painted = deck.settle();
    assert!(painted.has("Published the gallery page"));
    deck.click(painted.at(Part::Asks.name()));
    let painted = deck.settle();
    assert!(!painted.has("Chat a2") && painted.has(Part::Asks.name()));
    let turned: Vec<&String> = deck.state.saved.inbox_turned.iter().collect();
    assert_eq!(turned, ["asks", "older"], "kept with the folds of the list");
}

#[test]
fn a_single_new_reply_is_read_in_place_and_the_row_stays_until_another_is_picked() {
    let mut deck = on_inbox("single");
    let painted = deck.settle();
    assert!(!painted.has(view::OPEN_CHAT));
    deck.click(arrow(&painted, "Chat h"));
    assert_eq!(deck.state.news.open.as_deref(), Some("r4"));
    assert_eq!(inbox::count(&deck.state), 2, "opening it read it");
    let painted = later(&mut deck);
    assert!(
        painted.has("Show all \u{b7} 24 lines"),
        "{:?}",
        painted.texts
    );
    assert!(painted.has(view::OPEN_CHAT));
    above(&painted, &["Chat h", view::OPEN_CHAT, Part::Older.name()]);
    let saved = Marks::load(deck.state.news.file.as_ref().expect("a file"), NOW);
    assert!(saved.has("r4"), "the mark is saved");
    deck.click(painted.at("Show all"));
    let painted = deck.settle();
    assert!(!painted.has("Show all") && painted.has("Line 24 of the reply."));

    deck.click(painted.at("Chat b1"));
    let painted = later(&mut deck);
    assert!(!painted.has("Chat h"), "read, so it went to the last part");
    assert_eq!(deck.state.selected, Some(Pick::Chat("b1".into())));
}

#[test]
fn a_chat_with_more_new_replies_unfolds_to_them_and_then_to_all() {
    let mut deck = on_inbox("several");
    let painted = deck.settle();
    deck.click(arrow(&painted, "Chat b1"));
    let painted = later(&mut deck);
    assert_eq!(deck.state.news.open, None, "nothing is read yet");
    assert_eq!(deck.state.news.count, 3);
    above(
        &painted,
        &["Chat b1", "The tests are green.", &view::earlier(1)],
    );
    assert!(!painted.has("The lesson screen works."), "a seen one folds");
    deck.click(painted.at("The tests are green."));
    assert_eq!(deck.state.news.open.as_deref(), Some("r3"));
    let painted = later(&mut deck);
    deck.click(painted.at(&view::earlier(1)));
    let painted = later(&mut deck);
    assert!(painted.has("The lesson screen works."));
    assert_eq!(deck.state.news.count, 2, "only r3 was read");
    deck.click(painted.at("The tests are green."));
    assert_eq!(deck.state.news.open, None, "a second click closes it");
    let painted = later(&mut deck);
    assert!(
        painted.has("The tests are green."),
        "a read one stays listed"
    );
    deck.requests();
    deck.click(painted.at("The tests are green."));
    let painted = later(&mut deck);
    deck.click(painted.at(view::OPEN_CHAT));
    assert!(activated(&deck, 1234), "the chat's window comes forward");
    assert_eq!(deck.state.news.count, 1, "all of its replies are seen then");
}

#[test]
fn the_question_of_a_chat_reads_in_full_too() {
    let mut deck = on_inbox("question");
    let painted = deck.settle();
    assert!(!painted.has("in full?"));
    deck.click(arrow(&painted, "Chat a2"));
    assert!(later(&mut deck).has("Which one, in full?"));
    assert_eq!(inbox::count(&deck.state), 3, "it still asks");
}

#[test]
fn a_double_click_on_a_row_opens_the_chat_and_reads_its_replies() {
    let settings = Settings {
        double_click: false,
        ..Settings::default()
    };
    let mut deck = news_deck(settings, "opens");
    deck.state.news.tab = Tab::Inbox;
    let painted = deck.settle();
    deck.requests();
    deck.click(painted.at("Chat b1"));
    assert!(activated(&deck, 1234), "the chat's window comes forward");
    assert_eq!(deck.state.news.open, None, "no reply opens in place");
    assert_eq!(deck.state.news.count, 1, "both new ones of it are seen");
}

#[test]
fn mark_all_seen_empties_the_new_replies_and_nothing_else() {
    let mut deck = on_inbox("all");
    deck.state.selected = Some(Pick::Chat("b1".into()));
    let painted = deck.settle();
    deck.click(painted.at(view::MARK_ALL));
    let painted = deck.settle();
    assert!(!painted.has(Part::Replies.name()), "{:?}", painted.texts);
    assert!(painted.has("Chat a2"), "a question stays");
    assert_eq!(inbox::count(&deck.state), 1);
    assert!(!painted.has(NOTHING));
}

#[test]
fn a_done_chat_with_no_reply_known_can_be_marked_seen_too() {
    let mut chats = sample();
    chats[7].mark = Mark::DoneNotSeen;
    let mut deck = Deck::new(chats, Settings::default());
    let file = std::env::temp_dir().join(format!("wincraft-done-{}.json", std::process::id()));
    deck.state.news.file = Some(file.clone());
    deck.state.news.tab = Tab::Inbox;
    let painted = deck.settle();
    assert_eq!(inbox::count(&deck.state), 2);
    deck.click(painted.at(view::MARK_ALL));
    assert!(!deck.settle().has("Chat h"));
    assert_eq!(inbox::count(&deck.state), 1);
    let _ = std::fs::remove_file(file);
}

#[test]
fn the_keys_move_unfold_read_and_open() {
    let mut deck = on_inbox("keys");
    let selected = |deck: &Deck| deck.state.selected.clone();
    let chat = |id: &str| Some(Pick::Chat(id.to_string()));
    deck.key(Key::Home);
    assert_eq!(selected(&deck), None, "the line of the first part");
    deck.key(Key::ArrowLeft);
    assert!(!deck.settle().has("Chat a2"), "Left folds the part");
    deck.key(Key::Enter);
    assert!(deck.settle().has("Chat a2"), "Enter turns it");
    deck.key(Key::ArrowDown);
    assert_eq!(selected(&deck), chat("a2"));
    deck.key(Key::ArrowDown);
    deck.key(Key::K);
    assert!(deck.state.saved.kept.is_empty(), "K is for no part");
    deck.key(Key::ArrowDown);
    assert_eq!(selected(&deck), chat("b1"));
    deck.key(Key::ArrowRight);
    assert!(deck.settle().has("The tests are green."));
    deck.key(Key::ArrowRight);
    assert!(deck.settle().has("The lesson screen works."), "every one");
    deck.key(Key::ArrowDown);
    deck.key(Key::Space);
    assert_eq!(deck.state.news.open.as_deref(), Some("r1"));
    assert_eq!(selected(&deck), chat("b1"), "the right part shows its chat");
    deck.key(Key::ArrowLeft);
    assert_eq!(deck.state.news.open, None);
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.news.open.as_deref(), Some("r1"));
    deck.key(Key::ArrowLeft);
    deck.key(Key::ArrowLeft);
    deck.key(Key::ArrowLeft);
    assert!(
        !deck.settle().has("The tests are green."),
        "closed, then to the row, then folded"
    );
    deck.key(Key::End);
    deck.key(Key::Space);
    assert!(deck.settle().has("Published the gallery page"));
    deck.key(Key::ArrowUp);
    assert_eq!(selected(&deck), chat("h"));
    deck.key(Key::ArrowUp);
    deck.requests();
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };
    deck.key_with(Key::Enter, ctrl);
    assert!(activated(&deck, 1234), "Ctrl+Enter opens the chat");
    assert_eq!(deck.state.news.count, 1, "and its replies are seen");
    deck.key(Key::Escape);
    assert!(deck.asked.iter().any(|asked| asked.give_back));
}

#[test]
fn a_chat_row_with_an_unseen_reply_gets_a_dot() {
    let mut plain = Deck::new(sample(), Settings::default());
    let without = plain.settle().shapes;
    let mut chats = sample();
    chats
        .iter_mut()
        .for_each(|chat| chat.news = chat.id == "b1");
    let mut marked = Deck::new(chats, Settings::default());
    let with = marked.settle().shapes;
    assert_eq!(with, without + 1, "one amber dot");
}

#[test]
fn mini_mode_shows_the_count_and_a_click_opens_the_inbox() {
    let settings = Settings {
        mini: true,
        ..Settings::default()
    };
    let mut deck = news_deck(settings, "mini");
    let painted = deck.settle();
    assert!(
        painted.texts.iter().any(|t| t == "3"),
        "{:?}",
        painted.texts
    );
    deck.click(painted.at("3"));
    assert_eq!(deck.state.news.tab, Tab::Inbox);
    assert_eq!(deck.clicked, [Click::Mini], "the full window comes back");
    assert_eq!(mini::counted(0), 0.0, "no count, no room");
}

#[test]
fn a_click_on_the_tab_opens_it_with_the_count_beside_its_name() {
    let mut deck = news_deck(Settings::default(), "tab");
    let painted = deck.settle();
    assert!(painted.texts.iter().any(|t| t == "3"));
    deck.click(painted.at(TAB));
    assert_eq!(deck.state.news.tab, Tab::Inbox);
}
