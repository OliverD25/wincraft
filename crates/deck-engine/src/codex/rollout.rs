//! What one session file says, taken line by line. Each line is
//! `{"timestamp", "type", "payload"}`. Only the fields used are read, and a
//! line of a type not known is only counted.

use std::collections::VecDeque;

use serde_json::Value;

use super::tools;
use crate::agent::words::{cap, clean, TEXT_CAP};
use crate::agent::{End, Reply, Tool};
use crate::time::timestamp_ms;

/// A title is cut to this many characters.
pub const TITLE_CAP: usize = 80;
/// A reply is cut to this many characters.
pub const REPLY_CAP: usize = 4000;
/// How many finished replies are kept per chat, newest last.
pub const KEEP_REPLIES: usize = 21;

/// What a line was, for the counts of a check on real files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    Known,
    /// Its type, as `type` or `type/payload type`.
    Unknown(String),
    /// Not a JSON object.
    Bad,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rollout {
    pub cwd: Option<String>,
    pub branch: Option<String>,
    pub forked_from: Option<String>,
    pub created: Option<u64>,
    /// Started by `codex exec`.
    pub exec: bool,
    /// Started by a person in a terminal.
    pub cli: bool,
    /// A session an agent started for itself.
    pub subagent: bool,
    pub title: Option<String>,
    pub model: Option<String>,
    /// The time of the newest line.
    pub newest: Option<u64>,
    /// Whether a turn is open; None before any sign of one.
    pub working: Option<bool>,
    pub started: Option<u64>,
    pub asked_at: Option<u64>,
    pub turned_at: Option<u64>,
    pub end: End,
    /// The last text the agent showed, cleaned and cut.
    pub text: Option<String>,
    /// The tool called last, with its call id, while it has no result.
    pub pending: Option<(String, Tool)>,
    pub tokens: Option<u64>,
    pub window: Option<u64>,
    pub compactions: u32,
    pub replies: VecDeque<Reply>,
    /// The open turn reported an error.
    failed: bool,
}

fn text_at<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
}

fn number_at(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64).filter(|n| *n > 0)
}

/// The texts of a `content` list, one line each.
fn joined(content: Option<&Value>) -> String {
    content
        .and_then(Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|block| text_at(block, "text"))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

/// A response item's `content_item_kinds`, under whatever key the metadata
/// has.
fn has_kind(payload: &Value, kind: &str) -> bool {
    payload.as_object().is_some_and(|fields| {
        fields.values().any(|field| {
            field
                .get("content_item_kinds")
                .and_then(Value::as_array)
                .is_some_and(|kinds| kinds.iter().any(|k| k == kind))
        })
    })
}

impl Rollout {
    /// Forgets the turn, when a part of the file is skipped: what was read
    /// before it may be long over.
    pub fn gap(&mut self) {
        self.working = None;
        self.started = None;
        self.asked_at = None;
        self.turned_at = None;
        self.end = End::Unknown;
        self.text = None;
        self.pending = None;
        self.failed = false;
        self.replies.clear();
    }

    pub fn line(&mut self, line: &str) -> Seen {
        if line.trim().is_empty() {
            return Seen::Known;
        }
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            return Seen::Bad;
        };
        if !record.is_object() {
            return Seen::Bad;
        }
        let kind = text_at(&record, "type").unwrap_or_default();
        let empty = Value::Null;
        let payload = record.get("payload").unwrap_or(&empty);
        let at = timestamp_ms(line);
        self.newest = self.newest.max(at);
        let known = match kind {
            "session_meta" => {
                self.meta(payload);
                true
            }
            "turn_context" => {
                self.model_from(payload);
                if self.cwd.is_none() {
                    self.cwd = text_at(payload, "cwd").map(str::to_string);
                }
                true
            }
            "token_usage_record" => {
                self.model_from(payload);
                true
            }
            "compacted" => {
                self.compactions += 1;
                true
            }
            "world_state" => true,
            "event_msg" => self.event(payload, at),
            "response_item" => self.item(payload, at),
            _ => false,
        };
        if known {
            return Seen::Known;
        }
        Seen::Unknown(match text_at(payload, "type") {
            Some(inner) => format!("{kind}/{inner}"),
            None => kind.to_string(),
        })
    }

    fn model_from(&mut self, payload: &Value) {
        if let Some(model) = text_at(payload, "model") {
            self.model = Some(model.to_string());
        }
    }

    fn meta(&mut self, payload: &Value) {
        let source = payload.get("source");
        self.exec |= text_at(payload, "originator") == Some("codex_exec")
            || source.and_then(Value::as_str) == Some("exec");
        // A session that Codex runs in its background service says "vscode"
        // as its source, but still names the terminal's window as its origin.
        self.cli |= source.and_then(Value::as_str) == Some("cli")
            || text_at(payload, "originator") == Some("codex-tui");
        self.subagent |= text_at(payload, "thread_source") == Some("subagent")
            || source.is_some_and(|source| source.get("subagent").is_some());
        self.cwd = text_at(payload, "cwd").map(str::to_string);
        self.branch = payload
            .get("git")
            .and_then(|git| text_at(git, "branch"))
            .map(str::to_string);
        self.forked_from = text_at(payload, "forked_from_id").map(str::to_string);
        self.created = text_at(payload, "timestamp")
            .and_then(|stamp| timestamp_ms(&format!("\"timestamp\":\"{stamp}\"")));
        self.model_from(payload);
    }

    fn event(&mut self, payload: &Value, at: Option<u64>) -> bool {
        match text_at(payload, "type").unwrap_or_default() {
            "task_started" | "turn_started" => {
                self.working = Some(true);
                self.started = at;
                self.turned_at = at;
                self.failed = false;
                self.pending = None;
                self.end = End::UserMessage;
                self.window = number_at(payload, "model_context_window").or(self.window);
            }
            "task_complete" | "turn_complete" => {
                let message = text_at(payload, "last_agent_message");
                if let Some(message) = message {
                    self.said(message);
                    self.reply(message, at);
                }
                self.ended(
                    if self.failed {
                        End::Failed
                    } else {
                        End::Replied
                    },
                    at,
                );
            }
            "turn_aborted" => self.ended(End::Interrupted, at),
            "error" => {
                self.failed = true;
                self.end = End::Failed;
            }
            "token_count" => {
                if let Some(info) = payload.get("info") {
                    self.window = number_at(info, "model_context_window").or(self.window);
                    self.tokens = info
                        .get("last_token_usage")
                        .and_then(|usage| number_at(usage, "input_tokens"))
                        .or(self.tokens);
                }
            }
            "thread_settings_applied" => {
                if let Some(settings) = payload.get("thread_settings") {
                    self.model_from(settings);
                }
            }
            "item_completed" => {
                let item = payload.get("item").unwrap_or(&Value::Null);
                match text_at(item, "type") {
                    Some("UserMessage") => self.prompt(&joined(item.get("content")), at),
                    Some("AgentMessage") => self.said(&joined(item.get("content"))),
                    Some("ContextCompaction") => self.compactions += 1,
                    _ => {}
                }
            }
            "user_message" => self.prompt(text_at(payload, "message").unwrap_or_default(), at),
            "agent_message" => self.said(text_at(payload, "message").unwrap_or_default()),
            "context_compacted" => self.compactions += 1,
            "agent_reasoning" => self.busy(),
            "stream_error" | "warning" => {}
            _ => return false,
        }
        true
    }

    fn item(&mut self, payload: &Value, at: Option<u64>) -> bool {
        let inner = text_at(payload, "type").unwrap_or_default();
        match inner {
            "message" => match text_at(payload, "role") {
                // Codex also sends its instructions and the environment as
                // user messages; only the typed text is marked as such.
                Some("user") if has_kind(payload, "user.text") => {
                    self.prompt(&joined(payload.get("content")), at);
                }
                Some("assistant") => self.said(&joined(payload.get("content"))),
                _ => {}
            },
            "function_call" | "custom_tool_call" | "local_shell_call" | "web_search_call" => {
                let name = text_at(payload, "name").unwrap_or(match inner {
                    "local_shell_call" => "local_shell",
                    "web_search_call" => "web_search",
                    _ => "",
                });
                let id = text_at(payload, "call_id").unwrap_or_default().to_string();
                self.busy();
                self.pending = Some((id, tools::words(name)));
                self.end = End::ToolCalled;
            }
            "function_call_output" | "custom_tool_call_output" => {
                let id = text_at(payload, "call_id").unwrap_or_default();
                if self.pending.as_ref().is_some_and(|(open, _)| open == id) {
                    self.pending = None;
                    self.end = End::ToolDone;
                }
            }
            "reasoning" => self.busy(),
            "additional_tools" | "configuration_update" | "agent_message" | "compaction" => {}
            _ => return false,
        }
        true
    }

    /// The agent is at work. It matters only when the start of the turn was
    /// in a part that was skipped.
    fn busy(&mut self) {
        self.working.get_or_insert(true);
    }

    fn ended(&mut self, end: End, at: Option<u64>) {
        self.working = Some(false);
        self.turned_at = at;
        self.pending = None;
        self.failed = false;
        self.end = end;
    }

    fn prompt(&mut self, text: &str, at: Option<u64>) {
        if text.trim().is_empty() {
            return;
        }
        self.asked_at = at;
        self.pending = None;
        self.end = End::UserMessage;
        if self.title.is_none() {
            let line = clean(text).lines().next().map(|line| cap(line, TITLE_CAP));
            self.title = line.filter(|line| !line.is_empty());
        }
    }

    fn said(&mut self, text: &str) {
        let text = clean(text);
        if !text.is_empty() {
            self.text = Some(cap(&text, TEXT_CAP));
            self.end = End::Replied;
        }
    }

    fn reply(&mut self, message: &str, at: Option<u64>) {
        self.replies.push_back(Reply {
            at: at.unwrap_or(0),
            text: cap(message.trim(), REPLY_CAP),
        });
        if self.replies.len() > KEEP_REPLIES {
            self.replies.pop_front();
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
