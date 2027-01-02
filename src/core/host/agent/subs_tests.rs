//! The door's `chats sub`, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

#[test]
fn a_dry_run_says_what_would_change_and_changes_nothing() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.sub", "a", Some(json!("hide")), true);
    assert!(outcome.done.is_none());
    assert_eq!(outcome.reply["dry_run"], true);
    assert_eq!(
        outcome.reply["changes"],
        json!([{"entity": "chat", "id": "a", "field": "in_the_list", "from": "show", "to": "hide"}])
    );
    assert!(target.subs.is_empty());
}

#[test]
fn a_choice_is_set_read_back_and_undone() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.sub", "a", Some(json!("hide")), false);
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 1})
    );
    assert_eq!(target.sub_marks("a").unwrap().choice(), SubChoice::Hide);
    let done = outcome.done.unwrap();
    assert_eq!(done.what, "hid Chat a from the list");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert_eq!(target.sub_marks("a"), Some(SubMarks::default()));
}

/// "auto" is in old scripts. It gives the line back, as "show" does.
#[test]
fn show_and_the_old_auto_take_the_hide_mark_away() {
    for word in ["show", "auto"] {
        let mut target = fake();
        ask(&mut target, "chats.sub", "a", Some(json!("hide")), false);
        let outcome = ask(&mut target, "chats.sub", "a", Some(json!(word)), false);
        assert_eq!(outcome.reply["changes"][0]["from"], "hide", "{word}");
        assert_eq!(outcome.reply["changes"][0]["to"], "show", "{word}");
        assert_eq!(target.sub_marks("a"), Some(SubMarks::default()), "{word}");
        let done = outcome.done.unwrap();
        assert_eq!(done.what, "put Chat a into the list");
        undo(&mut target, done.undo.as_ref().unwrap());
        assert!(target.sub_marks("a").unwrap().hidden, "{word}");
    }
}

#[test]
fn show_brings_in_one_whose_chat_is_not_listed_and_undo_takes_it_out() {
    let mut target = fake();
    target.unlisted = true;
    let outcome = ask(&mut target, "chats.sub", "a", Some(json!("show")), false);
    assert_eq!(outcome.reply["changes"][0]["from"], "not listed");
    assert!(target.sub_marks("a").unwrap().shown);
    undo(&mut target, outcome.done.unwrap().undo.as_ref().unwrap());
    assert_eq!(target.sub_marks("a"), Some(SubMarks::default()));
}

#[test]
fn the_same_choice_changes_nothing_and_one_that_does_not_stick_fails() {
    let mut target = fake();
    let same = ask(&mut target, "chats.sub", "a", Some(json!("auto")), false);
    assert!(same.done.is_none());
    assert_eq!(same.reply["changes"], json!([]));
    target.deaf = true;
    let deaf = ask(&mut target, "chats.sub", "a", Some(json!("hide")), false);
    assert_eq!(exit_of(&deaf.reply), Exit::Failed);
    let nobody = ask(
        &mut target,
        "chats.sub",
        "nobody",
        Some(json!("show")),
        false,
    );
    assert_ne!(exit_of(&nobody.reply), Exit::Done);
}
