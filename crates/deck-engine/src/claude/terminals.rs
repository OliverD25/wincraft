//! The Claude Code sessions a person runs in a terminal. The hook writes
//! them down (`crate::terminal`); this makes each one a `Session` like the
//! desktop app's, so the same rules tell its status. Its name, its branch
//! and its model come from its transcript.

use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::hook::turn::is_user_prompt;
use super::sessions::{Lineage, Session, START_EDGE_MS};
use super::tail::title_of;
use super::turns::{context::model_of, text_of, words};
use super::AGENT;
use crate::host::Host;
use crate::terminal::{live_in, Program, Running, Terminal, PREFIX};

/// Claude Code names what started it in this variable: `cli` for a session
/// a person uses in a terminal, `sdk-cli` for `claude -p`, `sdk-ts` and
/// `sdk-py` for a program, `claude-desktop` and `local-agent` for the
/// desktop app, `claude-vscode` for that extension (read in the program,
/// 2.1.325, on 2026-12-22).
const ENTRYPOINT: &str = "CLAUDE_CODE_ENTRYPOINT";
const IN_A_TERMINAL: &str = "cli";
/// `bg` for a session that runs in the background, in no terminal.
const KIND: &str = "CLAUDE_CODE_SESSION_KIND";
const BACKGROUND: &str = "bg";

/// The program's name, and the package a Node install runs.
const PROGRAM: &str = "claude";
const PACKAGE: &str = "claude-code";

/// The name of a session with no message yet.
const NO_NAME: &str = "New chat";
/// How much of a first message names the chat.
const TITLE_CAP: usize = 80;
/// How much of a transcript's start and end is read for the name.
const READ: u64 = 256 * 1024;

pub fn in_terminal(variable: &dyn Fn(&str) -> Option<String>) -> bool {
    variable(ENTRYPOINT).as_deref() == Some(IN_A_TERMINAL)
        && variable(KIND).as_deref() != Some(BACKGROUND)
}

pub fn is_program(program: &Program) -> bool {
    match program.name().as_str() {
        PROGRAM => true,
        "node" | "bun" => program.command.to_ascii_lowercase().contains(PACKAGE),
        _ => false,
    }
}

/// What a transcript says about a session beyond its turns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Words {
    /// The name the user gave it.
    custom: Option<String>,
    /// The name Claude gave it.
    made: Option<String>,
    /// The first message the user typed.
    typed: Option<String>,
    branch: Option<String>,
    model: Option<String>,
}

impl Words {
    fn line(&mut self, line: &str) {
        if self.typed.is_none() {
            self.typed = typed(line);
        }
        if let Some(title) = title_of(line, "customTitle") {
            self.custom = Some(title);
        }
        for key in ["aiTitle", "summary"] {
            if let Some(title) = title_of(line, key) {
                self.made = Some(title);
            }
        }
        if let Some(branch) = field(line, "\"gitBranch\":\"") {
            self.branch = Some(branch.to_string());
        }
        if !line.contains("\"isSidechain\":true") {
            // `<synthetic>` is the model of an error the app wrote itself.
            if let Some(model) = model_of(line).filter(|model| !model.starts_with('<')) {
                self.model = Some(model.to_string());
            }
        }
    }

    fn title(&self) -> String {
        [&self.custom, &self.made, &self.typed]
            .into_iter()
            .flatten()
            .next()
            .cloned()
            .unwrap_or_else(|| NO_NAME.to_string())
    }
}

/// A field whose text holds no escapes, straight from the line.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = &line[line.find(key)? + key.len()..];
    let text = &rest[..rest.find('"')?];
    (!text.is_empty()).then_some(text)
}

/// The words of a message the user typed; None for a command, for what a
/// tool gave back and for what Claude Code wrote itself.
fn typed(line: &str) -> Option<String> {
    if !line.contains("\"type\":\"user\"") {
        return None;
    }
    let record: Value = serde_json::from_str(line).ok()?;
    let flag = |key| record.get(key).and_then(Value::as_bool) == Some(true);
    if record.get("type").and_then(Value::as_str) != Some("user")
        || flag("isMeta")
        || flag("isSidechain")
        || flag("isCompactSummary")
        || !is_user_prompt(
            &record,
            record.get("message").and_then(|m| m.get("content")),
        )
    {
        return None;
    }
    let text = text_of(&record)?;
    let text = text.trim();
    if text.starts_with('<') || text.starts_with("[Request interrupted") {
        return None;
    }
    let text = words::cap(&words::clean(text), TITLE_CAP);
    (!text.is_empty()).then_some(text)
}

/// A transcript as it was read last: its length and the time it was
/// written.
type Stamp = (u64, SystemTime);

/// Reads the start (the first time only) and the end of a transcript.
fn read_words(path: &Path, known: Option<Words>, length: u64) -> std::io::Result<Words> {
    let mut file = std::fs::File::open(path)?;
    let mut words = known.clone().unwrap_or_default();
    if words.typed.is_none() {
        let mut bytes = Vec::new();
        file.by_ref().take(READ).read_to_end(&mut bytes)?;
        String::from_utf8_lossy(&bytes)
            .lines()
            .for_each(|line| words.line(line));
    }
    if length > READ || known.is_some() {
        let from = length.saturating_sub(READ);
        file.seek(SeekFrom::Start(from))?;
        let mut bytes = Vec::new();
        file.take(READ).read_to_end(&mut bytes)?;
        String::from_utf8_lossy(&bytes)
            .lines()
            .skip(usize::from(from > 0))
            .for_each(|line| words.line(line));
    }
    Ok(words)
}

/// One session in a terminal, as the deck lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub terminal: Terminal,
    pub session: Session,
    words: Words,
    stamp: Option<Stamp>,
}

/// The session in the desktop app's words. The hook saw when the user's
/// message came and when the turn ended, so those are the turn's edges.
/// Before the first message nothing runs.
fn session(terminal: &Terminal, words: &Words, written: Option<u64>) -> Session {
    let before = |at: u64| at.saturating_sub(START_EDGE_MS);
    // A turn that ended is over, however short it was: its message must not
    // read as one that came right before a turn's start.
    let latest_user = match (terminal.asked, terminal.turned) {
        (Some(asked), Some(turned)) if turned >= asked => asked.min(before(turned)),
        (Some(asked), _) => asked,
        (None, _) => before(terminal.first),
    };
    // The transcript never names the 1M window; the hook's first event does.
    let model = match (&words.model, &terminal.model) {
        (Some(now), Some(first)) if first.starts_with(now.as_str()) => Some(first),
        (Some(now), _) => Some(now),
        (None, first) => first.as_ref(),
    };
    Session {
        id: format!("{PREFIX}{}", terminal.session),
        cli_session_id: terminal.session.clone(),
        title: words.title(),
        last_activity: Some(terminal.last.max(written.unwrap_or_default())),
        latest_user: Some(latest_user),
        last_turn_edge: Some(terminal.turned.unwrap_or(terminal.first)),
        lineage: Lineage {
            cwd: terminal.folder.clone(),
            branch: words.branch.clone(),
            model: model.cloned(),
            created: Some(terminal.first),
            ..Lineage::default()
        },
        ..Session::default()
    }
}

fn listed(terminal: Terminal, before: &[Listed]) -> Listed {
    let known = before
        .iter()
        .find(|known| known.terminal.session == terminal.session);
    let path = terminal.transcript.as_deref();
    let stamp: Option<Stamp> = path.and_then(|path| {
        let file = std::fs::metadata(path).ok()?;
        Some((file.len(), file.modified().ok()?))
    });
    let words = match (known, path, stamp) {
        (Some(known), _, _) if known.stamp == stamp => known.words.clone(),
        (_, Some(path), Some((length, _))) => {
            let known = known.map(|known| known.words.clone());
            read_words(path, known.clone(), length).unwrap_or(known.unwrap_or_default())
        }
        _ => Words::default(),
    };
    let written = stamp
        .and_then(|(_, at)| at.duration_since(UNIX_EPOCH).ok())
        .map(|at| at.as_millis() as u64);
    Listed {
        session: session(&terminal, &words, written),
        terminal,
        words,
        stamp,
    }
}

#[derive(Default)]
pub struct Terminals {
    list: Mutex<Arc<Vec<Listed>>>,
}

impl Terminals {
    /// The sessions in terminals as read last.
    pub fn all(&self) -> Arc<Vec<Listed>> {
        Arc::clone(&self.list.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Reads the hook's files. A session the desktop app lists too is left
    /// to the app: `in_app` are its sessions. Whether it found something new.
    pub fn read(&self, folders: &[PathBuf], host: &dyn Host, in_app: &[Session]) -> bool {
        let in_app: HashSet<&str> = in_app.iter().map(|s| s.cli_session_id.as_str()).collect();
        let before = self.all();
        let now: Vec<Listed> = live_in(host, folders, AGENT)
            .into_iter()
            .filter(|terminal| !in_app.contains(terminal.session.as_str()))
            .map(|terminal| listed(terminal, &before))
            .collect();
        let new = *before != now;
        *self.list.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(now);
        new
    }

    pub fn running(&self) -> Vec<Running> {
        self.all()
            .iter()
            .map(|listed| Running {
                id: listed.session.id.clone(),
                session: listed.terminal.session.clone(),
                console: listed.terminal.console(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
