//! What the plugin, its palette provider and its password box share: the
//! vault's state, the session key and the items read from it. The items live
//! in memory only; the key too, except in the DPAPI-encrypted session file
//! of `keep`. Neither goes into a setting or the log.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::keep::{self, LockAfter};
use super::parse::Item;
use super::secret::Secret;

/// Where the vault stands, as the palette's rows show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Not asked yet, or worth asking again: the next `bw ` search asks.
    Unknown,
    Checking,
    NotInstalled,
    SignedOut,
    Locked,
    /// Unlocked; the items are being read.
    Loading,
    Ready,
    /// `bw` failed; the text is short and has no secret in it.
    Failed(String),
}

impl Phase {
    /// `bw` is running for it now.
    pub fn busy(&self) -> bool {
        matches!(self, Phase::Checking | Phase::Loading)
    }
}

/// The password box's state while it is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PasswordBox {
    /// "Wrong master password." or another short line under the box.
    pub error: Option<String>,
    /// `bw unlock` runs now.
    pub busy: bool,
}

/// What the Show window shows: one item's name and fields, read for this
/// window only and wiped when it closes or the vault locks.
#[derive(Debug)]
pub struct Shown {
    pub name: String,
    /// Each field with what copying it is called: "Card number", "Notes".
    pub fields: Vec<(super::work::Fetch, Secret)>,
    pub opened: Instant,
}

/// Something for the host thread to put on the clipboard.
#[derive(Debug)]
pub enum Clip {
    /// A password or 2FA code: kept out of clipboard history and cleared.
    Secret(super::work::Fetch, Secret),
    /// A username: a normal copy.
    Plain(String),
}

pub struct Vault {
    pub phase: Phase,
    session: Option<Secret>,
    /// When the key came from `bw unlock`, in seconds since 1970.
    unlocked_at: Option<u64>,
    /// The "Lock the vault" setting.
    pub lock_after: LockAfter,
    /// The session file; None in tests.
    pub keep_file: Option<PathBuf>,
    pub items: Vec<Item>,
    /// The "Path to bw.exe" setting; empty searches the usual places.
    pub bw_path: String,
    /// The `bw` found last, to lock with while WinCraft quits.
    pub found: Option<PathBuf>,
    pub clear_seconds: u64,
    /// Set when the rows changed, for the palette's `has_news`.
    pub news: bool,
    pub password_box: Option<PasswordBox>,
    /// The Show window, while it is open.
    pub shown: Option<Shown>,
    /// Lines for WinCraft notices, which only the host thread can show.
    pub notices: Vec<String>,
    /// What to copy, on the host thread, which owns a window.
    pub copies: Vec<Clip>,
    /// The vault was just unlocked: open the palette on `bw ` again.
    pub open_palette: bool,
    /// The UI thread's context, so a finished run can wake the password box.
    pub repaint: Option<egui::Context>,
    /// Grows at every lock, so a run that started before it throws its
    /// result away instead of unlocking the vault again.
    generation: u64,
}

pub type Handle = Arc<Mutex<Vault>>;

pub const DEFAULT_CLEAR_SECONDS: u64 = 30;

impl Default for Vault {
    fn default() -> Self {
        Self {
            phase: Phase::Unknown,
            session: None,
            unlocked_at: None,
            lock_after: LockAfter::WindowsLocks,
            keep_file: None,
            items: Vec::new(),
            bw_path: String::new(),
            found: None,
            clear_seconds: DEFAULT_CLEAR_SECONDS,
            news: false,
            password_box: None,
            shown: None,
            notices: Vec::new(),
            copies: Vec::new(),
            open_palette: false,
            repaint: None,
            generation: 0,
        }
    }
}

impl Vault {
    pub fn new_handle() -> Handle {
        Arc::new(Mutex::new(Vault::default()))
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn unlocked(&self) -> bool {
        self.session.is_some()
    }

    /// A copy of the key for one run of `bw`, dropped (and wiped) after it.
    pub fn session(&self) -> Option<Secret> {
        self.session.clone()
    }

    pub fn unlocked_at(&self) -> Option<u64> {
        self.unlocked_at
    }

    /// Keeps the key from `bw unlock`, unless a lock came since `generation`.
    pub fn keep_session(&mut self, key: Secret, generation: u64) -> bool {
        self.keep_restored(key, keep::now(), generation)
    }

    /// Keeps a key unlocked at `at`, unless a lock came since `generation`.
    pub fn keep_restored(&mut self, key: Secret, at: u64, generation: u64) -> bool {
        if generation != self.generation {
            return false;
        }
        self.session = Some(key);
        self.unlocked_at = Some(at);
        true
    }

    /// The vault is unlocked and its time under "Lock the vault" ran out.
    pub fn due(&self, now: u64) -> bool {
        self.unlocked() && keep::due(self.lock_after, self.unlocked_at, now)
    }

    /// Seconds before the vault must lock, while it is unlocked under a
    /// time limit.
    pub fn left(&self, now: u64) -> Option<u64> {
        if !self.unlocked() {
            return None;
        }
        keep::left(self.lock_after, self.unlocked_at, now)
    }

    /// Keeps the items read, unless a lock came since `generation`.
    pub fn keep_items(&mut self, items: Vec<Item>, generation: u64) -> bool {
        if generation != self.generation || self.session.is_none() {
            return false;
        }
        self.items = items;
        self.phase = Phase::Ready;
        self.news = true;
        true
    }

    /// Opens the Show window on `shown`, unless a lock came since
    /// `generation`.
    pub fn keep_shown(&mut self, shown: Shown, generation: u64) -> bool {
        if generation != self.generation || self.session.is_none() {
            return false;
        }
        self.shown = Some(shown);
        true
    }

    /// Sets the phase, unless a lock came since `generation`.
    pub fn set_phase(&mut self, phase: Phase, generation: u64) {
        if generation == self.generation {
            self.phase = phase;
            self.news = true;
        }
    }

    /// Drops the key and the items and closes the password box and the
    /// Show window. True when
    /// the vault was unlocked, so `bw lock` is worth running.
    pub fn forget(&mut self) -> bool {
        let had = self.session.take().is_some();
        self.unlocked_at = None;
        self.items = Vec::new();
        self.phase = Phase::Unknown;
        self.password_box = None;
        self.shown = None;
        self.open_palette = false;
        self.copies.clear();
        self.generation += 1;
        self.news = true;
        had
    }

    /// The palette opened again: a state that may have changed outside
    /// WinCraft (installed, signed in) is asked again at the next search.
    pub fn palette_opened(&mut self) {
        if matches!(
            self.phase,
            Phase::NotInstalled | Phase::SignedOut | Phase::Locked | Phase::Failed(_)
        ) && self.password_box.is_none()
        {
            self.phase = Phase::Unknown;
        }
    }
}
