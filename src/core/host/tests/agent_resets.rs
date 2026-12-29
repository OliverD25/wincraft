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
        Some(json!("example.test/{query}")),
    );
    assert_eq!(host.config.search.web_url, "example.test/{query}");
    let note = address.reply["note"].as_str().unwrap();
    assert!(note.contains("https://"), "{note}");
    undo(&mut host, &address.done.unwrap().undo.unwrap());
    assert_eq!(host.config.search, Config::default().search);
    for (name, value) in [
        ("show_tips", "off"),
        ("terminal_shell", "Command Prompt"),
        ("terminal_custom", "cmd /c {cmd}"),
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
