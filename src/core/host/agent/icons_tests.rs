//! The door's `chats icon` and `groups icon`, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

const CRAB: &str = "\u{1f980}";

#[test]
fn a_dry_run_shows_the_new_emoji_and_changes_nothing() {
    let mut target = fake();
    let outcome = ask(
        &mut target,
        "chats.icon",
        "local_a",
        Some(json!(CRAB)),
        true,
    );
    assert!(outcome.done.is_none());
    assert_eq!(exit_of(&outcome.reply), Exit::Done);
    assert_eq!(outcome.reply["dry_run"], true);
    assert_eq!(
        outcome.reply["changes"],
        json!([{"entity": "chat", "id": "local_a", "field": "icon", "from": null, "to": CRAB}])
    );
    assert!(target.icons.is_empty());
}

#[test]
fn an_icon_is_set_read_back_and_undone_and_an_empty_value_removes_it() {
    let mut target = fake();
    let outcome = ask(&mut target, "groups.icon", "g1", Some(json!(CRAB)), false);
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 1})
    );
    assert_eq!(target.icons["group:g1"], CRAB);
    let done = outcome.done.unwrap();
    assert_eq!(done.what, format!("gave Chat g1 the icon {CRAB}"));
    undo(&mut target, done.undo.as_ref().unwrap());
    assert!(target.icons.is_empty(), "Undo took it away again");

    target.icons.insert("chat:local_a".into(), CRAB.into());
    let removed = ask(&mut target, "chats.icon", "local_a", Some(json!("")), false);
    assert_eq!(exit_of(&removed.reply), Exit::Done);
    assert!(target.icons.is_empty());
    let done = removed.done.unwrap();
    assert_eq!(done.what, "removed the icon of Chat local_a");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert_eq!(target.icons["chat:local_a"], CRAB, "Undo put it back");
}

#[test]
fn the_same_emoji_changes_nothing_and_a_set_that_does_not_stick_fails() {
    let mut target = fake();
    target.icons.insert("chat:local_a".into(), CRAB.into());
    let same = ask(
        &mut target,
        "chats.icon",
        "local_a",
        Some(json!(CRAB)),
        false,
    );
    assert!(same.done.is_none());
    assert_eq!(same.reply["changes"], json!([]));

    target.deaf = true;
    let deaf = ask(
        &mut target,
        "chats.icon",
        "local_b",
        Some(json!(CRAB)),
        false,
    );
    assert_eq!(exit_of(&deaf.reply), Exit::Failed);
    assert_eq!(deaf.reply["verify"]["passed"], false);

    let nobody = ask(
        &mut target,
        "chats.icon",
        "nobody",
        Some(json!(CRAB)),
        false,
    );
    assert_ne!(exit_of(&nobody.reply), Exit::Done);
}
