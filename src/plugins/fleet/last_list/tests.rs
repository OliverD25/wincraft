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
        main: None,
        visible: visible.collect(),
    }
}

/// Fleet reads until `at` seconds and finds `seen` each time.
fn see_found(list: &mut LastList, seen: &Found, at: u64) {
    let at = START + at * SECOND;
    while let Some(last) = list.read_at.filter(|last| at - last > 30 * SECOND) {
        list.follow(Some(seen), last + 30 * SECOND);
    }
    list.follow(Some(seen), at);
}

/// The windows `app` change at `at` seconds; until then all is as before.
fn see(list: &mut LastList, app: &[&str], at: u64) {
    see_with(list, None, (app, &[]), at);
}

fn see_with(list: &mut LastList, main: Option<isize>, (app, terminals): Seen, at: u64) {
    if let Some(last) = list.read_at {
        let as_before = Found {
            app: list.app.open.clone(),
            terminals: list.terminals.open.clone(),
            main: list.main.filter(|_| main.is_some()),
            ..found(&[], &[])
        };
        let before = (at * SECOND + START).saturating_sub(30 * SECOND);
        if list.read && before > last {
            see_found(list, &as_before, (before - START) / SECOND);
        }
    }
    let seen = Found {
        main,
        ..found(app, terminals)
    };
    see_found(list, &seen, at);
}

type Seen<'a> = (&'a [&'a str], &'a [&'a str]);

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
    see(&mut list, &["a"], 269);
    assert_eq!(stays(&list), TEN[2..], "a minute after the last one");
    assert!(!list.due(START + 269 * SECOND));
    assert!(list.due(START + 270 * SECOND), "a hidden Fleet looks again");
    see(&mut list, &["a"], 270);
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
    see_with(&mut list, None, (&["a", "b"], &["t", "old"]), 0);
    see_with(&mut list, None, (&["a", "b"], &["t"]), 5);
    assert!(stays(&list).is_empty(), "a closed terminal leaves at once");
    see_with(&mut list, None, (&[], &["t"]), 10);
    see_with(&mut list, None, (&[], &["t"]), 20);
    assert_eq!(stays(&list), ["a", "b"]);
    assert_eq!(list.says(), None, "a chat window is open");
    // Hours later the last terminal is closed too.
    see(&mut list, &[], 9_000);
    see(&mut list, &[], 9_010);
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
}

#[test]
fn a_remembered_list_with_no_chat_left_does_not_show_all_chats() {
    let mut list = LastList::new(kept(&["deleted"]));
    see(&mut list, &[], 0);
    see(&mut list, &[], 2);
    assert_eq!((list.says(), list.too_early()), (None, false));
}

/// The main window `9` stands, and the windows are these.
fn by_hand(list: &mut LastList, seen: Seen, at: u64) {
    see_with(list, Some(9), seen, at);
}

#[test]
fn chats_closed_by_hand_leave_while_another_window_is_open() {
    let mut list = LastList::default();
    by_hand(&mut list, (&["a", "b"], &["t"]), 0);
    by_hand(&mut list, (&["a"], &["t"]), 10);
    by_hand(&mut list, (&[], &["t"]), 20);
    assert!(stays(&list).is_empty(), "Claude stays open, and so does t");
    // Claude closes its main window last: it was a restart after all.
    see_with(&mut list, None, (&[], &["t"]), 24);
    assert_eq!(stays(&list), ["a", "b"]);
}

#[test]
fn chats_closed_by_hand_stay_while_the_list_would_be_empty() {
    let mut list = LastList::default();
    by_hand(&mut list, (&["a", "b"], &[]), 0);
    by_hand(&mut list, (&[], &[]), 10);
    by_hand(&mut list, (&[], &[]), 20);
    assert_eq!(stays(&list), ["a", "b"]);
    assert_eq!(list.says(), Some(Says::Last));
    by_hand(&mut list, (&["c"], &[]), 30);
    assert!(stays(&list).is_empty(), "another window is open");
    by_hand(&mut list, (&[], &[]), 200);
    assert_eq!(stays(&list), ["c"]);
    by_hand(&mut list, (&[], &["t"]), 210);
    assert!(stays(&list).is_empty(), "a terminal is open");
}

#[test]
fn another_main_window_is_a_restart() {
    let mut list = LastList::default();
    by_hand(&mut list, (&["a", "b", "c"], &["t"]), 0);
    // Claude was quick: the first chat is back at the very next read.
    see_with(&mut list, Some(10), (&["a"], &["t"]), 5);
    assert_eq!(stays(&list), ["b", "c"]);
    see_with(&mut list, Some(10), (&["a", "b"], &["t"]), 10);
    assert_eq!(stays(&list), ["c"]);
    see_with(&mut list, Some(10), (&["a", "b"], &["t"]), 70);
    assert!(stays(&list).is_empty());
    // From now on this one is the window that stands.
    see_with(&mut list, Some(10), (&[], &["t"]), 80);
    assert!(stays(&list).is_empty());
}

#[test]
fn a_slow_return_keeps_the_rest_and_the_good_file() {
    let mut list = on_disk(kept(&TEN));
    see(&mut list, &TEN, 0);
    see(&mut list, &[], 10);
    for back in 1..=5 {
        see(&mut list, &TEN[..back], 50 * back as u64);
        assert_eq!(stays(&list), TEN[back..]);
        assert_eq!(list.take_write(true), None, "a half list");
    }
    see(&mut list, &TEN[..5], 309);
    assert_eq!(stays(&list), TEN[5..]);
    see(&mut list, &TEN[..5], 310);
    assert!(stays(&list).is_empty(), "a minute after the last one");
    assert_eq!(written(&mut list, 311), Some(kept(&TEN[..5])));
}

#[test]
fn a_return_ends_after_five_minutes() {
    let mut list = LastList::default();
    see(&mut list, &TEN, 0);
    see(&mut list, &[], 10);
    for back in 1..=7 {
        see(&mut list, &TEN[..back], 50 * back as u64);
    }
    assert_eq!(BACK_WITHIN_MS, 300 * SECOND);
    assert!(stays(&list).is_empty(), "350 s, and the first came at 50 s");
}

#[test]
fn no_limit_runs_while_the_pc_sleeps() {
    let (hour, mut list) = (3600 * SECOND, all_gone());
    see(&mut list, &["a"], 110);
    let asleep = START + 110 * SECOND + hour;
    let a = found(&["a"], &[]);
    list.follow(Some(&a), asleep);
    list.follow(Some(&a), asleep + 59 * SECOND);
    assert_eq!(stays(&list), TEN[1..]);
    list.follow(Some(&a), asleep + 60 * SECOND);
    assert!(stays(&list).is_empty());
    // It sleeps while Claude closes its windows.
    let mut list = LastList::default();
    see(&mut list, &["a", "b"], 0);
    see(&mut list, &["a"], 20);
    list.follow(Some(&found(&[], &[])), START + hour);
    assert_eq!(stays(&list), ["a", "b"]);
    // A clock that goes back ends nothing and stops nothing.
    list.follow(Some(&found(&["a"], &[])), START);
    assert_eq!(stays(&list), ["b"]);
}

#[test]
fn a_look_after_a_pause_drops_what_was_closed_meanwhile() {
    let mut list = LastList::default();
    by_hand(&mut list, (&["a", "b"], &[]), 0);
    list.pause();
    list.pause();
    assert_eq!(stays(&list), ["a", "b"], "until the windows are read");
    assert_eq!(list.says(), None);
    by_hand(&mut list, (&["a"], &[]), 500);
    assert!(stays(&list).is_empty());
}

#[test]
fn a_look_in_the_middle_of_a_restart_keeps_the_chats_and_the_file() {
    for main in [Some(10), None] {
        let mut list = on_disk(kept(&TEN));
        by_hand(&mut list, (&TEN, &[]), 0);
        list.pause();
        see_with(&mut list, main, (&["a", "b"], &[]), 30);
        assert_eq!(stays(&list), TEN[2..], "{main:?}");
        assert_eq!(list.take_write(true), None);
    }
}

fn kept(app: &[&str]) -> Kept {
    Kept {
        app: ids(app),
        ..Kept::default()
    }
}

/// What is written when nothing changes until `at` seconds.
fn written(list: &mut LastList, at: u64) -> Option<Kept> {
    let seen = Found {
        app: list.app.open.clone(),
        ..found(&[], &[])
    };
    see_found(list, &seen, at);
    list.take_write(false)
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
    assert_eq!(list.take_write(true), None, "nothing was read");
    see(&mut list, &[], 0);
    assert_eq!(written(&mut list, 40), None);
    see(&mut list, &["a", "b"], 50);
    assert_eq!(written(&mut list, 100), None, "they come back");
    assert_eq!(list.take_write(true), None);
    see(&mut list, &TEN, 101);
    assert_eq!(written(&mut list, 101), None, "the same ten");
    // Claude closes its windows slowly.
    see(&mut list, &TEN[8..], 300);
    assert_eq!(written(&mut list, 300), None, "still ten");
    see(&mut list, &[], 310);
    assert_eq!(written(&mut list, 400), None);

    let mut none = on_disk(Kept::default());
    see(&mut none, &[], 0);
    assert_eq!(none.take_write(true), None);
}

#[test]
fn with_the_setting_off_nothing_is_written() {
    let mut list = on_disk(Kept::default());
    list.keep_on_disk(false);
    see(&mut list, &["a"], 0);
    assert_eq!(written(&mut list, 100), None);
    assert_eq!(list.take_write(true), None);
}

#[test]
fn the_file_survives_a_restart_and_a_broken_one_is_none() {
    let folder = test_folder::make("wincraft-last-list");
    let path = folder.join("last-list.json");
    let mut list = LastList::from_file(path.clone());
    list.keep_on_disk(true);
    assert!(stays(&list).is_empty(), "no file yet");
    list.follow(Some(&found(&["a", "b"], &["t"])), START);
    list.save(false);
    assert!(!path.exists());
    list.save_at_end();
    let text = std::fs::read_to_string(&path).expect("written");
    assert_eq!(text, r#"{"app":["a","b"],"terminals":["t"]}"#);
    assert_eq!(stays(&LastList::from_file(path.clone())), ["a", "b", "t"]);
    for broken in ["", "{\"app\":[", "[1]", "{\"app\":7}"] {
        std::fs::write(&path, broken).expect("written");
        assert!(stays(&LastList::from_file(path.clone())).is_empty());
    }
}

/// `found` with a plain terminal open, and only the ten chats and the open
/// terminals known: the row of a terminal goes when it ends.
fn seen(main: Option<isize>, (app, terminals): Seen, other: bool) -> Found {
    let visible = TEN.iter().chain(terminals).map(|id| id.to_string());
    Found {
        main,
        other,
        visible: visible.collect(),
        ..found(app, terminals)
    }
}

#[test]
fn the_list_is_back_when_the_last_terminal_closes_long_after_the_chats() {
    for (terminals, other) in [(&[][..], true), (&["t"][..], false)] {
        let mut list = on_disk(Kept::default());
        let main = Some(9);
        see_found(&mut list, &seen(main, (&["a", "b"], terminals), other), 0);
        see_found(&mut list, &seen(main, (&[], terminals), other), 10);
        see_found(&mut list, &seen(main, (&[], terminals), other), 300);
        assert!(stays(&list).is_empty(), "they left at once");
        let file = list.take_write(true).expect("changed");
        assert_eq!((file.app.len(), file.last), (0, ids(&["a", "b"])));
        let none = seen(main, (&[], &[]), false);
        see_found(&mut list, &none, 310);
        assert!(stays(&list).starts_with(&["a".into(), "b".into()]));
        see_found(&mut list, &none, 312);
        assert_eq!(list.says(), Some(Says::Last));
        see_found(&mut list, &seen(main, (&["c"], &[]), false), 320);
        assert!(stays(&list).is_empty(), "only while nothing is open");
    }
}

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % most
    }
}

#[test]
fn whatever_opens_and_closes_all_chats_never_show_after_the_first_list() {
    for seed in 1..=300u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut list = on_disk(Kept::default());
        let (mut main, mut mains) = (Some(1), 1);
        let (mut app, mut terminals) = (vec!["a"], Vec::new());
        let (mut other, mut at) = (false, START);
        list.follow(Some(&seen(main, (&app, &terminals), other)), at);
        list.take_write(true);
        for step in 0..200 {
            match dice.below(12) {
                0 => main = None,
                1 => {
                    mains += 1;
                    main = Some(mains);
                }
                2 => app.clear(),
                3 => (main, app) = (None, Vec::new()),
                4 | 5 => app.push(TEN[dice.below(10) as usize]),
                6 | 7 => drop(app.pop()),
                8 => terminals = vec!["t"],
                9 => terminals.clear(),
                10 => other = !other,
                _ => match dice.below(3) {
                    0 => list.follow(None, at),
                    // A crash writes nothing, an end does.
                    end => {
                        if end == 1 {
                            list.take_write(true);
                        }
                        let text = serde_json::to_string(&list.file.written).expect("text");
                        list = on_disk(serde_json::from_str(&text).expect("a list"));
                        assert!(!stays(&list).is_empty(), "before the first read");
                    }
                },
            }
            let gap = [0, 2, 5, 30, 59, 61, 7200][dice.below(7) as usize];
            at += gap * SECOND;
            let now = seen(main, (&app, &terminals), other);
            list.follow(Some(&now), at);
            list.take_write(false);
            assert_ne!(list.says(), Some(Says::All), "seed {seed}, step {step}");
            let shown = list.stays.iter().chain(&now.app).chain(&now.terminals);
            let rows = shown.filter(|id| now.visible.contains(*id)).count();
            assert!(rows > 0 || other, "seed {seed}, step {step}: empty");
        }
    }
}
