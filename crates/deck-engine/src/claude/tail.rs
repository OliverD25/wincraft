//! What the end of one transcript tells, for a chat the desktop app does
//! not list: a fork in a terminal, or a chat on a server whose end was sent
//! here.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::Value;

use super::turns::{Replies, Reply, Tail, Turn};
use crate::agent::{Last, SessionEnd};

/// How much of a file's end is read.
const READ_TAIL: u64 = 256 * 1024;

/// What the end of a transcript tells, kept while it does not change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub turn: Turn,
    /// The folder the chat runs in, from its records.
    pub cwd: Option<String>,
    /// The chat's title, when the transcript names one.
    pub title: Option<String>,
    /// The finished replies in the end that was sent, oldest first, in
    /// the server's clock.
    pub replies: Vec<Reply>,
}

/// Reads the end of a transcript. `whole` is false when the file was
/// longer than what was sent: its first line is then cut and is skipped.
pub fn parse_tail(bytes: &[u8], whole: bool) -> Parsed {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines();
    if !whole {
        lines.next();
    }
    let mut tail = Tail::default();
    let mut replies = Replies::default();
    let mut parsed = Parsed::default();
    for line in lines {
        tail.line(line);
        replies.line(line);
        if let Some(cwd) = string_field(line, "cwd") {
            parsed.cwd = Some(cwd);
        }
        for key in ["customTitle", "aiTitle", "summary"] {
            if let Some(title) = title_of(line, key) {
                parsed.title = Some(title);
            }
        }
    }
    parsed.turn = tail.turn();
    parsed.replies = replies.all();
    parsed
}

/// A string field of a JSON line, read only when the key is in it.
fn string_field(line: &str, key: &str) -> Option<String> {
    if !line.contains(&format!("\"{key}\":\"")) {
        return None;
    }
    let value: Value = serde_json::from_str(line).ok()?;
    let text = value.get(key)?.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// A title record (`custom-title`, `ai-title` or `summary`); never a
/// field of an ordinary message.
pub(super) fn title_of(line: &str, key: &str) -> Option<String> {
    if line.starts_with("{\"parentUuid\"") {
        return None;
    }
    let title = string_field(line, key)?;
    Some(title.chars().take(120).collect())
}

/// The end of `<session>.jsonl` in any of the project folders.
pub fn session_end(projects: &Path, session: &str) -> Option<SessionEnd> {
    let name = format!("{session}.jsonl");
    let file = std::fs::read_dir(projects)
        .ok()?
        .flatten()
        .map(|folder| folder.path().join(&name))
        .find(|path| path.is_file())?;
    let mut open = std::fs::File::open(&file).ok()?;
    let length = open.metadata().ok()?.len();
    let written = open.metadata().ok()?.modified().ok()?;
    open.seek(SeekFrom::Start(length.saturating_sub(READ_TAIL)))
        .ok()?;
    let mut bytes = Vec::new();
    open.take(READ_TAIL).read_to_end(&mut bytes).ok()?;
    let quiet_ms = written
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_millis() as u64);
    let parsed = parse_tail(&bytes, length <= READ_TAIL);
    Some(SessionEnd {
        last: Last::from(parsed.turn),
        title: parsed.title,
        quiet_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::End;

    #[test]
    fn a_session_is_found_in_any_project_folder_by_its_id() {
        let root = std::env::temp_dir().join(format!("deck-engine-tail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("other")).unwrap();
        std::fs::create_dir_all(root.join("app")).unwrap();
        let lines = concat!(
            r#"{"parentUuid":"p","isSidechain":false,"message":{"role":"assistant","content":[{"type":"text","text":"Done."}]},"type":"assistant"}"#,
            "\n",
            r#"{"type":"custom-title","customTitle":"The fork"}"#,
            "\n"
        );
        std::fs::write(root.join("app/abc.jsonl"), lines).unwrap();
        let end = session_end(&root, "abc").expect("the session");
        assert_eq!(end.last.end, End::Replied);
        assert_eq!(end.last.text.as_deref(), Some("Done."));
        assert_eq!(end.title.as_deref(), Some("The fork"));
        assert!(end.quiet_ms < 60_000);
        assert_eq!(session_end(&root, "none"), None);
        assert_eq!(session_end(&root.join("gone"), "abc"), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
