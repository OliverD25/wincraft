//! Every **label** in docs/ui-map.md must still be in the source, so the map
//! never names a button or menu that no longer exists.

use std::fs;
use std::path::Path;

mod ui_map_labels;
use ui_map_labels::{labels, normalize};

/// A text with the app's name in it is written `"Update {app}"` in the code
/// (`core::app`); the map says what the user sees, with the word WinCraft.
/// A text of the chat list is written with "Fleet", which WinCraft shows as
/// "WinCraft Chats" (`App::list_words`), so both names are looked for.
fn rust_files(dir: &Path, into: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            if let Ok(text) = fs::read_to_string(&path) {
                let text = normalize(&text.replace("{app}", "WinCraft"));
                into.push(
                    text.replace("Fleet's", "WinCraft Chats'")
                        .replace("Fleet", "WinCraft Chats"),
                );
                into.push(text);
            }
        }
    }
}

/// The parts of a label around its `{...}` wildcards, in order.
fn parts(label: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = label;
    while let Some(start) = rest.find('{') {
        parts.push(&rest[..start]);
        match rest[start..].find('}') {
            Some(end) => rest = &rest[start + end + 1..],
            None => return parts,
        }
    }
    parts.push(rest);
    parts
}

/// Whether the parts appear in order in one line (a label with a wildcard)
/// or anywhere in the file (a plain label).
fn found_in(source: &str, parts: &[&str]) -> bool {
    if parts.len() == 1 {
        return source.contains(parts[0]);
    }
    source.lines().any(|line| {
        let mut from = 0;
        parts
            .iter()
            .filter(|part| !part.is_empty())
            .all(|part| match line[from..].find(part) {
                Some(at) => {
                    from += at + part.len();
                    true
                }
                None => false,
            })
    })
}

#[test]
fn every_label_in_the_ui_map_is_in_the_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = fs::read_to_string(root.join("docs/ui-map.md")).expect("docs/ui-map.md");
    let mut sources = Vec::new();
    rust_files(&root.join("src"), &mut sources);
    rust_files(&root.join("crates"), &mut sources);
    assert!(!sources.is_empty(), "no .rs files under src/");

    let missing: Vec<String> = labels(&map)
        .into_iter()
        .filter(|(_, label)| {
            let parts = parts(label);
            !sources.iter().any(|source| found_in(source, &parts))
        })
        .map(|(line, label)| format!("  docs/ui-map.md:{line}: **{label}**"))
        .collect();
    assert!(
        missing.is_empty(),
        "labels in docs/ui-map.md that are not in src/ or crates/ (fix the map or the code):\n{}",
        missing.join("\n")
    );
}

#[test]
fn the_label_reader_follows_the_format_rules() {
    let found = labels("a **Plain** and **Skip me** (not ours) and **Dots...**\n**Two**");
    let texts: Vec<_> = found.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts, ["Plain", "Dots\u{2026}", "Two"]);
    assert_eq!(found[2].0, 2);
    assert_eq!(parts("Update to {version}"), ["Update to ", ""]);
    assert!(found_in(
        "format!(\"Update to {}\", x)",
        &["Update to ", ""]
    ));
    assert!(!found_in("\"Update\"", &["Update to ", ""]));
}
