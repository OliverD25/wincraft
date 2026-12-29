use super::super::tests::{ask, fake, Fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};

fn config(settings: Value, keys: &str) -> PluginConfig {
    PluginConfig {
        hotkeys: [("search".to_string(), keys.to_string())].into(),
        settings,
        ..PluginConfig::default()
    }
}

/// A page with one changed setting, one the page does not show, one that is
/// as it was, and other keys.
fn changed() -> Fake {
    let mut target = fake();
    let now = config(
        json!({"clear_seconds": 45, "lock_after": "After a day", "spot": {"x": 5}}),
        "Win+Alt+Z",
    );
    let defaults = config(
        json!({"clear_seconds": 30.0, "lock_after": "After a day"}),
        "Win+Alt+Q",
    );
    target.pages = [("bitwarden".to_string(), (now, defaults))].into();
    let search = ("bitwarden".to_string(), "search".to_string());
    target.keys.get_mut(&search).unwrap().1 = "Win+Alt+Z".to_string();
    target
}

#[test]
fn a_page_goes_back_to_its_defaults_and_undo_brings_every_value() {
    let mut target = changed();
    let before = target.pages.clone();
    let dry = ask(&mut target, "setting.reset", "bitwarden", None, true).reply;
    assert_eq!(
        dry["changes"],
        json!([
            {"entity": "setting", "id": "bitwarden.clear_seconds", "field": "value", "from": 45, "to": 30.0},
            {"entity": "setting", "id": "bitwarden.spot", "field": "value", "from": {"x": 5}, "to": null},
            {"entity": "hotkey", "id": "bitwarden.search", "field": "keys", "from": "Win+Alt+Z", "to": "Win+Alt+Q"},
        ])
    );
    assert_eq!(target.pages["bitwarden"].0.settings["clear_seconds"], 45);
    let outcome = ask(&mut target, "setting.reset", "bitwarden", None, false);
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 3})
    );
    let (now, defaults) = &target.pages["bitwarden"];
    assert_eq!(now.settings, defaults.settings);
    let done = outcome.done.unwrap();
    assert_eq!(
        done.what,
        "set 3 settings of Bitwarden back to their defaults"
    );
    undo(&mut target, &done.undo.unwrap());
    let page = |pages: &std::collections::BTreeMap<String, (PluginConfig, PluginConfig)>| {
        let now = &pages["bitwarden"].0;
        (now.settings.clone(), now.hotkeys.clone())
    };
    assert_eq!(page(&target.pages), page(&before));
}

#[test]
fn a_reset_that_loses_more_than_undo_brings_back_is_refused() {
    let mut target = changed();
    target.loses = Some("the names of the windows");
    let reply = ask(&mut target, "setting.reset", "bitwarden", None, true).reply;
    assert_eq!(exit_of(&reply), Exit::Refused, "in a dry run too");
    let message = reply["error"]["message"].as_str().unwrap();
    assert!(message.contains("the names of the windows"), "{message}");
}

#[test]
fn a_reset_keeps_out_of_the_way_of_keys_that_another_command_has() {
    let mut target = changed();
    target.keys.insert(
        ("quick_actions".to_string(), "jump".to_string()),
        ("Jump".to_string(), "Win+Alt+Q".to_string()),
    );
    let reply = ask(&mut target, "setting.reset", "bitwarden", None, false).reply;
    assert_eq!(exit_of(&reply), Exit::Refused);
    assert_eq!(target.pages["bitwarden"].0.settings["clear_seconds"], 45);
}

#[test]
fn a_name_without_a_page_fails_and_a_value_that_stays_is_said() {
    let mut target = changed();
    let reply = ask(&mut target, "setting.reset", "wincraft", None, false).reply;
    assert_eq!(exit_of(&reply), Exit::Failed);
    target.deaf = true;
    let reply = ask(&mut target, "setting.reset", "bitwarden", None, false).reply;
    assert_eq!(exit_of(&reply), Exit::Failed);
    assert_eq!(reply["verify"]["passed"], false);
}
