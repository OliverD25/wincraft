//! What the notice says of one change, of several, and of changes that
//! came back; and what its Undo does.

use serde_json::{json, Value};

use super::super::tests::{ask, fake, Fake};
use super::super::told::item;
use super::super::{undo, Target};
use super::*;

const LOCK: &str = "bitwarden.lock_after";
const SECONDS: &str = "bitwarden.clear_seconds";

/// Runs an action and adds what it did, all within one notice.
fn act(batch: &mut Batch, target: &mut Fake, action: &str, name: &str, value: Option<&str>) {
    let value = value.map(|text| json!(text));
    let done = ask(target, action, name, value, false).done;
    let item = item(target, done.expect("a change"), None);
    batch.add(1_000, item);
}

fn set(batch: &mut Batch, target: &mut Fake, name: &str, value: &str) {
    act(batch, target, "setting.set", name, Some(value));
}

/// A setting of the app itself, which the door leaves to the user.
fn switch(from: bool) -> Item {
    let change = Change::new(
        "setting",
        "wincraft.start",
        "value",
        json!(from),
        json!(!from),
    );
    let word = if from { "off" } else { "on" };
    Item {
        what: format!("set Start with Windows to {word}"),
        told: vec![Told {
            change: change.clone(),
            lead: String::new(),
            name: "Start with Windows".to_string(),
            act: false,
            vague: false,
        }],
        changes: vec![change],
        undo: Some(Undo::Setting {
            name: "wincraft.start".to_string(),
            from: json!(from),
        }),
        chat: None,
    }
}

#[test]
fn a_change_notice_stays_until_closed_and_undone_goes_by_itself() {
    let day = 24 * 60 * 60 * 1000;
    assert!(!clock_for(0, false).expired(day), "the change notice stays");
    assert!(clock_for(0, true).expired(day), "Undone goes");
    assert!(!clock_for(0, true).expired(1000));
}

#[test]
fn a_change_notice_waits_while_the_user_types_but_not_for_long() {
    assert!(may_show(5_000, 5_000, REST_MS), "the user rests");
    assert!(!may_show(5_000, 5_000, 300));
    assert!(!may_show(14_999, 5_000, 300));
    assert!(may_show(15_000, 5_000, 300), "ten seconds are enough");
}

#[test]
fn one_change_says_the_old_value_too() {
    let mut batch = Batch::default();
    batch.add(1_000, switch(true));
    let message = batch.message();
    assert_eq!(message.app, "WinCraft");
    assert_eq!(message.text, "An agent set Start with Windows to off");
    assert_eq!(message.lines, ["Start with Windows: on \u{2192} off"]);
    assert_eq!(message.button, Some("Undo"));
    let mut target = fake();
    let mut batch = Batch::default();
    act(
        &mut batch,
        &mut target,
        "cmd.run",
        "bitwarden.sync-vault",
        None,
    );
    let message = batch.message();
    assert_eq!(message.text, "An agent ran Label of bitwarden.sync-vault");
    assert!(message.lines.is_empty());
    assert_eq!(message.button, None, "a command has no Undo");
}

#[test]
fn several_changes_have_a_line_each() {
    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, LOCK, "week");
    set(&mut batch, &mut target, SECONDS, "45");
    let message = batch.message();
    assert_eq!(message.text, "An agent changed 2 settings");
    assert_eq!(
        message.lines,
        [
            "Bitwarden: Lock the vault: After a day \u{2192} After a week",
            "Bitwarden: Clear the clipboard after (seconds): 30 \u{2192} 45",
        ]
    );
    act(&mut batch, &mut target, "plugin.off", "bitwarden", None);
    let run = "bitwarden.turn-on-off";
    act(&mut batch, &mut target, "plugin.on", "quick_actions", None);
    act(&mut batch, &mut target, "cmd.run", run, None);
    assert_eq!(
        batch.words().0,
        "An agent made 3 changes",
        "Bitwarden is on again"
    );
}

#[test]
fn four_lines_are_the_most_and_the_same_command_is_one_line() {
    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, LOCK, "week");
    set(&mut batch, &mut target, SECONDS, "45");
    for _ in 0..2 {
        act(
            &mut batch,
            &mut target,
            "cmd.run",
            "bitwarden.sync-vault",
            None,
        );
    }
    act(
        &mut batch,
        &mut target,
        "hotkey.remove",
        "bitwarden.search",
        None,
    );
    let (title, lines) = batch.words();
    assert_eq!(title, "An agent made 5 changes");
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[2], "Ran Label of bitwarden.sync-vault, 2 times");
    act(&mut batch, &mut target, "plugin.on", "quick_actions", None);
    act(&mut batch, &mut target, "tabs.open", "local_a", None);
    let (_, lines) = batch.words();
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[4], "and 2 more");
}

#[test]
fn the_same_thing_changed_twice_is_one_line_from_first_to_last() {
    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, SECONDS, "45");
    set(&mut batch, &mut target, SECONDS, "60");
    let (title, lines) = batch.words();
    assert_eq!(
        title,
        "An agent set Bitwarden: Clear the clipboard after (seconds) to 60"
    );
    assert_eq!(
        lines,
        ["Bitwarden: Clear the clipboard after (seconds): 30 \u{2192} 60"]
    );
    let (undos, _, _) = batch.take_undo();
    undos.iter().for_each(|step| undo(&mut target, step));
    assert_eq!(target.setting(SECONDS), Some(json!(30.0)));
}

#[test]
fn a_switch_that_came_back_says_that_nothing_is_different() {
    let mut batch = Batch::default();
    batch.add(1_000, switch(true));
    batch.add(3_000, switch(false));
    let message = batch.message();
    assert_eq!(
        message.text,
        "An agent switched Start with Windows off and on again."
    );
    assert_eq!(message.lines, ["Nothing is different now."]);
    assert_eq!(message.button, None, "there is nothing to undo");
    assert!(batch.take_undo().0.is_empty());
    let mut batch = Batch::default();
    batch.add(1_000, switch(false));
    batch.add(1_000, switch(true));
    assert!(batch
        .text()
        .ends_with("Start with Windows on and off again."));

    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, LOCK, "week");
    set(&mut batch, &mut target, LOCK, "day");
    assert_eq!(
        batch.text(),
        "An agent changed Bitwarden: Lock the vault and put it back."
    );
    set(&mut batch, &mut target, SECONDS, "45");
    set(&mut batch, &mut target, SECONDS, "30");
    assert_eq!(
        batch.text(),
        "An agent changed 2 settings and put them back."
    );
    assert!(!batch.can_undo());
}

#[test]
fn a_thing_that_came_back_is_no_change_and_needs_no_undo() {
    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, LOCK, "week");
    set(&mut batch, &mut target, SECONDS, "45");
    set(&mut batch, &mut target, LOCK, "day");
    let (title, lines) = batch.words();
    assert_eq!(
        title,
        "An agent set Bitwarden: Clear the clipboard after (seconds) to 45"
    );
    assert_eq!(lines.len(), 1);
    let (undos, changes, _) = batch.take_undo();
    let only = Undo::Setting {
        name: SECONDS.to_string(),
        from: json!(30.0),
    };
    assert_eq!(undos, [only]);
    assert_eq!(changes[0].from, json!(45.0));
    assert_eq!(changes[0].to, json!(30.0));
    assert!(batch.text().is_empty());
}

/// The setting came back by the reset of its whole page, whose Undo gives it
/// the middle value: then its own step must stay.
#[test]
fn undo_keeps_a_step_that_a_kept_one_builds_on() {
    let config = |lock: &str, spot: i32| crate::core::config::PluginConfig {
        settings: json!({"lock_after": lock, "spot": spot}),
        ..Default::default()
    };
    let (mut batch, mut target) = (Batch::default(), fake());
    set(&mut batch, &mut target, LOCK, "week");
    target.pages = [(
        "bitwarden".to_string(),
        (config("After a week", 5), config("After a day", 0)),
    )]
    .into();
    act(&mut batch, &mut target, "setting.reset", "bitwarden", None);
    let (_, lines) = batch.words();
    assert_eq!(lines, ["Bitwarden: Other settings: changed"]);
    let (undos, _, _) = batch.take_undo();
    assert_eq!(undos.len(), 2);
    assert!(matches!(undos[0], Undo::Page { .. }), "the newest first");
    let week = json!("After a day");
    assert!(matches!(&undos[1], Undo::Setting { from, .. } if *from == week));
}

#[test]
fn hotkeys_that_swapped_go_back_newest_first() {
    let (mut batch, mut target) = (Batch::default(), fake());
    let start = target.keys.clone();
    act(
        &mut batch,
        &mut target,
        "hotkey.set",
        "bitwarden.search",
        Some("Win+Alt+Z"),
    );
    act(
        &mut batch,
        &mut target,
        "hotkey.set",
        "wincraft.palette",
        Some("Win+Alt+Q"),
    );
    let (title, lines) = batch.words();
    assert_eq!(title, "An agent changed 2 hotkeys");
    assert_eq!(
        lines[0],
        "Bitwarden: Search hotkey: Win+Alt+Q \u{2192} Win+Alt+Z"
    );
    let (undos, _, _) = batch.take_undo();
    assert!(matches!(&undos[0], Undo::Hotkey { action, .. } if action == "palette"));
    undos.iter().for_each(|step| undo(&mut target, step));
    assert_eq!(target.keys, start);
}

#[test]
fn a_bookmark_that_was_renamed_is_still_the_same_one() {
    let (mut batch, mut target) = (Batch::default(), fake());
    act(
        &mut batch,
        &mut target,
        "bookmarks.add",
        "notes",
        Some("D:\\Notes"),
    );
    let mut rename = |batch: &mut Batch, from: &str, to: &str| {
        let value = Some(json!({ "phrase": to }));
        let done = ask(&mut target, "bookmarks.edit", from, value, false).done;
        batch.add(1_000, item(&target, done.unwrap(), None));
    };
    let mut names = Batch::default();
    rename(&mut names, "notes", "my notes");
    rename(&mut names, "my notes", "notes");
    assert_eq!(
        names.text(),
        "An agent changed Bookmark phrase and put it back."
    );
    assert!(!names.can_undo());
    rename(&mut batch, "notes", "my notes");
    let place = Some(json!({"place": "D:\\Old"}));
    let done = ask(&mut target, "bookmarks.edit", "my notes", place, false).done;
    batch.add(1_000, item(&target, done.unwrap(), None));
    assert_eq!(
        batch.words().1,
        [
            "Bookmark notes: none \u{2192} D:\\Old",
            "Bookmark phrase: notes \u{2192} my notes",
        ]
    );
}

fn pin(name: &str, from: Value, to: Value) -> Item {
    let change = Change::new("pin", name, "place", from, to);
    Item {
        what: format!("put {name} at a place"),
        told: vec![Told {
            change: change.clone(),
            lead: String::new(),
            name: name.to_string(),
            act: false,
            vague: false,
        }],
        changes: vec![change],
        undo: None,
        chat: None,
    }
}

#[test]
fn two_pins_of_the_same_name_stay_two() {
    let mut batch = Batch::default();
    batch.add(1_000, pin("Notepad", json!("1"), json!("3")));
    batch.add(1_000, pin("Notepad", Value::Null, json!("C")));
    let (title, lines) = batch.words();
    assert_eq!(title, "An agent changed 2 pins");
    assert_eq!(
        lines,
        [
            "Notepad: Quick access 1 \u{2192} Quick access 3",
            "Notepad: not pinned \u{2192} Quick access C",
        ]
    );
    assert!(!batch.can_undo(), "QuickJump's own notice has the Undo");
    let mut batch = Batch::default();
    batch.add(1_000, pin("Notepad", json!("1"), json!("3")));
    batch.add(1_000, pin("Notepad", json!("3"), json!("C")));
    let line = "Notepad: Quick access 1 \u{2192} Quick access C";
    assert_eq!(batch.words().1, [line]);
}

#[test]
fn a_later_change_starts_afresh_unless_the_notice_still_waits() {
    let mut batch = Batch::default();
    batch.add(0, switch(true));
    batch.keep_open(9_000);
    batch.add(9_000, switch(false));
    assert!(batch.text().contains("off and on again"));
    batch.add(18_000, switch(true));
    assert_eq!(batch.text(), "An agent set Start with Windows to off");
}

#[test]
fn a_known_chat_is_named_and_two_chats_are_an_agent() {
    let from = |chat: Option<&str>, on: bool| Item {
        chat: chat.map(str::to_string),
        ..switch(on)
    };
    let mut batch = Batch::default();
    batch.add(1_000, from(Some("Fix the tests"), true));
    assert_eq!(
        batch.text(),
        "The chat \"Fix the tests\" set Start with Windows to off"
    );
    batch.add(1_000, from(Some("Another one"), false));
    assert!(batch.text().starts_with("An agent switched"));
    let mut batch = Batch::default();
    batch.add(1_000, from(Some("Fix the tests"), true));
    batch.add(1_000, from(None, false));
    assert!(batch.text().starts_with("An agent switched"));
}

#[test]
fn undone_names_what_was_undone() {
    let mut batch = Batch::default();
    batch.add(1_000, switch(true));
    let (_, _, text) = batch.take_undo();
    let message = undone(&text);
    assert_eq!(message.text, "Undone");
    assert_eq!(message.detail, Some(text));
}

/// The notices to look at, with made-up values, into `target/shots/page`:
/// `cargo test agent_notice_pictures -- --ignored`.
#[test]
#[ignore]
fn agent_notice_pictures() {
    use crate::core::{config::ThemeName, notice::render, theme::Tokens};
    let (mut two, mut target) = (Batch::default(), fake());
    set(&mut two, &mut target, LOCK, "week");
    set(&mut two, &mut target, SECONDS, "45");
    let (mut many, mut target) = (Batch::default(), fake());
    for (name, value) in [(LOCK, "week"), (SECONDS, "45")] {
        set(&mut many, &mut target, name, value);
    }
    act(
        &mut many,
        &mut target,
        "hotkey.set",
        "bitwarden.search",
        Some("Win+Alt+Z"),
    );
    act(&mut many, &mut target, "plugin.on", "quick_actions", None);
    act(&mut many, &mut target, "tabs.open", "local_a", None);
    let mut one = Batch::default();
    one.add(1_000, switch(true));
    let mut back = Batch::default();
    back.add(1_000, switch(true));
    back.add(1_000, switch(false));
    let mut chat = Batch::default();
    chat.add(
        1_000,
        Item {
            chat: Some("Fix the tests".to_string()),
            ..switch(true)
        },
    );
    let mut long = Batch::default();
    let mut item = switch(true);
    item.told[0].lead = "Bitwarden: ".to_string();
    item.told[0].name = "A setting with a very long name that goes on ".repeat(4);
    long.add(1_000, item);
    set(&mut long, &mut fake(), LOCK, "week");
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots/page");
    for (name, batch, scale, theme, dark) in [
        ("two-light", &two, 1.5, ThemeName::Fluent, false),
        ("two-dark", &two, 1.5, ThemeName::Fluent, true),
        ("long-name-dark", &long, 1.5, ThemeName::Fluent, true),
        ("many-dark", &many, 2.0, ThemeName::Classic, true),
        ("one-light", &one, 1.0, ThemeName::Fluent, false),
        ("back-light", &back, 1.75, ThemeName::Classic, false),
        ("chat-dark", &chat, 1.75, ThemeName::Classic, true),
    ] {
        let tokens = Tokens::of(theme, dark);
        let image = render(&batch.message(), scale, &tokens).0.into_image();
        test_canvas::save_card(
            &folder.join(format!("agent-{name}.png")),
            image.width as usize,
            &image.pixels,
            tokens.window_bg,
        );
    }
}
