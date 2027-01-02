//! The sub-sessions whose main chat is not in the list: the line of the
//! forgotten ones, the counts, and that nothing gets lost.

use super::*;
use crate::list::keep;
use crate::list::listed::{counts, in_list};
use crate::list::outside::quiet_days;
use crate::view::find::{filter, unfolded};
use crate::view::waits;

const HOUR: u64 = 60 * MIN;

/// A chat with a window, so it is in the list.
fn open(id: &str) -> Chat {
    Chat {
        window: Some(7.into()),
        ..chat(id, Some(r"E:\code\garden"), 1)
    }
}

/// A sub-session with no window, quiet for this long.
fn sub(id: &str, parent: &str, quiet: u64) -> Chat {
    Chat {
        since: Some(NOW - quiet),
        folder: Some(r"E:\code\garden".into()),
        text: Some(format!("Last: Text of {id}.")),
        ..fork(id, parent, 2)
    }
}

/// The shop, which has no window, with four quiet sub-sessions, and a chat of
/// another project that is in the list.
fn shop() -> Vec<Chat> {
    vec![
        Chat {
            window: None,
            ..open("shop")
        },
        sub("design", "shop", HOUR),
        sub("search", "shop", 26 * HOUR),
        sub("feed", "shop", 2 * HOUR),
        sub("price", "shop", 6 * DAY_MS),
        Chat {
            folder: Some(r"E:\code\law".into()),
            since: Some(NOW - HOUR),
            ..open("law")
        },
    ]
}

fn view(saved: Saved) -> View {
    view_of(true, saved)
}

fn ids(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

fn shown(chats: &[Chat], view: &View) -> Vec<String> {
    shape(&lines(chats, &Archived::new(), view, NOW))
}

fn sub_rows(shape: &[String]) -> Vec<&str> {
    shape
        .iter()
        .filter_map(|line| line.strip_prefix("- "))
        .collect()
}

#[test]
fn loops_and_missing_parents_lose_nothing_and_end() {
    let old = 4 * DAY_MS;
    let chats = vec![
        open("shop"),
        sub("a", "b", old),
        sub("b", "a", old),
        sub("self", "self", old),
        sub("lost", "nobody", old),
        sub("empty", "", old),
    ];
    let saved = Saved {
        forgotten_open: true,
        ..Saved::default()
    };
    let got = shown(&chats, &view(saved.clone()));
    assert_eq!(sub_rows(&got), ["a", "b", "lost"]);
    assert_eq!(got[..2], ["G All chats 1", "C shop 0"]);
    assert_eq!(got.last().map(String::as_str), Some("+ 5"));
    let mut round = chats;
    round[0].parent = Some("a".into());
    round[1].parent = Some("shop".into());
    let got = shown(&round, &view(saved));
    for line in ["C shop 0", "C a 1", "C b 1"] {
        assert!(got.contains(&line.to_string()), "{line}: {got:?}");
    }
}

#[test]
fn the_forgotten_ones_say_whose_they_are() {
    let mut chats = shop();
    chats.push(sub("lone", "attic", 9 * DAY_MS));
    let archived = Archived::from([("attic".to_string(), "Court codes".to_string())]);
    let saved = Saved {
        forgotten_open: true,
        ..Saved::default()
    };
    let all = lines(&chats, &archived, &view(saved), NOW);
    let texts: Vec<_> = all
        .iter()
        .filter_map(|line| match line {
            Line::Sub(sub) => sub.line.chat.text.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        [
            "From Chat shop \u{b7} Text of price.",
            "From Court codes \u{b7} Text of lone."
        ]
    );
}

#[test]
fn the_forgotten_line_stands_above_add_a_chat() {
    let mut chats = shop();
    let got = shown(&chats, &view(Saved::default()));
    assert_eq!(got[got.len() - 2..], ["? 1", "+ 5"]);
    chats.retain(|chat| chat.id != "price");
    let got = shown(&chats, &view(Saved::default()));
    assert!(
        !got.iter().any(|line| line.starts_with('?')),
        "none, no line"
    );
}

#[test]
fn only_a_chat_that_rests_is_quiet() {
    let at = |mark, ago: u64| Chat {
        mark,
        since: Some(NOW - ago),
        ..sub("x", "shop", 0)
    };
    let three = 3 * DAY_MS;
    assert_eq!(quiet_days(&at(Mark::Idle(Age::Cold), three), NOW), Some(3));
    assert_eq!(quiet_days(&at(Mark::Idle(Age::Cold), three - 1), NOW), None);
    assert_eq!(quiet_days(&at(Mark::DoneNotSeen, 5 * DAY_MS), NOW), Some(5));
    for mark in [
        Mark::Working,
        Mark::Background,
        Mark::AsksYou,
        Mark::Unknown,
    ] {
        assert_eq!(quiet_days(&at(mark, 9 * DAY_MS), NOW), None, "{mark:?}");
    }
}

#[test]
fn one_that_is_added_brings_its_main_chat_and_all_its_sisters() {
    let chats = shop();
    let mut saved = Saved::default();
    assert_eq!(counts(&chats, &in_list(&chats, &view(saved.clone()))), []);
    assert!(!in_list(&chats, &view(saved.clone())).contains("feed"));
    keep::set(&mut saved, "feed", "Chat feed", true);
    let got = shown(&chats, &view(saved));
    assert_eq!(
        got,
        [
            "G All chats 2",
            "C shop 0",
            "C design 1",
            "C feed 1",
            "C search 1",
            "C price 1",
            "C law 0"
        ]
    );
}

/// A sub-session with no window comes in by itself with a reply nobody saw
/// or a question, also one the user hid from the list.
#[test]
fn waits_for_you_lists_one_that_asks_or_is_done() {
    let mut chats = shop();
    let rows = |chats: &[Chat], only_open| {
        let view = View {
            only_open,
            ..view(Saved {
                not_needed: ids(&["feed"]),
                ..Saved::default()
            })
        };
        shape(&waits::build(chats, &Archived::new(), &view, NOW).lines)
    };
    chats[5].mark = Mark::DoneNotSeen;
    chats[5].window = None;
    chats[5].since = Some(NOW - 9 * HOUR);
    assert_eq!(rows(&chats, true), ["C law 0"]);
    chats[3].mark = Mark::DoneNotSeen;
    assert_eq!(rows(&chats, true).len(), 2);
    chats[3].mark = Mark::AsksYou;
    for only_open in [true, false] {
        assert_eq!(rows(&chats, only_open), ["C feed 0", "C law 0"]);
    }
}

/// A question or an approval brings it in with its main chat. One the user hid
/// gets no line for it, but it is counted, and the line under its chat says it
/// is there.
#[test]
fn one_that_asks_comes_into_the_list_by_itself() {
    for mark in [Mark::AsksYou, Mark::NeedsApproval] {
        for marked in [&[][..], &["feed"]] {
            let mut chats = shop();
            chats[3].mark = mark;
            let saved = Saved {
                not_needed: ids(marked),
                ..Saved::default()
            };
            assert_eq!(
                counts(&chats, &in_list(&chats, &view(saved.clone()))),
                [(mark, 1)]
            );
            let got = shown(&chats, &view(saved));
            let has = |line: &str| got.contains(&line.to_string());
            assert!(has("C shop 0") && has("C search 1"), "{got:?}");
            assert_eq!(has("C feed 1"), marked.is_empty(), "{got:?}");
            assert_eq!(has("> shop 1"), !marked.is_empty(), "{got:?}");
        }
    }
}

#[test]
fn one_hidden_from_the_list_is_not_forgotten_and_adding_shows_it() {
    let mut saved = Saved {
        not_needed: ids(&["price"]),
        ..Saved::default()
    };
    let got = shown(&shop(), &view(saved.clone()));
    assert!(!got.iter().any(|line| line.starts_with('?')), "{got:?}");
    assert!(got.contains(&"+ 5".to_string()), "it can still be added");
    keep::set(&mut saved, "price", "Chat price", true);
    assert!(saved.not_needed.is_empty());
}

#[test]
fn a_hidden_main_chat_takes_its_forgotten_ones_along() {
    let saved = Saved {
        hidden: ids(&["shop"]),
        ..Saved::default()
    };
    let got = shown(&shop(), &view(saved));
    assert!(!got.iter().any(|line| line.starts_with('?')), "{got:?}");
}

#[test]
fn the_marks_are_dropped_with_a_chat_that_is_gone() {
    let saved = Saved {
        not_needed: ids(&["price", "gone"]),
        shown_subs: ids(&["feed", "gone"]),
        ..Saved::default()
    };
    let first = arrange(&saved, &shop(), NOW);
    assert_eq!(first.not_needed, ids(&["price", "gone"]), "for 30 days");
    let later = arrange(&first, &shop(), NOW + 31 * DAY_MS);
    assert_eq!(later.not_needed, ids(&["price"]));
    assert_eq!(later.shown_subs, ids(&["feed"]));
}

#[test]
fn a_search_finds_every_sub_session_of_a_listed_chat_hidden_or_not() {
    let mut chats = shop();
    chats[0].window = Some(7.into());
    let search = |needle: &str| {
        let saved = Saved {
            not_needed: ids(&["design"]),
            ..Saved::default()
        };
        let all = lines(
            &chats,
            &Archived::new(),
            &View {
                subs_open: true,
                ..view(unfolded(&saved))
            },
            NOW,
        );
        let found = filter(&all, needle, &saved);
        (shape(&found.lines), found.matched, found.total)
    };
    assert_eq!(
        search("chat price"),
        (vec!["G All chats 1".into(), "C price 0".into()], 1, 6),
        "alone it is a row like any other"
    );
    assert_eq!(
        search("garden").0,
        [
            "G All chats 1",
            "C shop 0",
            "C design 1",
            "C feed 1",
            "C search 1",
            "C price 1"
        ]
    );
}
