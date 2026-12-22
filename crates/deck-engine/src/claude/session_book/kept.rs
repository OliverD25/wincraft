//! What was read of each session, kept between looks and over restarts, so
//! a big transcript is read whole only once. Only sums, times and ids are
//! saved, never a chat's texts.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::clock::DAYS;
use super::facts::Facts;
use crate::agent::session::SessionStats;
use crate::agent::tokens::Tokens;
use crate::claude::usage::files::{self, Added, Found};
use crate::claude::usage::parse::{self, Reply};
use crate::claude::usage::prices;
use crate::claude::usage::state::FileState;
use crate::files::{line_start_after, FIRST_WINDOW};
use crate::time::Slot;

const VERSION: u32 = 1;
/// The sessions looked at last that are kept.
const MOST_SESSIONS: usize = 30;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    version: u32,
    pub sessions: BTreeMap<String, Kept>,
}

impl Book {
    /// The saved book; an empty one when the file is missing, broken or
    /// from another version (then everything is read again).
    pub fn load(path: &Path) -> Book {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Book>(&text).ok())
            .filter(|book| book.version == VERSION)
            .unwrap_or_default()
    }

    /// The text to save, without the sessions nobody looked at for long.
    pub fn saved_text(&mut self) -> serde_json::Result<String> {
        self.version = VERSION;
        while self.sessions.len() > MOST_SESSIONS {
            let oldest = self.sessions.iter().min_by_key(|(_, kept)| kept.used_ms);
            let Some(oldest) = oldest.map(|(id, _)| id.clone()) else {
                break;
            };
            self.sessions.remove(&oldest);
        }
        serde_json::to_string(self)
    }
}

/// What was read of one session.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// When someone looked at it last.
    pub used_ms: u64,
    pub main: FileState,
    pub facts: Facts,
    /// The subagents' files by their name inside the session's folder. One
    /// that was deleted stays: its tokens were used.
    pub subagents: BTreeMap<String, FileState>,
}

fn subagent_key(folder: &Path, file: &Found) -> String {
    let inside = file.path.strip_prefix(folder.join(&file.session));
    let inside = inside.unwrap_or(&file.path).to_string_lossy();
    inside.replace('\\', "/")
}

/// Counts a reply. The page needs no days here, so a bucket's hour holds
/// how many times its normal price the model cost for the reply.
fn count(state: &mut FileState, reply: &Reply) {
    let times = prices::long_prompt(&reply.model, reply.tokens.context());
    state.count(reply, (0, times));
}

impl Kept {
    /// Whether any of the files changed since it was read.
    pub fn is_old(&self, folder: &Path, found: &[Found]) -> bool {
        found.iter().any(|file| {
            let state = if file.subagent {
                self.subagents.get(&subagent_key(folder, file))
            } else {
                Some(&self.main)
            };
            files::changed(state, file)
        })
    }

    /// Finds the plan again after a restart, from where its list starts.
    pub fn find_plan(&mut self, path: &Path, slot: &dyn Fn(u64) -> Slot) {
        let Some(from) = self.facts.plan_from.filter(|_| self.facts.lacks_plan()) else {
            return;
        };
        match read_part(path, from, self.main.offset, slot) {
            Ok(part) => self.facts.take_plan(part),
            Err(err) => log::debug!("Fleet session: the plan was not found again: {err}"),
        }
    }

    /// Reads what was added to the session's own transcript. False when
    /// `go_on` ended it early.
    pub fn read_main(
        &mut self,
        path: &Path,
        slot: &dyn Fn(u64) -> Slot,
        go_on: &dyn Fn() -> bool,
    ) -> io::Result<bool> {
        let facts = &mut self.facts;
        files::read_lines(path, &mut self.main, &mut |state, added| {
            match added {
                Added::Restart => *facts = Facts::default(),
                Added::Line(line, at) => {
                    if let Some(reply) = parse::reply(line) {
                        count(state, &reply);
                    }
                    facts.line(line, at, slot);
                }
            }
            go_on()
        })
    }

    /// Reads what was added to the subagents' files. False when `go_on`
    /// ended it early.
    pub fn read_subagents(
        &mut self,
        folder: &Path,
        found: &[Found],
        go_on: &dyn Fn() -> bool,
    ) -> bool {
        for file in found.iter().filter(|file| file.subagent) {
            let state = self
                .subagents
                .entry(subagent_key(folder, file))
                .or_default();
            if !files::changed(Some(state), file) {
                continue;
            }
            let read = files::read_lines(&file.path, state, &mut |state, added| {
                if let Added::Line(line, _) = added {
                    if let Some(reply) = parse::reply(line) {
                        count(state, &reply);
                    }
                }
                go_on()
            });
            match read {
                Ok(true) => {}
                Ok(false) => return false,
                Err(err) => {
                    log::debug!("Fleet session: could not read a subagent's file: {err}");
                }
            }
        }
        true
    }

    /// What the page shows of it now.
    pub fn stats(&self, now: u64, slot: &dyn Fn(u64) -> Slot, counting: bool) -> SessionStats {
        let mut stats = SessionStats {
            counting,
            started_ms: self.facts.started_ms,
            messages_today: self.facts.messages_on(slot(now).0),
            compactions: self.facts.compactions,
            plan: self.facts.plan(),
            days: self.facts.clock.days(now, slot),
            answer_ms: self.facts.clock.answer_ms(now),
            ..SessionStats::default()
        };
        debug_assert_eq!(stats.days.len(), DAYS as usize);
        add_costs(&mut stats, &self.main, false);
        for state in self.subagents.values() {
            add_costs(&mut stats, state, true);
        }
        stats
            .models
            .sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        stats
    }
}

/// Adds one file's tokens and their cost. A model without a known price
/// adds its tokens only: a cost is never made up.
fn add_costs(stats: &mut SessionStats, state: &FileState, subagent: bool) {
    for bucket in &state.buckets {
        stats.all_time.add(&bucket.tokens);
        if prices::known(&bucket.model).is_none() {
            stats.other_model |= bucket.tokens != Tokens::default();
            continue;
        }
        let cost = bucket.tokens.weight(&bucket.model) * f64::from(bucket.hour);
        stats.all_time_cost += cost;
        if subagent {
            stats.subagents_cost += cost;
        }
        match stats.models.iter_mut().find(|(m, _)| *m == bucket.model) {
            Some(part) => part.1 += cost,
            None => stats.models.push((bucket.model.clone(), cost)),
        }
    }
}

/// The end of a transcript that was never read, for its plan: the page
/// shows it while the whole file is read.
pub fn read_end(path: &Path, slot: &dyn Fn(u64) -> Slot) -> io::Result<Facts> {
    let mut file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    let mut from = 0;
    if size > END {
        from = line_start_after(&mut file, size - END, size)?;
    }
    drop(file);
    let mut end = read_part(path, from, size, slot)?;
    // Its first line is not the session's first one.
    end.started_ms = read_part(path, 0, START, slot)?.started_ms;
    Ok(end)
}

/// How much of the end `read_end` reads.
pub const END: u64 = 4 * FIRST_WINDOW;
/// The session's first time stands within this many bytes.
const START: u64 = 64 * 1024;

/// The facts of the lines that start in this part of a file.
fn read_part(path: &Path, from: u64, to: u64, slot: &dyn Fn(u64) -> Slot) -> io::Result<Facts> {
    let mut part = Facts::default();
    let mut state = FileState {
        offset: from,
        ..FileState::default()
    };
    files::read_lines(path, &mut state, &mut |_, added| match added {
        Added::Line(line, at) if at < to => {
            part.line(line, at, slot);
            true
        }
        // The file shrank meanwhile: nothing here holds, and the next pass
        // reads it again.
        _ => false,
    })?;
    Ok(part)
}
