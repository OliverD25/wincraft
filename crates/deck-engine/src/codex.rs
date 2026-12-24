//! The adapter for Codex: how its files and its hook are read. Its name
//! and its formats stay inside this module.
//!
//! What it reads: `sessions/<y>/<m>/<d>/rollout-<time>-<id>.jsonl` and
//! `archived_sessions/`. The chat's id and its session id are the same.
//! OpenAI says the format may change, so an unknown line or a missing
//! field only means "not known".

/// The short name of this agent in a `ChatId`.
pub const AGENT: &str = "codex";

mod adapter;
pub mod hook;
mod rollout;
mod store;
mod tail;
mod terminals;
#[cfg(test)]
mod tests;
mod tools;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::host::Host;
use store::Store;
use terminals::Terminals;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;
/// A chat is listed this long after its last activity.
pub const LISTED_MS: u64 = 14 * DAY_MS;
/// The most chats listed, the newest.
pub const LISTED_MOST: usize = 200;
/// A session of `codex exec` is listed while it works, and this long after.
pub const EXEC_LINGER_MS: u64 = 60 * 60 * 1000;
/// The files are read again at most this often.
pub const READ_EVERY: Duration = Duration::from_secs(3);
/// How much one pass reads of files not read to their end yet.
pub const FIRST_READ_BUDGET: u64 = 64 * 1024 * 1024;

/// Where Codex keeps its files on this machine: its `.codex` folder. None
/// is never read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    pub home: Option<PathBuf>,
    /// Where the hook of each app writes down the sessions in terminals.
    pub terminals: Vec<PathBuf>,
}

pub struct Codex {
    places: Places,
    host: Arc<dyn Host>,
    store: Store,
    terminals: Terminals,
    /// How many reads found something new.
    changes: AtomicU64,
    /// Nobody looks at the deck now.
    unwatched: AtomicBool,
    reading: AtomicBool,
    stop: AtomicBool,
}

/// Clears the flag when dropped, also when the thread panics.
struct ClearOnDrop<'a>(&'a AtomicBool);

impl Drop for ClearOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Codex {
    pub fn new(places: Places, host: Arc<dyn Host>) -> Codex {
        Codex {
            places,
            host,
            store: Store::default(),
            terminals: Terminals::default(),
            changes: AtomicU64::new(0),
            unwatched: AtomicBool::new(false),
            reading: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        }
    }

    /// Codex was used on this machine: its folder has sessions. Asked before
    /// each pass, so a first session needs no restart of the app.
    fn used(&self) -> bool {
        let home = self.places.home.as_ref();
        home.is_some_and(|home| home.join(store::SESSIONS).is_dir())
    }

    /// Starts one pass over the files on a thread of its own, unless one
    /// runs now or the last is younger than `READ_EVERY`. Never waits.
    fn start_read(self: &Arc<Self>) {
        if self.stop.load(Ordering::SeqCst)
            || self.store.fresh(self.host.uptime())
            || !self.used()
            || self.reading.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let me = Arc::clone(self);
        let started = crate::workers::run(move || {
            let _done = ClearOnDrop(&me.reading);
            me.pass(FIRST_READ_BUDGET);
        });
        if started.is_err() {
            self.reading.store(false, Ordering::Release);
        }
    }

    fn pass(&self, budget: u64) {
        let mut new = false;
        if !self.places.terminals.is_empty() {
            new |= self.terminals.read(&self.places.terminals, &*self.host);
            // An old session may run in a terminal again.
            for known in self.terminals.all().iter() {
                self.store.ask(&known.session);
            }
        }
        if let Some(home) = &self.places.home {
            let unwatched = self.unwatched.load(Ordering::SeqCst);
            let in_terminals = || {
                let all = self.terminals.all();
                all.iter().map(|known| known.session.clone()).collect()
            };
            let rests = unwatched.then(in_terminals);
            new |= self
                .store
                .read(home, &*self.host, budget, rests, &self.stop);
        }
        // After what was found can be asked for.
        if new {
            self.changes.fetch_add(1, Ordering::SeqCst);
        }
    }
}
