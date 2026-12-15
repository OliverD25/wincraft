//! How a Claude Code chat's last turn ended, and the last thing Claude
//! said in it, for ClaudeDeck's statuses and its line of text. Read from
//! the same transcript as the background jobs (`claude_jobs`), in the same
//! pass, so nothing is read twice.
//!
//! What was learned from real transcripts (2026-11-12):
//! - Records of the chat itself start with `{"parentUuid"` and have
//!   `"isSidechain":false` near the start. A user record names its type
//!   near the start; an assistant record names it near the end.
//! - The user's stop writes a user record whose text starts with
//!   `[Request interrupted by user` (16 of about 150 recent transcripts
//!   ended that way).
//! - A failed request writes an assistant record with
//!   `"isApiErrorMessage":true` and the model `<synthetic>`; its text is
//!   the error the app shows.
//! - A question card is an assistant `tool_use` named `AskUserQuestion`.
//!
//! Only Claude's visible text and a tool's name are kept: never a tool's
//! input (except the question of a question card, which the chat shows,
//! and a foreground shell command that runs ssh, for ClaudeDeck's "Waits
//! on <server>"), a tool's result, or a file. The text is cleaned by
//! `words::clean`.

use std::collections::VecDeque;

use serde_json::Value;

pub(crate) mod context;
mod replies;
pub(crate) mod ssh;
pub(crate) mod words;
pub use context::Context;
pub use replies::{Replies, Reply};
pub use words::{first_sentence, last_question};

/// The full text is cut to this many characters.
pub const TEXT_CAP: usize = 600;
/// How many of the chat's last records are kept, newest last.
const KEEP: usize = 8;
/// Where a user record names its type, and an assistant record.
const USER_TYPE_WITHIN: usize = 600;
const ASSISTANT_TYPE_WITHIN: usize = 3000;
/// A record longer than this is not kept as the last text: such a record
/// is a tool's big input, not words to show.
const MOST_TEXT_LINE: usize = 512 * 1024;

const INTERRUPTED: &str = "[Request interrupted by user";
const QUESTION_TOOL: &str = "AskUserQuestion";
/// The tools that run a shell command.
const SHELL_TOOLS: [&str; 2] = ["Bash", "PowerShell"];
/// How much of an ssh command is kept to show.
pub const COMMAND_CAP: usize = 120;

/// How the chat's last record leaves the turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// Nothing read yet, or no record of a known shape.
    #[default]
    Unknown,
    /// The user sent a message; Claude has not answered yet.
    UserMessage,
    /// Claude answered with text and called no tool.
    Replied,
    /// Claude called a tool whose result has not come back.
    ToolCalled,
    /// A tool's result came back; Claude goes on.
    ToolDone,
    /// The user stopped the turn.
    Interrupted,
    /// The request failed (an API error).
    Failed,
}

/// What ClaudeDeck needs of the last turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub end: End,
    /// The last text Claude showed, cleaned, at most `TEXT_CAP` characters.
    pub text: Option<String>,
    /// The question of a question card that waits for its answer.
    pub question: Option<String>,
    /// The tool Claude called last, while its result has not come back.
    pub tool: Option<String>,
    /// That tool runs ssh in the foreground: where to, and since when.
    pub ssh: Option<SshCall>,
    /// How full the chat's context is.
    pub context: Context,
    /// When the chat's newest record was written, in Unix ms. Records the
    /// status passes over (a command's output, the summary of `/compact`)
    /// count here.
    pub newest_at: Option<u64>,
    /// When the app took the last prompt (a `dequeue` record), while no
    /// record of the chat followed it.
    pub taken_at: Option<u64>,
}

impl Turn {
    /// What the status needs from this turn.
    pub fn transcript(&self) -> crate::core::claude_sessions::Transcript {
        crate::core::claude_sessions::Transcript {
            ended: self.ended_at(),
            taken: self.taken_at,
            newest: self.newest_at,
            now: None,
        }
    }

    /// When the turn ended: the newest record's time, when the last record
    /// closes the turn (a reply, the user's stop, a failed request).
    pub fn ended_at(&self) -> Option<u64> {
        matches!(self.end, End::Replied | End::Interrupted | End::Failed)
            .then_some(self.newest_at)
            .flatten()
    }
}

/// A shell command that runs ssh and that the chat waits on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SshCall {
    /// The hosts it runs ssh to, as written, in order.
    pub hosts: Vec<String>,
    /// The command, cleaned, at most `COMMAND_CAP` characters.
    pub command: String,
    /// When Claude called it, in Unix ms.
    pub at: Option<u64>,
}

/// The chat's last records, kept while the transcript is read. Only the
/// raw lines are kept; they are read as JSON when the turn is asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tail {
    recent: VecDeque<String>,
    /// The newest assistant record that holds text.
    text_line: Option<String>,
    context: Context,
    newest_at: Option<u64>,
    taken_at: Option<u64>,
}

impl Tail {
    /// Looks at one line of the transcript.
    pub fn line(&mut self, line: &str) {
        if line.starts_with(TAKEN) {
            self.taken_at = crate::core::claude_jobs::timestamp_ms(line);
            return;
        }
        if line.starts_with("{\"parentUuid\"") {
            self.taken_at = None;
        }
        let Some(kind) = kind_of(line) else {
            return;
        };
        match kind {
            Kind::Assistant => self.context.assistant(line),
            Kind::User => self.context.user(line),
        }
        if let Some(at) = crate::core::claude_jobs::timestamp_ms(line) {
            self.newest_at = Some(self.newest_at.map_or(at, |was| was.max(at)));
        }
        if kind == Kind::Assistant
            && line.len() <= MOST_TEXT_LINE
            && line.contains("\"type\":\"text\"")
        {
            self.text_line = Some(line.to_string());
        }
        if self.recent.len() == KEEP {
            self.recent.pop_front();
        }
        let kept = if line.len() <= MOST_TEXT_LINE {
            line.to_string()
        } else {
            stand_in(kind, line)
        };
        self.recent.push_back(kept);
    }

    pub fn reset(&mut self) {
        *self = Tail::default();
    }

    /// No line of the transcript was seen yet.
    pub fn is_empty(&self) -> bool {
        *self == Tail::default()
    }

    /// The last turn, as far as the kept lines tell.
    pub fn turn(&self) -> Turn {
        let mut turn = Turn {
            context: self.context,
            newest_at: self.newest_at,
            taken_at: self.taken_at,
            ..Turn::default()
        };
        let last = last_of_chat(
            self.recent
                .iter()
                .rev()
                .filter_map(|line| Some((line, serde_json::from_str::<Value>(line).ok()?))),
        );
        let (last_line, last) = match last {
            Some((line, record)) => (Some(line), Some(record)),
            None => (None, None),
        };
        if let Some(record) = &last {
            turn.end = end_of(record);
            if turn.end == End::ToolCalled {
                let tools = tool_names(record);
                turn.tool = tools.last().cloned();
                if tools.iter().any(|name| name == QUESTION_TOOL) {
                    turn.question = question_of(record);
                }
                turn.ssh = ssh_call(record, last_line.map_or("", String::as_str));
            }
        }
        let shown = if turn.end == End::Failed {
            // The error is the text the chat shows last.
            last
        } else {
            self.text_line
                .as_deref()
                .and_then(|line| serde_json::from_str::<Value>(line).ok())
        };
        turn.text = shown
            .as_ref()
            .and_then(text_of)
            .map(|text| words::cap(&words::clean(&text), TEXT_CAP))
            .filter(|text| !text.is_empty());
        turn
    }
}

/// The record the app writes when it takes a prompt from its queue.
const TAKEN: &str = r#"{"type":"queue-operation","operation":"dequeue""#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    User,
    Assistant,
}

/// A record of the chat itself (not a side chain) from the user or from
/// Claude, told from the raw line without reading it as JSON.
fn kind_of(line: &str) -> Option<Kind> {
    if !line.starts_with("{\"parentUuid\"") {
        return None;
    }
    let head = prefix(line, USER_TYPE_WITHIN);
    if !head.contains("\"isSidechain\":false") {
        return None;
    }
    if head.contains("\"type\":\"user\"") {
        return Some(Kind::User);
    }
    if head.contains("\"type\":\"") && !head.contains("\"message\":") {
        // An early type that is not "user": system, attachment and others.
        return None;
    }
    suffix(line, ASSISTANT_TYPE_WITHIN)
        .contains("\"type\":\"assistant\"")
        .then_some(Kind::Assistant)
}

/// A short record in place of a very long one, so the tail stays small:
/// a long user record is a tool's result, a long assistant record a tool
/// called with a big input (only its name is kept).
fn stand_in(kind: Kind, line: &str) -> String {
    let record = match kind {
        Kind::User => serde_json::json!({
            "type": "user",
            "message": {"content": [{"type": "tool_result"}]}
        }),
        Kind::Assistant => {
            let key = "\"type\":\"tool_use\"";
            let name = line
                .find(key)
                .map(|at| prefix(&line[at..], 4096))
                .and_then(|near| {
                    let from = near.find("\"name\":\"")? + "\"name\":\"".len();
                    let rest = &near[from..];
                    Some(rest[..rest.find('"')?].to_string())
                })
                .unwrap_or_default();
            serde_json::json!({
                "type": "assistant",
                "message": {"content": [{"type": "tool_use", "name": name}]}
            })
        }
    };
    record.to_string()
}

fn prefix(line: &str, most: usize) -> &str {
    let mut end = line.len().min(most);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

fn suffix(line: &str, most: usize) -> &str {
    let mut start = line.len().saturating_sub(most);
    while !line.is_char_boundary(start) {
        start += 1;
    }
    &line[start..]
}

fn is_meta(record: &Value) -> bool {
    let flag = |key| record.get(key).and_then(Value::as_bool) == Some(true);
    flag("isMeta") || flag("isSidechain") || flag("isCompactSummary")
}

/// The last record that tells where the chat is, newest first in `records`.
/// A command the app runs itself, such as `/compact`, writes "user" records
/// (the command, then its output) after Claude's last reply; Claude is not
/// asked anything, so they are passed over (seen on 2026-12-14: a chat
/// showed Working for an hour after `/compact`). A command whose output is
/// not there yet is still running, so it counts.
fn last_of_chat<'a>(
    records: impl Iterator<Item = (&'a String, Value)>,
) -> Option<(&'a String, Value)> {
    let mut command_done = false;
    for (line, record) in records {
        if is_meta(&record) {
            continue;
        }
        let text = first_text(&record);
        if LOCAL_OUTPUT.iter().any(|tag| text.starts_with(tag)) {
            command_done = true;
            continue;
        }
        if command_done && text.starts_with(COMMAND_TAG) {
            command_done = false;
            continue;
        }
        return Some((line, record));
    }
    None
}

const COMMAND_TAG: &str = "<command-name>";
const LOCAL_OUTPUT: [&str; 2] = ["<local-command-stdout>", "<local-command-stderr>"];

fn first_text(record: &Value) -> &str {
    if record.get("type").and_then(Value::as_str) != Some("user") {
        return "";
    }
    blocks(record)
        .into_iter()
        .find_map(block_text)
        .map_or("", str::trim_start)
}

fn blocks(record: &Value) -> Vec<&Value> {
    match record.get("message").and_then(|m| m.get("content")) {
        Some(Value::Array(list)) => list.iter().collect(),
        Some(text @ Value::String(_)) => vec![text],
        _ => Vec::new(),
    }
}

fn block_type(block: &Value) -> Option<&str> {
    block.get("type").and_then(Value::as_str)
}

fn block_text(block: &Value) -> Option<&str> {
    match block {
        Value::String(text) => Some(text.as_str()),
        _ if block_type(block) == Some("text") => block.get("text").and_then(Value::as_str),
        _ => None,
    }
}

/// The text of a record: its text blocks joined, or its plain text.
fn text_of(record: &Value) -> Option<String> {
    let parts: Vec<&str> = blocks(record).into_iter().filter_map(block_text).collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

fn tool_names(record: &Value) -> Vec<String> {
    blocks(record)
        .into_iter()
        .filter(|block| block_type(block) == Some("tool_use"))
        .filter_map(|block| block.get("name").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// The question a question card shows: the `question` of its first item.
fn question_of(record: &Value) -> Option<String> {
    let block = blocks(record).into_iter().find(|block| {
        block_type(block) == Some("tool_use")
            && block.get("name").and_then(Value::as_str) == Some(QUESTION_TOOL)
    })?;
    let question = block
        .get("input")?
        .get("questions")?
        .as_array()?
        .first()?
        .get("question")?
        .as_str()?;
    let question = words::cap(&words::clean(question), TEXT_CAP);
    (!question.is_empty()).then_some(question)
}

/// The last tool call of the record, when it is a shell command that runs
/// ssh in the foreground. Any other command is not kept.
fn ssh_call(record: &Value, line: &str) -> Option<SshCall> {
    let block = blocks(record)
        .into_iter()
        .rev()
        .find(|block| block_type(block) == Some("tool_use"))?;
    let name = block.get("name").and_then(Value::as_str)?;
    if !SHELL_TOOLS.contains(&name) {
        return None;
    }
    let input = block.get("input")?;
    if input.get("run_in_background").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let command = input.get("command").and_then(Value::as_str)?;
    let hosts = ssh::ssh_hosts(command);
    if hosts.is_empty() {
        return None;
    }
    Some(SshCall {
        hosts,
        command: words::cap(&words::clean(command), COMMAND_CAP),
        at: crate::core::claude_jobs::timestamp_ms(line),
    })
}

fn end_of(record: &Value) -> End {
    let all = blocks(record);
    match record.get("type").and_then(Value::as_str) {
        Some("assistant") => {
            if record.get("isApiErrorMessage").and_then(Value::as_bool) == Some(true) {
                End::Failed
            } else if all
                .iter()
                .any(|block| block_type(block) == Some("tool_use"))
            {
                End::ToolCalled
            } else {
                End::Replied
            }
        }
        Some("user") => {
            let interrupted = all.iter().any(|block| {
                block_text(block).is_some_and(|text| text.trim_start().starts_with(INTERRUPTED))
            });
            if interrupted {
                End::Interrupted
            } else if !all.is_empty()
                && all
                    .iter()
                    .all(|block| block_type(block) == Some("tool_result"))
            {
                End::ToolDone
            } else {
                End::UserMessage
            }
        }
        _ => End::Unknown,
    }
}

#[cfg(test)]
mod tests;
