//! What the user did in each task (stage D10): Fleet's own memory, so a
//! tick stays when an agent overwrites the task file, and Continue finds
//! the step after a restart. Pure, but for `load` and `save`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::steps::{Body, Step};

/// What the user said about one step, at a time in unix milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub at: u64,
    /// None: done. Some: it looks wrong, with what the user saw (may be "").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrong: Option<String>,
}

/// One task's walk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Walk {
    /// By `Step::key`.
    pub said: BTreeMap<String, Said>,
    /// The step the user is on, by its key.
    pub on: Option<String>,
    /// The option picked in a decision.
    pub choice: Option<String>,
    /// The last tick, note or pick; 0 for none.
    pub last: u64,
    /// When the report was copied; a later tick clears it.
    pub reported: Option<u64>,
}

/// Every walk, by the project's folder (`read::key`) and the task's number.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub projects: BTreeMap<String, BTreeMap<u32, Walk>>,
}

/// How a step stands, from the file and the memory together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stand {
    Open,
    /// The user ticked it, at this time.
    Yours(u64),
    /// Ticked in the file by someone else.
    Agent,
    Wrong(u64, String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub done: usize,
    pub wrong: usize,
    /// A range such as "1-4" counts as four.
    pub total: usize,
}

/// The user's word wins over the file.
pub fn stand(step: &Step, walk: Option<&Walk>) -> Stand {
    let _ = (step, walk);
    Stand::Open
}

pub fn counts(body: &Body, walk: Option<&Walk>) -> Counts {
    let _ = (body, walk);
    Counts::default()
}

/// The step to frame: the one the user is on when it still exists, else the
/// first open one, else None (every step is through).
pub fn current<'a>(body: &'a Body, walk: Option<&Walk>) -> Option<&'a Step> {
    let _ = (body, walk);
    None
}

/// What the user pastes into the project's chat: "107 done",
/// "3: Keep the old token", or
/// "107: steps 9, 11-13 done. Step 10 looks wrong: \"...\". Not done: 14-20."
/// Only the steps the user went through are named as done.
pub fn report(number: u32, body: &Body, walk: Option<&Walk>) -> String {
    let _ = (number, body, walk);
    String::new()
}

/// The task to continue: the one with the newest `last` that is still
/// open, has a step left and was not reported.
pub fn to_continue(memory: &Memory, project: &Path, open: &[(u32, Body)]) -> Option<u32> {
    let _ = (memory, project, open);
    None
}

/// A missing or broken file is an empty memory (a broken one is kept beside
/// as `.bad`, and logged).
pub fn load(path: &Path) -> Memory {
    let _ = path;
    Memory::default()
}

pub fn save(path: &Path, memory: &Memory) {
    let _ = (path, memory);
}
