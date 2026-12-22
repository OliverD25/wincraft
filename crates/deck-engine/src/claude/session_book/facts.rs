//! What a session's own transcript tells beyond its tokens, line by line.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::clock::{Clock, DAYS};
use super::plan::{self, Plan};
use super::records::{self, Record, Reply, What};
use crate::agent::session::Step;
use crate::time::{timestamp_ms, Slot};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Facts {
    pub started_ms: Option<u64>,
    pub compactions: u32,
    pub clock: Clock,
    /// The user's messages per local day.
    messages: BTreeMap<i32, u32>,
    /// The newest reply, message and compaction. A record older than the
    /// newest of its kind is a copy (see `FileState::count`).
    newest_reply: u64,
    newest_message: u64,
    newest_compaction: u64,
    /// Where in the file the newest plan starts. The plan itself is never
    /// saved: its steps are chat texts.
    pub plan_from: Option<u64>,
    #[serde(skip)]
    plan: Plan,
    /// Whether `plan` is the one at `plan_from`, which it is not after a
    /// restart.
    #[serde(skip)]
    plan_read: bool,
}

/// Whether a message or a compaction is new, and not a copy of an earlier
/// one.
fn is_new(newest: &mut u64, at: u64) -> bool {
    let new = at > *newest;
    *newest = at.max(*newest);
    new
}

impl Facts {
    /// Looks at the line that starts at `offset`.
    pub fn line(&mut self, line: &str, offset: u64, slot: &dyn Fn(u64) -> Slot) {
        if self.started_ms.is_none() {
            self.started_ms = timestamp_ms(line);
        }
        let Some(Record { at, what }) = records::read(line) else {
            return;
        };
        match what {
            What::Typed { starts } => {
                self.message(at, slot);
                if starts {
                    self.clock.typed(at);
                } else {
                    self.clock.record(at);
                }
            }
            What::Queued => {
                self.message(at, slot);
                self.clock.record(at);
            }
            What::Note => self.clock.note(at),
            What::Results(ids) => {
                let failed = self.clock.asks() && line.contains("<tool_use_error>");
                self.clock.results(at, &ids, failed);
                if at >= self.newest_reply {
                    if let Some(call) = plan::made(line) {
                        self.apply(call, offset);
                    }
                }
            }
            What::Stopped => self.clock.stopped(at),
            What::Compacted => {
                if is_new(&mut self.newest_compaction, at) {
                    self.compactions += 1;
                }
                self.clock.record(at);
            }
            What::Reply(reply) => self.reply(line, at, reply, offset),
            What::Other => self.clock.record(at),
        }
    }

    fn message(&mut self, at: u64, slot: &dyn Fn(u64) -> Slot) {
        if is_new(&mut self.newest_message, at) {
            *self.messages.entry(slot(at).0).or_default() += 1;
        }
    }

    fn reply(&mut self, line: &str, at: u64, reply: Reply, offset: u64) {
        // One reply can be written as several lines of the same time.
        if at < self.newest_reply {
            return;
        }
        self.newest_reply = at;
        self.clock.replied(at, reply.ends);
        for call in &reply.calls {
            self.clock.called(at, &call.id, call.asks);
        }
        if !reply.calls.is_empty() && plan::may_call(line) {
            for call in plan::calls(line) {
                self.apply(call, offset);
            }
        }
        if reply.ends && !reply.failed {
            self.plan.turn_ended();
        }
    }

    fn apply(&mut self, call: plan::Call, offset: u64) {
        if self.plan.apply(call) {
            self.plan_from = Some(offset);
            self.plan_read = true;
        }
    }

    pub fn plan(&self) -> Option<Vec<Step>> {
        self.plan.steps()
    }

    /// Whether the plan was in the file before a restart and must be read
    /// again.
    pub fn lacks_plan(&self) -> bool {
        self.plan_from.is_some() && !self.plan_read
    }

    /// Takes over the plan that `other` found in a part of the same file.
    pub fn take_plan(&mut self, other: Facts) {
        self.plan = other.plan;
        self.plan_read = true;
    }

    pub fn messages_on(&self, day: i32) -> u32 {
        self.messages.get(&day).copied().unwrap_or(0)
    }

    /// Drops what is older than the page shows.
    pub fn drop_old(&mut self, now: u64, slot: &dyn Fn(u64) -> Slot) {
        self.clock.drop_old(now);
        let oldest = slot(now).0 - DAYS;
        self.messages.retain(|day, _| *day >= oldest);
    }
}

#[cfg(test)]
mod tests;
