//! The tokens the chats used, as a tool's adapter counts them: raw, and
//! weighed by what each token costs on its model.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Counts tokens while it is held; the count stops when it is dropped.
pub trait TokenCount: Send + Sync {
    /// Someone looks at the numbers: the count goes on for a while.
    fn want(&self);

    /// Asks for a new count now, not at the next turn.
    fn now_please(&self);

    /// The newest summary, without waiting: None while it is written and
    /// before the first one.
    fn latest(&self) -> Option<Arc<Snapshot>>;
}

/// Tokens of the four kinds. `write_1h` is the part of `write` that went
/// to the 1-hour cache, which costs more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    #[serde(rename = "i", default)]
    pub input: u64,
    #[serde(rename = "o", default)]
    pub output: u64,
    #[serde(rename = "r", default)]
    pub read: u64,
    #[serde(rename = "w", default)]
    pub write: u64,
    #[serde(rename = "w1", default)]
    pub write_1h: u64,
}

impl Tokens {
    pub fn add(&mut self, other: &Tokens) {
        self.input += other.input;
        self.output += other.output;
        self.read += other.read;
        self.write += other.write;
        self.write_1h += other.write_1h;
    }

    pub fn take(&mut self, other: &Tokens) {
        self.input = self.input.saturating_sub(other.input);
        self.output = self.output.saturating_sub(other.output);
        self.read = self.read.saturating_sub(other.read);
        self.write = self.write.saturating_sub(other.write);
        self.write_1h = self.write_1h.saturating_sub(other.write_1h);
    }

    /// Every token, each kind once.
    pub fn total(&self) -> u64 {
        self.input + self.output + self.read + self.write
    }

    /// The context the request was sent with: input, cache read and cache
    /// write.
    pub fn context(&self) -> u64 {
        self.input + self.read + self.write
    }
}

/// One chat's use in a span. Its subagents are in it, and also apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatUse {
    /// The tool's session id; `Agent::chat_of` tells the chat.
    pub session: String,
    /// The project folder, as the tool names it.
    pub folder: String,
    pub tokens: Tokens,
    pub weight: f64,
    pub subagent_tokens: Tokens,
    pub subagent_weight: f64,
    /// The context of its last reply, any time in the last days.
    pub context: Option<u64>,
    /// Some tokens are of a model the price table does not know.
    pub other_model: bool,
    /// The chat's weight per model id, subagents in it, biggest first.
    pub models: Vec<(String, f64)>,
}

/// One model's use in a span.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelUse {
    pub model: String,
    pub tokens: Tokens,
    pub weight: f64,
    pub known: bool,
}

/// The sums of one span, biggest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub chats: Vec<ChatUse>,
    pub models: Vec<ModelUse>,
    /// Each day of the span, oldest first, with its weight.
    pub days: Vec<(i32, f64)>,
    pub hours: [f64; 24],
    pub tokens: Tokens,
    pub weight: f64,
}

/// How far the first pass has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub total: usize,
}

/// What the reader knows, for the UI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// Today, as a local day number.
    pub today: i32,
    pub today_span: Span,
    pub week: Span,
    /// While the first pass reads: how far it is.
    pub counting: Option<Progress>,
}
