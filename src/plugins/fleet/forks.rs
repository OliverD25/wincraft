//! Forks running in a terminal. "Fork in a terminal" starts a new chat in
//! a Windows Terminal window with a title WinCraft chose and a session id
//! WinCraft chose. Each start is written to a small file; while the
//! window is open, the fork shows as a row under its chat. Once the agent's
//! hook told of its session, the agent lists it, and this file adds only the
//! chat it came from.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Security::Cryptography::{
    BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
};

use deck_engine::agent::{End, SessionEnd};
use deck_engine::chats::ChatId;

use crate::core::agents::engine;
use crate::core::claude_sessions::{self, Age};
use crate::core::{config, instance, renamed, windows_list};

use super::model::{project_folder, Chat, Mark};
use super::status::{full_text, line_text};

#[cfg(test)]
mod tests;

/// The id of a terminal fork's row.
pub const ID_PREFIX: &str = deck_engine::terminal::WINDOW_PREFIX;
const MAX_RECORDS: usize = 20;
const HOUR_MS: u64 = 60 * 60 * 1000;
const KEEP_MS: u64 = 24 * HOUR_MS;
/// A fork whose window has not shown up yet is kept this long.
const GRACE_MS: u64 = 30_000;
const TITLE_MAX: usize = 60;
const SHORT: usize = 8;

/// One fork that was started.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// The new chat's session id.
    pub id: String,
    /// The chat it was forked from, as Fleet knows it.
    pub parent: String,
    /// The fork's name: "Fork of <chat>".
    pub title: String,
    /// The folder it runs in (on the server for a server fork).
    pub folder: String,
    #[serde(default)]
    pub server: Option<String>,
    /// Unix ms.
    pub started: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    #[serde(default)]
    records: Vec<Record>,
}

pub fn path() -> PathBuf {
    renamed::file("forks")
}

/// No fork runs in a terminal, as far as the file says.
pub fn none() -> bool {
    load(&path()).is_empty()
}

/// The records in the file; none when it is missing or broken.
pub fn load(path: &Path) -> Vec<Record> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Stored>(config::strip_bom(&text))
        .map(|stored| stored.records)
        .unwrap_or_default()
}

fn save(path: &Path, records: &[Record]) {
    let stored = Stored {
        records: records.to_vec(),
    };
    let written = serde_json::to_string_pretty(&stored)
        .map_err(|err| err.to_string())
        .and_then(|text| std::fs::write(path, text).map_err(|err| err.to_string()));
    if let Err(err) = written {
        log::warn!("Fleet: could not write {}: {err}", path.display());
    }
}

/// The records with a new one, at most `MAX_RECORDS`: the oldest go first.
pub fn add(mut records: Vec<Record>, record: Record) -> Vec<Record> {
    records.push(record);
    records.sort_by_key(|record| record.started);
    let extra = records.len().saturating_sub(MAX_RECORDS);
    records.drain(..extra);
    records
}

/// A random version 4 UUID from the bytes given.
pub fn uuid_from(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

fn new_uuid() -> Option<String> {
    let mut bytes = [0u8; 16];
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            bytes.as_mut_ptr(),
            16,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status == 0 {
        Some(uuid_from(bytes))
    } else {
        log::warn!("Fleet: Windows gave no random numbers ({status:#x})");
        None
    }
}

/// Words that are safe on the Windows Terminal command line: no quotes,
/// no `;` (Windows Terminal splits its tabs there), no control characters.
pub fn clean(words: &str, most: usize) -> String {
    words
        .chars()
        .filter(|c| !matches!(c, ';' | '"' | '\'' | '\\') && !c.is_control())
        .take(most)
        .collect::<String>()
        .trim()
        .to_string()
}

fn window_title(name: &str, id: &str) -> String {
    let short: String = id.chars().take(SHORT).collect();
    format!("{name} \u{b7} {short}")
}

/// A fork being started: its new session id and its name.
pub struct Launch {
    pub id: String,
    name: String,
}

impl Launch {
    pub fn new(parent_title: &str) -> Option<Launch> {
        new_uuid().map(|id| Launch::with_id(&id, parent_title))
    }

    pub fn with_id(id: &str, parent_title: &str) -> Launch {
        let room = TITLE_MAX - SHORT - 3;
        Launch {
            id: id.to_string(),
            name: clean(&format!("Fork of {parent_title}"), room),
        }
    }

    /// The Windows Terminal options before the command: a new window, with
    /// a title Claude cannot change.
    pub fn wt_prefix(&self) -> Vec<String> {
        vec![
            "-w".to_string(),
            "new".to_string(),
            "--title".to_string(),
            window_title(&self.name, &self.id),
            "--suppressApplicationTitle".to_string(),
        ]
    }

    /// Writes the start down, so the window shows as a row.
    pub fn remember(&self, parent: &str, folder: &str, server: Option<&str>) {
        if cfg!(test) || instance::is_test() {
            return;
        }
        let record = Record {
            id: self.id.clone(),
            parent: parent.to_string(),
            title: self.name.clone(),
            folder: folder.to_string(),
            server: server.map(str::to_string),
            started: claude_sessions::now_ms(),
        };
        let path = path();
        save(&path, &add(load(&path), record));
    }
}

fn mark_of(end: &SessionEnd, cold_ms: u64) -> Mark {
    let turn = &end.last;
    let recent = end.quiet_ms < HOUR_MS;
    if turn.question.is_some() {
        Mark::AsksYou
    } else if recent && matches!(turn.end, End::UserMessage | End::ToolCalled | End::ToolDone) {
        Mark::Working
    } else if recent && turn.end == End::Interrupted {
        Mark::Stopped
    } else if recent && turn.end == End::Failed {
        Mark::Failed
    } else {
        Mark::Idle(Age::of_with(end.quiet_ms, cold_ms))
    }
}

fn row(
    record: &Record,
    window: isize,
    chats: &[Chat],
    (now, cold_ms): (u64, u64),
    end: Option<SessionEnd>,
) -> Chat {
    let on_pc = record.server.is_none();
    let parent = chats
        .iter()
        .find(|chat| on_pc && chat.id == record.parent)
        .map(|chat| chat.id.clone());
    let mut chat = Chat {
        away: None,
        server: None,
        id: format!("{ID_PREFIX}{}", record.id).into(),
        title: record.title.clone(),
        folder: record
            .server
            .is_none()
            .then(|| project_folder(&record.folder))
            .flatten(),
        branch: None,
        model: None,
        parent,
        created: record.started,
        mark: Mark::Idle(Age::Fresh),
        since: Some(record.started),
        jobs: 0,
        window: Some(window.into()),
        text: None,
        full: None,
        fork: None,
        terminal: Some(match &record.server {
            Some(server) => format!("{server}:{}", record.folder),
            None => record.folder.clone(),
        }),
        news: false,
        job_on: None,
        focused_at: None,
        context: None,
    };
    match (&record.server, end) {
        (Some(server), _) => {
            let name = server.strip_prefix("rde").unwrap_or(server);
            chat.text = Some(format!("Runs on {name} in a terminal"));
        }
        (None, Some(end)) => {
            chat.mark = mark_of(&end, cold_ms);
            chat.since = Some(now.saturating_sub(end.quiet_ms));
            chat.text = line_text(chat.mark, Some(&end.last));
            chat.full = full_text(chat.mark, Some(&end.last));
            if let Some(title) = end.title {
                chat.title = title;
            }
        }
        (None, None) => {}
    }
    chat
}

/// The rows of the forks whose window is open (`windows` are the open
/// windows' handles and titles), and the records to keep: those with a
/// window, and those started a moment ago whose window has not opened yet.
pub fn rows(
    records: &[Record],
    windows: &[(isize, String)],
    chats: &[Chat],
    (now, cold_ms): (u64, u64),
    read: &dyn Fn(&Record) -> Option<SessionEnd>,
) -> (Vec<Chat>, Vec<Record>) {
    let mut shown = Vec::new();
    let mut kept = Vec::new();
    for record in records {
        let age = now.saturating_sub(record.started);
        let wanted = window_title(&record.title, &record.id);
        let window = windows.iter().find(|(_, title)| title.contains(&wanted));
        match window {
            Some((hwnd, _)) if age < KEEP_MS => {
                let end = read(record);
                shown.push(row(record, *hwnd, chats, (now, cold_ms), end));
                kept.push(record.clone());
            }
            None if age < GRACE_MS => kept.push(record.clone()),
            _ => {}
        }
    }
    (shown, kept)
}

/// Adds the rows of the open terminal forks to the chats, and forgets the
/// forks whose window is gone. Reads nothing when no fork was started.
pub fn add_rows(chats: &mut Vec<Chat>, now: u64, cold_ms: u64) {
    let path = path();
    let records = load(&path);
    if records.is_empty() {
        return;
    }
    let windows: Vec<(isize, String)> = windows_list::app_window_records(&|_| true)
        .into_iter()
        .map(|(hwnd, record)| (hwnd as isize, record.title))
        .collect();
    let read = |record: &Record| engine().session_end(&record.parent.as_str().into(), &record.id);
    let (shown, kept) = rows(&records, &windows, chats, (now, cold_ms), &read);
    if kept != records && !cfg!(test) && !instance::is_test() {
        save(&path, &kept);
    }
    let listed = |session: &str| engine().chat_of(session);
    merge(chats, shown, &records, &listed);
}

/// Adds the forks' rows. A fork whose session its agent lists by now keeps
/// that one row, which tells more; it only learns which chat it came from.
fn merge(
    chats: &mut Vec<Chat>,
    forks: Vec<Chat>,
    records: &[Record],
    listed: &dyn Fn(&str) -> Option<ChatId>,
) {
    for record in records.iter().filter(|record| record.server.is_none()) {
        let Some(id) = listed(&record.id) else {
            continue;
        };
        let parent = chats.iter().find(|chat| chat.id == record.parent);
        let parent = parent.map(|chat| chat.id.clone());
        if let Some(chat) = chats.iter_mut().find(|chat| chat.id == id) {
            chat.parent = chat.parent.take().or(parent);
        }
    }
    let has_row = |fork: &Chat| {
        let session = fork.id.strip_prefix(ID_PREFIX);
        let id = session.and_then(listed);
        id.is_some_and(|id| chats.iter().any(|chat| chat.id == id))
    };
    let new: Vec<Chat> = forks.into_iter().filter(|fork| !has_row(fork)).collect();
    chats.extend(new);
}
