//! The door's `tabs`, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

#[test]
fn a_dry_run_says_what_would_open_and_opens_nothing() {
    let mut target = fake();
    let outcome = ask(&mut target, "tabs.open", "local_a", None, true);
    assert!(outcome.done.is_none());
    assert_eq!(
        outcome.reply["changes"],
        json!([{"entity": "tab", "id": "local_a", "field": "tab", "from": "closed", "to": "open"}])
    );
    assert!(target.tabs.is_empty());
}

#[test]
fn a_tab_is_opened_read_back_closed_and_undone() {
    let mut target = fake();
    let opened = ask(&mut target, "tabs.open", "local_a", None, false);
    assert_eq!(opened.reply["verify"], json!({"passed": true, "checks": 1}));
    let done = opened.done.unwrap();
    assert_eq!(done.what, "opened Chat local_a in a tab");
    let listed = ask(&mut target, "tabs.list", "", None, false).reply;
    assert_eq!(listed["data"]["tabs"], json!(["local_a"]));

    let again = ask(&mut target, "tabs.open", "local_a", None, false);
    assert_eq!(again.reply["changes"], json!([]));
    undo(&mut target, done.undo.as_ref().unwrap());
    assert!(target.tabs.is_empty(), "Undo closed it");

    ask(&mut target, "tabs.open", "local_a", None, false);
    let closed = ask(&mut target, "tabs.close", "local_a", None, false);
    let done = closed.done.unwrap();
    assert_eq!(done.what, "closed the tab of Chat local_a");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert_eq!(target.tabs, ["local_a"], "Undo opened it again");
}

#[test]
fn a_tab_is_pinned_and_unpinned_and_undone() {
    let mut target = fake();
    let dry = ask(&mut target, "tabs.pin", "local_a", None, true);
    assert_eq!(
        dry.reply["changes"],
        json!([{"entity": "tab", "id": "local_a", "field": "tab", "from": "closed", "to": "pinned"}])
    );
    assert!(target.tabs.is_empty());

    let pinned = ask(&mut target, "tabs.pin", "local_a", None, false);
    assert_eq!(pinned.reply["verify"], json!({"passed": true, "checks": 1}));
    let done = pinned.done.unwrap();
    assert_eq!(done.what, "pinned the tab of Chat local_a");
    assert_eq!(target.pinned_tabs, ["local_a"]);
    let opened = ask(&mut target, "tabs.open", "local_a", None, false);
    assert_eq!(opened.reply["changes"], json!([]), "it is open");

    let unpinned = ask(&mut target, "tabs.unpin", "local_a", None, false);
    let undone = unpinned.done.unwrap();
    assert_eq!(undone.what, "took the pin off the tab of Chat local_a");
    assert!(target.pinned_tabs.is_empty() && target.tabs == ["local_a"]);
    let again = ask(&mut target, "tabs.unpin", "local_a", None, false);
    assert_eq!(again.reply["changes"], json!([]));
    undo(&mut target, undone.undo.as_ref().unwrap());
    assert_eq!(target.pinned_tabs, ["local_a"], "Undo pinned it again");

    let closed = ask(&mut target, "tabs.close", "local_a", None, false);
    undo(&mut target, closed.done.unwrap().undo.as_ref().unwrap());
    assert_eq!(target.pinned_tabs, ["local_a"], "it comes back pinned");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert!(target.tabs.is_empty(), "it was closed before");
}

#[test]
fn a_closed_chat_is_not_unpinned_and_one_pin_too_many_says_what_to_do() {
    let mut target = fake();
    let none = ask(&mut target, "tabs.unpin", "local_a", None, false);
    assert_eq!(none.reply["changes"], json!([]));
    assert!(target.tabs.is_empty());
    let many = ask(&mut target, "tabs.pin", "one_too_many", None, false);
    assert_eq!(exit_of(&many.reply), Exit::Failed);
    let hint = many.reply["error"]["hint"].as_str().unwrap();
    assert!(hint.contains("tabs unpin"), "{hint}");
    assert!(target.tabs.is_empty());
}

#[test]
fn an_unknown_chat_and_a_change_that_does_not_stick_fail() {
    let mut target = fake();
    let nobody = ask(&mut target, "tabs.open", "nobody", None, false);
    assert_eq!(exit_of(&nobody.reply), Exit::Failed);
    target.deaf = true;
    let deaf = ask(&mut target, "tabs.open", "local_a", None, false);
    assert_eq!(exit_of(&deaf.reply), Exit::Failed);
    assert_eq!(deaf.reply["verify"]["passed"], false);
}
