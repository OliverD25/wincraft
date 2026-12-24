//! The Codex sessions a person runs in a terminal now. The hook writes them
//! down (`crate::terminal`); everything else about them is in their session
//! files. A chat has the same id in a terminal and out of it.

use std::cell::Cell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::rollout::Rollout;
use super::tail::HEAD_WINDOW;
use super::AGENT;
use crate::agent::event::Event;
use crate::host::Host;
use crate::terminal::{live_in, Process, Program, Running, Terminal};

/// The program's name, and the package a Node install runs.
const PROGRAM: &str = "codex";
const PACKAGE: &str = "@openai/codex";

/// Codex runs the sessions of every terminal in one service, which the first
/// terminal starts and which goes on after it.
const SERVICE: &str = "app-server";
/// Runs of the program that show no session in a terminal.
const NO_WINDOW: [&str; 4] = [SERVICE, "exec", "exec-server", "mcp-server"];
/// A session is created when its terminal program is up; the two clocks may
/// differ by this much.
const CLOCKS_MS: u64 = 2_000;

/// The first line of the session's file; None when there is no file yet.
fn head(transcript: Option<&str>) -> Option<Rollout> {
    let file = std::fs::File::open(transcript?).ok()?;
    let mut line = String::new();
    BufReader::new(file.take(HEAD_WINDOW))
        .read_line(&mut line)
        .ok()?;
    let mut rollout = Rollout::default();
    rollout.line(&line);
    Some(rollout)
}

/// Whether the session with this file was started by a person in a terminal:
/// its first line says who started it. A session with no file yet is not
/// known to be one; its file is there from the first message on.
pub fn in_terminal(transcript: Option<&str>) -> bool {
    head(transcript).is_some_and(|head| head.cli && !head.exec && !head.subagent)
}

fn is_codex(program: &Program) -> bool {
    match program.name().as_str() {
        PROGRAM => true,
        "node" | "bun" => program
            .command
            .to_ascii_lowercase()
            .replace('\\', "/")
            .contains(PACKAGE),
        _ => false,
    }
}

/// Whether one of the command line's words, in quotes or not, is among
/// these. A prompt is one word: "explain exec" is not `exec`.
fn has_word(command: &str, words: &[&str]) -> bool {
    let mut quoted = false;
    command
        .split(|c: char| {
            quoted ^= c == '"';
            c.is_whitespace() && !quoted
        })
        .any(|word| words.contains(&word.trim_matches('"')))
}

/// The program that shows a session in a terminal.
pub fn is_program(program: &Program) -> bool {
    is_codex(program) && !has_word(program.command, &NO_WINDOW)
}

/// The Codex in the terminal of this session. Above the hook stands either
/// that program itself, or the service that runs the sessions of every
/// terminal and does not say which one a session belongs to.
pub fn process_of(event: &Event, taken: &[Process], host: &dyn Host) -> Option<Process> {
    let serves = |program: &Program| is_codex(program) && has_word(program.command, &[SERVICE]);
    let service = Cell::new(false);
    let above = host.parent(&|program| {
        service.set(serves(program));
        service.get() || is_program(program)
    });
    if above.is_some() && !service.get() {
        return above;
    }
    let mut seen = host.programs(&is_program);
    // The package of a Node install starts the real program.
    let parents: Vec<u32> = seen.iter().map(|one| one.parent).collect();
    seen.retain(|one| !parents.contains(&one.process.pid));
    let created = head(event.transcript.as_deref()).and_then(|head| head.created);
    let folder = event.folder.as_deref().map(folder_name).unwrap_or_default();
    let best = seen.into_iter().max_by_key(|one| {
        // Codex puts the folder's name into the title of its terminal.
        let here = !folder.is_empty() && one.title.to_lowercase().contains(&folder);
        let free = !taken.contains(&one.process);
        let before = created.is_some_and(|created| one.begun <= created + CLOCKS_MS);
        (here, free, before, one.begun)
    })?;
    Some(best.process)
}

/// The last part of a path, in small letters.
fn folder_name(path: &str) -> String {
    let path = path.trim_end_matches(['/', '\\']);
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
    name.to_lowercase()
}

#[derive(Default)]
pub struct Terminals {
    list: Mutex<Arc<Vec<Terminal>>>,
    /// The sessions whose process ended, and when that was seen: a killed
    /// Codex writes no end into its file.
    ended: Mutex<HashMap<String, u64>>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Terminals {
    /// The sessions in terminals as read last.
    pub fn all(&self) -> Arc<Vec<Terminal>> {
        Arc::clone(&lock(&self.list))
    }

    /// Reads the hook's files. Whether it found something new.
    pub fn read(&self, folders: &[PathBuf], host: &dyn Host) -> bool {
        let now = live_in(host, folders, AGENT);
        let runs = |session: &str| now.iter().any(|known| known.session == session);
        let mut ended = lock(&self.ended);
        for gone in self.all().iter().filter(|known| !runs(&known.session)) {
            ended.insert(gone.session.clone(), host.now_ms());
        }
        ended.retain(|session, _| !runs(session));
        let new = *self.all() != now;
        *lock(&self.list) = Arc::new(now);
        new
    }

    /// Where the session runs; None when it is in no terminal now.
    pub fn of(&self, session: &str) -> Option<Terminal> {
        let all = self.all();
        all.iter().find(|known| known.session == session).cloned()
    }

    /// Its process ended after `last`, the last thing it wrote.
    pub fn ended_after(&self, session: &str, last: u64) -> bool {
        lock(&self.ended).get(session).is_some_and(|at| *at >= last)
    }

    pub fn running(&self) -> Vec<Running> {
        self.all()
            .iter()
            .map(|known| Running {
                id: known.session.clone(),
                session: known.session.clone(),
                console: known.console(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
