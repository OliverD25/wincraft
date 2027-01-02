//! The table against the source: each `Key::X` in a file of Fleet must stand
//! in the table, in one of the places that file has the keys of. A new file
//! that handles keys must be added here, to `PLACES` or, with the reason, to
//! `OTHERS`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::table::{Place, TABLE};

/// The files with keys of the window, and the places they are for.
const PLACES: &[(&str, &[Place])] = &[
    ("answer/form.rs", &[Place::Answer]),
    ("answer/panel.rs", &[Place::Answer]),
    ("answer/tab.rs", &[Place::Answer]),
    ("chat_tabs/keys.rs", &[Place::OpenTabs]),
    (
        "enter.rs",
        &[
            Place::List,
            Place::Subs,
            Place::Search,
            Place::ProjectsTab,
            Place::StatsPage,
            Place::SessionsPage,
            Place::RoadmapPage,
        ],
    ),
    ("family/keys.rs", &[Place::SessionsPage]),
    ("find.rs", &[Place::Everywhere, Place::Search]),
    ("find/draw.rs", &[Place::Search]),
    ("full_screen.rs", &[Place::Everywhere]),
    ("inbox/keys.rs", &[Place::InboxTab]),
    (
        "keys.rs",
        &[Place::Everywhere, Place::List, Place::ProjectsTab],
    ),
    ("news/keys.rs", &[Place::Everywhere, Place::OpenTabs]),
    ("next_wait.rs", &[Place::Everywhere]),
    ("overlay/mod.rs", &[Place::Everywhere]),
    ("page/keys.rs", &[Place::Everywhere, Place::StatsPage]),
    ("page/walk/keys.rs", &[Place::TasksPage, Place::Task]),
    ("parts.rs", &[Place::Everywhere]),
    ("projects/page.rs", &[Place::Everywhere, Place::StatsPage]),
    ("roadmap/keys.rs", &[Place::RoadmapPage]),
    ("select.rs", &[Place::List]),
    (
        "servers/tab/keys.rs",
        &[Place::Everywhere, Place::ServersTab],
    ),
    ("sizes/mod.rs", &[Place::Everywhere]),
    ("subs/fold.rs", &[Place::List, Place::Subs]),
    ("subs/keys.rs", &[Place::Subs]),
    ("subs/mod.rs", &[Place::List]),
    ("subs/view.rs", &[Place::Everywhere]),
    ("stats/mod.rs", &[Place::StatsTab]),
    ("tab_keys.rs", &[Place::Everywhere]),
    ("tasks/keys.rs", &[Place::Everywhere, Place::TasksTab]),
];

/// The files whose keys are not in the table, and why.
const OTHERS: &[(&str, &str)] = &[
    (
        "copy/page.rs",
        "the page of the first start, before the list",
    ),
    (
        "icons/picker.rs",
        "the choice of an icon, a window of its own",
    ),
    (
        "jump/mod.rs",
        "the box of Ctrl+P names its keys in its last line",
    ),
    ("key_list/mod.rs", "this box, the same"),
    (
        "list.rs",
        "the field of a new name: Enter saves, Esc leaves it",
    ),
    ("list/drag.rs", "a drag: Esc ends it"),
    ("measure/script.rs", "presses keys to measure them"),
    ("menu_keys.rs", "a menu: the arrows and Enter"),
    ("note.rs", "the field of a note: Enter saves, Esc leaves it"),
    ("page/select/mod.rs", "marked text: Esc takes the mark away"),
    ("page/walk/note.rs", "the field of a note on a step"),
    ("quick.rs", "a menu: Esc closes it"),
    ("quick_view.rs", "a menu: Right opens the menu beside it"),
    ("side_menu.rs", "a menu: Left goes back, Esc closes it"),
];

/// Keys of the files in `PLACES` that need no line, and why.
const KEYS: &[(&str, &str, &str)] = &[
    ("answer/form.rs", "Backspace", "edits the typed words"),
    ("chat_tabs/keys.rs", "Escape", "leaves the list of Ctrl+Tab"),
    (
        "overlay/mod.rs",
        "Escape",
        "closes a box, as its last line says",
    ),
    ("overlay/mod.rs", "Enter", "a box names it in its last line"),
    ("overlay/mod.rs", "Home", "moves in a box"),
    ("overlay/mod.rs", "End", "moves in a box"),
];

/// The names egui has for the keys of an entry.
fn names(keys: &[&str]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for key in keys {
        // "Ctrl++": the key is the last plus.
        let last = match key.strip_suffix('+') {
            Some(_) => "+",
            None => key.rsplit('+').next().unwrap_or(key),
        };
        let mut add = |name: &str| names.insert(name.to_string());
        match last {
            "\u{2191}" => add("ArrowUp"),
            "\u{2193}" => add("ArrowDown"),
            "\u{2190}" => add("ArrowLeft"),
            "\u{2192}" => add("ArrowRight"),
            "PgUp" => add("PageUp"),
            "PgDn" => add("PageDown"),
            "Esc" => add("Escape"),
            "Alt" => add("AltLeft") | add("AltRight"),
            "Ctrl" => add("ControlLeft") | add("ControlRight"),
            "," => add("Comma"),
            "+" => add("Plus") | add("Equals"),
            "\u{2212}" => add("Minus"),
            digits if digits.starts_with(|at: char| at.is_ascii_digit()) => {
                let mut ends = digits.split('\u{2013}').map(|end| end.parse::<u8>());
                let from = ends.next().and_then(Result::ok).expect("a digit");
                let to = ends.next().and_then(Result::ok).unwrap_or(from);
                (from..=to).fold(false, |_, digit| add(&format!("Num{digit}")))
            }
            name => add(name),
        };
    }
    names
}

fn of_places(places: &[Place]) -> BTreeSet<String> {
    let entries = TABLE.iter().filter(|entry| places.contains(&entry.place));
    entries.flat_map(|entry| names(entry.keys)).collect()
}

/// The keys each file of Fleet names, by the file's path. Tests are left out.
fn handled() -> BTreeMap<String, BTreeSet<String>> {
    fn walk(at: &Path, root: &Path, all: &mut BTreeMap<String, BTreeSet<String>>) {
        for file in std::fs::read_dir(at).expect("a folder").flatten() {
            let (path, name) = (file.path(), file.file_name());
            let name = name.to_string_lossy().into_owned();
            if path.is_dir() && name != "tests" {
                walk(&path, root, all);
            }
            if !name.ends_with(".rs") || name.ends_with("tests.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("a source file");
            let source = source.split("#[cfg(test)]\nmod tests {").next();
            let keys = keys_in(source.unwrap_or_default());
            if !keys.is_empty() {
                let path = path.strip_prefix(root).expect("under Fleet");
                all.insert(path.to_string_lossy().replace('\\', "/"), keys);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/plugins/fleet");
    let mut all = BTreeMap::new();
    walk(&root, &root, &mut all);
    all
}

/// Every `Key::X` that is a key of egui.
fn keys_in(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (at, _) in source.match_indices("Key::") {
        let before = source[..at].chars().next_back();
        if before.is_some_and(|before| before.is_alphanumeric() || before == '_') {
            continue;
        }
        let name = source[at + "Key::".len()..].chars();
        let name: String = name.take_while(|letter| letter.is_alphanumeric()).collect();
        if egui::Key::ALL.iter().any(|key| format!("{key:?}") == name) {
            found.insert(name);
        }
    }
    found
}

#[test]
fn every_key_that_is_handled_stands_in_the_table() {
    let mut wrong = Vec::new();
    for (file, keys) in handled() {
        if OTHERS.iter().any(|(other, _)| *other == file) {
            continue;
        }
        let places = PLACES.iter().find(|(one, _)| *one == file);
        let Some((_, places)) = places else {
            wrong.push(format!("{file} is not in PLACES or OTHERS: {keys:?}"));
            continue;
        };
        let listed = of_places(places);
        let excused = |key: &String| {
            let mut all = KEYS.iter();
            all.any(|(one, name, _)| *one == file && name == key)
        };
        let missing = keys.iter().filter(|key| !listed.contains(*key));
        for key in missing.filter(|key| !excused(key)) {
            wrong.push(format!("{file}: {key} has no line for {places:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The other way round: a line whose key no file handles is old.
#[test]
fn every_line_of_the_table_has_a_key_that_is_handled() {
    let handled = handled();
    let mut wrong = Vec::new();
    for entry in TABLE {
        // Fleet's own keyboard hook takes these (`monitor_keys`).
        if entry.keys[0].starts_with("Win+") {
            continue;
        }
        // Windows tells of these as of hotkeys (`switcher::walk`).
        if entry.place == Place::Outside {
            continue;
        }
        let files = PLACES.iter().filter(|(_, at)| at.contains(&entry.place));
        // What all pages have, and the menu key, are read in shared places.
        let shared = ["page/keys.rs", "keys.rs"];
        let files = files.map(|(file, _)| *file).chain(shared);
        let keys: BTreeSet<&String> = files
            .filter_map(|file| handled.get(file))
            .flatten()
            .collect();
        // The card reads the digits as Windows key codes, not as egui's.
        if entry.place == Place::Answer && entry.keys == ["1\u{2013}9"] {
            continue;
        }
        for name in names(entry.keys) {
            // Ctrl+C comes to egui as the command to copy, and Equals and
            // Plus are one key.
            if !keys.contains(&name) && entry.keys != ["Ctrl+C"] {
                wrong.push(format!("{:?} {:?}: {name}", entry.place, entry.keys));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_files_named_here_are_there() {
    let handled = handled();
    let files = PLACES.iter().map(|(file, _)| file);
    for file in files.chain(OTHERS.iter().map(|(file, _)| file)) {
        assert!(handled.contains_key(*file), "{file} handles no key");
    }
}
