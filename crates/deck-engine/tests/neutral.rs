//! The engine's one rule, checked in its source: no Windows code, and no
//! agent tool's name outside that tool's adapter. It also reads no
//! environment variable: the app says where the files are.

use std::fs;
use std::path::{Path, PathBuf};

/// The adapters: a tool's name may stand in its own module.
const ADAPTERS: [&str; 2] = ["claude", "codex"];
/// The agent tools' names, in small letters.
const AGENTS: [&str; 2] = ["claude", "codex"];
/// What only Windows code needs.
const WINDOWS: [&str; 3] = ["windows_sys", "windows-sys", "os::windows"];

/// How a program reads its environment.
const ENVIRONMENT: [&str; 1] = ["env::var"];

/// The lines that may name an agent: file, line, and why.
const ALLOWED: [(&str, &str, &str); 3] = [
    ("lib.rs", "pub mod claude;", "the crate lists its adapters"),
    ("lib.rs", "pub mod codex;", "the crate lists its adapters"),
    (
        "chats.rs",
        "pub const BARE_AGENT: &str = crate::claude::AGENT;",
        "the saved lists hold this agent's chats by their bare ids",
    ),
];

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a source folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
}

/// Each source file as its path under `src/`, with forward slashes, and its
/// text.
fn sources() -> Vec<(String, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    files
        .iter()
        .map(|path| {
            let name = path.strip_prefix(&src).expect("under src");
            let name = name.to_string_lossy().replace('\\', "/");
            (name, fs::read_to_string(path).expect("a source file"))
        })
        .collect()
}

fn in_adapter(file: &str) -> bool {
    let first = file.split('/').next().unwrap_or(file);
    ADAPTERS.contains(&first.trim_end_matches(".rs"))
}

/// The lines of `text` with one of `words`, as "file:line: text".
fn hits(file: &str, text: &str, words: &[&str]) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            let line = line.to_lowercase();
            words.iter().any(|word| line.contains(word))
        })
        .filter(|(_, line)| {
            !ALLOWED
                .iter()
                .any(|(allowed, exact, _)| *allowed == file && *exact == line.trim())
        })
        .map(|(at, line)| format!("src/{file}:{}: {}", at + 1, line.trim()))
        .collect()
}

#[test]
fn no_agent_tool_is_named_outside_its_adapter() {
    let sources = sources();
    assert!(sources.iter().any(|(file, _)| in_adapter(file)));
    let found: Vec<String> = sources
        .iter()
        .filter(|(file, _)| !in_adapter(file))
        .flat_map(|(file, text)| hits(file, text, &AGENTS))
        .collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn there_is_no_windows_code() {
    let found: Vec<String> = sources()
        .iter()
        .flat_map(|(file, text)| hits(file, text, &WINDOWS))
        .collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let manifest = fs::read_to_string(manifest).expect("Cargo.toml");
    assert!(hits("Cargo.toml", &manifest, &WINDOWS).is_empty());
}

#[test]
fn it_reads_no_environment_variable() {
    let found: Vec<String> = sources()
        .iter()
        .flat_map(|(file, text)| hits(file, text, &ENVIRONMENT))
        .collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn every_allowed_line_is_still_there() {
    let sources = sources();
    for (file, exact, why) in ALLOWED {
        assert!(
            sources
                .iter()
                .any(|(name, text)| name == file && text.lines().any(|line| line.trim() == exact)),
            "{file} no longer has the line {exact:?} ({why}): take it off the list"
        );
    }
}

#[test]
fn the_scan_finds_a_name_in_any_letters() {
    let text = "fn a() {}\n// As a CLAUDE hook does\nuse windows_sys::X;\npub mod claude;\n";
    assert_eq!(
        hits("a.rs", text, &AGENTS),
        [
            "src/a.rs:2: // As a CLAUDE hook does",
            "src/a.rs:4: pub mod claude;"
        ]
    );
    assert_eq!(hits("lib.rs", "pub mod claude;", &AGENTS).len(), 0);
    assert_eq!(
        hits("a.rs", text, &WINDOWS),
        ["src/a.rs:3: use windows_sys::X;"]
    );
    assert!(in_adapter("claude.rs") && in_adapter("claude/turns/words.rs"));
    assert!(!in_adapter("list/claude.rs"));
}
