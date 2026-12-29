use std::collections::BTreeSet;

use super::enums::{check_at, At};
use super::*;
use crate::core::agent_describe::{self, VERBS};
use crate::core::host::agent::command_refusal;
use crate::core::registry;
use crate::plugins::load_active_plugins;

#[path = "../../../tests/ui_map_labels/mod.rs"]
mod ui_map_labels;

const GAPS: &str = include_str!("../../../tools/agent-gaps.txt");
const LABELS: &str = include_str!("labels.txt");
const MAP: &str = include_str!("../../../docs/ui-map.md");

/// Enums with a name like an action's that hold none of a person's.
const NOT_ACTIONS: [(&str, &str); 4] = [
    // The values of a setting.
    ("src/core/config.rs", "ThemeChoice"),
    // The steps of a job.
    ("src/core/update_all.rs", "Act"),
    ("src/plugins/quick_jump/wait.rs", "Act"),
    // A filter and a board: both only look.
    ("src/ui/arrange/claude/paint.rs", "Click"),
];

fn all_rows() -> impl Iterator<Item = &'static Row> {
    areas().flat_map(|area| area.rows)
}

#[test]
fn every_row_has_its_own_name_and_a_command_that_exists() {
    let mut names = BTreeSet::new();
    for row in all_rows() {
        assert!(names.insert(row.name), "{} is in the table twice", row.name);
        if let Door::Verb(verb) | Door::Registry(verb) = row.door {
            assert!(
                VERBS.iter().any(|known| known.name == verb),
                "{}: `{verb}` is not in agent_describe::VERBS",
                row.name
            );
        }
    }
}

#[test]
fn every_verb_has_a_row() {
    for verb in &VERBS {
        assert!(
            all_rows().any(
                |row| matches!(row.door, Door::Verb(name) | Door::Registry(name) if name == verb.name)
            ),
            "`{}` has no row in core/agent_coverage. If it closes a gap, write \
             Verb(\"{}\") in place of Gap and take the name out of tools/agent-gaps.txt",
            verb.usage,
            verb.name
        );
    }
}

/// A gap that is new fails here; check.ps1 stops a longer list.
#[test]
fn the_gaps_are_the_ones_in_the_list() {
    let listed: Vec<&str> = GAPS.lines().filter(|line| !line.is_empty()).collect();
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        listed, sorted,
        "tools/agent-gaps.txt: sort it, each name once"
    );
    let listed: BTreeSet<&str> = listed.into_iter().collect();
    let gaps: BTreeSet<&str> = all_rows()
        .filter(|row| row.door == Door::Gap)
        .map(|row| row.name)
        .collect();
    let new: Vec<_> = gaps.difference(&listed).collect();
    let closed: Vec<_> = listed.difference(&gaps).collect();
    assert!(
        new.is_empty() && closed.is_empty(),
        "without a command and not in tools/agent-gaps.txt: {new:?} (build the command); \
         in the file and no gap any more: {closed:?} (take them out of the file)"
    );
}

/// The door refuses a command that wants a pick from a list, so each one
/// needs a row of its own.
#[test]
fn every_command_the_door_refuses_has_a_row_that_says_so() {
    let picks = [
        ("quick_actions.switch-audio-output", "commands.audio-output"),
        ("quick_actions.keep-awake-for", "commands.keep-awake-for"),
        ("fleet.open-terminal", "servers.terminal"),
    ];
    for entry in registry::commands(&load_active_plugins()) {
        if command_refusal(&entry).is_none() || entry.risk == crate::core::traits::Risk::High {
            continue;
        }
        let name = entry.full_name.as_str();
        let row = match name.split_once('.') {
            Some(("bitwarden", _)) => "bitwarden.secrets",
            _ => picks
                .iter()
                .find(|(command, _)| *command == name)
                .map(|(_, row)| *row)
                .unwrap_or_else(|| panic!("{name} is refused: give it a row and name it here")),
        };
        assert!(all_rows().any(|known| known.name == row), "{row}");
    }
}

/// The labels of labels.txt with their section.
fn sorted_labels() -> Vec<(&'static str, &'static str)> {
    let mut section = "";
    let mut labels = Vec::new();
    for line in LABELS.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        match line
            .strip_prefix('[')
            .and_then(|name| name.strip_suffix(']'))
        {
            Some(name) => section = name,
            None => labels.push((section, line)),
        }
    }
    labels
}

/// What the registry declares, so parity.rs proves its door.
fn registry_labels() -> BTreeSet<String> {
    let plugins = load_active_plugins();
    let commands = registry::commands(&plugins)
        .into_iter()
        .map(|entry| entry.label);
    let settings = registry::host_settings()
        .into_iter()
        .chain(registry::settings(&plugins))
        .map(|entry| entry.label);
    commands
        .chain(settings)
        .map(|label| ui_map_labels::normalize(&label))
        .collect()
}

#[test]
fn ui_map_labels_are_sorted() {
    let sorted = sorted_labels();
    let sections: BTreeSet<&'static str> = sorted.iter().map(|(section, _)| *section).collect();
    for section in sections {
        let at = match section.split_once(": ") {
            Some(("command", name)) => At::Commands(Vec::leak(vec![name])),
            Some(("setting", name)) => At::Settings(Vec::leak(vec![name])),
            _ if ["moves", "text"].contains(&section) => continue,
            _ if section == "hotkeys.change" => At::AnyOf(section),
            _ => At::Row(section),
        };
        check_at(&format!("labels.txt [{section}]"), at);
    }
    let mut known = registry_labels();
    known.extend(sorted.iter().map(|(_, label)| label.to_string()));
    let on_map = ui_map_labels::labels(MAP);
    let mut new: Vec<String> = Vec::new();
    for (_, label) in &on_map {
        if !known.contains(label) && !new.contains(label) {
            new.push(label.clone());
        }
    }
    assert!(
        new.is_empty(),
        "docs/ui-map.md has labels that src/core/agent_coverage/labels.txt does not sort. \
         A button that does something goes under its row, the rest under [moves] or [text]:\n{}",
        new.join("\n")
    );
    let gone: Vec<&str> = sorted
        .iter()
        .map(|(_, label)| *label)
        .filter(|label| !on_map.iter().any(|(_, known)| known == label))
        .collect();
    assert!(
        gone.is_empty(),
        "in labels.txt and no longer in docs/ui-map.md, take them out:\n{}",
        gone.join("\n")
    );
}

/// An enum of actions that nobody gave a `covered!` is found by its name.
#[test]
fn every_enum_named_like_an_action_is_covered() {
    let mut open = Vec::new();
    let mut folders = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let is_test = path.to_string_lossy().contains("tests");
            if is_test || path.extension().is_none_or(|ending| ending != "rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            for name in source.lines().filter_map(enum_name) {
                let is_action = ["Action", "Choice", "Click", "Pick", "Act", "Request"]
                    .iter()
                    .any(|ending| name.ends_with(ending));
                let place = path.to_string_lossy().replace('\\', "/");
                let known = NOT_ACTIONS
                    .iter()
                    .any(|(file, known)| *known == name && place.ends_with(file))
                    || source.contains(&format!(": {name} {{"));
                if is_action && !known {
                    open.push(format!("{name} in {}", path.display()));
                }
            }
        }
    }
    assert!(
        open.is_empty(),
        "give each a `covered!` (core/agent_coverage/enums.rs), or a line in NOT_ACTIONS: {open:?}"
    );
}

fn enum_name(line: &str) -> Option<&str> {
    let (before, after) = line.split_once("enum ")?;
    let is_code = before.trim().is_empty() || before.trim_start().starts_with("pub");
    is_code.then(|| after.split([' ', '<', '{']).next())?
}

#[test]
fn the_report_counts_every_row_once_and_missing_shows_only_gaps() {
    let all = report::data(&crate::WINCRAFT, false);
    let counts = &all["counts"];
    let of = |key: &str| counts[key].as_u64().unwrap();
    assert_eq!(
        of("actions"),
        of("command") + of("closed") + of("missing"),
        "{counts}"
    );
    assert_eq!(
        all["actions"].as_array().unwrap().len() as u64,
        of("actions")
    );
    assert_eq!(all["mcp"], MCP);

    let missing = report::data(&crate::WINCRAFT, true);
    let gaps = missing["actions"].as_array().unwrap();
    assert_eq!(gaps.len() as u64, of("missing"));
    assert!(gaps
        .iter()
        .all(|gap| gap["state"] == "missing" && gap["where"].as_str().is_some()));
    assert_eq!(
        missing["counts"], all["counts"],
        "--missing keeps the counts"
    );

    let shown = text(&missing).unwrap();
    assert!(shown.contains("layout.read"), "{shown}");
    assert!(!shown.contains("tabs.list"), "{shown}");
}

#[test]
fn fleet_lists_only_its_own_actions_in_its_own_words() {
    let fleet = report::data(&crate::FLEET, false).to_string();
    assert!(fleet.contains("start.copy-list") && fleet.contains("chats.read"));
    assert!(fleet.contains("fleet tabs list"));
    for word in ["WinCraft", "wincraft", "windows.close", "alette", "lugin"] {
        assert!(!fleet.contains(word), "{word}");
    }
    let wincraft = report::data(&crate::WINCRAFT, false).to_string();
    assert!(!wincraft.contains("start.copy-list"));
    assert!(!wincraft.contains("Fleet"));
}

#[test]
fn every_command_of_a_row_is_one_the_describe_map_explains() {
    let plugins = load_active_plugins();
    for (_, row) in rows_of(crate::core::app::app()) {
        if let Door::Verb(verb) | Door::Registry(verb) = row.door {
            // The pins need QuickJump, here or in the other app.
            if agent_describe::has_noun(verb) {
                assert!(agent_describe::details(&plugins, verb).is_some(), "{verb}");
            }
        }
    }
}
