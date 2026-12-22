//! WinCraft's one copy of the deck engine: where Claude Code keeps its
//! files on this PC, and what the engine asks of Windows. ClaudeDeck,
//! WindowDeck and QuickJump all read from it, so a file is read once.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use deck_engine::claude::{Claude, Places};
use deck_engine::engine::Engine;
use deck_engine::host::Host;
use deck_engine::time::Slot;

use crate::core::{claude_usage, config, write_later};

static CLAUDE: LazyLock<Arc<Claude>> =
    LazyLock::new(|| Arc::new(Claude::new(places(), Arc::new(Pc))));

static ENGINE: LazyLock<Engine> = LazyLock::new(|| Engine::new(vec![CLAUDE.clone()]));

/// The agent tools WinCraft knows, behind one door. ClaudeDeck asks here;
/// what it lists must not depend on which tool a chat belongs to.
pub fn engine() -> &'static Engine {
    &ENGINE
}

/// Claude Code as WinCraft reads it, for what is about the Claude desktop
/// app itself: its windows, their titles and WindowDeck's cards. Nothing is read until someone asks.
pub fn claude() -> &'static Arc<Claude> {
    &CLAUDE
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
        book: Some(claude_usage::book_path()),
    }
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
}
