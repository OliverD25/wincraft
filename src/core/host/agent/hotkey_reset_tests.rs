use std::collections::BTreeMap;

use super::super::tests::{ask, fake, Fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

/// The keys as they are now, by name.
fn now(target: &Fake) -> BTreeMap<String, String> {
    let page = target.hotkeys_page().into_iter();
    page.map(|row| (row.action, row.keys)).collect()
}

fn with_keys(list: &[(&str, &str, &str)]) -> Fake {
    let mut target = fake();
    target.keys = list
        .iter()
        .map(|(plugin, action, keys)| {
            let name = (plugin.to_string(), action.to_string());
            (name, (format!("Label of {action}"), keys.to_string()))
        })
        .collect();
    target
}

fn reset(target: &mut Fake, name: &str, verdicts: &[(&str, &str)]) -> Outcome {
    let verdict = |status: &str| Verdict {
        status: status.to_string(),
        owner: "Other App".to_string(),
        text: String::new(),
    };
    dispatch(
        target,
        &Request {
            action: "hotkey.reset".to_string(),
            target: name.to_string(),
            verdicts: verdicts
                .iter()
                .map(|(keys, status)| (keys.to_string(), verdict(status)))
                .collect(),
            ..Request::default()
        },
    )
}

#[test]
fn a_hotkey_is_removed_and_undo_gives_the_keys_back() {
    let mut target = fake();
    let dry = ask(&mut target, "hotkey.remove", "bitwarden.search", None, true);
    assert_eq!(
        dry.reply["changes"],
        json!([{"entity": "hotkey", "id": "bitwarden.search", "field": "keys", "from": "Win+Alt+Q", "to": ""}])
    );
    assert_eq!(now(&target)["bitwarden.search"], "Win+Alt+Q", "a dry run");
    let done = ask(
        &mut target,
        "hotkey.remove",
        "bitwarden.search",
        None,
        false,
    );
    assert_eq!(done.reply["verify"]["passed"], true, "{}", done.reply);
    assert_eq!(now(&target)["bitwarden.search"], "");
    let again = ask(
        &mut target,
        "hotkey.remove",
        "bitwarden.search",
        None,
        false,
    );
    assert!(again.done.is_none(), "nothing to remove any more");
    let done = done.done.unwrap();
    assert_eq!(
        done.what,
        "removed the hotkey Win+Alt+Q of Bitwarden: Search"
    );
    undo(&mut target, &done.undo.unwrap());
    assert_eq!(now(&target)["bitwarden.search"], "Win+Alt+Q");
}

#[test]
fn the_palette_keeps_a_hotkey_and_a_wrong_name_fails() {
    let mut target = fake();
    let palette = ask(
        &mut target,
        "hotkey.remove",
        "wincraft.palette",
        None,
        false,
    );
    assert_eq!(exit_of(&palette.reply), Exit::Refused);
    for action in ["hotkey.remove", "hotkey.reset"] {
        let reply = ask(&mut target, action, "bitwarden.nope", None, false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed);
        assert!(reply["error"]["hint"]
            .as_str()
            .unwrap()
            .contains("hotkey get bitwarden"));
    }
    assert_eq!(now(&target)["wincraft.palette"], "Win+Alt+P");
}

#[test]
fn a_default_that_something_keeps_is_not_given_back() {
    let start = [
        ("bitwarden", "search", "Win+Alt+Z"),
        ("quick_actions", "jump", "Win+Alt+Q"),
    ];
    let mut target = with_keys(&start);
    let held = reset(&mut target, "bitwarden.search", &[]).reply;
    assert_eq!(exit_of(&held), Exit::Refused);
    assert!(
        held["error"]["message"]
            .as_str()
            .unwrap()
            .contains("quick_actions.jump"),
        "{held}"
    );
    // A chord that begins with the keys holds them too.
    let mut target = with_keys(&[start[0], ("quick_actions", "jump", "Win+Alt+Q, S")]);
    target.taken = vec!["Win+Alt+Q".to_string()];
    let other = [("Win+Alt+Q", "app")];
    let held = reset(&mut target, "bitwarden.search", &other).reply;
    assert_eq!(exit_of(&held), Exit::Refused);
    assert_eq!(now(&target)["bitwarden.search"], "Win+Alt+Z");
    let mut target = with_keys(&start[..1]);
    let free = reset(&mut target, "bitwarden.search", &[("Win+Alt+Q", "free")]);
    assert_eq!(free.reply["ok"], true, "{}", free.reply);
    assert_eq!(now(&target)["bitwarden.search"], "Win+Alt+Q");
}

/// Two commands that traded their keys, one with new keys and one that had
/// none: each goes back, and Windows gives every key.
#[test]
fn reset_all_puts_every_changed_hotkey_back_with_one_undo() {
    let start = [
        ("bitwarden", "search", "Win+Alt+J"),
        ("quick_actions", "jump", "Win+Alt+Q"),
        ("quick_actions", "tidy", "Win+Alt+T"),
        ("wincraft", "palette", "Win+Alt+K"),
    ];
    let mut target = with_keys(&start);
    let before = now(&target);
    let dry = ask(&mut target, "hotkey.reset", ALL, None, true).reply;
    assert_eq!(dry["changes"].as_array().unwrap().len(), 4);
    assert_eq!(now(&target), before);
    // The caller sees the keys as taken, by WinCraft itself: no reason.
    let own = [("Win+Alt+J", "wincraft"), ("Win+Alt+Q", "app")];
    let outcome = reset(&mut target, ALL, &own);
    assert_eq!(outcome.reply["ok"], true, "{}", outcome.reply);
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 8})
    );
    let defaults = now(&target);
    assert_eq!(defaults["bitwarden.search"], "Win+Alt+Q");
    assert_eq!(defaults["quick_actions.jump"], "Win+Alt+J");
    assert_eq!(defaults["quick_actions.tidy"], "");
    assert_eq!(defaults["wincraft.palette"], "Win+Alt+P");
    let done = outcome.done.unwrap();
    assert_eq!(done.what, "set 4 hotkeys back to their defaults");
    undo(&mut target, &done.undo.unwrap());
    assert_eq!(now(&target), before);
    assert!(target.hotkeys_page().iter().all(|row| row.registered));
    // Nothing changed: nothing to do, and no notice.
    let mut same = fake();
    assert!(reset(&mut same, ALL, &[]).done.is_none());
}

#[test]
fn reset_all_changes_nothing_when_one_default_is_taken() {
    let start = [
        ("bitwarden", "search", "Win+Alt+Z"),
        ("quick_actions", "jump", "Win+Alt+Y"),
    ];
    let mut target = with_keys(&start);
    let before = now(&target);
    let reply = reset(&mut target, ALL, &[("Win+Alt+J", "app")]).reply;
    assert_eq!(exit_of(&reply), Exit::Refused);
    let error = reply["error"].to_string();
    assert!(
        error.contains("Other App") && error.contains("quick_actions.jump"),
        "{error}"
    );
    assert_eq!(now(&target), before);
}
