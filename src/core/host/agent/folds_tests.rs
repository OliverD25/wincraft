//! The door's `chats fold` and `chats unfold`, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

const BOTH: Folds = Folds {
    list: true,
    right: true,
};

#[test]
fn a_dry_run_says_what_would_change_and_changes_nothing() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.fold", "a", Some(json!("list")), true);
    assert!(outcome.done.is_none());
    assert_eq!(outcome.reply["dry_run"], true);
    assert_eq!(
        outcome.reply["changes"],
        json!([{"entity": "chat", "id": "a", "field": "folded_in_list", "from": false, "to": true}])
    );
    assert_eq!(target.folds("a"), Some(Folds::default()));
}

#[test]
fn a_fold_is_set_read_back_and_undone_on_one_side_or_both() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.fold", "a", Some(json!("both")), false);
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 1})
    );
    assert_eq!(outcome.reply["changes"].as_array().unwrap().len(), 2);
    assert_eq!(target.folds("a"), Some(BOTH));
    let folded = outcome.done.unwrap();
    assert_eq!(folded.what, "folded the sub-sessions of Chat a");
    let outcome = ask(&mut target, "chats.unfold", "a", Some(json!("list")), false);
    assert_eq!(
        target.folds("a"),
        Some(Folds {
            list: false,
            ..BOTH
        })
    );
    let open = outcome.done.unwrap();
    assert_eq!(open.what, "unfolded the sub-sessions of Chat a");
    undo(&mut target, open.undo.as_ref().unwrap());
    assert_eq!(target.folds("a"), Some(BOTH));
    undo(&mut target, folded.undo.as_ref().unwrap());
    assert_eq!(target.folds("a"), Some(Folds::default()));
}

#[test]
fn undo_leaves_a_fold_the_user_made_since_on_the_other_side() {
    let mut target = fake();
    let outcome = ask(&mut target, "chats.fold", "a", Some(json!("list")), false);
    target.set_folds("a", BOTH);
    undo(&mut target, outcome.done.unwrap().undo.as_ref().unwrap());
    let right = Folds {
        list: false,
        right: true,
    };
    assert_eq!(target.folds("a"), Some(right));
}

#[test]
fn what_is_so_already_changes_nothing_and_one_that_does_not_stick_fails() {
    let mut target = fake();
    let same = ask(&mut target, "chats.unfold", "a", Some(json!("both")), false);
    assert!(same.done.is_none());
    assert_eq!(same.reply["changes"], json!([]));
    target.deaf = true;
    let deaf = ask(&mut target, "chats.fold", "a", Some(json!("list")), false);
    assert_eq!(exit_of(&deaf.reply), Exit::Failed);
    let nobody = Some(json!("list"));
    let nobody = ask(&mut target, "chats.fold", "nobody", nobody, false);
    assert_ne!(exit_of(&nobody.reply), Exit::Done);
}
