//! When the user was last in each chat: the app's own word, the windows
//! that came to the front, and what the deck had an app show.

use super::super::visits::*;
use super::*;

const HOME: isize = 1;
const OTHER: isize = 9;

/// A chat the app had in front `ago` minutes before `NOW`, with no window.
fn seen(id: &str, ago: u64) -> Chat {
    Chat {
        focused_at: Some(NOW - ago * MIN),
        ..chat(id, None, 1)
    }
}

fn own_window(window: isize, chat: Chat) -> Chat {
    Chat {
        window: Some(window.into()),
        ..chat
    }
}

fn turn(window: isize, at: u64) -> Turn {
    Turn {
        window: window.into(),
        home: window == HOME,
        shows: None,
        at,
    }
}

fn shows(id: &str, at: u64) -> Turn {
    Turn {
        shows: Some(id.to_string()),
        ..turn(HOME, at)
    }
}

fn with(turns: impl IntoIterator<Item = Turn>) -> Visits {
    let mut visits = Visits::default();
    turns.into_iter().for_each(|turn| visits.turn(turn));
    visits
}

fn order(visits: &Visits, chats: &[Chat], saved: &Saved) -> (Vec<String>, Option<String>) {
    let (all, current) = visits.now(chats, saved, NOW);
    let ids = all.iter().map(|one| chats[one.chat].id.to_string());
    (ids.collect(), current)
}

fn ids(visits: &Visits, chats: &[Chat]) -> Vec<String> {
    order(visits, chats, &Saved::default()).0
}

#[test]
fn without_notes_the_word_of_the_app_counts_and_never_seen_ones_are_left_out() {
    let chats = [seen("a", 30), chat("never", None, 1), seen("b", 5)];
    let (all, current) = order(&Visits::default(), &chats, &Saved::default());
    assert_eq!(all, ["b", "a"]);
    assert_eq!(current, None);
    let (all, _) = Visits::default().now(&chats, &Saved::default(), NOW);
    assert_eq!(all[0].at, NOW - 5 * MIN);
}

#[test]
fn hidden_gone_and_server_chats_are_left_out() {
    let mut gone = seen("gone", 1);
    gone.away = Some(Away::Archived);
    let mut far = seen("far", 1);
    far.server = Some("home9".into());
    let under = Chat {
        parent: Some("hidden".into()),
        ..seen("under", 1)
    };
    let sub = Chat {
        parent: Some("a".into()),
        ..seen("sub", 2)
    };
    let marked = Chat {
        parent: Some("a".into()),
        ..seen("marked", 1)
    };
    let chats = [
        gone,
        far,
        seen("hidden", 1),
        under,
        marked,
        sub,
        seen("a", 9),
    ];
    let saved = Saved {
        hidden: ["hidden".to_string()].into(),
        not_needed: ["marked".to_string()].into(),
        ..Saved::default()
    };
    let (all, _) = order(&Visits::default(), &chats, &saved);
    assert_eq!(
        all,
        ["marked", "sub", "a"],
        "a sub-session the user was in is there, also one hidden from the list"
    );
}

#[test]
fn a_window_of_its_own_counts_until_the_next_one_came() {
    let chats = [
        own_window(5, seen("a", 60)),
        own_window(6, chat("terminal", None, 1)),
        seen("b", 10),
    ];
    let visits = with([
        turn(5, NOW - 9 * MIN),
        turn(6, NOW - 4 * MIN),
        turn(OTHER, NOW - 3 * MIN),
    ]);
    let (all, current) = visits.now(&chats, &Saved::default(), NOW);
    let times: Vec<(usize, u64)> = all.iter().map(|one| (one.chat, one.at)).collect();
    let before = |minutes: u64| NOW - minutes * MIN - 1;
    assert_eq!(times, [(1, before(3)), (0, before(4)), (2, NOW - 10 * MIN)]);
    assert_eq!(current, None, "another program is in front");
}

#[test]
fn the_chat_in_front_is_first_and_named() {
    let chats = [own_window(5, seen("a", 60)), seen("b", 0)];
    let visits = with([turn(5, NOW - 9 * MIN)]);
    let (all, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(all, ["a", "b"]);
    assert_eq!(current.as_deref(), Some("a"));
}

/// The app's main window does not say what it shows.
#[test]
fn the_main_window_shows_the_last_one_without_a_window() {
    let chats = [seen("a", 60), seen("b", 50), own_window(5, seen("c", 1))];
    let visits = with([turn(5, NOW - 9 * MIN), turn(HOME, NOW - 2 * MIN)]);
    let (all, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(current.as_deref(), Some("b"));
    assert_eq!(all, ["b", "c", "a"]);
}

/// From chat b in the main window to a chat the deck had it show there. No
/// other window came to the front in between.
#[test]
fn a_chat_the_deck_had_it_show_is_the_one_there_and_the_one_before_is_second() {
    let chats = [seen("x", 500), seen("b", 50), own_window(5, seen("c", 90))];
    let mut visits = with([turn(5, NOW - 9 * MIN), turn(HOME, NOW - 4 * MIN)]);
    visits.turn(shows("x", NOW - MIN));
    let (all, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(current.as_deref(), Some("x"));
    assert_eq!(all, ["x", "b", "c"]);
}

#[test]
fn the_deck_can_have_it_show_a_chat_with_a_window_of_its_own() {
    let chats = [seen("b", 50), own_window(5, seen("c", 90))];
    let visits = with([shows("c", NOW - MIN), turn(HOME, NOW - MIN + 300)]);
    let (_, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(current.as_deref(), Some("c"));
}

/// The app says a minute late which chat was picked in its main window.
#[test]
fn a_late_word_of_the_app_puts_a_turn_right() {
    let early = [seen("a", 60), seen("b", 50)];
    let mut visits = with([turn(HOME, NOW - 3 * MIN), turn(OTHER, NOW - 30_000)]);
    assert_eq!(ids(&visits, &early), ["b", "a"]);
    assert!(!visits.keep(&early, NOW, false), "too early to keep it");
    let late = [seen("a", 1), seen("b", 50)];
    assert_eq!(ids(&visits, &late), ["a", "b"]);
    assert!(visits.keep(&late, NOW + LATE_MS, false));
    let (all, _) = visits.now(&late, &Saved::default(), NOW + LATE_MS);
    assert_eq!(all[0].at, NOW - 30_001, "until the other program came");
}

#[test]
fn chats_in_one_terminal_window_are_told_apart_by_the_last_visit() {
    let tab = |id: &str, since: u64| Chat {
        since: Some(since),
        ..own_window(5, chat(id, None, 1))
    };
    let chats = [tab("one", 10), tab("two", 20)];
    let visits = with([turn(5, NOW - MIN)]);
    let (all, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(current.as_deref(), Some("two"), "the last active");
    assert_eq!(all, ["two"], "the other one was not looked at");
}

#[test]
fn chats_an_app_opened_at_one_moment_stand_by_their_last_activity() {
    let at = |id: &str, since: u64| Chat {
        since: Some(since),
        ..seen(id, 5)
    };
    let chats = [at("old", 10), at("new", 30), at("mid", 20)];
    assert_eq!(ids(&Visits::default(), &chats), ["new", "mid", "old"]);
}

#[test]
fn what_is_kept_comes_back_from_the_file_and_the_open_turn_goes_on() {
    let chats = [
        own_window(5, chat("a", None, 1)),
        own_window(6, seen("b", 60)),
    ];
    let mut visits = with([turn(5, NOW - 9 * MIN), turn(6, NOW - 5 * MIN)]);
    assert!(visits.keep(&chats, NOW, false));
    let text = serde_json::to_string(&visits).expect("text");
    assert!(!text.contains("\"b\""), "it is still in front: {text}");
    let (all, current) = order(&visits, &chats, &Saved::default());
    assert_eq!(
        (all, current.as_deref()),
        (vec!["b".into(), "a".into()], Some("b"))
    );
    assert!(visits.keep(&chats, NOW, true), "the end of the app");
    let text = serde_json::to_string(&visits).expect("text");
    let back: Visits = serde_json::from_str(&text).expect("the same");
    assert_eq!(ids(&back, &chats), ["b", "a"]);
    assert!(!visits.keep(&chats, NOW, true), "nothing new");
}

#[test]
fn only_so_many_are_kept() {
    let chats: Vec<Chat> = (0..400)
        .map(|at| own_window(at + 100, chat(&format!("c{at}"), None, 1)))
        .collect();
    let mut visits = with((0..400).map(|at| turn(at + 100, NOW - 1000 + at as u64)));
    assert!(visits.keep(&chats, NOW, true));
    let kept = ids(&visits, &chats);
    assert_eq!(kept.len(), 300);
    assert_eq!(kept[0], "c399");
}
