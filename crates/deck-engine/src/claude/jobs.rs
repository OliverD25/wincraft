//! Background jobs of a Claude Code chat, for Custom WindowDeck's
//! "Background" status. The session file does not list them, but the chat's
//! transcript does: `%USERPROFILE%\.claude\projects\<folder>\<cliSessionId>.jsonl`.
//! A job starts with a tool result that holds `"backgroundTaskId":"<id>"`
//! (a background command) or `"status":"async_launched"` with
//! `"agentId":"<id>"` (a background subagent). A subagent that finished and
//! is sent a new message works again: its result holds
//! `"resumedAgentId":"<id>"`, and the same id starts once more. A job ends
//! with a task notice
//! (`<task-id><id></task-id>` and a `<status>`), or when the chat stops it
//! with the `TaskStop` tool.
//!
//! A notice is written up to three times: a `queue-operation` "enqueue"
//! when it arrives, then "remove" and a `queued_command` attachment when
//! the chat reads it. The chat may resume the subagent between the two, so
//! only the first copy ends the job (a resumed subagent showed as Done on
//! 2026-12-17).
//!
//! Text is searched, not parsed as JSON, so a line of an unknown shape
//! means "no job", never a wrong status. `transcripts` reads the files.

use std::collections::{HashMap, HashSet};

use super::transcript::{is_request_copy, COPY_HEAD};
use crate::time::timestamp_ms;

/// A job that started this long ago and never ended is ignored: the app may
/// have been closed while it ran, and then no end notice is ever written.
pub const MAX_JOB_AGE_MS: u64 = 3 * 60 * 60 * 1000;

/// How far after a `<task-id>` its `<status>` may be, in bytes.
const STATUS_REACH: usize = 400;

/// What was read of one transcript: how far, and which jobs are open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// Bytes of the file already read.
    offset: u64,
    /// The unfinished last line, kept for the next read.
    partial: Vec<u8>,
    /// Open jobs: id and start time in Unix milliseconds.
    open: HashMap<String, u64>,
    /// Jobs that ended. A later line that only quotes such an id (a grep
    /// result, a log) must not open it again.
    ended: HashSet<String>,
    /// Ids whose notice was queued and not yet read by the chat: the later
    /// copies of that notice end nothing.
    queued: HashSet<String>,
}

impl Scan {
    /// Reads bytes appended to the transcript. `seen_ms` is the start time
    /// of a job whose line has no `"timestamp"`.
    #[cfg(test)]
    pub fn feed(&mut self, bytes: &[u8], seen_ms: u64) {
        self.feed_with(bytes, seen_ms, |_| {});
    }

    /// The same, and hands each whole line to `each` as well.
    pub fn feed_with(&mut self, bytes: &[u8], seen_ms: u64, mut each: impl FnMut(&str)) {
        self.offset += bytes.len() as u64;
        self.partial.extend_from_slice(bytes);
        let mut start = 0;
        while let Some(end) = self.partial[start..].iter().position(|b| *b == b'\n') {
            let line = String::from_utf8_lossy(&self.partial[start..start + end]).into_owned();
            self.line(&line, seen_ms);
            each(&line);
            start += end + 1;
        }
        self.partial.drain(..start);
    }

    /// The open jobs alone, to be read while the file is read on.
    pub(super) fn open_jobs(&self) -> Scan {
        Scan {
            open: self.open.clone(),
            ..Scan::default()
        }
    }

    /// Forgets everything, for a file that got shorter.
    pub fn reset(&mut self) {
        *self = Scan::default();
    }

    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Starts a first read at `offset`, the start of a line, instead of at
    /// the file's first byte.
    pub(super) fn start_at(&mut self, offset: u64) {
        *self = Scan {
            offset,
            ..Scan::default()
        };
    }

    fn line(&mut self, line: &str, seen_ms: u64) {
        if is_request_copy(line) {
            return;
        }
        let started = line.contains("backgroundTaskId")
            || line.contains("async_launched")
            || line.contains("resumedAgentId");
        let ended = line.contains("<task-id>") || line.contains("TaskStop");
        if !started && !ended {
            return;
        }
        // A result may hold its JSON as an escaped string.
        let text = line.replace("\\\"", "\"");
        let at = timestamp_ms(&text).unwrap_or(seen_ms);
        if started {
            for id in values_after(&text, "\"backgroundTaskId\":\"") {
                self.start(id, at);
            }
            if text.contains("\"status\":\"async_launched\"") {
                for id in values_after(&text, "\"agentId\":\"") {
                    self.start(id, at);
                }
            }
            for id in values_after(&text, "\"resumedAgentId\":\"") {
                self.resume(id, at);
            }
        }
        if text.contains("\"name\":\"TaskStop\"") {
            for id in values_after(&text, "\"task_id\":\"") {
                self.end(&id);
            }
        }
        let copy = notice_copy(line);
        // One line can hold the same notice more than once (the attachment
        // repeats it), and each notice counts once.
        let mut noticed = HashSet::new();
        let mut rest = text.as_str();
        while let Some(found) = rest.find("<task-id>") {
            rest = &rest[found + "<task-id>".len()..];
            let Some(close) = rest.find("</task-id>") else {
                break;
            };
            let id = &rest[..close];
            let after = &rest[close..];
            let mut reach = after.len().min(STATUS_REACH);
            while !after.is_char_boundary(reach) {
                reach -= 1;
            }
            let window = &after[..reach];
            let window = window
                .find("<task-id>")
                .map_or(window, |next| &window[..next]);
            if window.contains("<status>") && is_id(id) && noticed.insert(id) {
                self.notice(id, copy);
            }
        }
    }

    fn start(&mut self, id: String, at: u64) {
        if !self.ended.contains(&id) {
            self.open.entry(id).or_insert(at);
        }
    }

    /// A finished subagent that was sent a new message runs again.
    fn resume(&mut self, id: String, at: u64) {
        self.ended.remove(&id);
        self.open.insert(id, at);
    }

    fn notice(&mut self, id: &str, copy: NoticeCopy) {
        match copy {
            NoticeCopy::Queued => {
                self.end(id);
                self.queued.insert(id.to_string());
            }
            NoticeCopy::Dequeued => {}
            NoticeCopy::Read => {
                if !self.queued.remove(id) {
                    self.end(id);
                }
            }
        }
    }

    fn end(&mut self, id: &str) {
        self.open.remove(id);
        self.ended.insert(id.to_string());
    }

    /// The jobs still running at `now`: how many, and the start of the
    /// oldest. Jobs older than `MAX_JOB_AGE_MS` are ignored.
    pub fn running(&self, now: u64) -> (usize, Option<u64>) {
        self.open
            .values()
            .filter(|start| now.saturating_sub(**start) < MAX_JOB_AGE_MS)
            .fold((0, None::<u64>), |(count, oldest), start| {
                (count + 1, Some(oldest.map_or(*start, |o| o.min(*start))))
            })
    }
}

fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The ids written right after `key` (which ends with an opening quote).
fn values_after(text: &str, key: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(key) {
        rest = &rest[at + key.len()..];
        let end = rest.find('"').unwrap_or(rest.len());
        let id = &rest[..end];
        if is_id(id) {
            found.push(id.to_string());
        }
    }
    found
}

/// Which copy of a task notice a line is.
#[derive(Clone, Copy)]
enum NoticeCopy {
    /// `queue-operation` "enqueue": the notice arrived.
    Queued,
    /// Any other `queue-operation` ("remove"): the queued notice is taken.
    Dequeued,
    /// The notice as the chat reads it, or as an older Claude Code wrote it.
    Read,
}

fn notice_copy(line: &str) -> NoticeCopy {
    let mut end = line.len().min(COPY_HEAD);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    let head = &line[..end];
    if !head.contains("\"type\":\"queue-operation\"") {
        NoticeCopy::Read
    } else if head.contains("\"operation\":\"enqueue\"") {
        NoticeCopy::Queued
    } else {
        NoticeCopy::Dequeued
    }
}

#[cfg(test)]
pub(super) mod tests;
