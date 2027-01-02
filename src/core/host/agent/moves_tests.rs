//! The door's `chats move`, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake, Fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

fn chats(target: &Fake, group: usize) -> String {
    target.list.groups[group].chats.join(" ")
}

fn to(group: &str, place: &str, beside: &str) -> Option<Value> {
    Some(json!({"group": group, "place": place, "beside": beside}))
}

#[test]
fn a_dry_run_says_what_would_change_and_changes_nothing() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.move", "a", to("Work", "last", ""), true);
    assert!(outcome.done.is_none());
    assert_eq!(
        outcome.reply["changes"],
        json!([{"entity": "chat", "id": "a", "field": "place", "from": 1, "to": 3}])
    );
    assert_eq!(chats(&target, 0), "a b c");
}

#[test]
fn a_chat_goes_to_its_place_and_undo_puts_it_back_exactly() {
    let moves = [
        (
            "b",
            to("work", "first", ""),
            "b a c",
            "",
            "moved Chat b in the group Work",
        ),
        (
            "a",
            to("g1", "after", "b"),
            "b a c",
            "",
            "moved Chat a in the group Work",
        ),
        (
            "b",
            to("Home", "", ""),
            "a c",
            "b",
            "put Chat b into the group Home",
        ),
        (
            "b",
            to("all", "", ""),
            "a c",
            "",
            "took Chat b out of the group Work",
        ),
        (
            "d",
            to("Work", "before", "Chat c"),
            "a b d c",
            "",
            "put Chat d into the group Work",
        ),
    ];
    for (id, value, work, home, what) in moves {
        let mut target = fake();
        let outcome = ask(&mut target, "chats.move", id, value, false);
        assert_eq!(
            outcome.reply["verify"],
            json!({"passed": true, "checks": 1})
        );
        assert_eq!(chats(&target, 0), work, "{what}");
        assert_eq!(chats(&target, 1), home, "{what}");
        let done = outcome.done.expect("done");
        assert_eq!(done.what, what);
        undo(&mut target, done.undo.as_ref().expect("undo"));
        assert_eq!(chats(&target, 0), "a b c", "{what}");
        assert_eq!(chats(&target, 1), "", "{what}");
    }
}

#[test]
fn what_is_so_already_changes_nothing() {
    let mut target = fake();
    for value in [
        to("Work", "", ""),
        to("Work", "before", "b"),
        to("Work", "first", ""),
    ] {
        let same = ask(&mut target, "chats.move", "a", value, false);
        assert!(same.done.is_none());
        assert_eq!(same.reply["changes"], json!([]));
    }
    assert_eq!(chats(&target, 0), "a b c");
}

#[test]
fn a_wrong_one_is_told_and_one_that_does_not_stick_fails() {
    let wrong = [
        ("nobody", to("Work", "", "")),
        ("a", to("Nowhere", "", "")),
        ("a", to("Work", "before", "d")),
        ("a", to("Work", "up", "")),
        ("a", to("all", "first", "")),
        ("sub", to("Work", "", "")),
        ("a", None),
    ];
    for (id, value) in wrong {
        let mut target = fake();
        let outcome = ask(&mut target, "chats.move", id, value.clone(), false);
        assert_ne!(exit_of(&outcome.reply), Exit::Done, "{id} {value:?}");
        assert!(outcome.done.is_none());
        assert_eq!(chats(&target, 0), "a b c");
    }
    let mut target = fake();
    target.deaf = true;
    let deaf = ask(&mut target, "chats.move", "a", to("Home", "", ""), false);
    assert_eq!(exit_of(&deaf.reply), Exit::Failed);
}
