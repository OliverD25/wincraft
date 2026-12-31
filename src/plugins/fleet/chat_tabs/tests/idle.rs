//! Tabs that are not used close by themselves, what keeps them, and what the
//! user is told.

use egui::Key;
use serde_json::json;

use super::super::idle::{After, DAY, KEY, SEEN};
use super::super::store::load;
use super::super::{list, save_now};
use super::store::{opened, File};
use super::*;

const HOUR: u64 = 60 * 60 * 1000;

fn later(deck: &mut Deck, hours: u64) -> Painted {
    deck.now += hours * HOUR;
    deck.settle()
}

#[test]
fn the_setting_is_a_day_at_first_and_an_unknown_word_too() {
    let read = |word: &str| After::read(&json!({ KEY: word }));
    assert_eq!(After::read(&json!({})), After::Day);
    assert_eq!(read("sometimes"), After::Day);
    assert_eq!(read("4 hours").ms(), Some(4 * HOUR));
    assert_eq!(read(DAY).ms(), Some(24 * HOUR));
    assert_eq!(read("a week").ms(), Some(7 * 24 * HOUR));
    assert_eq!(read("Never").ms(), None);
}

#[test]
fn a_tab_not_used_for_a_day_closes_and_waits_under_closed_lately() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    later(&mut deck, 23);
    assert_eq!(row(&deck), "a1 a2 >b1");
    later(&mut deck, 1);
    assert_eq!(row(&deck), ">b1", "the one that shows stays");
    agree(&deck);
    later(&mut deck, 24 * 30);
    assert_eq!(row(&deck), ">b1");

    deck.key_with(Key::T, CTRL_SHIFT);
    deck.settle();
    assert_eq!(row(&deck), ">a2 b1", "it is used now, so it stays");
    pick(&mut deck, "b1");
    later(&mut deck, 23);
    assert_eq!(row(&deck), "a2 >b1");
}

#[test]
fn the_first_time_a_line_says_so_and_never_again() {
    let file = File::new("told");
    let mut deck = opened(&file, sample());
    for id in ["a1", "a2", "b1"] {
        pick(&mut deck, id);
        deck.key(Key::T);
    }
    later(&mut deck, 12);
    pick(&mut deck, "a2");
    pick(&mut deck, "b1");
    let painted = later(&mut deck, 12);
    assert_eq!(row(&deck), "a2 >b1");
    let says = |painted: &Painted| painted.has("closed. You did not use");
    assert!(says(&painted) && painted.has("The tab \"Chat a1\" closed."));
    assert!(painted.has(list::KEYS) && painted.has("a day"));
    let painted = deck.click(painted.at(SEEN));
    assert!(!says(&painted) && !says(&deck.settle()));

    let painted = later(&mut deck, 12);
    assert_eq!(row(&deck), ">b1");
    assert!(!says(&painted), "not a second time");
    pick(&mut deck, "h");
    deck.key(Key::T);
    save_now(&mut deck.state);
    let now = deck.now;
    let mut again = opened(&file, sample());
    again.now = now;
    let painted = later(&mut again, 48);
    assert_eq!(row(&again), ">h");
    assert!(!says(&painted), "not after a restart");
}

#[test]
fn the_list_takes_the_line_away() {
    let mut deck = with_tabs(&["a1", "b1"]);
    assert!(later(&mut deck, 24).has(SEEN));
    deck.key_with(Key::A, CTRL_SHIFT);
    let painted = deck.settle();
    assert!(!painted.has("You did not use"));
    assert!(painted.has(list::CLOSED) && painted.has("just now"));
}

#[test]
fn a_pinned_tab_stays() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    pick(&mut deck, "a2");
    deck.key_with(Key::P, CTRL_SHIFT);
    pick(&mut deck, "b1");
    assert_eq!(row(&deck), "a2 a1 >b1");
    later(&mut deck, 24 * 30);
    assert_eq!(row(&deck), "a2 >b1");
    pick(&mut deck, "a2");
    deck.key_with(Key::P, CTRL_SHIFT);
    pick(&mut deck, "b1");
    later(&mut deck, 1);
    assert_eq!(
        row(&deck),
        "a2 >b1",
        "its age counts from the end of the pin"
    );
}

#[test]
fn a_tab_that_shows_behind_another_window_is_not_used() {
    let mut deck = with_tabs(&["a1", "b1"]);
    deck.screen.focused = false;
    later(&mut deck, 20);
    pick(&mut deck, "a1");
    deck.screen.focused = true;
    let painted = later(&mut deck, 5);
    assert_eq!(row(&deck), ">a1", "b1 only showed behind for 20 hours");
    assert!(painted.has("Chat b1"));
}

#[test]
fn a_clock_that_goes_back_closes_nothing_also_when_it_comes_back() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    let real = deck.now;
    deck.now = real - 5 * 24 * HOUR;
    deck.settle();
    pick(&mut deck, "a2");
    pick(&mut deck, "b1");
    assert_eq!(row(&deck), "a1 a2 >b1");
    deck.now = real;
    later(&mut deck, 1);
    assert_eq!(row(&deck), "a1 a2 >b1");
    later(&mut deck, 23);
    assert_eq!(row(&deck), ">b1", "a real day");
}

#[test]
fn the_setting_makes_it_sooner_or_never() {
    let mut deck = with_tabs(&["a1", "b1"]);
    deck.settings.close_tabs = After::Never;
    later(&mut deck, 24 * 300);
    assert_eq!(row(&deck), "a1 >b1");
    pick(&mut deck, "a1");
    pick(&mut deck, "b1");
    deck.settings.close_tabs = After::Hours;
    later(&mut deck, 3);
    assert_eq!(row(&deck), "a1 >b1");
    later(&mut deck, 1);
    assert_eq!(row(&deck), ">b1");
}

#[test]
fn the_time_goes_on_over_a_restart_and_starts_now_for_an_older_file() {
    let file = File::new("clock");
    let text = r#"{"tabs":[{"chat":"a1","page":"stats"},{"chat":"a2","page":"stats"},{"chat":"b1","page":"stats"}],"picked":"b1"}"#;
    std::fs::write(&file.0, text).unwrap();
    let mut deck = opened(&file, sample());
    let start = deck.now;
    assert_eq!(row(&deck), "a1 a2 >b1", "the update closes nothing");
    pick(&mut deck, "h");
    save_now(&mut deck.state);
    let saved = load(&file.0);
    assert!(
        saved.tabs.iter().all(|tab| tab.used_ms == start),
        "{saved:?}"
    );

    let mut again = opened(&file, sample());
    again.now = start + 23 * HOUR;
    again.settle();
    assert_eq!(row(&again), "a1 a2 >b1");
    later(&mut again, 1);
    assert_eq!(row(&again), ">b1");
}

#[test]
fn an_older_version_reads_the_new_file() {
    #[derive(serde::Deserialize)]
    struct OldTab {
        chat: String,
        page: String,
    }
    #[derive(serde::Deserialize)]
    struct Old {
        tabs: Vec<OldTab>,
        picked: Option<String>,
    }
    let file = File::new("older");
    let mut deck = opened(&file, sample());
    for id in ["a1", "a2", "b1"] {
        pick(&mut deck, id);
        deck.key(Key::T);
    }
    deck.key_with(Key::P, CTRL_SHIFT);
    pick(&mut deck, "a2");
    deck.key_with(Key::W, CTRL);
    deck.settle();
    save_now(&mut deck.state);
    let old: Old = serde_json::from_str(&std::fs::read_to_string(&file.0).unwrap()).unwrap();
    let chats: Vec<&str> = old.tabs.iter().map(|tab| tab.chat.as_str()).collect();
    assert_eq!(chats, ["b1", "a1"]);
    assert_eq!(old.tabs[0].page, "stats");
    assert_eq!(old.picked.as_deref(), Some("b1"));
}
