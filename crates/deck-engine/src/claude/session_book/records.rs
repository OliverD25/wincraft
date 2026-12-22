//! What one line of a transcript says for the page about its session. A
//! line can be megabytes long (a picture in a tool's result), so only the
//! short ones and the ones that matter are read as JSON.

use serde::Deserialize;
use serde_json::Value;

use crate::claude::turns::context::is_compact_summary;
use crate::claude::turns::{
    block_text, block_type, blocks, first_text, is_meta, kind_of, prefix, Kind, COMMAND_TAG,
    INTERRUPTED, QUESTION_TOOL,
};
use crate::time::timestamp_ms;

/// The tools whose result is the user's answer.
const ASKING: [&str; 2] = [QUESTION_TOOL, "ExitPlanMode"];
const RESULT_ID: &str = "\"tool_use_id\":\"";
const TIME: &str = "\"timestamp\":\"";
/// Where a record names its type, when it is not a reply.
const TYPE_WITHIN: usize = 600;
/// What the command of a skill starts with. Any other tag at the start of
/// a message is the app's, not the user's.
const SKILL_TAG: &str = "<command-message>";

#[derive(Debug, PartialEq, Eq)]
pub struct Record<'a> {
    pub at: u64,
    pub what: What<'a>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum What<'a> {
    /// The user's own message. `starts`: the agent is asked with it, which
    /// it is not by a command the app runs itself, such as `/compact`.
    Typed {
        starts: bool,
    },
    /// The user's own message, sent while the agent worked.
    Queued,
    /// The app's or another session's message to the agent.
    Note,
    /// The results of the tools with these ids.
    Results(Vec<&'a str>),
    /// The user stopped the turn.
    Stopped,
    Compacted,
    Reply(Reply),
    Other,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub ends: bool,
    pub failed: bool,
    pub calls: Vec<Call>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Call {
    pub id: String,
    pub asks: bool,
}

/// The record a line holds; None for a line that is not a record of the
/// session itself, or has no time.
pub fn read(line: &str) -> Option<Record<'_>> {
    if !line.starts_with("{\"parentUuid\"") {
        return None;
    }
    let (at, what) = match kind_of(line) {
        Some(Kind::Assistant) => {
            // A tool's input comes before the record's own time and can
            // hold a time too.
            let at = timestamp_ms(&line[line.rfind(TIME)?..]);
            (at, What::Reply(reply(line)?))
        }
        Some(Kind::User) => (timestamp_ms(line), user(line)),
        None => {
            let head = prefix(line, TYPE_WITHIN);
            if !head.contains("\"isSidechain\":false") {
                return None;
            }
            let at = timestamp_ms(&line[line.rfind(TIME)?..]);
            (at, other(head, line))
        }
    };
    Some(Record { at: at?, what })
}

#[derive(Deserialize)]
struct ReplyLine {
    message: Message,
    #[serde(rename = "isApiErrorMessage", default)]
    failed: bool,
}

#[derive(Deserialize)]
struct Message {
    #[serde(default)]
    stop_reason: Option<String>,
    #[serde(default)]
    content: Vec<Block>,
}

#[derive(Deserialize)]
struct Block {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

fn reply(line: &str) -> Option<Reply> {
    let ReplyLine { message, failed } = serde_json::from_str(line).ok()?;
    let has = |kind: &str| message.content.iter().any(|block| block.kind == kind);
    let ends = match message.stop_reason.as_deref() {
        _ if has("tool_use") => false,
        Some(reason) => reason != "tool_use",
        // Some lines name no reason; a text can end a turn, a thought not.
        None => has("text"),
    };
    let calls = message
        .content
        .into_iter()
        .filter(|block| block.kind == "tool_use")
        .filter_map(|block| {
            let name = block.name?;
            Some(Call {
                id: block.id?,
                asks: ASKING.contains(&name.as_str()),
            })
        })
        .collect();
    Some(Reply {
        ends: ends || failed,
        failed,
        calls,
    })
}

fn user(line: &str) -> What<'_> {
    if line.contains("\"type\":\"tool_result\"") {
        return What::Results(result_ids(line));
    }
    if is_compact_summary(line) {
        return What::Compacted;
    }
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return What::Other;
    };
    let all = blocks(&record);
    if all
        .iter()
        .filter_map(|block| block_text(block))
        .any(|text| text.trim_start().starts_with(INTERRUPTED))
    {
        return What::Stopped;
    }
    let text = first_text(&record);
    let empty = text.is_empty() && !all.iter().any(|b| block_type(b) == Some("image"));
    if !is_meta(&record) && !empty && is_own(record.get("origin"), text) {
        return What::Typed {
            starts: !text.starts_with(COMMAND_TAG),
        };
    }
    What::Note
}

/// Whether the user wrote the message. Newer versions name its origin.
fn is_own(origin: Option<&Value>, text: &str) -> bool {
    match origin.and_then(|origin| origin.get("kind")?.as_str()) {
        Some(kind) => kind == "human",
        None => !text.starts_with('<') || text.starts_with(SKILL_TAG),
    }
}

fn result_ids(line: &str) -> Vec<&str> {
    line.match_indices(RESULT_ID)
        .filter_map(|(at, key)| {
            let rest = &line[at + key.len()..];
            Some(&rest[..rest.find('"')?])
        })
        .collect()
}

fn other<'a>(head: &str, line: &'a str) -> What<'a> {
    if head.contains("\"type\":\"queued_command\"") && is_queued(line) {
        What::Queued
    } else {
        What::Other
    }
}

/// A message sent while the agent worked is an attachment, not a user
/// record.
fn is_queued(line: &str) -> bool {
    let Ok(record) = serde_json::from_str::<Value>(line) else {
        return false;
    };
    let Some(sent) = record.get("attachment") else {
        return false;
    };
    let is = |key: &str| sent.get(key).and_then(Value::as_bool) == Some(true);
    let text = match sent.get("prompt") {
        Some(Value::Array(list)) => list.iter().find_map(block_text),
        Some(text) => text.as_str(),
        None => None,
    };
    sent.get("commandMode").and_then(Value::as_str) == Some("prompt")
        && !is("isMeta")
        && is_own(sent.get("origin"), text.unwrap_or_default().trim_start())
}

#[cfg(test)]
mod tests;
