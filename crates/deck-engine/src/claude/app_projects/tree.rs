//! One project's value, turned into a `Space`. Only the named fields are
//! read; a message's text is looked at for a thread's name and dropped.

use std::cmp::Reverse;
use std::collections::HashMap;

use super::cursor::Bad;
use super::keys::id_of;
use super::v8::Value;
use crate::spaces::{doing_of, Doing, Space, Thread};
use crate::time::parse_iso;

/// No project has more threads or messages than this; past it a broken file
/// would only cost time.
const ROW_LIMIT: usize = 20_000;
const LINE_LIMIT: usize = 80;

pub(super) enum Problem {
    /// This one entry is not what it should be.
    Entry,
    /// The app keeps its projects in another shape now.
    Shape,
}

pub(super) struct Project {
    /// When the app wrote the entry, in ms.
    pub(super) written: u64,
    /// `None`: it has no name, or it is another kind of project.
    pub(super) space: Option<Space>,
}

impl From<Bad> for Problem {
    fn from(_: Bad) -> Problem {
        Problem::Entry
    }
}

pub(super) fn project(id: &str, value: Value<'_, '_>) -> Result<Project, Problem> {
    let written = value.get("writtenAt").and_then(Value::number).ok_or(Bad)? as u64;
    let tree = value.get("tree").ok_or(Bad)?;
    let kind = tree.get("kind").ok_or(Bad)?;
    let mut project = Project {
        written,
        space: None,
    };
    if !kind.is("code_project") {
        return Ok(project);
    }
    let rows = tree
        .get("threadList")
        .and_then(|list| list.get("rows"))
        .and_then(Value::items)
        .ok_or(Problem::Shape)?;
    let Some((name, main)) = overview(tree) else {
        return Ok(project);
    };
    let link = format!("claude://code/project/{id}");
    let threads = threads(tree, rows.take(ROW_LIMIT), &link);
    project.space = Some(Space {
        id: id.to_string(),
        name,
        doing: doing_of(main, &threads),
        as_of: written,
        newest: newest(tree),
        threads,
        link,
    });
    Ok(project)
}

/// The newest message of the main chat and of all threads, also of those
/// that rest.
fn newest(tree: Value<'_, '_>) -> Option<u64> {
    let rows = |name: &str| list(tree.get(name).and_then(|part| part.get("rows")));
    let threads = rows("threadList").filter_map(|row| time(row, "last_reply_at"));
    let messages = rows("chat").filter_map(|row| time(row, "created_at"));
    threads.chain(messages).max()
}

fn list<'a, 'd>(value: Option<Value<'a, 'd>>) -> impl Iterator<Item = Value<'a, 'd>> {
    value
        .and_then(Value::items)
        .into_iter()
        .flatten()
        .take(ROW_LIMIT)
}

fn field(value: Value<'_, '_>, name: &str) -> Option<String> {
    value.get(name).and_then(Value::text)
}

fn says(value: Value<'_, '_>, name: &str, word: &str) -> bool {
    value.get(name).is_some_and(|found| found.is(word))
}

fn time(value: Value<'_, '_>, name: &str) -> Option<u64> {
    millis(&field(value, name)?)
}

/// An RFC 3339 time, which may have a fraction of a second, as Unix ms.
fn millis(text: &str) -> Option<u64> {
    let (stamp, mut zone) = (text.get(..19)?, text.get(19..)?);
    let mut fraction = 0;
    if let Some(rest) = zone.strip_prefix('.') {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let mut scale = 100;
        for digit in rest.bytes().take(digits.min(3)) {
            fraction += u64::from(digit - b'0') * scale;
            scale /= 10;
        }
        zone = &rest[digits..];
    }
    let seconds = parse_iso(&format!("{stamp}{zone}"))?;
    u64::try_from(seconds)
        .ok()?
        .checked_mul(1000)?
        .checked_add(fraction)
}

/// The project's name and what its main chat does, both from the session of
/// its coordinator.
fn overview(tree: Value<'_, '_>) -> Option<(String, Doing)> {
    let sessions = list(tree.get("sessions").and_then(|all| all.get("sessions")));
    let session = sessions
        .filter(|session| list(session.get("tags")).any(|tag| tag.is("hearth-overview")))
        .max_by_key(|session| time(*session, "updated_at"))?;
    let title = field(session, "title")?;
    let name = title
        .strip_prefix("Project coordinator (\"")
        .and_then(|rest| rest.strip_suffix("\")"))
        .unwrap_or(&title)
        .trim();
    if name.is_empty() {
        return None;
    }
    let summary = session.get("post_turn_summary");
    let doing =
        if says(session, "worker_status", "running") || says(session, "worker_status", "working") {
            Doing::Works
        } else if says(session, "worker_status", "requires_action")
            || says(session, "status_bucket", "blocked")
            || summary.is_some_and(|summary| says(summary, "status_category", "need_input"))
        {
            Doing::Asks
        } else {
            Doing::Idle
        };
    Some((name.to_string(), doing))
}

fn threads<'a, 'd>(
    tree: Value<'a, 'd>,
    rows: impl Iterator<Item = Value<'a, 'd>>,
    project: &str,
) -> Vec<Thread> {
    let shown: Vec<(String, Doing, Value<'a, 'd>)> = rows
        .filter_map(|row| {
            let doing = if says(row, "thread_status", "working") {
                Doing::Works
            } else if says(row, "thread_status", "needs_input") {
                Doing::Asks
            } else {
                return None;
            };
            let id = field(row, "id").filter(|id| id_of(id, "cmsg_"))?;
            Some((id, doing, row))
        })
        .collect();
    let mut names: Option<Names> = None;
    let mut threads: Vec<Thread> = shown
        .into_iter()
        .map(|(id, doing, row)| {
            let name = list(row.get("bound_sessions"))
                .find_map(|session| one_line(&field(session, "title")?))
                .or_else(|| {
                    let names = names.get_or_insert_with(|| Names::of(tree));
                    names
                        .titles
                        .get(&id)
                        .or(names.links.get(&id))
                        .map(|found| found.1.clone())
                })
                .or_else(|| opening(&field(row, "body")?))
                .unwrap_or_else(|| "Thread".to_string());
            Thread {
                link: format!("{project}?thread={id}"),
                since: time(row, "last_reply_at").or_else(|| time(row, "created_at")),
                id,
                name,
                doing,
            }
        })
        .collect();
    threads.sort_by(|a, b| {
        let key = |thread: &Thread| (thread.doing != Doing::Asks, Reverse(thread.since));
        key(a).cmp(&key(b)).then_with(|| a.id.cmp(&b.id))
    });
    threads
}

/// A name per thread id, with the time of the message that gave it.
type ByThread = HashMap<String, (Option<u64>, String)>;

/// The names that the main chat's messages give to threads.
#[derive(Default)]
struct Names {
    titles: ByThread,
    links: ByThread,
}

impl Names {
    fn of(tree: Value<'_, '_>) -> Names {
        let mut names = Names::default();
        for row in list(tree.get("chat").and_then(|chat| chat.get("rows"))) {
            let Some(body) = field(row, "body") else {
                continue;
            };
            let when = time(row, "created_at");
            if body.starts_with('{') {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
                    names.message(when, &json);
                    continue;
                }
            }
            names.linked(when, &body);
        }
        names
    }

    /// A message that the app writes as JSON.
    fn message(&mut self, when: Option<u64>, json: &serde_json::Value) {
        let word = |name: &str| json.get(name).and_then(serde_json::Value::as_str);
        let thread = match word("kind") {
            Some("thread_started") => word("thread_root_id"),
            Some("device_folder_thread") => word("thread_id"),
            _ => None,
        };
        if let (Some(thread), Some(title)) = (thread, word("title").and_then(one_line)) {
            keep(&mut self.titles, thread, when, title);
        }
        if let Some(text) = word("text") {
            self.linked(when, text);
        }
    }

    /// Markdown links of the form `[words](#thread)`.
    fn linked(&mut self, when: Option<u64>, text: &str) {
        for (at, _) in text.match_indices("](#") {
            let target = &text[at + 3..];
            let Some(thread) = target.find(')').map(|end| &target[..end]) else {
                continue;
            };
            if !id_of(thread, "cmsg_") {
                continue;
            }
            if let Some(words) = words_before(&text[..at]).and_then(one_line) {
                keep(&mut self.links, thread, when, words);
            }
        }
    }
}

/// The newest message's name stays; of two as new, the later one.
fn keep(names: &mut ByThread, thread: &str, when: Option<u64>, name: String) {
    if names.get(thread).is_none_or(|old| old.0 <= when) {
        names.insert(thread.to_string(), (when, name));
    }
}

/// What stands after the `[` that the link's `]` closes. It looks back one
/// line and no further.
fn words_before(text: &str) -> Option<&str> {
    let mut open = 0;
    for (at, byte) in text.bytes().enumerate().rev().take(400) {
        match byte {
            b']' => open += 1,
            b'[' if open == 0 => return Some(&text[at + 1..]),
            b'[' => open -= 1,
            b'\n' => break,
            _ => {}
        }
    }
    None
}

fn one_line(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    Some(line.to_string())
}

/// The first words of the thread's opening message.
fn opening(body: &str) -> Option<String> {
    let mut body = body.trim_start();
    if body.starts_with("[Local:") {
        let mut open = 0usize;
        let end = body.bytes().position(|byte| {
            match byte {
                b'[' => open += 1,
                b']' => open = open.saturating_sub(1),
                _ => {}
            }
            open == 0
        })?;
        body = &body[end + 1..];
    }
    let line = one_line(body)?;
    if line.chars().count() <= LINE_LIMIT {
        return Some(line);
    }
    // One place is left for the "…".
    let (end, next) = line.char_indices().nth(LINE_LIMIT - 1)?;
    let mut cut = &line[..end];
    if !next.is_whitespace() {
        if let Some(space) = cut.rfind(char::is_whitespace) {
            cut = &cut[..space];
        }
    }
    Some(format!("{}…", cut.trim_end()))
}
