//! What the user did in each task (stage D10): Fleet's own memory, so a
//! tick stays when an agent overwrites the task file, and Continue finds
//! the step after a restart. Pure, but for `load` and `save`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::read::{self, Project};
use super::steps::{lines, plain, Block, Body, Step};
use super::walks::Say;
use crate::core::config;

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

impl Memory {
    pub fn walk(&self, project: &Path, number: u32) -> Option<&Walk> {
        self.projects.get(&read::key(project))?.get(&number)
    }

    pub fn walk_mut(&mut self, project: &Path, number: u32) -> &mut Walk {
        let walks = self.projects.entry(read::key(project)).or_default();
        walks.entry(number).or_default()
    }

    /// Drops the walks of tasks that are closed for a while, in the
    /// projects that were read. True when any went.
    pub fn forget(&mut self, projects: &[Project], now: u64) -> bool {
        let mut any = false;
        for project in projects {
            let Some(walks) = self.projects.get_mut(&read::key(&project.path)) else {
                continue;
            };
            let open: BTreeSet<u32> = project.tasks.iter().map(|task| task.number).collect();
            let before = walks.len();
            walks.retain(|number, walk| {
                let used = walk.last.max(walk.reported.unwrap_or(0));
                open.contains(number) || now.saturating_sub(used) < FORGET_AFTER
            });
            any |= walks.len() < before;
        }
        self.projects.retain(|_, walks| !walks.is_empty());
        any
    }
}

/// How long the walk of a closed task is kept: 30 days.
const FORGET_AFTER: u64 = 30 * 24 * 60 * 60 * 1000;

impl Walk {
    /// What the user says about a step. The answer is what its box in the
    /// file must become; None leaves the file alone.
    pub fn say(&mut self, body: &Body, key: &str, say: Say, now: u64) -> Option<bool> {
        let step = body.steps().find(|step| step.key == key)?;
        let was = self.said.remove(key);
        let was_done = was.as_ref().is_some_and(|said| said.wrong.is_none());
        self.last = now;
        self.reported = None;
        let ticked = step.ticked == Some(true);
        let (wrong, set) = match say {
            Say::Done => (None, Some(true)),
            Say::Wrong(note) => (Some(one_line(&note)), (was_done && ticked).then_some(false)),
            Say::Open => {
                self.on = Some(key.to_string());
                return (ticked && (was_done || was.is_none())).then_some(false);
            }
        };
        self.said.insert(key.to_string(), Said { at: now, wrong });
        self.on = next_open(body, self, key).map(|step| step.key.clone());
        set
    }

    /// Picks an option, or clears it when it is the picked one. A cleared
    /// pick leaves nothing behind: a task with no tick is not begun then.
    pub fn choose(&mut self, choice: &str, now: u64) {
        self.reported = None;
        if self.choice.as_deref() == Some(choice) {
            self.choice = None;
            self.last = self.said.values().map(|said| said.at).max().unwrap_or(0);
        } else {
            self.choice = Some(choice.to_string());
            self.last = now;
        }
    }
}

/// The next open step after this one, else the first open one.
pub fn next_open<'a>(body: &'a Body, walk: &Walk, key: &str) -> Option<&'a Step> {
    let open = |step: &&Step| stand(step, Some(walk)) == Stand::Open;
    let after = body.steps().skip_while(|step| step.key != key).skip(1);
    let mut after = after.filter(open);
    after.next().or_else(|| body.steps().find(open))
}

fn one_line(note: &str) -> String {
    note.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The user's word wins over the file.
pub fn stand(step: &Step, walk: Option<&Walk>) -> Stand {
    match walk.and_then(|walk| walk.said.get(&step.key)) {
        Some(Said { at, wrong: None }) => Stand::Yours(*at),
        Some(Said {
            at,
            wrong: Some(note),
        }) => Stand::Wrong(*at, note.clone()),
        None if step.ticked == Some(true) => Stand::Agent,
        None => Stand::Open,
    }
}

pub fn counts(body: &Body, walk: Option<&Walk>) -> Counts {
    let mut counts = Counts::default();
    for step in body.steps() {
        let many = range(step).map_or(1, |(from, to)| (to - from + 1) as usize);
        counts.total += many;
        match stand(step, walk) {
            Stand::Open => {}
            Stand::Yours(_) | Stand::Agent => counts.done += many,
            Stand::Wrong(..) => counts.wrong += many,
        }
    }
    counts
}

/// The numbers of a step's label: "9" is (9, 9), "1-4" is (1, 4).
fn range(step: &Step) -> Option<(u32, u32)> {
    let (from, to) = step
        .label
        .split_once('-')
        .unwrap_or((&step.label, &step.label));
    let from: u32 = from.parse().ok()?;
    let to: u32 = to.parse().ok()?;
    Some((from, to.max(from)))
}

/// The step to frame: the one the user is on when it still exists, else the
/// first open one, else None (every step is through).
pub fn current<'a>(body: &'a Body, walk: Option<&Walk>) -> Option<&'a Step> {
    let on = walk.and_then(|walk| walk.on.as_deref());
    on.and_then(|key| body.steps().find(|step| step.key == key))
        .or_else(|| body.steps().find(|step| stand(step, walk) == Stand::Open))
}

/// Each step with the name of its part, which is "" when the numbers alone
/// say which step is meant.
pub fn in_parts(body: &Body) -> Vec<(String, &Step)> {
    let mut seen = BTreeSet::new();
    let numbers = body.steps().filter_map(range);
    let twice = numbers.fold(false, |twice, (from, _)| !seen.insert(from) || twice);
    let mut part = String::new();
    let mut found = Vec::new();
    for block in &body.blocks {
        match block {
            Block::Heading(words) if twice => part = part_name(words),
            Block::Step(step) => found.push((part.clone(), step)),
            _ => {}
        }
    }
    found
}

/// "Part B" of "Part B. Codex", else the start of the words.
fn part_name(words: &str) -> String {
    if lines::is_part(words) {
        let two: Vec<&str> = words.split_whitespace().take(2).collect();
        return two.join(" ").trim_end_matches(['.', ':', ',']).to_string();
    }
    let mut name: String = words.chars().take(NAME_CHARS).collect();
    if name.len() < words.len() {
        name = format!("{}\u{2026}", name.trim_end());
    }
    name
}

const NAME_CHARS: usize = 40;

/// The name of a step with no number: "Part A", or its first words.
fn name(step: &Step) -> String {
    let words = quiet(&one_line(&plain(&step.words)));
    if lines::is_part(&words) {
        part_name(&words)
    } else {
        format!("\"{}\"", part_name(&words))
    }
}

/// How one step is called in a report: "step 9", "Part B step 1", "Part A".
pub fn step_name(part: &str, step: &Step) -> String {
    if step.label.is_empty() {
        return name(step);
    }
    let word = if step.label.contains('-') {
        "steps"
    } else {
        "step"
    };
    format!("{part} {word} {}", step.label).trim().to_string()
}

/// "steps 9, 11-13" of these steps; without the word when `bare`.
fn names(steps: &[(String, &Step)], bare: bool) -> String {
    // Of each part: its name, its runs of numbers, its steps with no number.
    type Group<'a> = (&'a str, Vec<(u32, u32)>, Vec<String>);
    let mut groups: Vec<Group> = Vec::new();
    for (part, step) in steps {
        if groups.last().is_none_or(|(last, ..)| last != part) {
            groups.push((part, Vec::new(), Vec::new()));
        }
        let Some((_, runs, others)) = groups.last_mut() else {
            continue;
        };
        match (range(step), runs.last_mut()) {
            (Some((from, to)), Some(last)) if last.1 + 1 == from => last.1 = to,
            (Some(run), _) => runs.push(run),
            (None, _) => others.push(name(step)),
        }
    }
    let mut all = Vec::new();
    for (part, runs, others) in groups {
        all.extend(others);
        let one = matches!(runs[..], [(from, to)] if from == to);
        let runs: Vec<String> = runs
            .iter()
            .map(|(from, to)| match from == to {
                true => from.to_string(),
                false => format!("{from}-{to}"),
            })
            .collect();
        if runs.is_empty() {
            continue;
        }
        let word = match (bare, one) {
            (true, _) => "",
            (_, true) => "step ",
            _ => "steps ",
        };
        let part = if part.is_empty() {
            String::new()
        } else {
            format!("{part} ")
        };
        all.push(format!("{part}{word}{}", runs.join(", ")));
    }
    all.join(", ")
}

/// Text that stands between quotes in the report.
fn quiet(text: &str) -> String {
    text.replace(['"', '\u{201c}', '\u{201d}'], "'")
}

/// What the user pastes into the project's chat: "107 done",
/// "3: Keep the old token", or
/// "107: steps 9, 11-13 done. Step 10 looks wrong: \"...\". Not done: 14-20."
/// Only the steps the user went through are named as done. When the parts
/// of a task count from 1 again, each number has its part: "Part B step 1".
pub fn report(number: u32, body: &Body, walk: Option<&Walk>) -> String {
    let choice = walk.and_then(|walk| walk.choice.as_deref());
    let picked = choice.map(one_line);
    let steps = in_parts(body);
    if steps.is_empty() && body.choices().next().is_some() {
        return match picked {
            Some(choice) => format!("{number}: {choice}"),
            None => format!("{number}: nothing picked yet"),
        };
    }
    let stands: Vec<Stand> = steps.iter().map(|(_, step)| stand(step, walk)).collect();
    let of = |wanted: fn(&Stand) -> bool| -> Vec<(String, &Step)> {
        let both = steps.iter().zip(&stands);
        both.filter(|(_, stand)| wanted(stand))
            .map(|(step, _)| step.clone())
            .collect()
    };
    let open = of(|stand| *stand == Stand::Open);
    let wrong = of(|stand| matches!(stand, Stand::Wrong(..)));
    let picked = picked.map(|choice| full_stop(format!("Picked: {choice}")));
    if open.is_empty() && wrong.is_empty() {
        let end = picked.map_or(String::new(), |picked| format!(". {picked}"));
        return format!("{number} done{end}");
    }
    let mut parts = Vec::new();
    let done = of(|stand| matches!(stand, Stand::Yours(_)));
    if !done.is_empty() {
        parts.push(format!("{} done.", names(&done, false)));
    }
    for ((part, step), stand) in steps.iter().zip(&stands) {
        if let Stand::Wrong(_, note) = stand {
            let name = step_name(part, step);
            let look = if step.label.contains('-') {
                "look wrong"
            } else {
                "looks wrong"
            };
            let note = quiet(&one_line(note));
            parts.push(match note.is_empty() {
                true => format!("{name} {look}."),
                false => format!("{name} {look}: \"{note}\"."),
            });
        }
    }
    if !open.is_empty() {
        parts.push(format!("not done: {}.", names(&open, true)));
    }
    parts.extend(picked);
    let later = parts.split_off(1);
    let later: String = later
        .iter()
        .map(|part| format!(" {}", capital(part)))
        .collect();
    format!("{number}: {}{later}", parts[0])
}

/// An option's name may already end its sentence, also inside quotes.
fn full_stop(mut text: String) -> String {
    let words = text.trim_end_matches(['"', '\'', '\u{201d}', '\u{2019}', ')']);
    if !words.ends_with(['.', '!', '?', '\u{2026}']) {
        text.push('.');
    }
    text
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The task to continue: the one with the newest `last` that is still
/// open, has a step left and was not reported.
pub fn to_continue(memory: &Memory, project: &Path, open: &[(u32, Body)]) -> Option<u32> {
    let walks = memory.projects.get(&read::key(project))?;
    open.iter()
        .filter_map(|(number, body)| {
            let walk = walks.get(number)?;
            let left = body
                .steps()
                .any(|step| stand(step, Some(walk)) == Stand::Open);
            (walk.last > 0 && walk.reported.is_none() && left).then_some((walk.last, *number))
        })
        .max()
        .map(|(_, number)| number)
}

/// A missing or broken file is an empty memory (a broken one is kept beside
/// as `.bad`, and logged).
pub fn load(path: &Path) -> Memory {
    open(path).unwrap_or_else(|err| {
        log::warn!("Fleet: could not read what you did in your tasks: {err}");
        Memory::default()
    })
}

/// An error only when the file is there and cannot be read now.
fn open(path: &Path) -> Result<Memory, Error> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Memory::default()),
        Err(err) => return Err(err),
    };
    Ok(serde_json::from_slice(&bytes).unwrap_or_else(|err| {
        let bad = path.with_extension("json.bad");
        log::warn!("Fleet: {} is broken ({err}); kept as .bad", path.display());
        config::replace_file(path, &bad);
        Memory::default()
    }))
}

pub fn save(path: &Path, memory: &Memory) {
    let text = match serde_json::to_string_pretty(memory) {
        Ok(text) => text,
        Err(err) => return log::warn!("Fleet: could not write your task steps: {err}"),
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save what you did in your tasks: {err}");
    }
}

/// Saves one walk and leaves the others as the file has them: the window
/// and `wincraft tasks tick` both write it.
pub fn put(path: &Path, project: &Path, number: u32, walk: Walk) {
    match open(path) {
        Ok(mut memory) => {
            *memory.walk_mut(project, number) = walk;
            save(path, &memory);
        }
        Err(err) => log::warn!("Fleet: could not save what you did in your tasks: {err}"),
    }
}

#[cfg(test)]
mod tests;
