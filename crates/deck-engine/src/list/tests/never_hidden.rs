//! Fleet never hides a sub-session by itself: each one stands under its main
//! chat as long as that one has a row, and only the user hides one.

use std::sync::Arc;

use super::*;
use crate::chats::ChatRecord;
use crate::list::listed::{counts, in_list, under_a_row};
use crate::list::outside::{left_out, Attic};
use crate::list::subs::{hide, Choice, Marks};
use crate::view::find::{filter_where, unfolded};
use crate::view::waits;

const HOUR: u64 = 60 * MIN;

/// A main chat with a window and five sub-sessions, all quiet and with no
/// window, one of them for nine days, and one below another.
fn shop() -> Vec<Chat> {
    let quiet = |id: &str, parent: &str, ago: u64| Chat {
        since: Some(NOW - ago),
        ..fork(id, parent, 2)
    };
    vec![
        Chat {
            window: Some(7.into()),
            ..chat("shop", None, 1)
        },
        quiet("design", "shop", HOUR),
        quiet("feed", "shop", 2 * HOUR),
        quiet("search", "shop", 26 * HOUR),
        quiet("price", "shop", 9 * DAY_MS),
        quiet("photos", "design", 3 * HOUR),
    ]
}

const SUBS: [&str; 5] = ["design", "feed", "photos", "search", "price"];

fn shown(chats: &[Chat], view: &View) -> Vec<String> {
    shape(&lines(chats, &Archived::new(), view, NOW))
}

fn hiding(ids: &[&str]) -> Saved {
    let mut saved = Saved::default();
    ids.iter().for_each(|id| hide(&mut saved, id));
    saved
}

/// This is the test that was missing while sub-sessions got lost.
#[test]
fn every_quiet_sub_session_of_a_listed_chat_has_its_line() {
    let mut wanted = vec!["G All chats 1".to_string(), "C shop 0".to_string()];
    wanted.extend(SUBS.map(|id| format!("C {id} 1")));
    for only_open in [true, false] {
        let view = view_of(only_open, Saved::default());
        let got = lines(&shop(), &Archived::new(), &view, NOW);
        assert_eq!(shape(&got), wanted, "only open: {only_open}");
        assert_eq!(chat_line(&got, "shop").subs.count, 5);
        assert_eq!(in_list(&shop(), &view).len(), 6);
        assert!(left_out(&shop(), &view).is_empty());
    }
}

#[test]
fn a_line_never_goes_by_itself_whatever_the_mark() {
    for only_open in [true, false] {
        for mark in [
            Mark::Working,
            Mark::DoneNotSeen,
            Mark::Idle(Age::Fresh),
            Mark::Idle(Age::Cold),
            Mark::Stopped,
            Mark::Failed,
            Mark::Unknown,
        ] {
            let mut chats = shop();
            chats.iter_mut().for_each(|chat| chat.mark = mark);
            let got = shown(&chats, &view_of(only_open, Saved::default()));
            assert_eq!(got.len(), 7, "{mark:?}: {got:?}");
        }
    }
}

#[test]
fn the_line_of_the_hidden_ones_is_the_last_one_and_stays() {
    for only_open in [true, false] {
        let of = |ids: &[&str]| shown(&shop(), &view_of(only_open, hiding(ids)))[2..].to_vec();
        assert_eq!(
            of(&["feed"]),
            [
                "C design 1",
                "C photos 1",
                "C search 1",
                "C price 1",
                "> shop 1"
            ]
        );
        // One below a hidden one keeps its line.
        assert_eq!(of(&["design", "feed", "search"]).len(), 3);
        assert_eq!(of(&SUBS), ["> shop 5"], "the chat's row stays too");
    }
    let view = view_of(true, hiding(&["feed"]));
    let all = lines(&shop(), &Archived::new(), &view, NOW);
    let main = chat_line(&all, "shop");
    assert_eq!((main.subs.count, main.subs.hidden), (5, 1));
    assert!(!all.iter().any(|line| matches!(line, Line::Add(_))));
    assert!(
        left_out(&shop(), &view).contains("feed"),
        "it gives no news"
    );
}

/// A main chat with no row keeps the older rule until one of its
/// sub-sessions has a reason to be there.
#[test]
fn one_with_a_reason_brings_its_main_chat_and_all_the_others() {
    let mut chats = shop();
    chats[0].window = None;
    let view = view_of(true, Saved::default());
    assert_eq!(shown(&chats, &view), ["? 1", "+ 6"]);
    assert!(in_list(&chats, &view).is_empty() && under_a_row(&chats, &view).is_empty());
    let reasons: [fn(&mut Chat); 5] = [
        |chat| chat.window = Some(9.into()),
        |chat| chat.mark = Mark::Working,
        |chat| chat.mark = Mark::AsksYou,
        |chat| chat.mark = Mark::NeedsApproval,
        |chat| chat.news = true,
    ];
    for (at, reason) in reasons.iter().enumerate() {
        // That of another sub-session too.
        for one in [2, 5] {
            let mut chats = chats.clone();
            reason(&mut chats[one]);
            let got = shown(&chats, &view);
            assert_eq!(got.len(), 7, "{at}: {got:?}");
            assert_eq!(got[..2], ["G All chats 1", "C shop 0"]);
        }
    }
}

#[test]
fn the_sisters_under_a_missing_chat_come_with_its_row() {
    let mut chats = shop();
    chats.remove(0);
    let view = view_of(true, hiding(&["price"]));
    assert!(!shown(&chats, &view)
        .iter()
        .any(|line| line.starts_with('S')));
    chats[1].window = Some(9.into());
    let got = shown(&chats, &view);
    assert!(got[1].starts_with("S "), "{got:?}");
    assert_eq!(
        got[2..],
        [
            "C design 1",
            "C feed 1",
            "C photos 1",
            "C search 1",
            "> shop 1"
        ]
    );
}

/// One that came from an archived sub-session: that one leaves the list as
/// before, and the one below it has a row all the same.
#[test]
fn one_below_an_archived_sub_session_has_its_line() {
    let record = ChatRecord {
        id: "old".into(),
        parent: Some("shop".into()),
        archived: true,
        ..ChatRecord::default()
    };
    let mut chats = shop();
    chats[2].parent = Some("old".into());
    for only_open in [true, false] {
        let view = View {
            attic: Arc::new(Attic::from([("old".to_string(), record.clone())])),
            ..view_of(only_open, Saved::default())
        };
        let got = shown(&chats, &view);
        assert!(got.contains(&"C feed 1".to_string()), "{got:?}");
        assert!(!got.contains(&"C old 1".to_string()), "{got:?}");
    }
}

#[test]
fn a_fork_in_a_terminal_has_its_line_too() {
    let mut chats = shop();
    chats[0].window = None;
    chats[2].id = "fork/1".into();
    chats[2].terminal = Some("This PC".into());
    chats[2].window = Some(9.into());
    let got = shown(&chats, &view_of(true, Saved::default()));
    assert!(got.contains(&"C fork/1 1".to_string()), "{got:?}");
    assert_eq!(got.len(), 7);
}

/// Hiding takes a line away and nothing else: the chat and its other
/// sub-sessions stay, also when that one was what brought them in.
#[test]
fn hiding_one_never_takes_the_others_along() {
    let mut chats = shop();
    chats[0].window = None;
    let listed = |saved: &Saved| shown(&chats, &view_of(true, saved.clone()));
    let mut saved = Saved::default();
    Marks::of(&saved, "feed")
        .chosen(Choice::Show, false)
        .save(&mut saved, "feed");
    assert!(saved.shown_subs.contains("feed"));
    assert_eq!(listed(&saved).len(), 7);
    hide(&mut saved, "feed");
    let got = listed(&saved);
    assert_eq!(got.len(), 7, "a line less and the line that says so");
    assert_eq!(got.last().map(String::as_str), Some("> shop 1"));
    saved.shown_subs.clear();
    saved.kept.insert("feed".into(), "Chat feed".into());
    assert_eq!(listed(&saved), got, "the same with Always keep");
}

/// Hiding and showing one of a listed chat leaves no mark behind, or that
/// chat would stay in the list after its window is closed.
#[test]
fn hide_and_show_do_not_keep_a_main_chat_for_ever() {
    let mut chats = shop();
    let view = view_of(true, hiding(&["feed"]));
    let under = under_a_row(&chats, &view);
    assert!(under.contains("feed") && !under.contains("shop"));
    let mut saved = view.saved;
    Marks::of(&saved, "feed")
        .chosen(Choice::Show, under.contains("feed"))
        .save(&mut saved, "feed");
    assert_eq!(saved, Saved::default());
    chats[0].window = None;
    assert!(in_list(&chats, &view_of(true, saved)).is_empty());
}

#[test]
fn old_files_load_and_mean_what_they_meant() {
    let old = r#"{"version":1,"not_needed":["feed"],"shown_subs":["search"],
        "outside_open":["shop"]}"#;
    let saved: Saved = serde_json::from_str(old).expect("a file of 0.30.0");
    let mut chats = shop();
    chats[0].window = None;
    let got = shown(&chats, &view_of(true, saved.clone()));
    assert_eq!(got.len(), 7, "a saved show brings its chat in: {got:?}");
    assert_eq!(got.last().map(String::as_str), Some("> shop 1"));
    let text = text(&saved).expect("written");
    assert!(text.contains("not_needed") && !text.contains("outside_open"));
}

#[test]
fn the_counts_and_the_inbox_have_a_hidden_one_that_asks() {
    let mut chats = shop();
    chats[2].mark = Mark::AsksYou;
    let view = view_of(true, hiding(&["feed"]));
    assert_eq!(
        counts(&chats, &in_list(&chats, &view)),
        [(Mark::AsksYou, 1)]
    );
    let inbox = waits::build(&chats, &Archived::new(), &view, NOW).lines;
    assert_eq!(shape(&inbox), ["C feed 0"]);
}

#[test]
fn a_folded_group_and_the_favorites_count_main_chats_only() {
    let saved = Saved {
        all_folded: true,
        ..hiding(&["feed"])
    };
    assert_eq!(shown(&shop(), &view_of(true, saved)), ["G All chats 1"]);
    let view = View {
        favorites: vec!["shop".into()],
        ..view_of(true, hiding(&["feed"]))
    };
    let all = lines(&shop(), &Archived::new(), &view, NOW);
    assert_eq!(shape(&all)[..2], ["G Favorites 1", "C shop 0"]);
    let Some(Line::HiddenSubs(last)) = all.last() else {
        panic!("{:?}", shape(&all));
    };
    assert!(last.badge.is_some(), "it stands in line with the others");
}

/// The list of one agent is cut like the matches of a search. There the line
/// stays; in a search each hidden one has its own.
#[test]
fn the_line_stays_while_the_list_shows_one_agent() {
    let saved = hiding(&["feed"]);
    let cut = |subs_open| {
        let view = View {
            subs_open,
            ..view_of(true, unfolded(&saved))
        };
        let all = lines(&shop(), &Archived::new(), &view, NOW);
        shape(&filter_where(&all, &|_, _| true, &saved, None).lines)
    };
    assert_eq!(cut(false).last().map(String::as_str), Some("> shop 1"));
    assert!(cut(true).contains(&"C feed 1".to_string()));
    assert_eq!(cut(true).len(), 7);
}
