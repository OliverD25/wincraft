//! The Fleet tool was called ClaudeDeck. The old name stays in records and
//! in the few places that still understand it from outside; anywhere else
//! it would come back into what people read and use.

use std::fs;
use std::path::Path;

/// What still understands the old name, or tests that. Each of these must
/// have it, so the list gets shorter by itself.
const UNDERSTAND: [&str; 7] = [
    "src/core/renamed.rs",
    "src/core/renamed/tests.rs",
    "src/core/host/tests/fleet.rs",
    "src/core/settings_index/tests.rs",
    "src/search/providers/commands.rs",
    "tests/one_name.rs",
    "tools/update-test.ps1",
];

/// Files and folders that say what was true on their day.
const RECORDS: [&str; 13] = [
    "CLAUDE.md",
    "design/",
    "docs/agent-first-gaps.md",
    "docs/agents-tasks-log/",
    "docs/my-tasks-done.md",
    "docs/my-tasks.md",
    "docs/roadmap.md",
    "docs/roadmap/stage-D1-new-name.md",
    "docs/roadmap/stage-D2-deck-engine.md",
    "docs/roadmap/stage-D9-one-name.md",
    "docs/roadmap/stage-D11-one-chat-app.md",
    "docs/test-map.md",
    "marketing/CHANGES.md",
    "marketing/posts/",
];

const TEXT: [&str; 10] = [
    "rs", "md", "ps1", "py", "json", "toml", "yml", "html", "txt", "svg",
];

fn has_old_name(text: &str) -> bool {
    let text = text.to_lowercase();
    ["claudedeck", "claude_deck", "claude-deck", "claude deck"]
        .iter()
        .any(|name| text.contains(name))
}

/// Every text file under `folder` as "path/from/the/root", with its text.
fn files(root: &Path, folder: &str, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(root.join(folder))
        .into_iter()
        .flatten()
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if folder.is_empty() {
            name.clone()
        } else {
            format!("{folder}/{name}")
        };
        if entry.path().is_dir() {
            if !["target", ".git", ".claude", "node_modules"].contains(&name.as_str()) {
                files(root, &path, found);
            }
        } else if TEXT.iter().any(|end| name.ends_with(&format!(".{end}"))) {
            let text = fs::read(entry.path()).unwrap_or_default();
            found.push((path, String::from_utf8_lossy(&text).into_owned()));
        }
    }
}

#[test]
fn the_old_name_is_only_where_it_is_still_needed() {
    let mut all = Vec::new();
    files(Path::new(env!("CARGO_MANIFEST_DIR")), "", &mut all);
    assert!(all.len() > 500, "only {} files were read", all.len());
    let old: Vec<&str> = all
        .iter()
        .filter(|(path, text)| has_old_name(path) || has_old_name(text))
        .map(|(path, _)| path.as_str())
        .collect();
    let wrong: Vec<&&str> = old
        .iter()
        .filter(|path| !UNDERSTAND.contains(path))
        .filter(|path| !RECORDS.iter().any(|record| path.starts_with(record)))
        .collect();
    assert!(
        wrong.is_empty(),
        "the tool is called Fleet; the old name is in {wrong:#?}"
    );
    for path in UNDERSTAND {
        assert!(
            old.contains(&path),
            "{path} does not need the old name any more"
        );
    }
}
