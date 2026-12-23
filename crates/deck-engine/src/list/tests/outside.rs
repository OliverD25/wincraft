//! The sub-sessions that are not in the list: under which chat they stand,
//! the line of the forgotten ones, and that nothing gets lost.

use std::sync::Arc;

use super::*;
use crate::chats::ChatRecord;
use crate::list::keep;
use crate::list::listed::{counts, in_list};
use crate::list::outside::{quiet_days, Attic};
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

/// The shop with three sub-sessions that are not in the list and one that
/// is, and a chat of another project.
fn shop() -> Vec<Chat> {
    let mut design = sub("design", "shop", HOUR);
    design.window = Some(8.into());
    vec![
        open("shop"),
        design,
        sub("search", "shop", 26 * HOUR),
        sub("feed", "shop", 2 * HOUR),
        sub("price", "shop", 6 * DAY_MS),
        Chat {
            folder: Some(r"E:\code\law".into()),
            ..open("law")
        },
    ]
}

fn view(saved: Saved) -> View {
    View {
        only_open: true,
        saved,
        ..View::default()
    }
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
fn a_line_under_the_main_chat_counts_those_not_in_the_list() {
    let folded = shown(&shop(), &view(Saved::default()));
    assert_eq!(
        folded,
        [
            "G garden 2",
            "C shop 0",
            "C design 1",
            "> shop 3 1",
            "G law 1",
            "C law 0",
            "? 1",
            "+ 3"
        ]
    );
    let saved = Saved {
        outside_open: ids(&["shop"]),
        ..Saved::default()
    };
    let open = shown(&shop(), &view(saved.clone()));
    assert_eq!(
        open[3..7],
        ["> shop 3 1", "- feed", "- search", "- price"],
        "newest activity first"
    );
    let all = lines(&shop(), &Archived::new(), &view(saved), NOW);
    let line = all.iter().find_map(|line| match line {
        Line::Outside(line) => Some(line),
        _ => None,
    });
    let line = line.expect("the line");
    assert_eq!((line.quiet, line.days, line.open), (1, 6, true));
    let everything = View {
        only_open: false,
        ..view(Saved::default())
    };
    let everything = shown(&shop(), &everything);
    assert!(
        !everything.iter().any(|line| line.starts_with(['>', '?'])),
        "every chat is in the list: {everything:?}"
    );
}

#[test]
fn folding_the_forks_folds_the_line_too() {
    let folded = shown(&shop(), &view(folded_chat("shop")));
    assert_eq!(folded[..2], ["G garden 2", "C shop 0"]);
    assert_eq!(folded[2], "G law 1");
}

#[test]
fn a_sub_session_stands_under_the_nearest_chat_in_the_list() {
    let mut chats = shop();
    chats.push(sub("deep", "search", HOUR));
    chats.push(sub("tile", "design", HOUR));
    let saved = Saved {
        outside_open: ids(&["shop", "design"]),
        ..Saved::default()
    };
    let got = shown(&chats, &view(saved));
    assert_eq!(
        got[..9],
        [
            "G garden 2",
            "C shop 0",
            "C design 1",
            "> design 1 2",
            "- tile",
            "> shop 4 1",
            "- deep",
            "- feed",
            "- search",
        ]
    );
}

#[test]
fn an_archived_chat_in_between_does_not_break_the_family() {
    let chats = vec![open("shop"), sub("deep", "gone", HOUR)];
    let record = ChatRecord {
        id: "gone".into(),
        parent: Some("shop".into()),
        archived: true,
        ..ChatRecord::default()
    };
    let without = shown(&chats, &view(Saved::default()));
    assert!(!without.iter().any(|line| line.starts_with('>')));
    let with = View {
        attic: Arc::new(Attic::from([("gone".to_string(), record)])),
        ..view(Saved::default())
    };
    assert_eq!(shown(&chats, &with)[2], "> shop 1 1");
}

#[test]
fn a_missing_main_chat_with_a_row_has_the_line_too() {
    let mut listed = sub("one", "gone", HOUR);
    listed.window = Some(3.into());
    let chats = vec![listed, sub("two", "gone", HOUR)];
    let got = shown(&chats, &view(Saved::default()));
    assert_eq!(
        got,
        [
            "G garden 1",
            "S Chat not found",
            "C one 1",
            "> gone 1 1",
            "+ 1"
        ]
    );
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
    assert_eq!(got[..2], ["G garden 1", "C shop 0"]);
    assert_eq!(got.last().map(String::as_str), Some("+ 5"));
    let mut round = chats;
    round[0].parent = Some("a".into());
    round[1].parent = Some("shop".into());
    let got = shown(&round, &view(saved));
    assert!(got.contains(&"C shop 0".to_string()), "{got:?}");
}

#[test]
fn the_forgotten_ones_say_whose_they_are() {
    let mut chats = shop();
    chats.push(sub("lone", "attic", 9 * DAY_MS));
    let archived = Archived::from([("attic".to_string(), "Court codes".to_string())]);
    let saved = Saved {
        forgotten_open: true,
        cold_open: true,
        ..Saved::default()
    };
    let all = lines(&chats, &archived, &view(saved), NOW);
    let texts: Vec<_> = all
        .iter()
        .filter_map(|line| match line {
            Line::Sub(sub) if sub.forgotten => sub.line.chat.text.as_deref(),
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
fn the_forgotten_line_stands_above_the_cold_chats() {
    let mut chats = shop();
    let mut old = cold("old", Some(r"E:\code\law"), 5);
    old.window = Some(9.into());
    chats.push(old);
    let folds = View {
        fold_cold: true,
        ..view(Saved::default())
    };
    let got = shown(&chats, &folds);
    assert_eq!(got[got.len() - 3..], ["? 1", "~ 1", "+ 3"]);
    chats.retain(|chat| chat.id != "price");
    let got = shown(&chats, &folds);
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
fn they_are_in_no_count_until_they_are_added() {
    let mut chats = shop();
    chats[3].mark = Mark::DoneNotSeen;
    let mut saved = Saved::default();
    assert_eq!(counts(&chats, true, &saved.kept), []);
    assert!(!in_list(&chats, &view(saved.clone())).contains("feed"));
    keep::set(&mut saved, "feed", "Chat feed", true);
    assert_eq!(counts(&chats, true, &saved.kept), [(Mark::DoneNotSeen, 1)]);
    let got = shown(&chats, &view(saved));
    assert_eq!(
        got[..5],
        [
            "G garden 3",
            "C shop 0",
            "C design 1",
            "C feed 1",
            "> shop 2 1"
        ]
    );
}

/// A chat with a closed window still waits for the user, but a sub-session
/// that is not in the list does not, until it asks.
#[test]
fn waits_for_you_lists_none_of_them() {
    let mut chats = shop();
    let rows = |chats: &[Chat], only_open| {
        let view = View {
            only_open,
            ..view(Saved::default())
        };
        shape(&waits::build(chats, &Archived::new(), &view, NOW).lines)
    };
    chats[3].mark = Mark::DoneNotSeen;
    chats[5].mark = Mark::DoneNotSeen;
    chats[5].window = None;
    assert_eq!(rows(&chats, true), ["C law 0"]);
    assert_eq!(rows(&chats, false).len(), 2, "all are in the list");
    chats[3].mark = Mark::AsksYou;
    assert_eq!(rows(&chats, true), ["C feed 0", "C law 0"]);
}

/// As before: a question or an approval brings the chat into the list, and
/// the answer takes it out again.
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
            assert_eq!(counts(&chats, true, &saved.kept), [(mark, 1)]);
            let got = shown(&chats, &view(saved));
            assert!(got.contains(&"C feed 1".to_string()), "{got:?}");
            assert!(got.contains(&"> shop 2 1".to_string()), "{got:?}");
        }
    }
}

#[test]
fn not_needed_hides_it_from_both_lines_and_adding_ends_the_mark() {
    let mut saved = Saved {
        not_needed: ids(&["price"]),
        ..Saved::default()
    };
    let got = shown(&shop(), &view(saved.clone()));
    assert!(got.contains(&"> shop 2 1".to_string()), "{got:?}");
    assert!(!got.iter().any(|line| line.starts_with('?')), "{got:?}");
    assert!(got.contains(&"+ 3".to_string()), "it can still be added");
    keep::set(&mut saved, "price", "Chat price", true);
    assert!(saved.not_needed.is_empty());
}

#[test]
fn a_hidden_chat_is_under_neither_line() {
    let saved = Saved {
        hidden: ids(&["price", "search"]),
        ..Saved::default()
    };
    let got = shown(&shop(), &view(saved));
    assert!(got.contains(&"> shop 1 1".to_string()), "{got:?}");
    assert!(!got.iter().any(|line| line.starts_with('?')), "{got:?}");
}

#[test]
fn the_marks_are_dropped_with_a_chat_that_is_gone() {
    let saved = Saved {
        not_needed: ids(&["price", "gone"]),
        outside_open: ids(&["shop", "gone"]),
        ..Saved::default()
    };
    let first = arrange(&saved, &shop(), NOW, DAY_MS);
    assert_eq!(first.not_needed, ids(&["price", "gone"]), "for 30 days");
    let later = arrange(&first, &shop(), NOW + 31 * DAY_MS, DAY_MS);
    assert_eq!(later.not_needed, ids(&["price"]));
    assert_eq!(later.outside_open, ids(&["shop"]));
}

#[test]
fn a_search_finds_a_main_chat_by_a_sub_session() {
    let search = |needle: &str, saved: &Saved| {
        let all = lines(
            &shop(),
            &Archived::new(),
            &View {
                subs_open: true,
                ..view(unfolded(saved))
            },
            NOW,
        );
        let found = filter(&all, needle, saved, NOW);
        (shape(&found.lines), found.matched, found.total)
    };
    let none = Saved::default();
    assert_eq!(
        search("chat price", &none),
        (
            ["G garden 1", "C shop 0", "> shop 1 1", "- price"]
                .map(String::from)
                .to_vec(),
            1,
            3
        ),
        "the found one is open"
    );
    let (whole, ..) = search("garden", &none);
    assert_eq!(
        whole,
        ["G garden 2", "C shop 0", "C design 1", "> shop 3 1"],
        "the line keeps its fold"
    );
    let opened = Saved {
        outside_open: ids(&["shop"]),
        ..Saved::default()
    };
    assert_eq!(sub_rows(&search("garden", &opened).0).len(), 3);
}
