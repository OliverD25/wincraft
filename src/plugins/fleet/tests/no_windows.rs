//! What the list shows with "Only open windows" on and no chat window open
//! (design section 23): the last list, and all chats when there is none.

use std::collections::HashSet;

use super::deck::{sample, Deck};
use super::screen::Painted;
use super::*;
use crate::plugins::fleet::last_list::Says;
use crate::plugins::fleet::no_windows::{self, ALL, LAST};
use crate::plugins::fleet::reads::{answer, Read};
use crate::plugins::fleet::{family, inbox, mini, Settings};

const SECOND: u64 = 1_000;
const OPEN: [&str; 3] = ["n", "b1", "h"];

fn only_open() -> Settings {
    Settings {
        only_open: true,
        ..Settings::default()
    }
}

fn open_only(deck: &mut Deck, ids: &[&str]) {
    for chat in &mut deck.state.chats {
        let open = ids.contains(&chat.id.key());
        chat.window = open.then(|| 1234.into());
    }
}

/// The sample with no window, not read yet.
fn closed(settings: Settings) -> Deck {
    let mut deck = Deck::new(sample(), settings);
    open_only(&mut deck, &[]);
    deck.build();
    deck
}

/// The sample with three windows, read at `NOW`.
fn open(settings: Settings) -> Deck {
    let mut deck = Deck::new(sample(), settings);
    see(&mut deck, &OPEN, 0);
    deck
}

/// The chats with a window `after` seconds are `ids`.
fn see(deck: &mut Deck, ids: &[&str], after: u64) {
    open_only(deck, ids);
    deck.read_at(NOW + after * SECOND);
}

/// Nothing is open at 100 s, nor three seconds later.
fn close_all(deck: &mut Deck) {
    see(deck, &[], 100);
    see(deck, &[], 103);
}

fn chat_ids(deck: &Deck) -> Vec<String> {
    let lines = deck.lines();
    let ids = lines.iter().filter_map(|line| match line {
        Line::Chat(line) => Some(line.chat.id.to_string()),
        _ => None,
    });
    ids.collect()
}

fn no_line(painted: &Painted) -> bool {
    !painted.has(ALL) && !painted.has(LAST)
}

#[test]
fn with_nothing_remembered_all_chats_show_under_the_line() {
    let all = closed(Settings::default());
    let mut deck = closed(only_open());
    let early = deck.settle();
    assert!(no_line(&early) && !early.has("No chat has a window open."));
    assert!(!chat_ids(&deck).contains(&"n".to_string()));
    deck.read_at(NOW);
    assert!(no_line(&deck.settle()), "it may be a moment only");
    deck.read_at(NOW + 2 * SECOND);
    assert_eq!(chat_ids(&deck), chat_ids(&all));
    assert_eq!(deck.state.cache.counts, all.state.cache.counts);
    let painted = deck.settle();
    assert!(painted.has(ALL) && !painted.has(LAST));
    assert!(deck.settings.only_open, "the setting never changes");
}

#[test]
fn an_empty_list_says_nothing_before_the_windows_are_read() {
    let words = "No chat has a window open.";
    let mut deck = Deck::new(vec![chat("a", Some(r"E:\a\Alpha"), 1)], only_open());
    assert!(!deck.settle().has(words));
    deck.read_at(NOW);
    assert!(!deck.settle().has(words));
}

#[test]
fn the_last_list_stays_as_it_was_through_a_whole_restart() {
    let mut deck = open(only_open());
    let look = |deck: &mut Deck| {
        family::leave_out(&mut deck.state, true);
        deck.settle();
        let data = answer(&deck.state, &Read::Chats(None), NOW).expect("read");
        let rows = data["chats"].as_array().expect("rows").clone();
        let listed = rows.iter().filter(|row| row["in_list"] == true);
        let listed: HashSet<String> = listed.map(|row| row["id"].to_string()).collect();
        (
            deck.lines(),
            deck.state.cache.counts.clone(),
            inbox::count(&deck.state),
            inbox::icons::counts(&deck.state),
            deck.state.family.left_out.clone(),
            listed,
        )
    };
    let without_windows = |lines: &[Line]| {
        let mut lines = lines.to_vec();
        for line in &mut lines {
            if let Line::Chat(line) = line {
                line.chat.window = None;
            }
        }
        lines
    };
    deck.state.built = Some(std::time::Instant::now());
    let before = look(&mut deck);
    assert!(!chat_ids(&deck).contains(&"old".to_string()));
    let steps: [(&[&str], u64); 9] = [
        (&["n", "b1"], 90),
        (&["b1"], 100),
        (&[], 110),
        (&[], 113),
        (&[], 9_000),
        (&["h"], 9_010),
        (&["h", "b1"], 9_020),
        (&OPEN, 9_030),
        (&OPEN, 9_100),
    ];
    for (at, (windows, after)) in steps.into_iter().enumerate() {
        see(&mut deck, windows, after);
        deck.state.built = Some(std::time::Instant::now());
        let now = look(&mut deck);
        let says = (at == 3 || at == 4).then_some(Says::Last);
        assert_eq!(deck.state.cache.says, says, "step {at}");
        if at < 2 {
            continue;
        }
        assert_eq!(
            without_windows(&now.0),
            without_windows(&before.0),
            "step {at}"
        );
        assert_eq!(
            (now.1, now.2, now.3),
            (before.1.clone(), before.2, before.3)
        );
        assert_eq!((now.4, now.5), (before.4.clone(), before.5.clone()));
    }
}

#[test]
fn a_kept_chat_says_open_window_false_and_in_list_true() {
    let mut deck = open(only_open());
    close_all(&mut deck);
    deck.state.built = Some(std::time::Instant::now());
    let data = answer(&deck.state, &Read::Chats(None), NOW).expect("read");
    let rows = data["chats"].as_array().expect("rows");
    let row = rows.iter().find(|row| row["id"] == "n").expect("a row");
    assert_eq!(
        (&row["in_list"], &row["open_window"]),
        (&true.into(), &false.into())
    );
    assert_eq!(data["only_open_windows"], true);
}

#[test]
fn the_line_over_the_last_list_is_true_and_goes_with_the_first_window() {
    let mut deck = open(only_open());
    close_all(&mut deck);
    let painted = deck.settle();
    assert!(painted.has(LAST) && !painted.has(ALL));
    assert!(deck.lines().iter().any(|line| matches!(line, Line::Add(_))));
    see(&mut deck, &["b1"], 200);
    assert!(no_line(&deck.settle()));
    see(&mut deck, &["b1"], 230);
    see(&mut deck, &["b1"], 260);
    assert!(
        !chat_ids(&deck).contains(&"n".to_string()),
        "a minute is over"
    );
}

#[test]
fn a_chat_closed_while_others_are_open_leaves_at_once() {
    let mut deck = open(only_open());
    see(&mut deck, &["n", "b1"], 1);
    assert!(!chat_ids(&deck).contains(&"h".to_string()));
}

#[test]
fn chats_closed_by_hand_stay_only_while_nothing_else_is_open() {
    let mut deck = Deck::new(sample(), only_open());
    deck.main = Some(9);
    see(&mut deck, &["n", "h"], 0);
    close_all(&mut deck);
    assert_eq!(deck.state.cache.says, Some(Says::Last));
    assert!(chat_ids(&deck).contains(&"n".to_string()));
    see(&mut deck, &["b1"], 110);
    assert!(!chat_ids(&deck).contains(&"n".to_string()));
    assert!(no_line(&deck.settle()));
}

#[test]
fn with_the_setting_off_nothing_changes() {
    let mut deck = open(Settings::default());
    let all = chat_ids(&deck);
    close_all(&mut deck);
    assert_eq!(chat_ids(&deck), all);
    assert_eq!(deck.state.cache.says, None);
    assert!(no_line(&deck.settle()));
    // It looked all the time, so the list is right at once.
    deck.settings.only_open = true;
    deck.build();
    assert_eq!(deck.state.cache.says, Some(Says::Last));
}

#[test]
fn the_search_finds_what_the_last_list_shows() {
    let mut deck = open(only_open());
    let found = |deck: &mut Deck| {
        deck.state.find.start("Chat", false);
        deck.settle();
        let lines = crate::plugins::fleet::find::lines(&mut deck.state, &only_open(), NOW);
        deck.state.find.close();
        let ids = lines.iter().filter_map(|line| match line {
            Line::Chat(line) => Some(line.chat.id.to_string()),
            _ => None,
        });
        ids.collect::<Vec<_>>()
    };
    let before = found(&mut deck);
    close_all(&mut deck);
    assert_eq!(found(&mut deck), before);
}

#[test]
fn no_chats_at_all_still_says_so_and_hidden_chats_are_not_shown_again() {
    let mut empty = Deck::new(Vec::new(), only_open());
    empty.read_at(NOW);
    empty.read_at(NOW + 9 * SECOND);
    let words = empty.settle();
    assert!(no_line(&words));
    assert!(words.has("No Claude chats yet."), "{:?}", words.texts);
    let mut deck = closed(only_open());
    for chat in &deck.state.chats {
        deck.state.saved.hidden.insert(chat.id.to_string());
    }
    close_all(&mut deck);
    assert_eq!(deck.state.cache.says, None);
}

#[test]
fn the_line_texts_and_the_room_in_mini_mode() {
    assert_eq!(ALL, "No chat windows are open. Showing all chats.");
    assert_eq!(LAST, "No chat windows are open. This is your last list.");
    assert_eq!(no_windows::mini_room(None), 0.0);
    assert_eq!(no_windows::mini_room(Some(Says::Last)), no_windows::MINI);
}

#[test]
fn mini_mode_keeps_the_marks_with_the_info_icon_and_its_tip() {
    let mut deck = open(Settings {
        mini: true,
        ..only_open()
    });
    let marks = mini::items(&deck.lines()).len();
    close_all(&mut deck);
    assert_eq!(mini::items(&deck.lines()).len(), marks);
    let icon = egui::pos2(mini::WIDTH / 2.0, mini::TOP + no_windows::MINI / 2.0);
    let painted = deck.rest(icon, 30);
    assert!(painted.has(LAST), "the tooltip: {:?}", painted.texts);
}
