//! The Codex sessions a person runs in a terminal now. The hook writes them
//! down (`crate::terminal`); everything else about them is in their session
//! files. A chat has the same id in a terminal and out of it.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::rollout::Rollout;
use super::tail::HEAD_WINDOW;
use super::AGENT;
use crate::host::Host;
use crate::terminal::{live_in, Program, Running, Terminal};

/// The program's name, and the package a Node install runs.
const PROGRAM: &str = "codex";
const PACKAGE: &str = "@openai/codex";

/// Whether the session with this file was started by a person in a terminal:
/// its first line says who started it. A session with no file yet is not
/// known to be one; its file is there from the first message on.
pub fn in_terminal(transcript: Option<&str>) -> bool {
    let Some(file) = transcript.and_then(|path| std::fs::File::open(path).ok()) else {
        return false;
    };
    let mut line = String::new();
    let mut head = BufReader::new(file.take(HEAD_WINDOW));
    if head.read_line(&mut line).is_err() {
        return false;
    }
    let mut rollout = Rollout::default();
    rollout.line(&line);
    rollout.cli && !rollout.subagent
}

pub fn is_program(program: &Program) -> bool {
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

    /// Reads the hook's files.
    pub fn read(&self, folders: &[PathBuf], host: &dyn Host) {
        let now = live_in(host, folders, AGENT);
        let runs = |session: &str| now.iter().any(|known| known.session == session);
        let mut ended = lock(&self.ended);
        for gone in self.all().iter().filter(|known| !runs(&known.session)) {
            ended.insert(gone.session.clone(), host.now_ms());
        }
        ended.retain(|session, _| !runs(session));
        *lock(&self.list) = Arc::new(now);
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
