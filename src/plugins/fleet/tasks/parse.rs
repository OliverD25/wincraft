//! Reading a project's `docs/my-tasks.md` (the my-tasks format of the
//! user's Claude config, `skills/my-tasks/format.md`) into its open tasks.
//! Pure: text in, tasks out; it never panics on a file it cannot read, it
//! skips what does not fit.
//!
//! The rules:
//! - An open task is a `### N. Title` heading (`N)` and `N:` work too)
//!   before the `## Done` section, if the file has one. A heading with no
//!   number is skipped: the user closes a task by its number.
//! - Headings inside fenced code blocks do not count.
//! - The task's text is every line under its heading up to the next `##`
//!   or `###` heading.
//! - Ready or waiting: the first `**State:**` line decides. It waits when
//!   the state starts with `Wait:`, `Wait ` or `Waiting` (any case).
//!   Everything else is ready, also `Waits for your answer` (the user can
//!   answer now), `Partly ready` and `Partly done`.
//! - A `**Wait:**` line makes the task wait too, unless it says `none` or
//!   `no`; so a task with no State line is ready unless such a line exists.
//! - Kind and Added come from the `**Kind:** test · **Added:** 2026-11-08
//!   (PC)` line; either may be missing.
//! - CRLF and LF both work.

/// How many first lines hold the `Next number:` line.
pub const HEAD_LINES: usize = 20;

/// The `Next number: N` of a file's first lines; 0 when there is none.
pub fn next_number(head: &str) -> u32 {
    head.trim_start_matches('\u{feff}')
        .lines()
        .take(HEAD_LINES)
        .find_map(|line| {
            let rest = strip_prefix_ignore_case(
                line.trim().trim_start_matches(['-', '*', ' ']),
                "next number",
            )?;
            let rest = rest.trim_start_matches(['*', ':', ' ']);
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .unwrap_or(0)
}

/// One open task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub number: u32,
    pub title: String,
    pub kind: Option<String>,
    /// The first line of its State, as written.
    pub state: Option<String>,
    /// The Added date, or whatever stands before the first space.
    pub added: Option<String>,
    pub ready: bool,
    /// The line of its `###` heading, counted from 1.
    pub line: usize,
    /// The lines under its heading, with the bold marks taken out.
    pub text: String,
    /// The same lines as written, for `steps::read`.
    pub raw: String,
}

/// The open tasks of a file's text, in the file's order.
pub fn tasks(text: &str) -> Vec<Task> {
    let mut found = Vec::new();
    let mut current: Option<(Task, Vec<&str>, bool)> = None;
    let mut fenced = false;
    for (at, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if !fenced && (level == 2 || level == 3) && line[level..].starts_with([' ', '\t']) {
            if let Some(task) = current.take() {
                found.push(finish(task));
            }
            let words = line[level..].trim();
            if level == 2 && words.to_lowercase().starts_with("done") {
                return found;
            }
            if level == 3 {
                current = heading(words, at + 1).map(|task| (task, Vec::new(), false));
            }
            continue;
        }
        if let Some((task, lines, wait_line)) = current.as_mut() {
            lines.push(line);
            if let Some(value) = field(line, "State") {
                if task.state.is_none() {
                    task.state = Some(value.to_string());
                }
            } else if let Some(value) = field(line, "Wait") {
                *wait_line |= waits_line(value);
            } else if let Some(value) = field(line, "Kind") {
                let (kind, added) = kind_and_added(value);
                task.kind = task.kind.take().or(kind);
                task.added = task.added.take().or(added);
            } else if let Some(value) = field(line, "Added") {
                task.added = task.added.take().or_else(|| first_word(value));
            }
        }
    }
    if let Some(task) = current {
        found.push(finish(task));
    }
    found
}

fn finish((mut task, lines, wait_line): (Task, Vec<&str>, bool)) -> Task {
    let state_waits = task.state.as_deref().is_some_and(waits);
    task.ready = !(state_waits || wait_line);
    let text: Vec<String> = lines.iter().map(|line| line.replace("**", "")).collect();
    task.text = text.join("\n").trim().to_string();
    task.raw = lines.join("\n");
    task
}

/// `12. Title` as a task; None when it has no number.
fn heading(words: &str, line: usize) -> Option<Task> {
    let digits: String = words.chars().take_while(char::is_ascii_digit).collect();
    let number = digits.parse::<u32>().ok()?;
    let rest = words[digits.len()..].trim_start_matches(['.', ')', ':']);
    let title = rest.trim().to_string();
    Some(Task {
        number,
        title,
        kind: None,
        state: None,
        added: None,
        ready: true,
        line,
        text: String::new(),
        raw: String::new(),
    })
}

/// A title and the minutes its last brackets hold: "Try it (about 5
/// minutes left)" is "Try it" and 5. The first number with a unit counts,
/// and "1 hour 30 minutes" is 90. Brackets with no time stay in the title.
/// The task keeps its whole title: a hidden task is known by it.
pub fn title_and_minutes(title: &str) -> (&str, Option<u32>) {
    let brackets = title
        .trim_end()
        .strip_suffix(')')
        .and_then(|start| start.rsplit_once('('));
    match brackets.and_then(|(name, inside)| Some((name, minutes(inside)?))) {
        Some((name, minutes)) if !name.trim().is_empty() => (name.trim_end(), Some(minutes)),
        _ => (title, None),
    }
}

/// The first number that has a unit of time right after it, in minutes.
fn minutes(text: &str) -> Option<u32> {
    let text = text.to_lowercase();
    let mut parts: Vec<&str> = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        // "5min" is a number and its unit too.
        let digits = word.len() - word.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (number, unit) = word.split_at(digits);
        parts.extend([number, unit].into_iter().filter(|part| !part.is_empty()));
    }
    let time = |at: usize| -> Option<(u32, u32)> {
        let number = parts.get(at)?.parse::<u32>().ok()?;
        let unit = match parts.get(at + 1)?.trim_end_matches('.') {
            "min" | "mins" | "minute" | "minutes" => 1,
            "h" | "hour" | "hours" => 60,
            _ => return None,
        };
        Some((number.checked_mul(unit)?, unit))
    };
    let (at, (first, unit)) = (0..parts.len()).find_map(|at| Some((at, time(at)?)))?;
    let rest = match time(at + 2) {
        Some((rest, 1)) if unit == 60 => rest,
        _ => 0,
    };
    first.checked_add(rest)
}

/// The value of a `- **Label:** value` line (the dash may be `*` or
/// missing, and the colon may stand after the bold mark).
pub fn field<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    let line = line.trim_start();
    let line = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .unwrap_or(line)
        .trim_start();
    let rest = line.strip_prefix("**")?;
    let rest = strip_prefix_ignore_case(rest, label)?;
    let rest = rest
        .strip_prefix(":**")
        .or_else(|| rest.strip_prefix("**:"))?;
    Some(rest.trim())
}

fn strip_prefix_ignore_case<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let head = text.get(..start.len())?;
    head.eq_ignore_ascii_case(start)
        .then(|| &text[start.len()..])
}

/// A State that means the task waits.
pub fn waits(state: &str) -> bool {
    let state = state.trim().to_lowercase();
    state.starts_with("wait:")
        || state.starts_with("wait ")
        || state == "wait"
        || state.starts_with("waiting")
}

/// A `Wait:` line that holds the task back: anything but "none" or "no".
fn waits_line(value: &str) -> bool {
    let word: String = value
        .trim()
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    !value.trim().is_empty() && word != "none" && word != "no"
}

/// `test · **Added:** 2026-11-08 (PC)` as ("test", "2026-11-08").
fn kind_and_added(value: &str) -> (Option<String>, Option<String>) {
    let (kind, rest) = match value.find('\u{b7}') {
        Some(at) => (&value[..at], &value[at + '\u{b7}'.len_utf8()..]),
        None => (value, ""),
    };
    let kind = kind.trim().trim_matches('*').trim();
    let added = field(rest.trim(), "Added").and_then(first_word);
    ((!kind.is_empty()).then(|| kind.to_string()), added)
}

/// When an agent checked the tasks last: the newest "Checked 2026-12-22" or
/// "Checked 2026-12-22, 21:23" of their states, else the date of the
/// file's "Updated:" line.
pub fn checked(text: &str, tasks: &[Task]) -> Option<String> {
    let mut newest = None;
    for task in tasks {
        let mut in_state = false;
        for line in task.raw.lines() {
            let starts = line.trim_start().starts_with(['-', '*', '#']);
            if starts || line.trim().is_empty() {
                in_state = field(line, "State").is_some();
            }
            if in_state {
                newest = newest.max(dates_after(line, "Checked ").max());
            }
        }
    }
    newest.or_else(|| {
        let head = text.trim_start_matches('\u{feff}').lines().take(HEAD_LINES);
        head.filter(|line| line.trim_start().starts_with("Updated:"))
            .find_map(|line| dates_after(line, "Updated: ").next())
    })
}

/// The dates right after a word, each with the time that follows it.
fn dates_after<'a>(line: &'a str, word: &'a str) -> impl Iterator<Item = String> + 'a {
    line.match_indices(word).filter_map(move |(at, _)| {
        let rest = &line[at + word.len()..];
        let date = rest.get(..10).filter(|date| is_date(date.as_bytes()))?;
        let time = rest[10..].strip_prefix(", ").and_then(|rest| rest.get(..5));
        let time = time.filter(|time| {
            let digits = time.bytes().enumerate();
            digits.fold(true, |fits, (at, byte)| {
                fits && if at == 2 {
                    byte == b':'
                } else {
                    byte.is_ascii_digit()
                }
            })
        });
        Some(match time {
            Some(time) => format!("{date}, {time}"),
            None => date.to_string(),
        })
    })
}

/// Whether ten bytes are a date such as "2026-12-22".
pub fn is_date(bytes: &[u8]) -> bool {
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn first_word(value: &str) -> Option<String> {
    value
        .split_whitespace()
        .next()
        .map(|word| word.trim_end_matches([',', '.', ';']).to_string())
        .filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests;
