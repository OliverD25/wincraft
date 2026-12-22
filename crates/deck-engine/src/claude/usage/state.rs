//! What was read of one transcript: how far, and the tokens found so far
//! in buckets by local day, hour and model.

use serde::{Deserialize, Serialize};

use super::parse::{Reply, Tokens};
use crate::time::Slot;

/// Tokens of one model in one local hour.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bucket {
    pub day: i32,
    pub hour: u8,
    pub model: String,
    pub tokens: Tokens,
}

/// What was read of one transcript.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileState {
    /// The chat's Claude Code session id; a subagent's file counts for
    /// the chat that started it.
    pub session: String,
    /// The project folder's name under `projects`.
    pub folder: String,
    pub subagent: bool,
    pub offset: u64,
    pub size: u64,
    pub modified_ms: u64,
    pub buckets: Vec<Bucket>,
    /// The id of the last reply counted, with where it went and what it
    /// held: the next line with the same id replaces it.
    pub last_id: Option<String>,
    pub last_bucket: Option<usize>,
    pub last_tokens: Tokens,
    /// The last reply's time and context, for "context now".
    pub context: Option<(u64, u64)>,
}

impl FileState {
    /// Counts one reply. A reply split over several lines is counted once,
    /// and so is one written again: Claude Code sometimes copies earlier
    /// lines to the end of a moved chat's file, with their old times, while
    /// a new reply is never older than the ones before it.
    pub fn count(&mut self, reply: &Reply, slot: Slot) {
        if self.context.is_some_and(|(newest, _)| reply.at_ms < newest) {
            return;
        }
        if reply.id.is_some() && reply.id == self.last_id {
            if let Some(bucket) = self.last_bucket.and_then(|at| self.buckets.get_mut(at)) {
                bucket.tokens.take(&self.last_tokens);
            }
        }
        let at = match self
            .buckets
            .iter()
            .position(|b| (b.day, b.hour) == slot && b.model == reply.model)
        {
            Some(at) => at,
            None => {
                self.buckets.push(Bucket {
                    day: slot.0,
                    hour: slot.1,
                    model: reply.model.clone(),
                    tokens: Tokens::default(),
                });
                self.buckets.len() - 1
            }
        };
        self.buckets[at].tokens.add(&reply.tokens);
        self.last_id = reply.id.clone();
        self.last_bucket = Some(at);
        self.last_tokens = reply.tokens;
        self.context = Some((reply.at_ms, reply.tokens.context()));
    }

    /// Forgets what was read, to read the file again from the start.
    pub fn restart(&mut self) {
        *self = FileState {
            session: std::mem::take(&mut self.session),
            folder: std::mem::take(&mut self.folder),
            subagent: self.subagent,
            ..FileState::default()
        };
    }

    /// Drops the buckets of days before `first_day`.
    pub fn drop_before(&mut self, first_day: i32) {
        let before = self.buckets.len();
        self.buckets.retain(|b| b.day >= first_day);
        if self.buckets.len() != before {
            self.last_id = None;
            self.last_bucket = None;
        }
    }
}
