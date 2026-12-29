use super::super::tests::{ask, fake, Fake};
use super::*;
use crate::core::agent_door::{exit_of, Exit};
use crate::core::ui_bridge::{ArrangeDesktop, LayoutRef};

fn window(index: usize, title: &str, desktop: &str, hwnd: Option<isize>) -> LayoutEntry {
    LayoutEntry {
        entry: LayoutRef {
            exe: "notes.exe".to_string(),
            index,
            title: title.to_string(),
        },
        title: title.to_string(),
        desktop: desktop.to_string(),
        desktop_removed: false,
        monitor: Some("Left".to_string()),
        hwnd,
        closed_since: None,
        same_title: false,
    }
}

/// One open window, one closed, and two closed ones with the same title.
fn with_layout() -> Fake {
    let desktop = |id: &str, name: &str| ArrangeDesktop {
        id: id.to_string(),
        name: name.to_string(),
        current: id == "{1}",
    };
    let mut target = fake();
    target.layout = Some(LayoutSnapshot {
        plugin: "layout_keeper".to_string(),
        last_saved: Some("14:05".to_string()),
        desktops: vec![desktop("{1}", "Home"), desktop("{2}", "Work")],
        apps: vec![LayoutApp {
            key: "Notes".to_string(),
            label: "Notes".to_string(),
            windows: vec![
                window(0, "Open one", "{1}", Some(77)),
                window(1, "Plan", "{1}", None),
                window(2, "Twin", "{1}", None),
                window(3, "Twin", "{2}", None),
            ],
        }],
        can_rename: false,
    });
    target
}

fn ids(target: &mut Fake) -> Vec<String> {
    let reply = ask(target, "layout.list", "", None, false).reply;
    let windows = reply["data"]["windows"].as_array().unwrap();
    let id = |row: &Value| row["id"].as_str().unwrap().to_string();
    windows.iter().map(id).collect()
}

fn titles(target: &Fake) -> Vec<String> {
    let layout = target.layout.as_ref().unwrap();
    let windows = &layout.apps[0].windows;
    windows.iter().map(|window| window.title.clone()).collect()
}

#[test]
fn the_list_has_every_window_and_ids_that_stay() {
    let mut target = with_layout();
    let reply = ask(&mut target, "layout.list", "", None, false).reply;
    let plan = &reply["data"]["windows"][1];
    assert_eq!(plan["title"], "Plan");
    assert_eq!(plan["app"], "Notes");
    assert_eq!(plan["desktop"], "Home");
    assert_eq!(plan["monitor"], "Left");
    assert_eq!(plan["open"], false);
    assert_eq!(reply["data"]["windows"][0]["open"], true);
    assert_eq!(reply["data"]["desktops"][1]["name"], "Work");
    assert_eq!(reply["data"]["last_saved"], "14:05");
    let before = ids(&mut target);
    assert!(before[1].starts_with("notes-"), "{before:?}");
    assert_eq!(before[3], format!("{}-2", before[2]));
    ask(&mut target, "layout.forget", "Plan", None, false);
    let after = ids(&mut target);
    assert_eq!(
        after,
        [&before[0], &before[2], &before[3]].map(String::clone)
    );
}

#[test]
fn a_closed_window_is_forgotten_by_title_or_id_and_undo_brings_it_back() {
    let mut target = with_layout();
    let dry = ask(&mut target, "layout.forget", "plan", None, true);
    assert_eq!(dry.reply["changes"][0]["from"], "Plan");
    assert_eq!(titles(&target).len(), 4, "a dry run");
    let outcome = ask(&mut target, "layout.forget", "plan", None, false);
    assert_eq!(outcome.reply["verify"]["passed"], true, "{}", outcome.reply);
    assert_eq!(titles(&target), ["Open one", "Twin", "Twin"]);
    undo(&mut target, &outcome.done.unwrap().undo.unwrap());
    assert_eq!(titles(&target), ["Open one", "Plan", "Twin", "Twin"]);

    let twins = ask(&mut target, "layout.forget", "Twin", None, false).reply;
    assert_eq!(exit_of(&twins), Exit::Refused);
    let ids = ids(&mut target);
    let hint = twins["error"]["hint"].as_str().unwrap();
    assert!(hint.contains(&ids[2]) && hint.contains(&ids[3]), "{hint}");
    let one = ask(&mut target, "layout.forget", &ids[3], None, false).reply;
    assert_eq!(one["ok"], true, "{one}");
    assert_eq!(titles(&target), ["Open one", "Plan", "Twin"]);
}

#[test]
fn nothing_is_done_to_an_open_window() {
    let mut target = with_layout();
    let work = Some(json!("Work"));
    let moved = ask(&mut target, "layout.desktop", "Open one", work, false).reply;
    assert_eq!(exit_of(&moved), Exit::Refused);
    assert_eq!(moved["error"]["message"], HIGH_RISK);
    let gone = ask(&mut target, "layout.forget", "Open one", None, false).reply;
    assert_eq!(exit_of(&gone), Exit::Refused);
    assert_eq!(target.layout, with_layout().layout);
}

#[test]
fn a_closed_window_gets_another_desktop_by_name_or_id() {
    let mut target = with_layout();
    let outcome = ask(
        &mut target,
        "layout.desktop",
        "Plan",
        Some(json!("work")),
        false,
    );
    assert_eq!(outcome.reply["changes"][0]["from"], "Home");
    assert_eq!(outcome.reply["changes"][0]["to"], "Work");
    assert_eq!(outcome.reply["verify"]["passed"], true, "{}", outcome.reply);
    let done = outcome.done.unwrap();
    assert_eq!(done.what, "saved the desktop Work for Plan");
    let again = ask(
        &mut target,
        "layout.desktop",
        "Plan",
        Some(json!("{2}")),
        false,
    );
    assert!(again.done.is_none(), "it has that desktop already");
    undo(&mut target, &done.undo.unwrap());
    assert_eq!(target.layout, with_layout().layout);
    let wrong = ask(
        &mut target,
        "layout.desktop",
        "Plan",
        Some(json!("Garden")),
        false,
    )
    .reply;
    assert_eq!(exit_of(&wrong), Exit::Failed);
    assert!(wrong["error"]["hint"].as_str().unwrap().contains("Work"));
}

#[test]
fn a_save_is_undone_and_refused_while_the_earlier_layout_is_held() {
    let mut target = with_layout();
    let dry = ask(&mut target, "layout.save", "", None, true).reply;
    assert_eq!(dry["changes"][0]["from"], "14:05");
    let outcome = ask(&mut target, "layout.save", "", None, false);
    assert_eq!(outcome.reply["ok"], true, "{}", outcome.reply);
    assert_eq!(outcome.reply["windows"], 4);
    assert!(matches!(
        outcome.done.unwrap().undo,
        Some(Undo::Layout { .. })
    ));
    target.held = true;
    for dry_run in [true, false] {
        let reply = ask(&mut target, "layout.save", "", None, dry_run).reply;
        assert_eq!(exit_of(&reply), Exit::Refused);
    }
}

#[test]
fn without_layoutkeeper_each_one_says_how_to_turn_it_on() {
    let mut target = fake();
    for action in [
        "layout.list",
        "layout.save",
        "layout.forget",
        "layout.desktop",
    ] {
        let reply = ask(&mut target, action, "Plan", None, false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{action}");
        let hint = reply["error"]["hint"].as_str().unwrap();
        assert!(hint.contains("plugin on layout_keeper"), "{hint}");
    }
}
