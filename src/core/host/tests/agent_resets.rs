//! The agent door's resets on a whole host with made-up plugins, so the
//! files, the keys Windows gives and the plugins themselves take part.

use super::*;
use crate::core::agent_door::Request;
use crate::core::host::agent::{undo, Outcome, Target};
use serde_json::json;

fn ask(host: &mut Host, action: &str, target: &str, value: Option<Value>) -> Outcome {
    let request = Request {
        action: action.to_string(),
        target: target.to_string(),
        value,
        ..Request::default()
    };
    let outcome = agent::dispatch(host, &request);
    assert_eq!(outcome.reply["ok"], true, "{action}: {}", outcome.reply);
    outcome
}

fn two(data: &Scratch, keyboard: &FakeKeys) -> (Host, Receiver<UiCommand>) {
    let log = diary();
    let first = fake("fake_a", "Fake A", "Win+Alt+F1", &log);
    let second = fake("fake_b", "Fake B", "Win+Alt+F2", &log);
    test_host(vec![first, second], keyboard, data)
}

#[test]
fn a_page_and_its_keys_go_back_and_undo_brings_them_again() {
    let data = Scratch::new("agent-reset-page");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = two(&data, &keyboard);
    host.set_setting("fake_a", "level", json!(7));
    host.set_setting("fake_a", "hidden", json!({"kept": [1, 2]}));
    host.set_hotkey("fake_a", "go", "Win+Alt+F3");
    let outcome = ask(&mut host, "setting.reset", "fake_a", None);
    assert_eq!(outcome.reply["verify"]["passed"], true);
    assert_eq!(data.saved("fake_a").settings, json!({"level": 1}));
    assert!(keyboard.held().contains(&"Win+Alt+F1".to_string()));
    undo(&mut host, &outcome.done.unwrap().undo.unwrap());
    let saved = data.saved("fake_a");
    assert_eq!(
        saved.settings,
        json!({"level": 7, "hidden": {"kept": [1, 2]}})
    );
    assert_eq!(saved.hotkeys["go"], "Win+Alt+F3");
    let held = keyboard.held();
    assert!(held.contains(&"Win+Alt+F3".to_string()) && !held.contains(&"Win+Alt+F1".to_string()));
    assert!(host.plugins.is_on("fake_a"));
}

#[test]
fn a_reset_page_of_a_plugin_that_is_off_leaves_it_off() {
    let data = Scratch::new("agent-reset-off");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = two(&data, &keyboard);
    host.set_setting("fake_a", "level", json!(7));
    Target::set_plugin_on(&mut host, "fake_a", false);
    let outcome = ask(&mut host, "setting.reset", "fake_a", None);
    assert!(!host.plugins.is_on("fake_a"));
    undo(&mut host, &outcome.done.unwrap().undo.unwrap());
    assert!(!host.plugins.is_on("fake_a") && !data.saved("fake_a").enabled);
    assert_eq!(data.saved("fake_a").settings["level"], 7);
}

/// Two plugins that traded their keys, and a command shortcut on the first
/// one's default: Windows gives each key to one owner only.
#[test]
fn traded_keys_all_go_back_and_undo_trades_them_again() {
    let data = Scratch::new("agent-reset-keys");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = two(&data, &keyboard);
    ask(&mut host, "hotkey.remove", "fake_a.go", None);
    assert_eq!(data.saved("fake_a").hotkeys["go"], "");
    ask(
        &mut host,
        "hotkey.set",
        "fake_b.go",
        Some(json!("Win+Alt+F1")),
    );
    ask(
        &mut host,
        "hotkey.set",
        "wincraft.log-file",
        Some(json!("Win+Alt+F2")),
    );
    let outcome = ask(&mut host, "hotkey.reset", "--all", None);
    assert_eq!(outcome.reply["changes"].as_array().unwrap().len(), 3);
    assert_eq!(outcome.reply["verify"]["passed"], true);
    assert_eq!(data.saved("fake_a").hotkeys["go"], "Win+Alt+F1");
    assert_eq!(data.saved("fake_b").hotkeys["go"], "Win+Alt+F2");
    assert!(host.config.shortcuts.is_empty());
    undo(&mut host, &outcome.done.unwrap().undo.unwrap());
    assert_eq!(data.saved("fake_a").hotkeys["go"], "");
    assert_eq!(data.saved("fake_b").hotkeys["go"], "Win+Alt+F1");
    assert_eq!(host.config.shortcuts["wincraft.log-file"], "Win+Alt+F2");
    let page = Target::hotkeys_page(&host);
    assert!(page.iter().all(|row| row.registered));
}

#[test]
fn the_palette_search_fields_and_the_tips_are_settings_of_the_app() {
    let data = Scratch::new("agent-search-fields");
    let (mut host, _ui) = two(&data, &FakeKeys::default());
    let address = ask(
        &mut host,
        "setting.set",
        "wincraft.web_url",
        Some(json!(" https://example.test/{query} ")),
    );
    assert_eq!(host.config.search.web_url, "https://example.test/{query}");
    undo(&mut host, &address.done.unwrap().undo.unwrap());
    assert_eq!(host.config.search, Config::default().search);
    for (name, value) in [
        ("show_tips", "off"),
        ("terminal_shell", "Command Prompt"),
        ("ask_ai_site", "Custom URL"),
        ("ask_ai_custom", "https://ai.test/{query}"),
        ("file_search", "off"),
        ("file_search_fallback", "off"),
        ("terminal_history", "off"),
        ("rank_by_use", "off"),
    ] {
        let name = format!("wincraft.{name}");
        let outcome = ask(&mut host, "setting.set", &name, Some(json!(value)));
        assert_eq!(outcome.reply["verify"]["passed"], true, "{name}");
        assert!(outcome.reply["note"].is_null(), "{name}");
    }
    let search = &host.config.search;
    assert!(!search.everything && !search.file_search_fallback);
    assert!(!search.terminal_history && !search.rank_by_use && !host.config.tips.show);

    let seen = json!({"a tip": {"shown": 3}});
    Target::set_setting(&mut host, "wincraft.show_tips_again", seen).unwrap();
    let before = host.config.tips.clone();
    assert!(!before.state.is_empty());
    let press = ask(&mut host, "setting.press", "wincraft.show_tips_again", None);
    assert!(host.config.tips.state.is_empty() && !host.config.tips.show);
    undo(&mut host, &press.done.unwrap().undo.unwrap());
    assert_eq!(host.config.tips, before);
}

/// What `describe` says to type must be a name that the door knows, and the
/// name config.json has must go on working.
fn check_shortcut_names(host: &mut Host) {
    use crate::core::agent_describe::details;
    use crate::core::registry;
    let plugins = crate::plugins::load_active_plugins();
    // "Update all" is there only while both apps can be updated.
    host.updates.blocked = None;
    host.other_update = Some(OtherUpdate::default());
    for entry in registry::commands(&plugins) {
        let name = entry.full_name.as_str();
        let shortcut = details(&plugins, name).unwrap()["shortcut"].clone();
        let Some(shortcut) = shortcut.as_str() else {
            assert!(entry.asks && !app().has_palette, "{name} has no shortcut");
            continue;
        };
        let typed = shortcut.split(' ').nth(3).unwrap();
        let got = ask(host, "hotkey.get", typed, None).reply;
        assert_eq!(got["data"]["name"], name, "`{shortcut}`");
        let key = host.plugins.shortcut_id(entry.id);
        let got = ask(host, "hotkey.get", &key, None).reply;
        assert_eq!(got["data"]["name"], name, "by its config.json key {key}");
    }
    let page = Target::hotkeys_page(host);
    let names: std::collections::BTreeSet<&str> =
        page.iter().map(|row| row.action.as_str()).collect();
    assert_eq!(names.len(), page.len(), "two rows have one name");
    let numbered: Vec<_> = names
        .iter()
        .filter(|name| name.contains(".command-"))
        .collect();
    assert!(numbered.is_empty(), "{numbered:?}");
}

#[test]
fn the_shortcut_describe_prints_is_a_hotkey_the_door_knows() {
    let data = Scratch::new("agent-shortcut-names");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = test_host(Vec::new(), &keyboard, &data);
    host.plugins = boxed_set(crate::plugins::load_active_plugins(), &keyboard, &data);
    check_shortcut_names(&mut host);
}

#[test]
fn the_same_in_fleet() {
    crate::core::app::tests::as_app(&crate::FLEET, || {
        let data = Scratch::new("agent-shortcut-names-fleet");
        let keyboard = FakeKeys::default();
        let (mut host, _ui) = test_host(Vec::new(), &keyboard, &data);
        host.plugins = boxed_set(crate::plugins::load_active_plugins(), &keyboard, &data);
        check_shortcut_names(&mut host);
    });
}

#[test]
fn a_command_shortcut_goes_by_name_and_keeps_its_place_in_the_file() {
    let data = Scratch::new("agent-command-shortcut");
    let keyboard = FakeKeys::default();
    let (mut host, _ui) = two(&data, &keyboard);
    let keys = |host: &Host| host.config.shortcuts.get("fake_a.command-7").cloned();
    let set = ask(
        &mut host,
        "hotkey.set",
        "fake_a.tidy-up",
        Some(json!("Win+Alt+F5")),
    );
    assert_eq!(set.reply["changes"][0]["id"], "fake_a.tidy-up");
    assert_eq!(set.reply["verify"]["passed"], true);
    assert_eq!(keys(&host).as_deref(), Some("Win+Alt+F5"));
    assert_eq!(
        Target::hotkey_holder(&host, "Win+Alt+F5").as_deref(),
        Some("fake_a.tidy-up")
    );
    let all = ask(&mut host, "hotkey.get", "fake_a", None)
        .reply
        .to_string();
    assert!(
        all.contains("fake_a.tidy-up") && !all.contains("command-7"),
        "{all}"
    );

    let removed = ask(&mut host, "hotkey.remove", "fake_a.command-7", None);
    assert_eq!(removed.reply["changes"][0]["id"], "fake_a.tidy-up");
    assert_eq!(keys(&host), None);
    undo(&mut host, &removed.done.unwrap().undo.unwrap());
    assert_eq!(keys(&host).as_deref(), Some("Win+Alt+F5"));
    let reset = ask(&mut host, "hotkey.reset", "fake_a.tidy-up", None);
    assert_eq!(keys(&host), None);
    undo(&mut host, &reset.done.unwrap().undo.unwrap());
    undo(&mut host, &set.done.unwrap().undo.unwrap());
    assert_eq!(keys(&host), None, "as it was before the first change");
}

#[test]
fn an_agent_does_not_choose_what_the_palette_starts() {
    use crate::core::agent_door::{exit_of, Exit};
    let data = Scratch::new("agent-custom-shell");
    let (mut host, _ui) = two(&data, &FakeKeys::default());
    host.config.search.terminal_custom = "my-shell {cmd}".to_string();
    let before = host.config.search.clone();
    let got = ask(&mut host, "setting.get", "wincraft.terminal_custom", None).reply;
    assert_eq!(got["data"]["value"], "my-shell {cmd}");
    let mut set = |name: &str, value: &str, dry_run: bool| {
        let request = Request {
            action: "setting.set".to_string(),
            target: format!("wincraft.{name}"),
            value: Some(json!(value)),
            dry_run,
            ..Request::default()
        };
        exit_of(&agent::dispatch(&mut host, &request).reply)
    };
    for dry_run in [true, false] {
        for (name, value) in [
            ("terminal_custom", "cmd /c {cmd}"),
            ("terminal_custom", ""),
            ("terminal_shell", "Custom"),
            ("terminal_shell", " custom "),
        ] {
            assert_eq!(set(name, value, dry_run), Exit::Refused, "{name} {value:?}");
        }
        for name in ["web_url", "ask_ai_custom"] {
            for value in [
                "example.test/{query}",
                "file:///C:/x.bat?{query}",
                "javascript:alert(1)",
                "C:\\x.exe {query}",
            ] {
                assert_eq!(set(name, value, dry_run), Exit::Failed, "{name} {value:?}");
            }
        }
    }
    assert_eq!(host.config.search, before);
}
