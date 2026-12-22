//! WinCraft's one copy of the deck engine: where Claude Code keeps its
//! files on this PC, and what the engine asks of Windows. ClaudeDeck,
//! WindowDeck and QuickJump all read from it, so a file is read once.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::{Duration, Instant};

use deck_engine::agent::{Agent, Open};
use deck_engine::chats::ChatId;
use deck_engine::claude::{Claude, Places, AGENT};
use deck_engine::engine::Engine;
use deck_engine::host::Host;
use deck_engine::terminal::{self, Console, Process, Program};
use deck_engine::time::Slot;

use crate::core::{
    claude_app, claude_hook, claude_usage, config, processes, terminal_window, write_later,
};

static CLAUDE: LazyLock<Arc<Claude>> =
    LazyLock::new(|| Arc::new(Claude::new(places(), Arc::new(Pc))));

static ENGINE: OnceLock<Engine> = OnceLock::new();

/// The agent tools WinCraft knows, behind one door. ClaudeDeck asks here;
/// what it lists must not depend on which tool a chat belongs to.
pub fn engine() -> &'static Engine {
    ENGINE.get_or_init(|| Engine::new(vec![CLAUDE.clone()]))
}

/// Connects this agent and no other, for a scene with made-up chats. Only
/// before the first use of the engine; false when it is too late.
pub fn connect_only(agent: Arc<dyn Agent>) -> bool {
    ENGINE.set(Engine::new(vec![agent])).is_ok()
}

/// Claude Code as WinCraft reads it, for what is about the Claude desktop
/// app itself: its windows and their titles. Nothing is read until someone
/// asks.
pub fn claude() -> &'static Arc<Claude> {
    &CLAUDE
}

/// The link that shows this chat in its agent's own app, when that app has
/// one for it.
pub fn chat_link(id: &str) -> Option<String> {
    match engine().open(&id.into())? {
        Open::Link(link) => Some(link),
        Open::Run(_) | Open::Terminal(_) => None,
    }
}

/// Where this chat runs in a terminal now; None when it does not.
pub fn terminal_of(id: &str) -> Option<Console> {
    match engine().open(&id.into())? {
        Open::Terminal(console) => Some(console),
        Open::Link(_) | Open::Run(_) => None,
    }
}

/// Whether a chat can be shown when it has no window of its own.
pub fn can_show(id: &str) -> bool {
    chat_link(id).is_some() || terminal_of(id).is_some()
}

/// Shows the chat in its agent's own app. False when the app has no link
/// for it or Windows could not open the link.
pub fn show_chat(id: &str) -> bool {
    show_chat_then(id, || {})
}

/// `show_chat`, and `finished` runs once the app had its time to show it.
/// A chat in a terminal has its terminal brought forward. Of the apps, only
/// the Claude app's main window is found and brought forward; another
/// agent's app does that itself.
pub fn show_chat_then(id: &str, finished: impl FnOnce() + Send + 'static) -> bool {
    if let Some(console) = terminal_of(id) {
        terminal_window::show(console, || {});
        finished();
        return true;
    }
    if ChatId::from(id).agent() == AGENT {
        return claude_app::show_chat_then(id, finished);
    }
    let shown = chat_link(id).is_some_and(|link| claude_app::open_link(&link));
    finished();
    shown
}

fn places() -> Places {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let home = folder("USERPROFILE").map(|home| home.join(".claude"));
    Places {
        app: folder("APPDATA").map(|roaming| roaming.join("Claude")),
        projects: home.as_ref().map(|home| home.join("projects")),
        settings: folder("CLAUDE_CONFIG_DIR")
            .or(home)
            .map(|folder| folder.join("settings.json")),
        terminals: terminal_folders(),
        // No book, no count: tests never read the user's chats.
        book: (!cfg!(test)).then(claude_usage::book_path),
    }
}

/// The files the hook writes for sessions in a terminal, of either app's
/// hook. None in a test: it never reads the user's.
fn terminal_folders() -> Vec<PathBuf> {
    if cfg!(test) {
        return Vec::new();
    }
    let hooks = claude_hook::state_dirs();
    hooks.iter().map(|hook| terminal::dir_in(hook)).collect()
}

/// This PC, as the engine needs it.
pub struct Pc;

impl Host for Pc {
    fn uptime(&self) -> Duration {
        static STARTED: LazyLock<Instant> = LazyLock::new(Instant::now);
        STARTED.elapsed()
    }

    fn local_slot(&self, at_ms: u64) -> Slot {
        claude_usage::local_slot(at_ms)
    }

    fn save(&self, path: &Path, text: String, what: &'static str) {
        write_later::write_later(path.to_path_buf(), text, what);
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        config::write_atomic(path, text)
    }

    /// Lowers the thread's CPU and disk priority, so the first pass over
    /// the transcripts does not slow the PC.
    fn calm(&self) {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
        };
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
        }
    }

    /// Tests see none, so they do the same in a terminal of an agent as
    /// anywhere else.
    fn variable(&self, name: &str) -> Option<String> {
        if cfg!(test) {
            return None;
        }
        std::env::var(name).ok()
    }

    fn parent(&self, wanted: &dyn Fn(&Program) -> bool) -> Option<Process> {
        processes::parent(wanted)
    }

    fn runs(&self, process: &Process) -> bool {
        processes::runs(process)
    }

    /// Only the hook asks: it is a short process with no console of its own.
    fn console(&self, process: &Process) -> i64 {
        if cfg!(test) {
            return 0;
        }
        terminal_window::console_of(process.pid) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_is_shown_by_its_own_agents_link_only() {
        assert_eq!(
            chat_link("local_a1").as_deref(),
            Some("claude://code/continue?session=local_a1")
        );
        assert!(show_chat("local_a1"));
        // An agent that is not connected: never the Claude app instead.
        assert_eq!(chat_link("agent:other:local_a1"), None);
        assert!(!show_chat("agent:other:local_a1"));
    }
}
