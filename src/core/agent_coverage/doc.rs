//! The table of docs/agent-first-gaps.md is written from the rows.
//! `cargo test write_the_gap_table -- --ignored` writes it again.

use super::report::word;
use super::{areas, Apps, Door, MCP};

const START: &str = "<!-- coverage: made by src/core/agent_coverage, do not edit -->";
const END: &str = "<!-- coverage end -->";

fn path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/agent-first-gaps.md")
}

fn table() -> String {
    let mut text = format!("MCP: {MCP}.\n\n| Area | Action | Name | Where | App | Agents |\n");
    text.push_str("|---|---|---|---|---|---|\n");
    for area in areas() {
        for row in area.rows {
            let app = match row.apps {
                Apps::Both => "both",
                Apps::WinCraft => "WinCraft",
                Apps::Fleet => "Fleet",
            };
            let door = match row.door {
                Door::Verb(verb) => format!("`{}`", verb.replace('.', " ")),
                Door::Registry(verb) => format!("`{}`, every one", verb.replace('.', " ")),
                Door::Closed(why) => format!("closed: {why}"),
                Door::Gap => format!("**{}**", word(row.door)),
            };
            text.push_str(&format!(
                "| {} | {} | `{}` | {} | {app} | {door} |\n",
                area.name, row.what, row.name, row.place
            ));
        }
    }
    text
}

/// The file's text before, in and after the block.
fn parts(text: &str) -> (&str, &str, &str) {
    let (before, rest) = text.split_once(START).expect("the block's first comment");
    let (block, after) = rest.split_once(END).expect("the block's last comment");
    (before, block, after)
}

#[test]
fn the_gap_table_in_the_docs_is_the_one_in_the_code() {
    let text = std::fs::read_to_string(path())
        .unwrap()
        .replace("\r\n", "\n");
    assert!(
        parts(&text).1.trim() == table().trim(),
        "docs/agent-first-gaps.md is behind the table in src/core/agent_coverage. \
         Write it again: cargo test write_the_gap_table -- --ignored"
    );
}

#[test]
#[ignore = "writes docs/agent-first-gaps.md; run it by name after a change of the table"]
fn write_the_gap_table() {
    let text = std::fs::read_to_string(path()).unwrap();
    let text = text.replace("\r\n", "\n");
    let (before, _, after) = parts(&text);
    std::fs::write(path(), format!("{before}{START}\n{}{END}{after}", table())).unwrap();
}
