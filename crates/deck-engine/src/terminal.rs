//! A session that a person runs in a terminal. No app lists such a session,
//! so the agent's hook writes it down: one small file per session, next to
//! the marks of the waiting chats. The app reads the files, shows each
//! session while its process runs, and deletes the files of the ended ones.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::agent::event::What;
use crate::agent::hook::HookCall;
use crate::agent::Agent;
use crate::chats::ChatId;
use crate::files::{strip_bom, write_whole};
use crate::hook::state_path;
use crate::host::Host;

/// The start of the id of a chat in a terminal, for an agent whose chats have
/// another id in its own app.
pub const PREFIX: &str = "terminal/";
/// The start of the id of a terminal window the app lists itself: a fork it
/// started, with no session its agent tells about.
pub const WINDOW_PREFIX: &str = "fork/";
/// The folder of the files, in the hook's folder.
const FOLDER: &str = "terminals";
/// An event that changes nothing else moves the time of the last one only
/// this often: a session runs a tool every few seconds.
const NOTE_EVERY_MS: u64 = 30_000;

/// Whether this is the id of a session that is only in a terminal. Another
/// agent's chat keeps its id when it runs in one.
pub fn is_terminal(chat: &ChatId) -> bool {
    chat.id().starts_with(PREFIX)
}

/// One process. The system uses a number again after its process ended, so
/// the start time belongs to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Process {
    pub pid: u32,
    /// In the system's own count.
    pub started: u64,
}

/// A running process, as a hook sees it when it looks for its terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    pub process: Process,
    /// The number of the process that started it.
    pub parent: u32,
    /// When it started, in Unix ms.
    pub begun: u64,
    /// The title of its console; empty when it has none.
    pub title: String,
}

/// What a process runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program<'a> {
    pub path: &'a str,
    /// Empty when the system did not tell it.
    pub command: &'a str,
}

impl Program<'_> {
    /// The file's name in small letters, without `.exe`.
    pub fn name(&self) -> String {
        let file = self.path.rsplit(['/', '\\']).next().unwrap_or_default();
        let file = file.to_ascii_lowercase();
        file.strip_suffix(".exe").unwrap_or(&file).to_string()
    }
}

/// Where a session runs: its agent's process, and the console window that
/// process writes to (0 when it is not known).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Console {
    pub process: Process,
    pub window: i64,
}

/// A listed session that runs in a terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    /// The chat's id, as the agent's adapter knows it.
    pub id: String,
    /// The id its hook events carry.
    pub session: String,
    pub console: Console,
}

/// The file of one session. Times are Unix ms.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Terminal {
    /// The agent's name in a `ChatId`.
    pub agent: String,
    pub session: String,
    /// The folder of the first event: where the session was started.
    pub folder: Option<String>,
    pub transcript: Option<PathBuf>,
    pub model: Option<String>,
    pub process: Process,
    pub console: i64,
    /// The first and the last event.
    pub first: u64,
    pub last: u64,
    /// The user's last message.
    pub asked: Option<u64>,
    /// When a turn last ended.
    pub turned: Option<u64>,
}

impl Terminal {
    pub fn console(&self) -> Console {
        Console {
            process: self.process,
            window: self.console,
        }
    }
}

/// The folder of the files in the hook's folder.
pub fn dir_in(hook: &Path) -> PathBuf {
    hook.join(FOLDER)
}

fn read(path: &Path) -> Option<Terminal> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(strip_bom(&text)).ok()
}

/// The hook's part: writes the session of this event down, or takes it out
/// when the session ended. Nothing for a session that is in no terminal, or
/// whose agent is not among the processes above: such a row could never
/// leave the list.
pub fn note(agent: &dyn Agent, host: &dyn Host, hook: &Path, call: &HookCall) {
    let event = &call.event;
    if !agent.in_terminal(event, &|name| host.variable(name)) {
        return;
    }
    let path = state_path(&dir_in(hook), &event.session);
    if event.what == What::Ended {
        let _ = std::fs::remove_file(&path);
        return;
    }
    let now = host.now_ms();
    let known = read(&path).filter(|known| host.runs(&known.process));
    let mut next = match &known {
        Some(known) => known.clone(),
        None => {
            let taken = seen_in(&dir_in(hook), &event.session);
            let Some(process) = agent.terminal_process(event, &taken, host) else {
                return;
            };
            Terminal {
                agent: agent.name().to_string(),
                session: event.session.clone(),
                folder: event.folder.clone(),
                process,
                console: host.console(&process),
                first: now,
                last: now,
                ..Terminal::default()
            }
        }
    };
    if let Some(transcript) = &event.transcript {
        next.transcript = Some(PathBuf::from(transcript));
    }
    if call.model.is_some() {
        next.model.clone_from(&call.model);
    }
    match event.what {
        What::Message => next.asked = Some(now),
        What::TurnEnded(_) => next.turned = Some(now),
        _ => {}
    }
    let same = known.as_ref() == Some(&next);
    if same && now.saturating_sub(next.last) < NOTE_EVERY_MS {
        return;
    }
    next.last = now;
    let Ok(text) = serde_json::to_string(&next) else {
        return;
    };
    let saved = match known {
        Some(_) => write_over(&path, &text),
        None => write_whole(&path, &text),
    };
    if saved.is_err() {
        let _ = host.write(&path, &text);
    }
}

/// The processes the other sessions of this folder were seen in.
fn seen_in(folder: &Path, session: &str) -> Vec<Process> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| read(&entry.path()))
        .filter(|other| other.session != session)
        .map(|other| other.process)
        .collect()
}

/// Writes into the file that is there, in one go. The agent waits for this:
/// the host's own way also waits for the disk, and a new file that takes the
/// old one's place costs several times as much. A shorter text gets blanks
/// at its end, so there is no moment with a rest of the old one.
fn write_over(path: &Path, text: &str) -> Result<(), String> {
    let failed = |err: std::io::Error| format!("cannot write {}: {err}", path.display());
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(failed)?;
    let length = file.metadata().map_err(failed)?.len() as usize;
    let mut bytes = text.as_bytes().to_vec();
    bytes.resize(length.max(bytes.len()), b' ');
    file.write_all(&bytes).map_err(failed)
}

/// The app's part: this agent's sessions whose process still runs. The
/// files of the ended ones are deleted. A process has one session at a
/// time: when it started another one without telling the end of the first,
/// the newest counts. `folders` are those of every app whose hook may have
/// written them.
pub fn live_in(host: &dyn Host, folders: &[PathBuf], agent: &str) -> Vec<Terminal> {
    let files = |folder: &PathBuf| {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        entries
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .filter_map(|path| read(&path).map(|terminal| (path, terminal)))
            .filter(|(path, terminal)| {
                terminal.agent == agent && *path == state_path(folder, &terminal.session)
            })
            .collect::<Vec<_>>()
    };
    let mut found: Vec<(PathBuf, Terminal)> = folders.iter().flat_map(files).collect();
    found.sort_by(|(_, a), (_, b)| (b.last, &b.session).cmp(&(a.last, &a.session)));
    let mut live: Vec<Terminal> = Vec::new();
    for (path, terminal) in found {
        let replaced = live.iter().any(|other| other.process == terminal.process);
        if !replaced && host.runs(&terminal.process) {
            live.push(terminal);
        } else if read(&path).as_ref() == Some(&terminal) {
            // Read again: the hook may have written it a moment ago, for the
            // same session in a new process.
            let _ = std::fs::remove_file(&path);
        }
    }
    live
}

#[cfg(test)]
mod tests;
