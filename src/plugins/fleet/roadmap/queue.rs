//! Reading the agents' queue (`docs/agents-tasks-queue.md`) and their log
//! (`docs/agents-tasks-log/<month>.md`): the agents-tasks-queue format of the
//! user's Claude config, and the older table form of it. Pure.

use super::text::{self, date, fields, heading, item, plain, When};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    /// Who holds it, and since when.
    Held(String, Option<When>),
    /// It waits for the user: the number of the user's task, when it is said.
    User(Option<u32>),
    /// It waits for a date, another task or another party.
    Waits,
    /// Fleet does not know these words.
    Unread,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// "Q12".
    pub id: String,
    pub name: String,
    /// The stage's id, "4" or "T1"; None for a small fix.
    pub stage: Option<String>,
    /// "S", "M" or "L".
    pub size: Option<String>,
    pub state: State,
    /// The point of its stage that it moves, as written.
    pub point: Option<String>,
    /// The line of its heading or its row, from 1.
    pub line: usize,
}

/// A finished task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub id: Option<String>,
    pub name: String,
    pub when: When,
    pub line: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    pub tasks: Vec<Task>,
    pub done: Vec<Done>,
    /// It has a list of tasks, also an empty one.
    pub known: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Log {
    pub done: Vec<Done>,
    /// Entries of finished tasks with no date.
    pub undated: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    /// Before the first heading of a part, or a part of another kind.
    Other,
    Queue,
    Done,
    Dropped,
}

/// The columns of the table form.
#[derive(Clone, Copy)]
struct Columns {
    task: usize,
    stage: Option<usize>,
    size: Option<usize>,
    state: usize,
}

pub fn read(text: &str) -> Queue {
    let mut queue = Queue::default();
    let mut part = Part::Other;
    let mut open = false;
    let mut columns: Option<Columns> = None;
    for (at, line) in text::lines(text) {
        if let Some((level, words)) = heading(line) {
            open = false;
            columns = None;
            let named = numbered(words);
            let Some((id, name)) = named else {
                if level <= 2 {
                    part = part_of(words);
                    queue.known |= part == Part::Queue;
                }
                continue;
            };
            match part {
                Part::Done => {
                    // What stands under it is about this task.
                    open = true;
                    queue.done.extend(entry(Some(id), &name, at));
                }
                Part::Dropped => {}
                Part::Queue | Part::Other => {
                    queue.known = true;
                    open = true;
                    queue.tasks.push(task(id, plain(&name), at));
                }
            }
            continue;
        }
        if part == Part::Done {
            queue.done.extend(bullet(line, at).filter(|_| !open));
            continue;
        }
        if part == Part::Dropped {
            continue;
        }
        if line.trim_start().starts_with('|') {
            if let Some(found) = head(line) {
                columns = Some(found);
                queue.known = true;
            } else if let Some(columns) = columns {
                queue.tasks.extend(row(line, columns, at));
            }
            continue;
        }
        let task = queue.tasks.last_mut().filter(|_| open);
        if let Some(task) = task {
            for (name, value) in fields(line) {
                field(task, &name, value);
            }
        }
    }
    queue
}

/// The finished tasks of one month's log.
pub fn log(text: &str) -> Log {
    let mut log = Log::default();
    // An entry whose heading has no date: a line under it can hold it.
    let mut open: Option<(Option<String>, String, usize)> = None;
    for (at, line) in text::lines(text) {
        if let Some((level, words)) = heading(line) {
            log.undated += usize::from(open.take().is_some());
            if level == 1 {
                continue;
            }
            let (id, name) = match numbered(words) {
                Some((id, name)) => (Some(id), name),
                None => (None, words.to_string()),
            };
            let lower = words.to_lowercase();
            if lower.contains("\u{b7} dropped") || lower.contains("(dropped") {
                continue;
            }
            match finished_in(&lower) {
                Some((_, when)) => {
                    let end = finished_in(&name.to_lowercase()).map(|(end, _)| end);
                    let name = tidy(name.get(..end.unwrap_or(0)).unwrap_or(&name));
                    log.done.push(Done {
                        id,
                        name,
                        when,
                        line: at,
                    });
                }
                None => open = Some((id, name, at)),
            }
            continue;
        }
        if open.is_none() {
            continue;
        }
        for (name, value) in fields(line) {
            let lower = value.to_lowercase();
            if name == "state" && lower.starts_with("dropped") || name == "dropped" {
                open = None;
                break;
            }
            let says = matches!(name.as_str(), "finished" | "done" | "closed")
                || name == "state" && lower.starts_with("done");
            if let Some((when, _)) = date(value).filter(|_| says) {
                if let Some((id, name, line)) = open.take() {
                    let name = plain(&name);
                    log.done.push(Done {
                        id,
                        name,
                        when,
                        line,
                    });
                }
                break;
            }
        }
    }
    log.undated += usize::from(open.is_some());
    log
}

/// Where "done 2026-12-23" stands in a heading in small letters, and when.
fn finished_in(lower: &str) -> Option<(usize, When)> {
    lower.match_indices("done ").find_map(|(at, _)| {
        let (when, found) = date(&lower[at + 5..])?;
        (found.start == 0).then_some((at, when))
    })
}

/// A name without what the date left at its end.
fn tidy(name: &str) -> String {
    let marks = |c: char| c.is_whitespace() || ",;:\u{b7}\u{2014}\u{2013}-(".contains(c);
    let name = name.trim_end_matches(marks);
    // "(PR 7, " lost its other half with the date.
    let name = match (name.rfind(" ("), name.rfind(')')) {
        (Some(at), None) => &name[..at],
        (Some(at), Some(end)) if end < at => &name[..at],
        _ => name,
    };
    plain(name.trim_start_matches(|c: char| c.is_whitespace() || ".:\u{b7}\u{2014}".contains(c)))
}

fn entry(id: Option<String>, words: &str, line: usize) -> Option<Done> {
    let (when, at) = date(words)?;
    let before = words[..at.start].trim_end();
    let before = before.strip_suffix("done").unwrap_or(before);
    let (id, name) = if before.trim().is_empty() && id.is_none() {
        // "2026-12-14, **Q7** Name, what it brought", with dots.
        let after = plain(words[at.end..].trim_start_matches([' ', '\u{b7}', ',', ':']));
        let first = after.split(" \u{b7} ").next().unwrap_or_default();
        match numbered(first) {
            Some((id, name)) => (Some(id), name),
            None => (None, first.to_string()),
        }
    } else {
        (id, before.to_string())
    };
    Some(Done {
        id,
        name: tidy(&name),
        when,
        line,
    })
}

/// "- Q12. Name, 2026-12-23, PR 7" of the queue's list of finished tasks.
fn bullet(line: &str, at: usize) -> Option<Done> {
    let words = item(line.trim()).filter(|_| text::indent(line) < 2)?;
    match numbered(words) {
        Some((id, name)) => entry(Some(id), &name, at),
        None => entry(None, words, at),
    }
}

/// "Q12. Name" as "Q12" and what follows it.
fn numbered(words: &str) -> Option<(String, String)> {
    let words = words.trim_start_matches(['*', '`', '[']);
    let rest = words.strip_prefix('Q')?;
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if !(1..=5).contains(&digits) {
        return None;
    }
    let mut end = digits + 1;
    if words
        .as_bytes()
        .get(end)
        .is_some_and(u8::is_ascii_lowercase)
    {
        end += 1;
    }
    let (id, name) = words.split_at(end);
    let ends = name.chars().next().is_none_or(|c| !c.is_alphanumeric());
    let name = name.trim_start_matches([
        '*', '`', '.', ':', ')', ' ', '\u{2014}', '\u{2013}', '\u{b7}',
    ]);
    ends.then(|| (id.to_string(), name.to_string()))
}

fn part_of(words: &str) -> Part {
    let words = plain(words).to_lowercase();
    if words.starts_with("queue") || words.starts_with("the queue") {
        Part::Queue
    } else if words.starts_with("done") || words.starts_with("finished") {
        Part::Done
    } else if words.starts_with("dropped") {
        Part::Dropped
    } else {
        Part::Other
    }
}

fn task(id: String, name: String, line: usize) -> Task {
    Task {
        id,
        name,
        stage: None,
        size: None,
        state: State::Unread,
        point: None,
        line,
    }
}

fn field(task: &mut Task, name: &str, value: &str) {
    match name {
        "stage" if task.stage.is_none() => task.stage = stage(value),
        "size" if task.size.is_none() => task.size = size(value),
        "state" if task.state == State::Unread => task.state = state(value),
        "stage point" if task.point.is_none() => task.point = Some(plain(value)),
        _ => {}
    }
}

/// "T1 'Name'" and "Stage 4: Name" are "T1" and "4"; "none (small fix)" is
/// no stage.
fn stage(value: &str) -> Option<String> {
    let words = plain(value);
    let words = words.strip_prefix("Stage ").unwrap_or(&words);
    let id: String = words
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    (id.len() <= 6 && id.bytes().any(|b| b.is_ascii_digit())).then_some(id)
}

fn size(value: &str) -> Option<String> {
    let words = plain(value);
    let first = words.split([' ', ',', '(']).next()?;
    ["XS", "S", "M", "L", "XL"]
        .contains(&first)
        .then(|| first.to_string())
}

/// The fixed forms of a state, and "free" of the table form.
fn state(value: &str) -> State {
    let words = plain(value);
    let lower = words.to_lowercase();
    let starts = |all: &[&str]| all.iter().any(|start| lower.starts_with(start));
    if starts(&["ready", "free"]) {
        return State::Ready;
    }
    if starts(&["held", "in work", "in progress"]) {
        return held(&words);
    }
    if !starts(&["wait"]) {
        return State::Unread;
    }
    let rest = lower.split_once([':', ' ']).map_or("", |(_, rest)| rest);
    let rest = rest.trim_start_matches([':', ' ']);
    let rest = rest.strip_prefix("for ").unwrap_or(rest);
    let of_user = [
        "my-task",
        "my task",
        "your ",
        "the owner",
        "the user",
        "you",
    ];
    if !of_user.iter().any(|start| rest.starts_with(start)) {
        return State::Waits;
    }
    let own = rest.starts_with("my");
    State::User(text::tasks_named(rest).first().copied().filter(|_| own))
}

/// "held by Oven chat since 2026-12-20 12:00 (branch ...)".
fn held(words: &str) -> State {
    let by = words.split_once(" by ").map_or("", |(_, by)| by);
    let since = by.split_once(" since ").and_then(|(_, at)| date(at));
    let end = by.find(" since ").or_else(|| by.find(" ("));
    let by = end.map_or(by, |end| &by[..end]);
    let by = by.split([':', ',', ';']).next().unwrap_or_default();
    State::Held(text::cut(by.trim(), 60), since.map(|(when, _)| when))
}

/// The head of a table of tasks.
fn head(line: &str) -> Option<Columns> {
    let cells: Vec<String> = cells(line).map(|cell| plain(cell).to_lowercase()).collect();
    let at = |name: &str| cells.iter().position(|cell| cell == name);
    Some(Columns {
        task: at("task")?,
        stage: at("stage"),
        size: at("size"),
        state: at("state").or_else(|| at("holder"))?,
    })
}

fn row(line: &str, columns: Columns, at: usize) -> Option<Task> {
    let cells: Vec<&str> = cells(line).collect();
    let (id, _) = cells.iter().find_map(|cell| numbered(cell))?;
    let mut task = task(id, plain(cells.get(columns.task)?), at);
    let cell = |column: Option<usize>| cells.get(column?).copied();
    task.stage = cell(columns.stage).and_then(stage);
    task.size = cell(columns.size).and_then(size);
    task.state = cell(Some(columns.state)).map_or(State::Unread, state);
    Some(task)
}

fn cells(line: &str) -> impl Iterator<Item = &str> {
    let inside = line.trim().trim_start_matches('|').trim_end_matches('|');
    inside.split('|').map(str::trim)
}
