use super::file::{Kept, WRITE_EVERY_MS};
use super::*;
use crate::core::test_folder;

const START: u64 = 1_000_000;
const SECOND: u64 = 1_000;
const TEN: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];

fn ids(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

fn found(app: &[&str], terminals: &[&str]) -> Found {
    let visible = TEN.iter().chain(&["t", "old"]).map(|id| id.to_string());
    Found {
        app: ids(app),
        terminals: ids(terminals),
        other: false,
        visible: visible.collect(),
    }
}

/// The list after windows `app` were seen at `at` seconds.
fn see(list: &mut LastList, app: &[&str], at: u64) {
    list.follow(Some(&found(app, &[])), START + at * SECOND);
}

fn stays(list: &LastList) -> Vec<String> {
    let mut ids: Vec<String> = list.stays().iter().cloned().collect();
    ids.sort();
    ids
}

/// The ten chats, kept after all their windows went at 100 s.
fn all_gone() -> LastList {
    let mut list = LastList::default();
    see(&mut list, &TEN, 0);
    see(&mut list, &[], 100);
    list
}

#[test]
fn windows_that_go_together_leave_their_chats() {
    let list = all_gone();
    assert_eq!(stays(&list), TEN);
    assert_eq!(list.says(), None, "the line does not flash");
}

#[test]
fn windows_that_go_one_after_another_leave_all_their_chats() {
    let mut list = LastList::default();
    see(&mut list, &TEN, 0);
    for gone in 1..=10 {
        see(&mut list, &TEN[gone..], 2 * gone as u64);
        if gone < 10 {
            assert!(stays(&list).is_empty(), "a closed chat leaves at once");
        }
    }
    assert_eq!(stays(&list), TEN);
}

#[test]
fn chats_closed_long_before_do_not_come_back() {
    let mut list = LastList::default();
    see(&mut list, &["a", "b", "c"], 0);
    see(&mut list, &["a", "b"], 10);
    see(&mut list, &["a"], 50);
    see(&mut list, &[], 75);
    assert_eq!(stays(&list), ["a", "b"]);
}

#[test]
fn a_kept_chat_goes_when_its_window_is_back_or_after_a_minute() {
    let mut list = all_gone();
    see(&mut list, &["a"], 200);
    assert_eq!(stays(&list), TEN[1..]);
    see(&mut list, &["a", "b"], 210);
    assert_eq!(stays(&list), TEN[2..]);
    // "b" is closed during that minute: it was back, so it goes at once.
    see(&mut list, &["a"], 220);
    assert_eq!(stays(&list), TEN[2..]);
    assert!(!list.due(START + 259 * SECOND));
    assert!(list.due(START + 260 * SECOND), "a hidden Fleet looks again");
    see(&mut list, &["a"], 259);
    assert_eq!(stays(&list), TEN[2..]);
    see(&mut list, &["a"], 260);
    assert!(stays(&list).is_empty());
    assert!(!list.due(u64::MAX));
}

#[test]
fn windows_that_go_again_while_they_come_back_lose_nothing() {
    let mut list = all_gone();
    see(&mut list, &["a", "b"], 200);
    see(&mut list, &[], 205);
    assert_eq!(stays(&list), TEN);
    see(&mut list, &["a"], 300);
    see(&mut list, &["a"], 359);
    assert_eq!(stays(&list), TEN[1..], "a new minute");
}

#[test]
fn the_last_list_stays_for_hours_and_the_line_says_so() {
    let mut list = all_gone();
    assert!(list.too_early());
    see(&mut list, &[], 101);
    assert_eq!(list.says(), None);
    assert!(list.due(START + 102 * SECOND));
    see(&mut list, &[], 102);
    assert_eq!(list.says(), Some(Says::Last));
    assert!(!list.too_early());
    see(&mut list, &[], 5 * 3600);
    assert_eq!((stays(&list).len(), list.says()), (10, Some(Says::Last)));
    see(&mut list, &["a"], 5 * 3600 + 1);
    assert_eq!(list.says(), None);
}

#[test]
fn open_terminals_do_not_hold_the_last_list_back_and_no_line_is_wrong() {
    let mut list = LastList::default();
    let at = |at: u64| START + at * SECOND;
    list.follow(Some(&found(&["a", "b"], &["t", "old"])), at(0));
    list.follow(Some(&found(&["a", "b"], &["t"])), at(5));
    assert!(stays(&list).is_empty(), "a closed terminal leaves at once");
    list.follow(Some(&found(&[], &["t"])), at(10));
    list.follow(Some(&found(&[], &["t"])), at(20));
    assert_eq!(stays(&list), ["a", "b"]);
    assert_eq!(list.says(), None, "a chat window is open");
    // Hours later the last terminal is closed too.
    list.follow(Some(&found(&[], &[])), at(9_000));
    list.follow(Some(&found(&[], &[])), at(9_010));
    assert_eq!(stays(&list), ["a", "b", "t"]);
    assert_eq!(list.says(), Some(Says::Last));
}

#[test]
fn a_terminal_window_that_is_no_chat_keeps_the_line_away() {
    let mut list = LastList::default();
    see(&mut list, &["a"], 0);
    let other = Found {
        other: true,
        ..found(&[], &[])
    };
    list.follow(Some(&other), START + 10 * SECOND);
    list.follow(Some(&other), START + 20 * SECOND);
    assert_eq!((stays(&list).len(), list.says()), (1, None));
}

#[test]
fn with_nothing_remembered_all_chats_show_once_it_is_sure() {
    let mut list = LastList::default();
    assert!(list.too_early(), "not read yet");
    see(&mut list, &[], 0);
    assert_eq!((list.says(), list.too_early()), (None, true));
    see(&mut list, &[], 2);
    assert_eq!((list.says(), list.too_early()), (Some(Says::All), false));
    // A remembered chat that is gone or hidden is nothing to show.
    let gone = Kept {
        app: ids(&["deleted"]),
        ..Kept::default()
    };
    let mut list = LastList::new(gone);
    see(&mut list, &[], 0);
    see(&mut list, &[], 2);
    assert_eq!(list.says(), Some(Says::All));
}

#[test]
fn a_look_after_a_pause_drops_what_was_closed_meanwhile() {
    let mut list = LastList::default();
    see(&mut list, &["a", "b"], 0);
    list.pause();
    list.pause();
    assert_eq!(stays(&list), ["a", "b"], "until the windows are read");
    assert_eq!(list.says(), None);
    see(&mut list, &["a"], 500);
    assert!(stays(&list).is_empty());
    // Claude was closed before the pause and comes back after it.
    see(&mut list, &[], 510);
    list.pause();
    see(&mut list, &["b"], 900);
    assert_eq!(stays(&list), ["a"]);
}

fn kept(app: &[&str]) -> Kept {
    Kept {
        app: ids(app),
        ..Kept::default()
    }
}

/// What is written at `at` seconds.
fn written(list: &mut LastList, at: u64) -> Option<Kept> {
    list.take_write(START + at * SECOND, false)
}

fn on_disk(kept: Kept) -> LastList {
    let mut list = LastList::new(kept.clone());
    list.keep_on_disk(true);
    list.file.written = kept;
    list
}

#[test]
fn a_start_with_a_file_shows_it_before_the_first_read_with_no_line() {
    let mut list = on_disk(kept(&TEN));
    assert_eq!((stays(&list).len(), list.says()), (10, None));
    list.follow(None, START);
    assert_eq!((stays(&list).len(), list.says()), (10, None));
    see(&mut list, &TEN[..9], 1);
    assert_eq!(stays(&list), ["j"]);
    see(&mut list, &TEN[..9], 61);
    assert!(stays(&list).is_empty());
}

#[test]
fn the_file_is_written_when_it_changed_and_not_too_often() {
    let mut list = on_disk(Kept::default());
    see(&mut list, &["a"], 0);
    assert_eq!(written(&mut list, 0), None, "the first windows only");
    see(&mut list, &["a", "b"], 30);
    assert_eq!(written(&mut list, 30), Some(kept(&["a", "b"])));
    see(&mut list, &["a", "b", "c"], 31);
    assert_eq!(written(&mut list, 31), None);
    assert_eq!(written(&mut list, 60), Some(kept(&["a", "b", "c"])));
    assert_eq!(written(&mut list, 200), None, "the same");
    assert_eq!(WRITE_EVERY_MS, 30 * SECOND);
}

#[test]
fn the_file_never_gets_an_empty_or_a_half_list() {
    let mut list = on_disk(kept(&TEN));
    assert_eq!(list.take_write(START, true), None, "nothing was read");
    see(&mut list, &[], 0);
    assert_eq!(written(&mut list, 40), None);
    see(&mut list, &["a", "b"], 50);
    assert_eq!(written(&mut list, 100), None, "they come back");
    assert_eq!(list.take_write(START + 100 * SECOND, true), None);
    see(&mut list, &TEN, 101);
    assert_eq!(written(&mut list, 101), None, "the same ten");
    // Claude closes its windows slowly.
    see(&mut list, &TEN[8..], 300);
    assert_eq!(written(&mut list, 300), None, "still ten");
    see(&mut list, &[], 310);
    assert_eq!(written(&mut list, 400), None);

    let mut none = on_disk(Kept::default());
    see(&mut none, &[], 0);
    assert_eq!(none.take_write(START + 100 * SECOND, true), None);
}

#[test]
fn with_the_setting_off_nothing_is_written() {
    let mut list = on_disk(Kept::default());
    list.keep_on_disk(false);
    see(&mut list, &["a"], 0);
    assert_eq!(written(&mut list, 100), None);
    assert_eq!(list.take_write(START, true), None);
}

#[test]
fn the_file_survives_a_restart_and_a_broken_one_is_none() {
    let folder = test_folder::make("wincraft-last-list");
    let path = folder.join("last-list.json");
    let mut list = LastList::from_file(path.clone());
    list.keep_on_disk(true);
    assert!(stays(&list).is_empty(), "no file yet");
    list.follow(Some(&found(&["a", "b"], &["t"])), START);
    list.save(START, false);
    assert!(!path.exists());
    list.save_at_end(START + SECOND);
    let text = std::fs::read_to_string(&path).expect("written");
    assert_eq!(text, r#"{"app":["a","b"],"terminals":["t"]}"#);
    assert_eq!(stays(&LastList::from_file(path.clone())), ["a", "b", "t"]);
    for broken in ["", "{\"app\":[", "[1]", "{\"app\":7}"] {
        std::fs::write(&path, broken).expect("written");
        assert!(stays(&LastList::from_file(path.clone())).is_empty());
    }
}
