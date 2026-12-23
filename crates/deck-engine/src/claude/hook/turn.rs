//! The turn that just ended, read from the end of the chat's transcript,
//! and whether its last reply asks the user something.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::Value;

use super::QUESTION_TOOL;
use crate::agent::hook::last_paragraph_asks;

/// Only this much of the transcript's end is read: a turn is far shorter,
/// and a long chat's transcript can be many megabytes.
const TAIL_BYTES: u64 = 400_000;

/// Whether a `user` entry is the user's own message, which starts a turn.
/// Tool results, Stop hook feedback, meta and system entries come in the
/// middle of a turn and do not start one.
pub fn is_user_prompt(entry: &Value, content: Option<&Value>) -> bool {
    if entry.get("isCompactSummary").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    if let Some(origin) = entry.get("origin").and_then(Value::as_object) {
        return origin.get("kind").and_then(Value::as_str) == Some("human");
    }
    if entry.get("isMeta").and_then(Value::as_bool) == Some(true)
        || entry.get("promptSource").and_then(Value::as_str) == Some("system")
    {
        return false;
    }
    !content.and_then(Value::as_array).is_some_and(|blocks| {
        blocks
            .iter()
            .all(|block| block.get("type").and_then(Value::as_str) == Some("tool_result"))
    })
}

/// Whether this entry is a message the user typed while the turn ran.
fn is_typed_meanwhile(entry: &Value) -> bool {
    let Some(sent) = entry.get("attachment") else {
        return false;
    };
    let word = |key: &str| sent.get(key).and_then(Value::as_str);
    let from = sent.get("origin").and_then(|origin| origin.get("kind"));
    word("type") == Some("queued_command")
        && word("commandMode") == Some("prompt")
        && from.is_none_or(|kind| kind.as_str() == Some("human"))
}

/// The tool calls whose results are in this entry.
fn results(content: Option<&Value>) -> impl Iterator<Item = &str> {
    let blocks = content.and_then(Value::as_array).into_iter().flatten();
    blocks.filter_map(|block| block.get("tool_use_id").and_then(Value::as_str))
}

/// The last reply text of the turn in these transcript lines, and the
/// question of the app's next-step box (a `wrap_up` tool call's `ask`).
///
/// Only what came after the user's last word counts: their message, or
/// their answer to a question card. A box from before it is answered too: a
/// turn that asked in the box, asked again with a card (a Stop hook can make
/// it do so) and got the answer asks nothing any more.
pub fn turn_of(lines: &str) -> (String, String) {
    let (mut text, mut ask) = (String::new(), String::new());
    let mut done: Vec<String> = Vec::new();
    for line in lines.lines().rev() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let content = entry.get("message").and_then(|m| m.get("content"));
        match entry.get("type").and_then(Value::as_str) {
            Some("user") if is_user_prompt(&entry, content) => break,
            Some("user") => {
                done.extend(results(content).map(str::to_string));
                continue;
            }
            Some("attachment") if is_typed_meanwhile(&entry) => break,
            Some("assistant") => {}
            _ => continue,
        }
        let Some(blocks) = content.and_then(Value::as_array) else {
            continue;
        };
        for block in blocks.iter().rev() {
            let kind = block.get("type").and_then(Value::as_str);
            if kind == Some("text") && text.is_empty() {
                text = block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
            }
            let name = block
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let id = block.get("id").and_then(Value::as_str);
            if name == QUESTION_TOOL && id.is_some_and(|id| done.iter().any(|done| done == id)) {
                return (text, ask);
            }
            if kind == Some("tool_use") && name.ends_with("wrap_up") && ask.is_empty() {
                ask = block
                    .get("input")
                    .and_then(|input| input.get("ask"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
            }
        }
    }
    (text, ask)
}

/// `turn_of` the transcript file's end. Empty when it cannot be read.
pub fn last_turn(path: &Path) -> (String, String) {
    let Ok(mut file) = std::fs::File::open(path) else {
        return Default::default();
    };
    let length = file.metadata().map(|m| m.len()).unwrap_or(0);
    if file
        .seek(SeekFrom::Start(length.saturating_sub(TAIL_BYTES)))
        .is_err()
    {
        return Default::default();
    }
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return Default::default();
    }
    turn_of(&String::from_utf8_lossy(&bytes))
}

/// Whether a finished turn leaves the user a question: the app's next-step
/// box asks one, or the last paragraph of the reply ends with "?".
pub fn reply_asks(text: &str, ask: &str) -> bool {
    !ask.trim().is_empty() || last_paragraph_asks(text)
}

#[cfg(test)]
pub mod tests;
