use super::*;
use crate::core::traits::FieldKind;
use crate::core::ui_bridge::{FieldInfo, HotkeyInfo};

fn field(key: &str, label: &str, help: &str, group: Option<&str>) -> FieldInfo {
    FieldInfo {
        key: key.to_string(),
        label: label.to_string(),
        help: help.to_string(),
        kind: FieldKind::Toggle,
        value: serde_json::Value::Null,
        group: group.map(str::to_string),
        sketches: &[],
        greyed: false,
    }
}

fn deck() -> PluginInfo {
    PluginInfo {
        id: "claude_deck".to_string(),
        name: "Fleet".to_string(),
        fields: vec![
            field("animate", "Animate cards", "Cards slide in.", Some("View")),
            field("sound", "Play a sound", "When a chat waits for you.", None),
            field(
                "quiet",
                "Quiet hours",
                "No sound while a theme is dark.",
                None,
            ),
        ],
        hotkeys: vec![HotkeyInfo {
            action: "open".to_string(),
            label: "Open Fleet".to_string(),
            binding: "Win+Alt+C".to_string(),
            default_binding: "Win+Alt+C".to_string(),
            registered: true,
        }],
        ..PluginInfo::default()
    }
}

fn labels(hits: &[Hit]) -> Vec<String> {
    hits.iter().map(|hit| hit.entry.label.clone()).collect()
}

#[test]
fn every_field_and_hotkey_of_a_plugin_is_in_the_index_with_its_place() {
    let all = build(&[deck()], &[]);
    let animate = all.iter().find(|e| e.key == "claude_deck.animate").unwrap();
    assert_eq!(animate.at, "Fleet \u{203a} View");
    assert_eq!(animate.place, Place::Plugin("claude_deck".to_string()));
    assert_eq!(animate.anchor, "animate");
    assert_eq!(animate.kind, Kind::Setting);
    let sound = all.iter().find(|e| e.key == "claude_deck.sound").unwrap();
    assert_eq!(sound.at, "Fleet");
    let open = all.iter().find(|e| e.key == "claude_deck.open").unwrap();
    assert_eq!(open.kind, Kind::Hotkey);
    assert_eq!(open.at, "Fleet \u{203a} Hotkeys");
    assert_eq!(open.anchor, "claude_deck.open");
    assert_eq!(all.len(), HOST_ROWS.len() + 4);
}

#[test]
fn a_renamed_plugins_rows_are_still_found_by_its_old_name() {
    let mut renamed = deck();
    renamed.former_name = "ClaudeDeck claude deck".to_string();
    let all = build(&[renamed], &[]);
    for text in ["claudedeck", "claude deck"] {
        let hits = find(&all, text);
        assert_eq!(hits.len(), 4, "{text}");
        assert!(hits.iter().all(|hit| hit.strong), "{text}");
    }
    assert_eq!(labels(&find(&all, "claudedeck sound")), ["Play a sound"]);
    assert_eq!(all.last().unwrap().at, "Fleet \u{203a} Hotkeys");
}

#[test]
fn the_hotkeys_page_rows_open_on_the_hotkeys_page() {
    let shortcut = ShortcutInfo {
        id: "wincraft.open-settings".to_string(),
        command: None,
        group: "WinCraft".to_string(),
        plugin: None,
        category: String::new(),
        icon: None,
        label: "Open settings".to_string(),
        description: String::new(),
        binding: String::new(),
        default_binding: String::new(),
        registered: true,
        one_press: false,
    };
    let all = build(&[], &[shortcut]);
    let entry = all.last().unwrap();
    assert_eq!(entry.place, Place::Hotkeys);
    assert_eq!(entry.at, "Hotkeys");
    assert_eq!(entry.id(), "hotkeys/wincraft.open-settings");
}

#[test]
fn a_match_in_the_name_ranks_above_one_in_the_help_text() {
    let all = build(&[deck()], &[]);
    // "theme" is the name of a Themes row and only in the help of Quiet hours.
    let hits = find(&all, "theme");
    let names = labels(&hits);
    let theme = names.iter().position(|l| l == "Theme").unwrap();
    let quiet = names.iter().position(|l| l == "Quiet hours").unwrap();
    assert!(theme < quiet, "{names:?}");
    assert_eq!(hits[quiet].tier, Tier::Help);
    assert_eq!(hits[theme].tier, Tier::Name);
}

#[test]
fn words_match_in_any_order_and_letters_in_order() {
    let all = build(&[deck()], &[]);
    assert_eq!(labels(&find(&all, "sound play"))[0], "Play a sound");
    assert_eq!(labels(&find(&all, "plsnd"))[0], "Play a sound");
    // Letters out of order are no match in the name.
    assert!(find(&all, "dnslp")
        .iter()
        .all(|hit| hit.entry.label != "Play a sound"));
}

#[test]
fn the_plugin_and_section_names_find_their_rows() {
    let all = build(&[deck()], &[]);
    // "fleet view" is also scattered through some host row's name.
    let mut hits = find(&all, "fleet view");
    hits.retain(|hit| hit.strong);
    assert_eq!(labels(&hits)[0], "Animate cards");
    assert_eq!(hits[0].tier, Tier::Place);
}

#[test]
fn empty_text_finds_nothing_and_scattered_letters_are_not_strong() {
    let all = build(&[deck()], &[]);
    assert!(find(&all, "  ").is_empty());
    let hits = find(&all, "pas");
    let play = hits
        .iter()
        .find(|hit| hit.entry.label == "Play a sound")
        .unwrap();
    assert!(!play.strong);
    assert!(find(&all, "sound")[0].strong);
}

#[test]
fn every_entry_id_is_unique() {
    let all = build(&[deck()], &[]);
    let mut ids: Vec<String> = all.iter().map(Entry::id).collect();
    ids.sort();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

/// The page files each table row may live in.
fn sources(page: Page) -> Vec<&'static str> {
    match page {
        Page::General => vec![
            include_str!("../../ui/settings/general.rs"),
            include_str!("../../ui/settings/path_row.rs"),
        ],
        Page::Themes => vec![include_str!("../../ui/settings/themes.rs")],
        Page::Layout => vec![include_str!("../../ui/settings/layout.rs")],
        Page::Bookmarks => vec![include_str!("../../ui/settings/bookmarks.rs")],
        Page::Store => vec![include_str!("../../ui/settings/store.rs")],
        Page::About => vec![include_str!("../../ui/settings/about.rs")],
        Page::Plugins | Page::Shortcuts => Vec::new(),
    }
}

/// The source without its tests, which draw rows of their own.
fn drawn(source: &str) -> &str {
    source.split("#[cfg(test)]").next().unwrap_or(source)
}

#[test]
fn every_host_row_label_and_anchor_is_drawn_on_its_page() {
    let mut wrong = Vec::new();
    for row in HOST_ROWS {
        let files = sources(row.page);
        let has = |text: &str| {
            files
                .iter()
                .any(|f| drawn(f).contains(&format!("\"{text}\"")))
        };
        if !has(row.label) {
            wrong.push(format!("label \"{}\" not on {:?}", row.label, row.page));
        }
        if !row.anchor.is_empty() && !has(row.anchor) {
            wrong.push(format!("anchor \"{}\" not on {:?}", row.anchor, row.page));
        }
        if !row.section.is_empty() && !has(row.section) {
            wrong.push(format!("section \"{}\" not on {:?}", row.section, row.page));
        }
    }
    assert!(
        wrong.is_empty(),
        "host_rows.rs is out of date:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_row_a_host_page_draws_is_in_the_table() {
    const OPEN: &str = "RowText::new(\"";
    let mut missing = Vec::new();
    for page in [
        Page::General,
        Page::Themes,
        Page::Layout,
        Page::Bookmarks,
        Page::Store,
        Page::About,
    ] {
        for file in sources(page) {
            let source = drawn(file).replace("RowText::new(&app().words(", "RowText::new(");
            let mut rest = source.as_str();
            while let Some(at) = rest.find(OPEN) {
                rest = &rest[at + OPEN.len()..];
                let label = &rest[..rest.find('"').unwrap_or(0)];
                let known = HOST_ROWS
                    .iter()
                    .any(|row| row.page == page && row.label == label);
                if !known {
                    missing.push(format!("{page:?}: \"{label}\""));
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "rows drawn on a host page but missing from settings_index/host_rows.rs:\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_agent_keys_of_host_rows_are_real_door_names() {
    let door: Vec<String> = crate::core::registry::host_settings()
        .into_iter()
        .map(|entry| entry.full_name)
        .collect();
    for row in HOST_ROWS.iter().filter(|row| row.kind == Kind::Setting) {
        assert!(door.contains(&row.key.to_string()), "{}", row.key);
    }
}
