//! When the agent worked and when it waited for the user, from the times of
//! a session's records.
//!
//! - Worked: from the message, or the note of the app, that starts a turn to
//!   the end of the turn.
//! - Waited: from the end of a turn, or from a question, to the user's next
//!   message or answer. Only the first 60 minutes of one wait count as
//!   waited; what is longer is idle after them. When a note of the app ends
//!   the wait and not the user, the agent waited for its own background
//!   task: up to 60 minutes of that are work.
//! - A gap of more than 10 minutes inside a turn with no record at all is
//!   idle, because the PC slept, unless a tool ran until then.
//!
//! A permission the user is asked for is not in the transcript, so its wait
//! counts as a tool that runs.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::agent::session::{Day, Stretch};
use crate::time::Slot;

const MIN: u64 = 60_000;
const HOUR: u64 = 60 * MIN;
const DAY: u64 = 24 * HOUR;
/// How much of one wait counts as waited.
const MOST_WAIT: u64 = HOUR;
/// A longer gap inside a turn is idle.
const MOST_SILENCE: u64 = 10 * MIN;
/// A tool that runs now is shown as work for this long after the last
/// record. The app may be gone, and then its result never comes.
const MOST_TOOL: u64 = HOUR;
/// A stop hook, a queued note: the turn goes on this soon after its end
/// without the user, so it did not wait for him.
const GOES_ON: u64 = 30_000;
/// Records are written a little out of order. One that is older than this
/// is a copy of an earlier one.
const JITTER: u64 = MIN;
/// Longer waits do not say how fast the user answers.
const LONGEST_ANSWER: u64 = 12 * HOUR;
const FEWEST_ANSWERS: usize = 3;
pub const DAYS: i32 = 7;
/// Stretches older than this are dropped: 7 local days and some room.
const KEEP: u64 = 9 * DAY;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    #[default]
    Unknown,
    Working {
        since: u64,
    },
    Waiting {
        since: u64,
        /// The call that asks the user, while its answer is awaited.
        asked: Option<String>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clock {
    phase: Phase,
    /// The newest record's time.
    last: u64,
    /// The tools called in this turn whose result did not come yet.
    tools: BTreeSet<String>,
    /// When the app wrote the note that may start the next turn.
    note: Option<u64>,
    /// From, to, and whether the agent worked.
    past: Vec<(u64, u64, bool)>,
    /// When the user answered, and after how long.
    answers: Vec<(u64, u64)>,
}

impl Clock {
    /// Any record of the session.
    pub fn record(&mut self, at: u64) {
        self.tick(at, false);
    }

    /// The user's message that starts a turn.
    pub fn typed(&mut self, at: u64) {
        let Some(at) = self.tick(at, false) else {
            return;
        };
        self.tools.clear();
        if let Phase::Waiting { since, .. } = self.phase {
            self.waited(since, at, true);
        }
        if !matches!(self.phase, Phase::Working { .. }) {
            self.phase = Phase::Working { since: at };
        }
        self.note = None;
    }

    /// A note of the app, such as the end of a background task. It starts a
    /// turn only when the agent answers it.
    pub fn note(&mut self, at: u64) {
        if let Some(at) = self.tick(at, false) {
            self.note = self.fresh_note(at).or(Some(at));
        }
    }

    /// The agent wrote something; `ends` when that ends its turn.
    pub fn replied(&mut self, at: u64, ends: bool) {
        let Some(at) = self.tick(at, true) else {
            return;
        };
        let note = self.fresh_note(at);
        let began = note.unwrap_or(at);
        self.note = None;
        match self.phase.clone() {
            Phase::Unknown => self.phase = Phase::Working { since: began },
            Phase::Working { .. } => {}
            Phase::Waiting { since, asked } => {
                let began = if asked.is_some() {
                    at
                } else {
                    began.max(since)
                };
                let goes_on = began - since < GOES_ON;
                if goes_on && asked.is_some() {
                    return;
                }
                if goes_on {
                    self.phase = Phase::Working { since };
                } else {
                    if note.is_some() && asked.is_none() {
                        self.add(since, began.min(since + MOST_TOOL), true);
                    } else {
                        self.waited(since, began, false);
                    }
                    self.phase = Phase::Working { since: began };
                }
            }
        }
        if ends {
            self.stop_work(at, None);
        }
    }

    /// The agent called a tool. `asks`: the tool asks the user something.
    pub fn called(&mut self, at: u64, id: &str, asks: bool) {
        let Some(at) = self.tick(at, true) else {
            return;
        };
        if asks {
            self.stop_work(at, Some(id.to_string()));
        } else {
            self.tools.insert(id.to_string());
        }
    }

    /// Whether the user is asked something now.
    pub fn asks(&self) -> bool {
        matches!(&self.phase, Phase::Waiting { asked: Some(_), .. })
    }

    /// The results of tools came. `failed`: a question was never shown.
    pub fn results(&mut self, at: u64, ids: &[&str], failed: bool) {
        let Some(at) = self.tick(at, true) else {
            return;
        };
        for id in ids {
            self.tools.remove(*id);
        }
        if let Phase::Waiting {
            since,
            asked: Some(id),
        } = &self.phase
        {
            if ids.contains(&id.as_str()) {
                let since = *since;
                self.waited(since, at, !failed);
                self.phase = Phase::Working { since: at };
            }
        }
    }

    /// The user stopped the turn.
    pub fn stopped(&mut self, at: u64) {
        let Some(at) = self.tick(at, true) else {
            return;
        };
        if self.asks() {
            if let Phase::Waiting { since, .. } = self.phase {
                self.waited(since, at, true);
                self.phase = Phase::Working { since: at };
            }
        }
        if !matches!(self.phase, Phase::Waiting { .. }) {
            self.stop_work(at, None);
        }
    }

    /// Moves the clock on. None for a copy of an earlier record. `alive`:
    /// the record shows that a tool may have run until now. The first
    /// records after a crash do not, and its tools stay open.
    fn tick(&mut self, at: u64, alive: bool) -> Option<u64> {
        if at.saturating_add(JITTER) < self.last {
            return None;
        }
        let at = at.max(self.last);
        if let Phase::Working { since } = self.phase {
            let ran = alive && !self.tools.is_empty();
            if at - self.last > MOST_SILENCE && !ran {
                self.add(since, self.last, true);
                self.phase = Phase::Working { since: at };
            }
        }
        self.last = at;
        Some(at)
    }

    /// The first note that nothing answered yet. One from long ago did not
    /// start what comes now.
    fn fresh_note(&self, at: u64) -> Option<u64> {
        self.note.filter(|note| at - note <= MOST_SILENCE)
    }

    fn stop_work(&mut self, at: u64, asked: Option<String>) {
        if let Phase::Working { since } = self.phase {
            self.add(since, at, true);
        }
        if asked.is_none() {
            self.tools.clear();
        }
        self.note = None;
        self.phase = Phase::Waiting { since: at, asked };
    }

    fn waited(&mut self, since: u64, at: u64, answered: bool) {
        self.add(since, at.min(since + MOST_WAIT), false);
        if answered && at - since <= LONGEST_ANSWER {
            self.answers.push((at, at - since));
        }
    }

    fn add(&mut self, from: u64, to: u64, worked: bool) {
        if to <= from {
            return;
        }
        match self.past.last_mut() {
            Some(last) if last.2 == worked && from <= last.1 => last.1 = last.1.max(to),
            _ => self.past.push((from, to, worked)),
        }
    }

    pub fn drop_old(&mut self, now: u64) {
        let oldest = now.saturating_sub(KEEP);
        self.past.retain(|(_, to, _)| *to >= oldest);
        self.answers.retain(|(at, _)| *at >= oldest);
    }

    /// The usual time the user takes to answer, over the last 7 days.
    pub fn answer_ms(&self, now: u64) -> Option<u64> {
        let since = now.saturating_sub(DAYS as u64 * DAY);
        let mut waits: Vec<u64> = self
            .answers
            .iter()
            .filter(|(at, _)| *at >= since)
            .map(|(_, wait)| *wait)
            .collect();
        if waits.len() < FEWEST_ANSWERS {
            return None;
        }
        waits.sort_unstable();
        let middle = waits.len() / 2;
        Some(if waits.len() % 2 == 1 {
            waits[middle]
        } else {
            (waits[middle - 1] + waits[middle]) / 2
        })
    }

    /// The stretch that is still going on. Its end moves once a minute, so
    /// a page about a quiet session is not drawn again for nothing.
    fn open(&self, now: u64) -> Option<(u64, u64, bool)> {
        let now = (now - now % MIN).max(self.last);
        match self.phase {
            Phase::Unknown => None,
            Phase::Working { since } => {
                let quiet = now - self.last;
                let on = quiet <= MOST_SILENCE || (!self.tools.is_empty() && quiet <= MOST_TOOL);
                Some((since, if on { now } else { self.last }, true))
            }
            Phase::Waiting { since, .. } => Some((since, now.min(since + MOST_WAIT), false)),
        }
    }

    /// The last 7 local days, oldest first, with the stretches cut at local
    /// midnight.
    pub fn days(&self, now: u64, slot: &dyn Fn(u64) -> Slot) -> Vec<Day> {
        let today = slot(now).0;
        let first = today - (DAYS - 1);
        // Where each of the days starts, and the end of the last one.
        let mut edges: Vec<u64> = (first..=today)
            .map(|day| start_of(day, today, now, slot))
            .collect();
        edges.push(u64::MAX);
        let mut days: Vec<Day> = (first..=today)
            .map(|day| Day {
                day,
                ..Day::default()
            })
            .collect();
        for (from, to, worked) in self.past.iter().copied().chain(self.open(now)) {
            for (day, edge) in days.iter_mut().zip(edges.windows(2)) {
                let (from_ms, to_ms) = (from.max(edge[0]), to.min(edge[1]));
                if from_ms >= to_ms {
                    continue;
                }
                let sum = if worked {
                    &mut day.worked_ms
                } else {
                    &mut day.waited_ms
                };
                *sum += to_ms - from_ms;
                match day.stretches.last_mut() {
                    Some(last) if last.worked == worked && last.to_ms == from_ms => {
                        last.to_ms = to_ms;
                    }
                    _ => day.stretches.push(Stretch {
                        from_ms,
                        to_ms,
                        worked,
                    }),
                }
            }
        }
        days
    }
}

/// The first moment of a local day up to today. Only `slot` knows the time
/// zone, so it is asked again and again until the moment is found.
fn start_of(day: i32, today: i32, now: u64, slot: &dyn Fn(u64) -> Slot) -> u64 {
    let back = (today - day) as u64 + 1;
    let mut before = now.saturating_sub(back * DAY + 2 * HOUR);
    let mut in_it = now;
    while in_it - before > 1 {
        let middle = before + (in_it - before) / 2;
        if slot(middle).0 >= day {
            in_it = middle;
        } else {
            before = middle;
        }
    }
    in_it
}

#[cfg(test)]
mod tests;
