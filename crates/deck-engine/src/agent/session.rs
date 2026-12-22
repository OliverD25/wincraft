//! What a page about one session shows beyond the list's own facts: its
//! plan, its tokens of all time, and how its days went. An adapter reads it
//! from the session's file in the background; nobody waits for it.

use std::sync::Arc;

use super::tokens::Tokens;

/// Reads the sessions someone looks at, while it is held.
pub trait SessionBook: Send + Sync {
    /// Someone looks at this chat (`ChatId::id`): its session is read, and
    /// read again when its file grew, for as long as the looks go on (at
    /// least one a minute). Never waits.
    fn look(&self, session: &str);

    /// What was read last; None before the first look. Never waits for the
    /// reader.
    fn latest(&self, session: &str) -> Option<Arc<SessionStats>>;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionStats {
    /// The file is still read for the first time: `plan` may be here
    /// already, the sums are not complete.
    pub counting: bool,
    /// The session has no file on this PC, so nothing of it is known.
    pub missing: bool,
    pub started_ms: Option<u64>,
    /// The user's own messages today, not tool results.
    pub messages_today: u32,
    pub compactions: u32,
    /// Everything since the session started, subagents in it.
    pub all_time: Tokens,
    /// Its cost at API prices, in dollars: an estimate.
    pub all_time_cost: f64,
    /// The cost per model id, biggest first, subagents in it.
    pub models: Vec<(String, f64)>,
    /// The part of `all_time_cost` its subagents used.
    pub subagents_cost: f64,
    /// Some tokens are of a model the price table does not know.
    pub other_model: bool,
    /// The list of steps the agent keeps for itself; None when it has none.
    pub plan: Option<Vec<Step>>,
    /// The last 7 local days, oldest first, today last.
    pub days: Vec<Day>,
    /// The usual (median) time the user takes to answer; None with fewer
    /// than 3 answers in the 7 days.
    pub answer_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub text: String,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Done,
    Now,
    Next,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Day {
    /// The local day number (`time::Slot`).
    pub day: i32,
    pub worked_ms: u64,
    pub waited_ms: u64,
    /// The day's stretches in order, for the line of the day: from and to
    /// in ms since 1970, cut at midnight. What lies between two is idle.
    pub stretches: Vec<Stretch>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub from_ms: u64,
    pub to_ms: u64,
    /// True while the agent worked, false while it waited for the user.
    pub worked: bool,
}
