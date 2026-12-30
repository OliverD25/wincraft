//! Which part of the Inbox a chat stands in, the order there, and the one
//! count.

use std::collections::BTreeSet;

use super::super::news::lines;
use super::*;
use crate::age::Age;
use crate::list::model::Mark;

const MIN: u64 = 60_000;
const NOW: u64 = 100 * 24 * 60 * MIN;

/// A reply of `chat`, `ago` minutes ago.
fn said(chat: &str, key: &str, ago: u64, unseen: bool) -> Item {
    Item {
        key: key.to_string(),
        chat: chat.to_string(),
        title: chat.to_string(),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - ago * MIN,
        text: format!("{key} said"),
        unseen,
        mark: None,
        status: Mark::Idle(Age::Fresh),
    }
}

fn asked(chat: &str, ago: u64) -> Item {
    Item {
        mark: Some(Mark::AsksYou),
        ..said(chat, &format!("wait:{chat}"), ago, true)
    }
}

fn replies(pinned: Vec<Item>, recent: Vec<Item>, older: Vec<Item>) -> Replies {
    Replies::new(&Arc::new(News {
        pinned,
        recent,
        older,
    }))
}

#[derive(Default)]
struct Case {
    asks: Vec<String>,
    done: Vec<(String, u64)>,
    handled: Vec<String>,
    gone: HashMap<String, u64>,
    marks: Marks,
    stays: Option<&'static str>,
}

impl Case {
    fn parts(&self, replies: &Replies) -> Parts {
        let given = Given {
            asks: &self.asks,
            done: &self.done,
            handled: &self.handled,
            gone: &self.gone,
            marks: &self.marks,
            stays: self.stays,
        };
        arrange(replies, &given, |id| id != "not listed")
    }
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn shape(parts: &Parts) -> [String; 3] {
    Part::ALL.map(|part| parts.of(part).join(" "))
}

#[test]
fn each_chat_stands_once_and_the_count_is_the_first_two_parts() {
    let replies = replies(
        vec![asked("w", 1)],
        vec![
            said("w", "w1", 2, true),
            said("a", "a1", 3, true),
            said("b", "b1", 4, false),
            said("a", "a2", 5, true),
            said("not listed", "n1", 6, true),
        ],
        vec![said("c", "c1", 3000, true), said("d", "d1", 3001, false)],
    );
    let case = Case {
        asks: ids(&["w", "server", "w", "not listed"]),
        ..Case::default()
    };
    let parts = case.parts(&replies);
    assert_eq!(shape(&parts), ["w server", "a c", "b d"]);
    assert_eq!(parts.count, 4, "a chat with two new replies counts once");
    assert_eq!((replies.unseen("a"), replies.unseen("w")), (2, 1));
    assert_eq!(
        replies.newest("w").map(|item| item.key.as_str()),
        Some("w1")
    );
    let of_w: Vec<&str> = replies.of("w").iter().map(|i| i.key.as_str()).collect();
    assert_eq!(of_w, ["wait:w", "w1"], "the question first");
}

#[test]
fn the_newest_reply_is_on_top_and_the_asking_ones_keep_their_order() {
    let replies = replies(
        Vec::new(),
        vec![
            said("b", "b1", 2, true),
            said("a", "a1", 3, false),
            said("a", "a2", 9, true),
        ],
        Vec::new(),
    );
    let case = Case {
        asks: ids(&["waits longest", "waits less"]),
        done: vec![("c".into(), NOW - MIN), ("b".into(), NOW)],
        ..Case::default()
    };
    let parts = case.parts(&replies);
    assert_eq!(shape(&parts), ["waits longest waits less", "c b a", ""]);
    assert_eq!(parts.count, 5);
}

#[test]
fn a_done_chat_counts_by_its_replies_or_else_by_its_own_mark() {
    let replies = replies(Vec::new(), vec![said("a", "a1", 3, false)], Vec::new());
    let mut case = Case {
        done: vec![("a".into(), NOW), ("d".into(), NOW - 7 * MIN)],
        ..Case::default()
    };
    let parts = case.parts(&replies);
    assert_eq!(shape(&parts), ["", "d", "a"], "the reply of a was read");
    case.marks.mark(&key_of("d", NOW - 7 * MIN), NOW);
    let parts = case.parts(&replies);
    assert_eq!(shape(&parts), ["", "", "a d"], "seen, and still there");
    assert_eq!(parts.count, 0);
}

#[test]
fn the_chat_being_read_keeps_its_place_but_is_not_counted() {
    let read = |stays| {
        let replies = replies(
            Vec::new(),
            vec![
                said("a", "a1", 1, true),
                said("b", "b1", 2, false),
                said("c", "c1", 3, true),
            ],
            Vec::new(),
        );
        Case {
            stays,
            ..Case::default()
        }
        .parts(&replies)
    };
    assert_eq!(shape(&read(Some("b"))), ["", "a b c", ""]);
    assert_eq!(read(Some("b")).count, 2);
    assert_eq!(shape(&read(None)), ["", "a c", "b"]);
}

#[test]
fn handled_chats_come_before_the_older_replies_and_one_taken_out_stays_out() {
    let mut case = Case {
        handled: ids(&["h2", "a", "h1", "w"]),
        asks: ids(&["w"]),
        ..Case::default()
    };
    let old = |ago| {
        replies(
            Vec::new(),
            vec![said("b", "b1", ago, false), said("a", "a1", 9, false)],
            Vec::new(),
        )
    };
    assert_eq!(shape(&case.parts(&old(5))), ["w", "", "h2 a h1 b"]);
    case.gone.insert("b".into(), NOW - 5 * MIN);
    assert_eq!(shape(&case.parts(&old(5))), ["w", "", "h2 a h1"]);
    assert_eq!(
        shape(&case.parts(&old(4))),
        ["w", "", "h2 a h1 b"],
        "a newer reply brings it back"
    );
}

#[test]
fn an_unfolded_chat_lists_its_new_replies_first_and_all_on_request() {
    let replies = replies(
        vec![asked("a", 1)],
        vec![
            said("a", "a1", 2, true),
            said("a", "a2", 3, false),
            said("a", "a3", 4, true),
        ],
        Vec::new(),
    );
    let keys = |all| {
        let of = replies.of("a");
        let (shown, rest) = lines::fold(&of, all, |_| false);
        let keys: Vec<String> = shown.iter().map(|item| item.key.clone()).collect();
        (keys.join(" "), rest)
    };
    assert_eq!(keys(false), ("wait:a a1 a3".to_string(), 1));
    assert_eq!(keys(true), ("wait:a a1 a2 a3".to_string(), 0));
}

#[test]
fn only_the_last_part_is_folded_at_first_and_each_turns() {
    let mut turned = BTreeSet::new();
    let folded = |turned: &BTreeSet<String>| Part::ALL.map(|part| part.is_folded(turned));
    assert_eq!(folded(&turned), [false, false, true]);
    turned.extend([Part::Asks, Part::Older].map(|part| part.key().to_string()));
    assert_eq!(folded(&turned), [true, false, false]);
}

#[test]
fn a_sub_session_is_named_after_its_main_chat() {
    assert_eq!(
        full_name(Some("Garden shop"), "Cart page"),
        "Garden shop \u{203a} Cart page"
    );
    assert_eq!(full_name(None, "Travel diary"), "Travel diary");
}
