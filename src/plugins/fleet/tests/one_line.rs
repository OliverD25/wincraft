//! "One line for each chat": what a row shows, what it leaves out first,
//! and the switch itself.

use egui::{pos2, vec2, Rect};
use serde_json::{json, Value};

use super::draw_rows::line_of;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::traits::{Hotkey, WinCraftPlugin};
use crate::plugins::fleet::rows::{self, Look};
use crate::plugins::fleet::{Fleet, MarkStyle, Settings, ONE_LINE_KEY, TEXT_KEY};

const TEXT: &str = "Reading the files of the shop";

fn working() -> Chat {
    Chat {
        title: "Garden shop".into(),
        mark: Mark::Working,
        text: Some(TEXT.into()),
        jobs: 2,
        ..chat("a", None, 1)
    }
}

fn one_line() -> Settings {
    Settings {
        one_line: true,
        branch: true,
        ..Settings::default()
    }
}

fn row(chat: Chat, settings: &Settings, width: f32) -> Painted {
    let mut screen = Screen::new(ThemeChoice::Dark);
    let tokens = screen.tokens();
    let look = Look {
        tokens: &tokens,
        settings,
        now: NOW,
        clock: None,
        shares: &Default::default(),
        find: "",
        agents: &Default::default(),
    };
    let line = line_of(chat);
    let high = if settings.two_lines() {
        rows::ROW_TWO
    } else {
        rows::ROW
    };
    let rect = Rect::from_min_size(pos2(0.0, 30.0), vec2(width, high));
    let painted = screen.frame(Vec::new(), |ui| {
        rows::chat(ui.painter(), rect, &line, &look, false, false);
    });
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    for (words, at) in &painted.rects {
        assert!(rect.contains_rect(at.shrink(1.0)), "{words} at {at:?}");
    }
    painted
}

#[test]
fn the_name_the_text_and_the_branch_stand_in_one_line() {
    let painted = row(working(), &one_line(), 700.0);
    let x = |words: &str| painted.at(words).x;
    assert!(x("Garden shop") < x(TEXT) && x(TEXT) < x("main"));
    assert!(x("main") < x("2 jobs") && x("2 jobs") < x("1 min"));
}

#[test]
fn a_narrow_row_loses_the_branch_then_the_text_and_keeps_the_name() {
    let settings = one_line();
    let widths = (160..700).rev().step_by(4);
    let mut lost: Vec<&str> = Vec::new();
    for width in widths {
        let painted = row(working(), &settings, width as f32);
        // A cut text ends with "…", so its start stays a text of its own.
        let starts = |words: &str| painted.texts.iter().any(|t| t.starts_with(words));
        for (part, there) in [("branch", painted.has("main")), ("text", starts("Re"))] {
            if !there && !lost.contains(&part) {
                lost.push(part);
            }
        }
        assert!(painted.has("Garden shop"), "the whole name at {width}");
        assert!(painted.has("1 min"), "the time stays at {width}");
    }
    assert_eq!(lost, ["branch", "text"]);
}

#[test]
fn the_word_idle_is_left_out_and_the_other_status_words_stay() {
    let settings = Settings {
        mark: MarkStyle::ShapesAndWords,
        ..one_line()
    };
    let idle = |text: Option<&str>| Chat {
        mark: Mark::Idle(Age::Fresh),
        text: text.map(str::to_string),
        ..working()
    };
    let painted = row(idle(Some("The page is live.")), &settings, 700.0);
    assert!(painted.has("The page is live.") && !painted.has("Idle"));
    let last = row(idle(Some("Last: The page is live.")), &settings, 700.0);
    assert!(last.has("The page is live.") && !last.has("Last:"));
    assert!(!row(idle(None), &settings, 700.0).has("Idle"));
    assert!(row(working(), &settings, 700.0).has("Working"));
    let two_lines = Settings {
        one_line: false,
        ..settings
    };
    assert!(row(idle(None), &two_lines, 700.0).has("Idle"));
}

#[test]
fn a_server_chat_says_its_server_before_the_text() {
    let away = Chat {
        server: Some("home2".into()),
        ..working()
    };
    let painted = row(away, &one_line(), 420.0);
    let x = |words: &str| painted.at(words).x;
    assert!(x("Garden shop") < x("home2") && x("home2") < x("Reading"));
}

#[test]
fn with_no_line_of_text_the_switch_means_nothing_and_is_grey() {
    let names = Settings {
        text: false,
        ..one_line()
    };
    assert!(!names.two_lines() && !names.text_beside());
    assert!(!row(working(), &names, 700.0).has("Reading"));
    let fleet = Fleet::new();
    let grey = |text: bool| fleet.field_greyed(ONE_LINE_KEY, &json!({ TEXT_KEY: text }));
    assert!(grey(false) && !grey(true));
}

#[test]
fn it_is_off_for_a_new_user_and_has_a_field_and_a_hotkey_with_no_keys() {
    let fleet = Fleet::new();
    assert!(!Settings::default().one_line);
    assert_eq!(fleet.default_settings()[ONE_LINE_KEY], Value::Bool(false));
    assert!(Settings::read(&json!({ ONE_LINE_KEY: true })).one_line);
    let fields = fleet.settings_fields();
    let field = fields.iter().find(|field| field.key == ONE_LINE_KEY);
    assert_eq!(field.expect("a field").label, "One line for each chat");
    let hotkeys = fleet.hotkey_actions();
    let action = hotkeys.iter().find(|action| action.name == "one_line");
    assert_eq!(action.expect("a hotkey").default, Hotkey::NONE);
}
