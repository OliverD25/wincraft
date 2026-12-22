//! `wincraft.exe --claude-hook`: WinCraft's own Claude Code hook. Claude
//! Code runs it for the events ClaudeDeck's "Connect to Claude Code" button
//! adds to its `settings.json`, and sends one JSON object on stdin. What the
//! event means and what is held is decided in `deck_engine::hook`; this
//! tells the running WinCraft, which finds the chat's windows by a
//! `session:<id>` target (see `claude_waits`). For a session in a terminal it
//! also keeps the file Fleet lists it by (`deck_engine::terminal`).
//!
//! It always exits 0, does nothing when no WinCraft runs, never starts
//! WinCraft and never writes WinCraft's log.

use std::io::{Read, Write};
use std::path::PathBuf;

use deck_engine::agent::Agent;
use deck_engine::hook::{App, Hook};

use crate::core::agents::{self, Pc};
use crate::core::app::Name;
use crate::core::claude_hold;
use crate::core::claude_waits::{self, Ask, Kind};
use crate::core::config;

pub mod settings;

/// The flag that runs the hook.
pub const FLAG: &str = "--claude-hook";
/// Claude Code's input is small; anything bigger is not ours.
const MOST_INPUT_BYTES: u64 = 4 << 20;
/// What Claude reads when the user denied a permission on the card.
static DENIED: Name = Name::new(|app| match app.only_plugin() {
    Some(_) => format!("The user denied this from {}'s card.", app.name),
    None => format!("The user denied this from {}'s Fleet card.", app.name),
});

/// The folder of the marks and the held questions.
pub fn state_dir() -> PathBuf {
    config::data_dir().join("claude-hook")
}

/// The running WinCraft, reached by messages to its host window.
struct Running;

fn target(session: &str) -> String {
    format!("session:{session}")
}

impl App for Running {
    fn waits(&mut self, session: &str, ask: Ask) {
        let _ = claude_waits::run_as(Kind::Waiting, ask, &target(session));
    }

    fn answered(&mut self, session: &str) {
        let _ = claude_waits::run_as(Kind::Answered, Ask::Question, &target(session));
    }

    fn hold(&mut self, id: &str) -> u64 {
        claude_hold::ask_running(id)
    }

    fn denied(&self) -> &str {
        &DENIED
    }
}

/// The whole command: reads stdin and tells the running WinCraft. Quiet in
/// every case but one: a question or approval the user answered on the
/// card prints its decision JSON.
pub fn run() {
    run_for(&**agents::claude());
}

/// `run`, for the hook of any agent.
pub fn run_for(agent: &dyn Agent) {
    let mut text = String::new();
    if std::io::stdin()
        .take(MOST_INPUT_BYTES)
        .read_to_string(&mut text)
        .is_err()
    {
        return;
    }
    if !claude_waits::running() {
        return;
    }
    let folder = state_dir();
    let hook = Hook {
        agent,
        host: &Pc,
        folder: &folder,
    };
    if let Some(text) = hook.run(&text, &mut Running) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{text}");
        let _ = out.flush();
    }
}

#[cfg(test)]
mod tests;
