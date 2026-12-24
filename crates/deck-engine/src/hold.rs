//! A question or an approval that waits for the user's answer in the app
//! while the agent's hook waits too: the files between the hook, a short
//! process the agent starts, and the running app. The app names the folder.
//!
//! 1. The hook writes the request, `<id>.ask.json`, and asks the running
//!    app (`hook::App::hold`) whether it holds it, and for how long. An app
//!    that does not hold it lets the hook end at once with no output.
//! 2. The app shows the card. The user's answer is written once, with
//!    create-new, to `<id>.reply.json`: the first answer wins.
//! 3. The hook waits for the reply up to the hold time. It takes the reply
//!    by renaming it, so the app can tell a reply it took from one it did
//!    not (`answer`). Then it removes the request: a missing request tells
//!    the app the hook is done.
//! 4. An app that ends lets its requests go. One that crashed cannot, so
//!    the hook sees that it is gone (`wait`) and asks another app of ours
//!    (`hook::App::hold_again`), or lets the agent ask.
//!
//! The hook and the app can be of two versions: during an update, and for
//! months when the hook is the exe of another app of ours. So these files
//! and names must not change, and the app writes what the hook prints
//! (`answer_with`): a change in it then needs no newer hook. A new kind of
//! answer is a new text to print, never a new `Reply`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::agent::hook::Asks;
use crate::chats::BARE_AGENT;
use crate::files::strip_bom;
use crate::host::Host;

mod desk;
mod front;

pub use desk::Desk;
pub use front::{
    agree, at_chat, away_releases, front_kind, refusal, releases, with_mouse, Front, Refusal,
    Release, Seen,
};

/// Requests older than this are left over from a hook that was stopped.
const STALE_MS: u64 = 60 * 60 * 1000;

/// What the hook hands to the app.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Request {
    pub id: String,
    /// The agent that asks (`Request::agent`). Empty for the one with bare
    /// chat ids, so its files are as they always were.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub asks: String,
    /// The agent's session id.
    pub session: String,
    /// A permission request; else a question.
    pub approval: bool,
    pub tool_name: String,
    pub tool_input: Value,
    pub cwd: String,
    /// The hook's process, so the app sees when it ended.
    pub pid: u32,
    /// When the hook wrote it, in Unix ms.
    pub at: u64,
    /// The hook prints the text the app writes for it. Not in the requests
    /// of a hook older than Fleet 0.15 and WinCraft 0.35.2.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub prints: bool,
}

impl Request {
    /// The short name of the agent that asks.
    pub fn agent(&self) -> &str {
        match self.asks.as_str() {
            "" => BARE_AGENT,
            name => name,
        }
    }

    /// The question as the hook had it. Its input's keys are sorted here.
    pub fn asks(&self) -> Asks {
        Asks {
            approval: self.approval,
            tool: self.tool_name.clone(),
            id: Some(self.id.clone()),
            input: serde_json::from_value(self.tool_input.clone()).ok(),
        }
    }
}

/// The user's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum Reply {
    /// Each question's exact text and the answer to it.
    Answers {
        answers: Vec<(String, String)>,
    },
    Allow,
    Deny,
    /// "Answer in the app": the hook stops waiting, and the agent asks in
    /// its own window.
    Pass {
        /// The questions of several that the user answered on the card
        /// already, as in `Answers`: the agent asks only the others. A hook
        /// of an older version reads past them and lets the agent ask all.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        given: Vec<(String, String)>,
    },
}

impl Reply {
    /// The agent asks everything itself.
    pub const PASS: Reply = Reply::Pass { given: Vec::new() };
}

/// The file with the reply, as the app writes it.
#[derive(Serialize)]
struct Written<'a> {
    #[serde(flatten)]
    reply: &'a Reply,
    #[serde(skip_serializing_if = "Option::is_none")]
    print: Option<&'a str>,
}

/// The reply, as the hook reads it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Taken {
    #[serde(flatten)]
    pub reply: Reply,
    /// The text the hook prints for the agent, empty for none. None from an
    /// app too old to write it: the hook makes the text itself.
    #[serde(default)]
    pub print: Option<String>,
}

/// What became of an answer the app wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The hook has it.
    Taken,
    /// The hook stopped waiting first: the agent asks itself.
    TooLate,
    /// Another answer was written first.
    Already,
    /// The file could not be written.
    Failed,
}

/// Only letters, digits, `-` and `_`, so an id is a safe file name.
pub fn safe_id(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(120)
        .collect()
}

/// The folder of the holds, in the folder of the hook's marks.
pub fn dir_in(state_dir: &Path) -> PathBuf {
    state_dir.join("holds")
}

pub fn ask_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.ask.json", safe_id(id)))
}

pub fn reply_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.reply.json", safe_id(id)))
}

fn taken_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{}.taken.json", safe_id(id)))
}

pub fn write_request(host: &dyn Host, dir: &Path, request: &Request) -> Result<(), String> {
    let text = serde_json::to_string(request).map_err(|err| err.to_string())?;
    host.write(&ask_path(dir, &request.id), &text)
}

pub fn read_request(dir: &Path, id: &str) -> Option<Request> {
    let text = std::fs::read_to_string(ask_path(dir, id)).ok()?;
    serde_json::from_str(strip_bom(&text)).ok()
}

/// The folder of these that holds this request; None when the hook of none
/// of them waits for it.
pub fn folder_of<'a>(dirs: &'a [PathBuf], id: &str) -> Option<&'a PathBuf> {
    dirs.iter().find(|dir| waiting(dir, id))
}

/// Whether the hook still waits for this request.
pub fn waiting(dir: &Path, id: &str) -> bool {
    ask_path(dir, id).exists()
}

/// Whether a hook waits for the user's approval in this session now. A
/// request whose process is gone was left behind by a stopped hook.
pub fn approval_waits(host: &dyn Host, dir: &Path, session: &str) -> bool {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            read_request(dir, name.strip_suffix(".ask.json")?)
        })
        .any(|request| request.approval && request.session == session && host.alive(request.pid))
}

/// The app's side: writes the user's answer, once. The hook takes it
/// within a moment, or has stopped waiting.
pub fn answer(dir: &Path, id: &str, reply: &Reply) -> Sent {
    answer_with(dir, id, reply, None)
}

/// The same with the text the hook prints for the agent.
pub fn answer_with(dir: &Path, id: &str, reply: &Reply, print: Option<&str>) -> Sent {
    if !waiting(dir, id) {
        return Sent::TooLate;
    }
    let Ok(text) = serde_json::to_string(&Written { reply, print }) else {
        return Sent::Failed;
    };
    let path = reply_path(dir, id);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    let mut file = match file {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => return Sent::Already,
        Err(_) => return Sent::Failed,
    };
    use std::io::Write;
    if file.write_all(text.as_bytes()).is_err() {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Sent::Failed;
    }
    drop(file);
    // The hook may have stopped between the check and the write: a reply
    // it never took is taken back, so the card does not claim it went.
    if !waiting(dir, id) && std::fs::remove_file(&path).is_ok() {
        return Sent::TooLate;
    }
    Sent::Taken
}

/// The hook's side: takes the reply if there is one. The rename is the
/// moment it is taken.
pub fn take_reply(dir: &Path, id: &str) -> Option<Taken> {
    let taken = taken_path(dir, id);
    std::fs::rename(reply_path(dir, id), &taken).ok()?;
    let text = std::fs::read_to_string(&taken).ok();
    let _ = std::fs::remove_file(&taken);
    serde_json::from_str(strip_bom(&text?)).ok()
}

/// How the hook's wait ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waited {
    Answered(Taken),
    /// Nobody answered in time.
    Nobody,
    /// The app that held the request is gone. The request is still there,
    /// for another app or for `finish`.
    AppGone,
}

/// The hook's side: waits for the reply up to `hold`, looking every
/// `every`, then stops waiting. `holds` says whether the app that holds
/// the request still runs.
pub fn wait(
    dir: &Path,
    id: &str,
    hold: Duration,
    every: Duration,
    mut holds: impl FnMut() -> bool,
) -> Waited {
    let start = Instant::now();
    loop {
        // Asked before the reply is looked for: an app that ends writes its
        // last reply first.
        let gone = !holds();
        if let Some(taken) = take_reply(dir, id) {
            finish(dir, id);
            return Waited::Answered(taken);
        }
        if start.elapsed() >= hold || !waiting(dir, id) {
            break;
        }
        if gone {
            return Waited::AppGone;
        }
        std::thread::sleep(every.min(hold.saturating_sub(start.elapsed())));
    }
    // The request goes first, so an answer written after this is taken
    // back by `answer`; one written before it is still taken here.
    let _ = std::fs::remove_file(ask_path(dir, id));
    let reply = take_reply(dir, id);
    finish(dir, id);
    reply.map_or(Waited::Nobody, Waited::Answered)
}

/// Removes every file of a request.
pub fn finish(dir: &Path, id: &str) {
    for path in [ask_path(dir, id), reply_path(dir, id), taken_path(dir, id)] {
        let _ = std::fs::remove_file(path);
    }
}

/// Removes the files of requests older than an hour, left by a hook that
/// was stopped before it could.
pub fn sweep(dir: &Path, now: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_suffix(".ask.json") else {
            continue;
        };
        let old = read_request(dir, id).is_none_or(|request| request.at + STALE_MS < now);
        if old {
            finish(dir, id);
        }
    }
}

#[cfg(test)]
mod tests;
