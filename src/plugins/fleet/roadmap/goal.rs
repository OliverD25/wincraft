//! Reading a goal plan (`docs/goal-plans/*.md`, the roadmap-goal-plan
//! format of the user's Claude config): its name, its goal, how many of its
//! tasks are done and what of the user it waits for. Pure.

use super::stages::GoalLine;
use super::text::{self, date, fields, heading, plain};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Active,
    /// Nothing can be done before something outside happens; looked at again
    /// on this day.
    Waiting(Option<i32>),
    Paused,
    /// Its points are met since this day.
    Finished(Option<i32>),
    /// The user closed it before that.
    Closed(Option<i32>),
    Dropped,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Goal {
    /// "G3".
    pub id: String,
    pub name: String,
    pub words: Option<String>,
    /// How many of its tasks are done, and of how many.
    pub done: Option<(u32, u32)>,
    /// The user's tasks it waits for.
    pub waits: Vec<u32>,
    pub state: Option<State>,
}

/// One plan's file. A file with no box at its top has no state.
pub fn read(text: &str) -> Goal {
    let mut goal = Goal::default();
    let mut section = String::new();
    let mut rows = (0, 0);
    for (_, line) in text::lines(text) {
        if let Some((level, words)) = heading(line) {
            if level == 1 && goal.id.is_empty() {
                (goal.id, goal.name) = titled(words).unwrap_or_default();
            }
            section = plain(words).to_lowercase();
            continue;
        }
        if let Some(boxed) = line.trim().strip_prefix('>') {
            the_box(boxed.trim(), &mut goal);
        } else if section.starts_with("waits for you") {
            for number in waits(line) {
                if !goal.waits.contains(&number) {
                    goal.waits.push(number);
                }
            }
        } else if section == "tasks" {
            match row(line) {
                Some(true) => rows = (rows.0 + 1, rows.1 + 1),
                Some(false) => rows.1 += 1,
                None => {}
            }
        }
    }
    if goal.done.is_none() && rows.1 > 0 {
        goal.done = Some(rows);
    }
    goal
}

/// A plan of the roadmap's list whose file is gone or cannot be read: what
/// the line itself says.
pub fn of_line(line: &GoalLine) -> Goal {
    let bare = line
        .words
        .trim_start_matches(|c: char| c != '*' && !c.is_ascii_alphanumeric());
    let named = bare
        .strip_prefix("**")
        .and_then(|rest| rest.split("**").next());
    let (id, name) = named
        .and_then(titled)
        .unwrap_or_else(|| (line.id.clone(), quoted(bare)));
    let mut parts = line.words.split(" \u{b7} ");
    let words = parts.find_map(|part| part.trim().strip_prefix("Goal:"));
    Goal {
        id,
        name,
        words: words.map(plain).filter(|words| !words.is_empty()),
        done: counts(&line.words),
        waits: Vec::new(),
        state: Some(line.state),
    }
}

/// The name in "G1 'Name' \u{b7} 2026-12-01".
fn quoted(line: &str) -> String {
    let first = line.split(" \u{b7} ").next().unwrap_or_default();
    let opens = ['\'', '"', '\u{2018}', '\u{201c}', '\u{ab}'];
    let closes = ['\'', '"', '\u{2019}', '\u{201d}', '\u{bb}'];
    let inside = first.split_once(opens).and_then(|(_, rest)| {
        let end = rest.rfind(closes)?;
        Some(plain(&rest[..end]))
    });
    inside.unwrap_or_default()
}

/// "Goal plan G2 'Name'" as "G2" and "Name".
fn titled(words: &str) -> Option<(String, String)> {
    let words = plain(words);
    let words = words.strip_prefix("Goal plan ").unwrap_or(&words);
    let (id, name) = words.split_once(' ').unwrap_or((words, ""));
    let digits = id.strip_prefix('G')?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let quotes = |c: char| {
        c.is_whitespace() || "'\"\u{2018}\u{2019}\u{201c}\u{201d}\u{ab}\u{bb}:\u{2014}-".contains(c)
    };
    Some((id.to_string(), name.trim_matches(quotes).to_string()))
}

fn the_box(words: &str, goal: &mut Goal) {
    if goal.state.is_none() {
        if let Some(from) = words.strip_prefix("**") {
            goal.state = state(from.split("**").next().unwrap_or_default());
        }
    }
    if let Some(State::Waiting(day @ None)) = &mut goal.state {
        // The goal's own sentence can name a day too.
        if words.starts_with("**Waits for") || words.contains("Waiting") {
            *day = until(words);
        }
    }
    if goal.done.is_none() {
        goal.done = counts(words);
    }
    if goal.words.is_none() {
        let mut all = fields(words).into_iter();
        let named = all.find(|(name, _)| name == "goal");
        goal.words = named
            .map(|(_, value)| plain(value))
            .filter(|w| !w.is_empty());
    }
}

/// The state in "Closed 2026-12-02, partly", with or without its mark.
fn state(said: &str) -> Option<State> {
    let lower = said.to_lowercase();
    let first = lower.trim_start_matches(|c: char| !c.is_alphabetic());
    let first: String = first.chars().take_while(|c| c.is_alphabetic()).collect();
    let day = date(said).map(|(when, _)| when.day);
    Some(match first.as_str() {
        "active" => State::Active,
        "waiting" => State::Waiting(None),
        "paused" => State::Paused,
        "closed" if lower.contains("partly") => State::Closed(day),
        "finished" | "done" | "closed" => State::Finished(day),
        "dropped" => State::Dropped,
        _ => return None,
    })
}

/// The state that a line of the roadmap's list has: by its mark, and with
/// no mark a line after "Last closed:" is `closed`.
pub fn state_of_line(words: &str, closed: bool) -> Option<State> {
    let mark = words.chars().next()?;
    Some(match mark {
        '\u{1f7e1}' | '\u{26d4}' => State::Active,
        '\u{23f3}' => State::Waiting(until(words)),
        '\u{23f8}' => State::Paused,
        '\u{2705}' => State::Finished(ended(words)),
        '\u{1f7e0}' => State::Closed(ended(words)),
        '\u{2716}' => State::Dropped,
        _ if closed && words.contains("partly") => State::Closed(ended(words)),
        _ if closed => State::Finished(ended(words)),
        _ => return None,
    })
}

/// The day right after "check again on" or "until".
fn until(words: &str) -> Option<i32> {
    let lower = words.to_ascii_lowercase();
    ["check again", "until"].iter().find_map(|name| {
        let after = &words[lower.find(name)? + name.len()..];
        let (when, at) = date(after)?;
        (at.start < 12).then_some(when.day)
    })
}

/// The day a plan of the list ended: "2026-11-20 to 2026-11-26" or
/// "finished 2026-11-26".
fn ended(words: &str) -> Option<i32> {
    let other = |part: &&str| {
        let starts = ["made", "Goal", "["];
        !starts.iter().any(|start| part.trim().starts_with(start))
    };
    let mut parts = words.split(" \u{b7} ").skip(1).filter(other);
    parts.find_map(|mut part| {
        let mut last = None;
        while let Some((when, at)) = date(part) {
            last = Some(when.day);
            part = &part[at.end..];
        }
        last
    })
}

/// The numbers of "3 of 7 tasks done"; None when they make no sense.
fn counts(words: &str) -> Option<(u32, u32)> {
    let words = words.replace("**", "");
    words.match_indices(" of ").find_map(|(at, _)| {
        let before = words[..at].rsplit(|c: char| !c.is_ascii_digit()).next()?;
        let after = &words[at + 4..];
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        let tasks = after[digits..].trim_start().starts_with("task");
        let (done, all) = (before.parse().ok()?, after[..digits].parse().ok()?);
        (tasks && done <= all).then_some((done, all))
    })
}

/// A row of the table of tasks: whether it is done. A dropped one and the
/// table's head are none.
fn row(line: &str) -> Option<bool> {
    let first = line.trim().strip_prefix('|')?.split('|').next()?.trim();
    if first.starts_with('\u{2716}') {
        return None;
    }
    text::mark(first).map(|(done, _)| done)
}

/// "- [12 Place one real order](../my-tasks.md)" is task 12.
fn waits(line: &str) -> Vec<u32> {
    let linked = line.match_indices('[').filter_map(|(at, _)| {
        let rest = line[at + 1..].trim_start_matches("task ");
        let target = rest.split_once("](")?.1;
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        let own = target.split(')').next()?.contains("my-tasks");
        rest[..digits].parse().ok().filter(|_| own)
    });
    let linked: Vec<u32> = linked.collect();
    if linked.is_empty() {
        return text::tasks_named(line);
    }
    linked
}
