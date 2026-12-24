//! `wincraft.exe --claude-hook`: WinCraft's own Claude Code hook. Claude
//! Code runs it for the events Fleet's "Connect to Claude Code" button
//! adds to its `settings.json`, and sends one JSON object on stdin. What the
//! event means and what is held is decided in `deck_engine::hook`; this
//! tells the running WinCraft, which finds the chat's windows by a
//! `session:<id>` target (see `claude_waits`). For a session in a terminal it
//! also keeps the file Fleet lists it by (`deck_engine::terminal`).
//!
//! WinCraft and Fleet share one hook: the entry in Claude Code's settings
//! names either exe (`settings`). The exe writes its files in its own app's
//! folder, and both apps look in both folders, because a session that was
//! open while the entry changed goes on with the old one. Every running app
//! is told of a wait. One is asked to hold a question: Fleet when it runs,
//! else WinCraft.
//!
//! It always exits 0, does nothing when no WinCraft runs, never starts
//! WinCraft and never writes WinCraft's log.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use deck_engine::agent::Agent;
use deck_engine::hook::{self, Hook};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::IsWindow;

use crate::core::agents::{self, Pc};
use crate::core::app::{app, App};
use crate::core::claude_waits::{self, Ask, Kind};
use crate::core::{claude_hold, other_app};

pub mod settings;

/// The flag that runs the hook.
pub const FLAG: &str = "--claude-hook";
/// Claude Code's input is small; anything bigger is not ours.
const MOST_INPUT_BYTES: u64 = 4 << 20;
/// What Claude reads when the user denied a permission on the card, of
/// WinCraft's deck and of the app that is the deck alone.
const DENIED: &str = "The user denied this from the WinCraft Chats card.";
const DENIED_ALONE: &str = "The user denied this from Fleet's card.";

/// An app that was only the deck crashed while it held a question: how long
/// the other one, whose deck comes back then, is asked to hold it instead,
/// and how often. Longer than `host::step_back` waits.
const AGAIN_FOR: Duration = Duration::from_secs(5);
const AGAIN_EVERY: Duration = Duration::from_millis(300);

/// The folder of the marks and the held questions, when this exe is the
/// hook.
pub fn state_dir() -> PathBuf {
    dir_of(app())
}

/// The folders of either app's hook, this app's first.
pub fn state_dirs() -> Vec<PathBuf> {
    std::iter::once(state_dir())
        .chain(other_app::others().map(dir_of))
        .collect()
}

/// What the agent reads when the user denied it on the card of `app`.
pub fn denied(app: &App) -> &'static str {
    match app.only_plugin() {
        Some(_) => DENIED_ALONE,
        None => DENIED,
    }
}

fn dir_of(app: &App) -> PathBuf {
    other_app::data_dir(app).join("claude-hook")
}

/// The running apps, reached by messages to their host windows.
#[derive(Default)]
struct Running {
    /// The app that holds the question, and its host window.
    holder: Option<(&'static App, isize)>,
}

impl Running {
    fn ask(&mut self, id: &str) -> u64 {
        // Only the first one: when it does not hold, the user is at the chat
        // or wants no card, and the other app has no say.
        let Some((app, hwnd)) = claude_waits::running().into_iter().next() else {
            return 0;
        };
        let secs = claude_hold::ask(hwnd, id);
        self.holder = (secs > 0).then_some((app, hwnd));
        secs
    }
}

fn target(session: &str) -> String {
    format!("session:{session}")
}

impl hook::App for Running {
    fn waits(&mut self, session: &str, ask: Ask) {
        let _ = claude_waits::run_as(Kind::Waiting, ask, &target(session));
    }

    fn answered(&mut self, session: &str) {
        let _ = claude_waits::run_as(Kind::Answered, Ask::Question, &target(session));
    }

    fn hold(&mut self, id: &str) -> u64 {
        self.ask(id)
    }

    fn holds(&mut self) -> bool {
        let holder = self.holder.map_or(0, |(_, hwnd)| hwnd);
        unsafe { IsWindow(holder as HWND) != 0 }
    }

    fn hold_again(&mut self, id: &str) -> u64 {
        let start = Instant::now();
        while start.elapsed() < AGAIN_FOR && !claude_waits::running().is_empty() {
            let secs = self.ask(id);
            if secs > 0 {
                return secs;
            }
            std::thread::sleep(AGAIN_EVERY);
        }
        0
    }

    fn denied(&self) -> &str {
        self.holder.map_or(DENIED, |(app, _)| denied(app))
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
    if claude_waits::running().is_empty() {
        return;
    }
    let folder = state_dir();
    let hook = Hook {
        agent,
        host: &Pc,
        folder: &folder,
    };
    if let Some(text) = hook.run(&text, &mut Running::default()) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{text}");
        let _ = out.flush();
    }
}

#[cfg(test)]
mod tests;
