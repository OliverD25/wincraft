//! The words of the notice, on the changes the door's own actions make.

use super::super::tests::{ask, fake, Fake};
use super::*;

fn done(target: &mut Fake, action: &str, name: &str, value: Option<Value>) -> Item {
    let done = ask(target, action, name, value, false).done;
    item(target, done.expect("a change"), None)
}

fn lines(item: &Item) -> Vec<String> {
    item.told.iter().map(Told::line).collect()
}

#[test]
fn each_kind_of_change_is_named_as_the_user_knows_it() {
    let mut target = fake();
    for (action, name, value, wanted) in [
        (
            "setting.set",
            "bitwarden.lock_after",
            Some(json!("week")),
            "Lock the vault (Bitwarden): After a day, now After a week",
        ),
        (
            "setting.set",
            "bitwarden.clear_seconds",
            Some(json!("45")),
            "Clear the clipboard after (seconds) (Bitwarden): 30, now 45",
        ),
        (
            "hotkey.remove",
            "bitwarden.search",
            None,
            "Bitwarden: Search hotkey: Win+Alt+Q, now none",
        ),
        ("plugin.off", "bitwarden", None, "Bitwarden: on, now off"),
        (
            "bookmarks.add",
            "my notes",
            Some(json!("D:\\Notes")),
            "Bookmark my notes: none, now D:\\Notes",
        ),
        (
            "bookmarks.edit",
            "my notes",
            Some(json!({"phrase": "old notes"})),
            "Bookmark phrase: my notes, now old notes",
        ),
        (
            "tabs.open",
            "local_a",
            None,
            "Tab of Chat local_a: closed, now open",
        ),
        (
            "groups.icon",
            "g1",
            Some(json!("\u{1f980}")),
            "Icon of Chat g1: none, now \u{1f980}",
        ),
    ] {
        let item = done(&mut target, action, name, value);
        assert_eq!(lines(&item), [wanted], "{action}");
    }
}

#[test]
fn the_apps_own_setting_has_no_owner_in_its_name() {
    let mut target = fake();
    let change = Change::new(
        "setting",
        "wincraft.agent_door",
        "value",
        json!(true),
        json!(false),
    );
    assert_eq!(
        name(&target, &change).as_deref(),
        Some("Let agents change WinCraft")
    );
    // Fleet is one tool: its settings have no plugin in their name.
    crate::core::app::tests::as_app(&crate::FLEET, || {
        let item = done(
            &mut target,
            "setting.set",
            "bitwarden.lock_after",
            Some(json!("week")),
        );
        assert_eq!(
            lines(&item),
            ["Lock the vault: After a day, now After a week"]
        );
    });
}

fn told(id: &str, from: Value, to: Value) -> Told {
    Told {
        change: Change::new("setting", id, "value", from, to),
        name: "Name".to_string(),
        act: false,
        vague: false,
    }
}

#[test]
fn a_secret_and_a_raw_list_show_no_value() {
    let secret = told("vault.master_password", json!("old-one"), json!("new-one"));
    assert_eq!(secret.line(), "Name: changed");
    assert!(!secret.says_old());
    for raw in [
        json!("local_a|local_b"),
        json!("local_a"),
        json!({"x": 5}),
        json!([1, 2]),
        json!("{\"x\": 5}"),
    ] {
        let list = told("fleet.favorites", json!("one"), raw);
        assert_eq!(list.line(), "Name: changed");
    }
}

#[test]
fn a_secret_stays_out_of_the_title_too() {
    let mut target = fake();
    target.add_text("bitwarden.api_key", "Key of the server", "old-one");
    let item = done(
        &mut target,
        "setting.set",
        "bitwarden.api_key",
        Some(json!("new-one")),
    );
    assert_eq!(item.what, "changed Bitwarden: Key of the server");
    assert_eq!(lines(&item), ["Key of the server (Bitwarden): changed"]);
}

#[test]
fn a_long_value_is_cut_and_a_long_old_one_is_left_out() {
    let long = "a word and ".repeat(9);
    let new = told("x.text", json!("short"), json!(long));
    assert!(new.line().starts_with("Name: short, now a word"));
    assert!(new.line().ends_with('\u{2026}'));
    assert!(new.line().chars().count() < 65, "{}", new.line());
    let old = told("x.text", json!(long), json!("short"));
    assert_eq!(old.line(), "Name: now short");
    assert!(!old.says_old());
    let empty = told("x.text", json!("short"), json!(""));
    assert_eq!(empty.line(), "Name: short, now empty");
}

#[test]
fn a_page_reset_names_what_no_page_shows_without_its_key() {
    let mut target = fake();
    let config = |value: Value| crate::core::config::PluginConfig {
        settings: value,
        ..Default::default()
    };
    let now = config(json!({"clear_seconds": 45, "spot": {"x": 5}, "seen": 3}));
    let defaults = config(json!({"clear_seconds": 30.0}));
    target.pages = [("bitwarden".to_string(), (now, defaults))].into();
    let item = done(&mut target, "setting.reset", "bitwarden", None);
    assert_eq!(
        lines(&item),
        [
            "Clear the clipboard after (seconds) (Bitwarden): 45, now 30",
            "Other settings of Bitwarden: changed",
            "Other settings of Bitwarden: changed",
        ]
    );
}

#[test]
fn a_command_is_something_done_and_the_chats_name_is_cut() {
    let mut target = fake();
    let ran = done(&mut target, "cmd.run", "bitwarden.sync-vault", None);
    assert_eq!(ran.told.len(), 1);
    assert!(ran.told[0].act);
    assert_eq!(ran.told[0].name, "ran Label of bitwarden.sync-vault");
    assert_eq!(chat_words(" Fix the tests "), "The chat \"Fix the tests\"");
    let long = chat_words("A chat with a very long name of its own");
    assert_eq!(long, "The chat \"A chat with a very long\u{2026}\"");
}
