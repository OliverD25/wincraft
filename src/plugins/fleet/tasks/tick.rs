//! Changes one box in a task file, only after the user's click or key
//! (Fleet's constitution, 1). The step is found by its whole line, first at
//! its old place, then anywhere in its task; when it is not there word for
//! word exactly once, nothing is written. The letter in its box may differ:
//! then the box is as somebody else left it. The rest of the file, its line
//! ends and its byte order mark stay byte for byte, and the file is
//! replaced in one move. Nothing is committed.

use std::path::Path;

use super::parse;
use super::steps::{self, lines, Step};
use crate::core::config;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ticked {
    /// The box is as asked now.
    Written,
    /// It was so already.
    Same,
    /// The step has no box: old layout.
    NoBox,
    /// The step's line is not there any more, or twice.
    Moved,
    /// The file could not be read or replaced.
    Failed,
}

/// The new text of the file, pure. `task` is the step's task: two tasks of
/// a list may have the same line. An `Err` says why nothing is to be
/// written.
pub fn changed(text: &str, task: u32, step: &Step, on: bool) -> Result<String, Ticked> {
    if step.ticked.is_none() {
        return Err(Ticked::NoBox);
    }
    let found = parse::tasks(text)
        .into_iter()
        .find(|found| found.number == task)
        .ok_or(Ticked::Moved)?;
    let body = steps::read(&found.raw, found.line);
    let same: Vec<&Step> = body
        .steps()
        .filter(|now| same_line(&now.first_line, &step.first_line))
        .collect();
    let now = match (same.iter().find(|now| now.line == step.line), &same[..]) {
        (Some(now), _) => now,
        (None, [only]) => only,
        _ => return Err(Ticked::Moved),
    };
    if now.ticked == Some(on) {
        return Err(Ticked::Same);
    }
    let in_line = lines::box_at(&now.first_line).ok_or(Ticked::Moved)?;
    let bom = text.len() - text.trim_start_matches('\u{feff}').len();
    let before: usize = text[bom..]
        .split_inclusive('\n')
        .take(now.line - 1)
        .map(str::len)
        .sum();
    let at = bom + before + in_line;
    let mark = if on { "x" } else { " " };
    Ok(format!("{}{mark}{}", &text[..at], &text[at + 1..]))
}

/// The same line but for the letter in its box.
fn same_line(one: &str, two: &str) -> bool {
    let parts = |line: &str| {
        let at = lines::box_at(line)?;
        Some((line[..at].to_string(), line[at + 1..].to_string()))
    };
    parts(one).is_some_and(|one| Some(one) == parts(two))
}

pub fn set(file: &Path, task: u32, step: &Step, on: bool) -> Ticked {
    let text = match std::fs::read(file).map(String::from_utf8) {
        Ok(Ok(text)) => text,
        Ok(Err(_)) => return failed(file, "it is not UTF-8"),
        Err(err) => return failed(file, &err.to_string()),
    };
    let text = match changed(&text, task, step, on) {
        Ok(text) => text,
        Err(why) => return why,
    };
    match config::write_atomic(file, &text) {
        Ok(()) => Ticked::Written,
        Err(err) => failed(file, &err),
    }
}

fn failed(file: &Path, why: &str) -> Ticked {
    log::warn!("Fleet: could not tick a step in {}: {why}", file.display());
    Ticked::Failed
}

#[cfg(test)]
mod tests;
