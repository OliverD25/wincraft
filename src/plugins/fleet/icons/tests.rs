//! The icon window's keys, which text is an emoji, and the words and plan
//! of `wincraft chats icon` and `groups icon`.

use egui::Key;

use super::cli::{self, Kind, Known};
use super::picker::{closes_on_focus_loss, Foreground, Outcome, Picker, Target};
use super::*;
use crate::plugins::fleet::store::Group;
use crate::plugins::fleet::store::Saved;

const CRAB: &str = "\u{1f980}";
const CODER: &str = "\u{1f469}\u{200d}\u{1f4bb}";
const FLAG_UA: &str = "\u{1f1fa}\u{1f1e6}";
const WAVE_DARK: &str = "\u{1f44b}\u{1f3ff}";

fn picker(own: Option<&str>) -> Picker {
    Picker::new(
        Target::Chat("local_a".into()),
        "Svitlo design",
        own.map(str::to_string),
    )
}

#[test]
fn the_grid_has_40_emoji_in_8_columns_and_each_is_one_emoji() {
    assert_eq!(GRID.len(), 40);
    assert_eq!(COLUMNS, 8);
    for emoji in GRID {
        assert_eq!(clean(emoji).as_deref(), Some(emoji), "{emoji}");
    }
}

#[test]
fn arrows_move_in_the_grid_and_stop_at_its_edges() {
    let mut window = picker(None);
    assert_eq!(window.cursor, 0);
    assert_eq!(window.key(Key::ArrowLeft), None);
    assert_eq!(window.cursor, 0);
    window.key(Key::ArrowUp);
    assert_eq!(window.cursor, 0);
    window.key(Key::ArrowRight);
    window.key(Key::ArrowDown);
    assert_eq!(window.cursor, 1 + COLUMNS);
    for _ in 0..10 {
        window.key(Key::ArrowDown);
    }
    assert_eq!(window.cursor, 1 + 4 * COLUMNS, "the last row");
    for _ in 0..10 {
        window.key(Key::ArrowRight);
    }
    assert_eq!(window.cursor, GRID.len() - 1);
    window.key(Key::ArrowUp);
    assert_eq!(window.cursor, GRID.len() - 1 - COLUMNS);
}

#[test]
fn enter_saves_the_grids_emoji_and_esc_cancels() {
    let mut window = picker(None);
    window.key(Key::ArrowRight);
    assert_eq!(window.key(Key::Enter), Some(Outcome::Save(GRID[1].into())));
    assert_eq!(picker(None).key(Key::Escape), Some(Outcome::Cancel));
    assert_eq!(picker(None).click(5), Outcome::Save(GRID[5].into()));
}

#[test]
fn a_typed_emoji_is_kept_whole_and_wins_over_the_grid() {
    for emoji in [CODER, FLAG_UA, WAVE_DARK, "1\u{fe0f}\u{20e3}"] {
        let mut window = picker(None);
        window.text(emoji);
        assert_eq!(window.typed, emoji);
        assert_eq!(window.key(Key::Enter), Some(Outcome::Save(emoji.into())));
    }
    let mut window = picker(None);
    window.text(&format!("{CODER} and more"));
    assert_eq!(window.typed, CODER, "the first emoji only");
    window.text("hello");
    assert_eq!(window.typed, CODER, "letters are not an emoji");
    window.key(Key::Backspace);
    assert_eq!(window.typed, "");
    window.text(CRAB);
    window.key(Key::ArrowRight);
    assert_eq!(window.typed, "", "an arrow goes back to the grid");
}

#[test]
fn the_window_starts_on_the_chats_own_emoji() {
    assert_eq!(picker(Some(GRID[9])).cursor, 9);
    let mut window = picker(Some(FLAG_UA));
    assert_eq!(window.typed, FLAG_UA, "not in the grid: in the box");
    assert_eq!(window.key(Key::Enter), Some(Outcome::Save(FLAG_UA.into())));
}

#[test]
fn only_an_emoji_is_an_icon() {
    for text in ["", " ", "a", "Z", "7", "#", "ab", "\u{416}"] {
        assert_eq!(clean(text), None, "{text:?}");
    }
    assert_eq!(clean(&format!(" {CRAB} ")).as_deref(), Some(CRAB));
    assert_eq!(
        clean("\u{1f6e0}\u{fe0f}x").as_deref(),
        Some("\u{1f6e0}\u{fe0f}")
    );
    assert!(hits("\u{1f6e0}\u{fe0f}", "\u{1f6e0}"));
    assert!(!hits(CRAB, " "));
}

#[test]
fn set_and_remove_change_only_that_chat_or_group() {
    let mut saved = Saved::default();
    saved.groups.push(Group {
        id: "g1".into(),
        name: "WinCraft".into(),
        ..Group::default()
    });
    set_chat(&mut saved, "a", Some(CRAB));
    set_chat(&mut saved, "b", Some("not one"));
    assert_eq!(saved.icons.len(), 1);
    set_group(&mut saved, "g1", Some(CODER));
    assert_eq!(saved.groups[0].icon.as_deref(), Some(CODER));
    assert!(saved.groups[0].keep, "a group with an emoji stays");
    set_chat(&mut saved, "a", None);
    set_group(&mut saved, "g1", None);
    assert!(saved.icons.is_empty() && saved.groups[0].icon.is_none());
}

fn words(kind: Kind, line: &[&str]) -> Result<(String, String), cli::Usage> {
    let line: Vec<String> = line.iter().map(|w| w.to_string()).collect();
    cli::words(kind, &line)
}

#[test]
fn the_cli_takes_a_name_with_spaces_then_the_emoji_and_an_empty_one_removes() {
    assert_eq!(
        words(Kind::Chat, &["Svitlo", "design", CRAB]).unwrap(),
        ("Svitlo design".to_string(), CRAB.to_string())
    );
    assert_eq!(
        words(Kind::Group, &["g1", ""]).unwrap(),
        ("g1".to_string(), String::new())
    );
    assert!(words(Kind::Chat, &[CRAB]).is_err(), "no chat");
    let (what, _) = words(Kind::Chat, &["local_a", "rocket"]).unwrap_err();
    assert!(what.contains("not an emoji"), "{what}");
}

#[test]
fn the_cli_finds_a_chat_or_group_by_id_or_name() {
    let mut saved = Saved::default();
    saved.groups.push(Group {
        id: "g1".into(),
        name: "WinCraft".into(),
        icon: Some(CRAB.into()),
        ..Group::default()
    });
    saved.icons.insert("local_a".into(), CRAB.into());
    let known = [
        Known {
            id: "local_a".into(),
            title: "Svitlo design".into(),
            is_sub: false,
            under_a_row: false,
        },
        Known {
            id: "local_b".into(),
            title: "Twin".into(),
            is_sub: false,
            under_a_row: false,
        },
        Known {
            id: "local_c".into(),
            title: "Twin".into(),
            is_sub: false,
            under_a_row: false,
        },
    ];
    let plan = cli::plan(Kind::Chat, &saved, &known, "svitlo design", CODER).unwrap();
    assert_eq!(
        (plan.id.as_str(), plan.from.as_deref(), plan.to.as_deref()),
        ("local_a", Some(CRAB), Some(CODER))
    );
    let removed = cli::plan(Kind::Chat, &saved, &known, "local_a", "").unwrap();
    assert_eq!(removed.to, None, "an empty value removes it");
    let (what, hint) = cli::plan(Kind::Chat, &saved, &known, "Twin", CRAB).unwrap_err();
    assert!(what.starts_with("2 match"), "{what}");
    assert!(hint.contains("local_b") && hint.contains("local_c"));
    assert!(cli::plan(Kind::Chat, &saved, &known, "Nobody", CRAB).is_err());

    let group = cli::plan(Kind::Group, &saved, &known, "wincraft", "").unwrap();
    assert_eq!(
        (group.id.as_str(), group.from.as_deref()),
        ("g1", Some(CRAB))
    );
    cli::set(&mut saved, Kind::Group, "g1", group.to.as_deref());
    assert_eq!(cli::read(&saved, Kind::Group, "g1"), None);
    cli::set(&mut saved, Kind::Chat, "local_b", Some(CODER));
    assert_eq!(
        cli::read(&saved, Kind::Chat, "local_b").as_deref(),
        Some(CODER)
    );
}

#[test]
fn the_cli_line_reaches_the_door_as_one_request() {
    use crate::core::agent_cli::{parse, Cli};
    let args: Vec<String> = [
        "wincraft",
        "chats",
        "icon",
        "Svitlo",
        "design",
        CRAB,
        "--dry-run",
    ]
    .iter()
    .map(|w| w.to_string())
    .collect();
    let parsed = parse(&args).expect("an agent command").expect("it parses");
    let Cli::Door(request) = parsed.cli else {
        panic!("not a door request: {:?}", parsed.cli);
    };
    assert_eq!(request.action, "chats.icon");
    assert_eq!(request.target, "Svitlo design");
    assert_eq!(request.value, Some(serde_json::json!(CRAB)));
    assert!(request.dry_run);
}

fn front(exe: &str, class: &str, title: &str) -> Foreground {
    Foreground {
        exe: exe.into(),
        class: class.into(),
        title: title.into(),
    }
}

#[test]
fn the_emoji_panel_in_front_keeps_the_window_open_and_any_other_window_closes_it() {
    let panel = front(
        "TextInputHost.exe",
        "Windows.UI.Core.CoreWindow",
        "Windows Input Experience",
    );
    assert!(!closes_on_focus_loss(Some(&panel)));
    let lower = front("textinputhost.exe", "", "");
    assert!(!closes_on_focus_loss(Some(&lower)), "any case");
    let unread = front("", "Windows.UI.Core.CoreWindow", "Windows Input Experience");
    assert!(
        !closes_on_focus_loss(Some(&unread)),
        "known by class and title when its process cannot be read"
    );
    assert!(!closes_on_focus_loss(None), "nothing in front yet: wait");
    let list = front("wincraft.exe", "Window Class", "WinCraft \u{b7} Fleet");
    assert!(
        closes_on_focus_loss(Some(&list)),
        "a click back in the list"
    );
    let other = front("Notepad.exe", "Notepad", "Untitled - Notepad");
    assert!(closes_on_focus_loss(Some(&other)));
    let store_app = front(
        "ApplicationFrameHost.exe",
        "Windows.UI.Core.CoreWindow",
        "Calculator",
    );
    assert!(closes_on_focus_loss(Some(&store_app)));
}

#[test]
fn an_input_methods_commit_and_a_paste_put_the_whole_emoji_in_the_box() {
    use egui::{Event, ImeEvent};
    let mut window = picker(None);
    assert_eq!(
        window.event(&Event::Ime(ImeEvent::Commit(CODER.into()))),
        None
    );
    assert_eq!(window.typed, CODER, "the emoji panel's emoji");
    let mut window = picker(None);
    window.event(&Event::Paste(format!("{FLAG_UA}{CRAB}")));
    assert_eq!(window.typed, FLAG_UA, "a pasted flag stays whole");
    window.event(&Event::Text(WAVE_DARK.into()));
    assert_eq!(window.typed, WAVE_DARK);
    window.event(&Event::Ime(ImeEvent::Preedit {
        text: String::new(),
        active_range_chars: None,
    }));
    assert_eq!(
        window.typed, WAVE_DARK,
        "an empty composition changes nothing"
    );
    let enter = Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    assert_eq!(window.event(&enter), Some(Outcome::Save(WAVE_DARK.into())));
}
