//! Reads one session for the page about it: its transcript and its
//! subagents'. A thread of its own does it, only while someone looks, and
//! it reads only what was added since the last time. The page gets the
//! newest result and never waits. The thread is one of the pool, as the page
//! comes and goes with the window, and each new thread would cost memory for
//! good (`crate::workers`).
//!
//! What was read is kept in a file next to the counted tokens (`kept`), so
//! a transcript of hundreds of megabytes is read whole only once.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

mod clock;
mod facts;
mod kept;
#[cfg(test)]
mod made;
mod plan;
mod records;

use super::bell::Bell;
use super::usage::files;
use crate::agent::session::{SessionBook, SessionStats};
use crate::host::Host;
use kept::{Book, Kept};

/// The files are looked at this often while someone looks at the session.
const EVERY: Duration = Duration::from_secs(2);
/// Someone looks while `look` was called this recently.
const LOOKED_FOR: Duration = Duration::from_secs(90);
/// What was read is saved at most this often while the session goes on.
const SAVE_EVERY: Duration = Duration::from_secs(60);
/// The results that are held for the page, so going back to a session shows
/// it at once.
const MOST_RESULTS: usize = 50;

/// Tells the session id of a chat, which names its transcript.
pub type SessionOf = Box<dyn Fn(&str) -> Option<String> + Send>;

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    looked: Mutex<Option<(String, Instant)>>,
    /// Goes up when another chat is looked at, so a long read ends early.
    turn: AtomicU64,
    results: Mutex<HashMap<String, Arc<SessionStats>>>,
    bell: Bell,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    /// The chat someone looks at now, and its turn.
    fn wanted(&self) -> Option<(String, u64)> {
        let looked = lock(&self.looked);
        let (chat, at) = looked.as_ref()?;
        (at.elapsed() < LOOKED_FOR).then(|| (chat.clone(), self.turn.load(Ordering::SeqCst)))
    }

    fn publish(&self, chat: &str, stats: SessionStats) {
        let mut results = lock(&self.results);
        if results.get(chat).is_some_and(|known| **known == stats) {
            return;
        }
        if results.len() >= MOST_RESULTS && !results.contains_key(chat) {
            results.clear();
        }
        results.insert(chat.to_string(), Arc::new(stats));
    }
}

/// The thread has a low priority until this is dropped, also after a panic:
/// the pool gives it other work then.
struct Calm(Arc<dyn Host>);

impl Calm {
    fn begin(host: Arc<dyn Host>) -> Calm {
        host.calm();
        Calm(host)
    }
}

impl Drop for Calm {
    fn drop(&mut self) {
        self.0.calm_over();
    }
}

/// Reads the sessions on its own thread until dropped.
pub struct Sessions {
    shared: Arc<Shared>,
}

impl Sessions {
    /// Starts the thread. The transcripts are under `projects`; what was
    /// read is kept in `book_file`.
    pub fn start(
        projects: PathBuf,
        book_file: PathBuf,
        session_of: SessionOf,
        host: Arc<dyn Host>,
    ) -> Sessions {
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        let spawned = crate::workers::run(move || {
            let _calm = Calm::begin(Arc::clone(&host));
            let mut reader = Reader {
                book: Book::load(&book_file),
                projects,
                book_file,
                session_of,
                host,
                folders: HashMap::new(),
                counted: HashSet::new(),
                unsaved: false,
                saved_at: None,
            };
            run(&worker, &mut reader);
        });
        if let Err(err) = spawned {
            log::warn!("Fleet: could not start reading sessions: {err}");
        }
        Sessions { shared }
    }
}

impl SessionBook for Sessions {
    fn look(&self, session: &str) {
        let wake = {
            let mut looked = lock(&self.shared.looked);
            match looked.as_mut() {
                Some((chat, at)) if chat == session => {
                    // Half of `LOOKED_FOR`: the thread may be about to
                    // find that nobody looks.
                    let slept = at.elapsed() >= LOOKED_FOR / 2;
                    *at = Instant::now();
                    slept
                }
                _ => {
                    *looked = Some((session.to_string(), Instant::now()));
                    self.shared.turn.fetch_add(1, Ordering::SeqCst);
                    true
                }
            }
        };
        if wake {
            self.shared.bell.ring();
        }
    }

    fn latest(&self, session: &str) -> Option<Arc<SessionStats>> {
        lock(&self.shared.results).get(session).cloned()
    }
}

impl Drop for Sessions {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.bell.ring();
    }
}

fn run(shared: &Shared, reader: &mut Reader) {
    while !shared.stop.load(Ordering::SeqCst) {
        let Some((chat, turn)) = shared.wanted() else {
            reader.save();
            shared.bell.sleep(None);
            continue;
        };
        let go_on =
            || !shared.stop.load(Ordering::SeqCst) && shared.turn.load(Ordering::SeqCst) == turn;
        reader.pass(&chat, &go_on, &|stats| shared.publish(&chat, stats));
        if reader.saved_at.is_none_or(|at| at.elapsed() >= SAVE_EVERY) {
            reader.save();
        }
        if go_on() {
            shared.bell.sleep(Some(EVERY));
        }
    }
    reader.save();
}

struct Reader {
    projects: PathBuf,
    book_file: PathBuf,
    session_of: SessionOf,
    host: Arc<dyn Host>,
    book: Book,
    /// The project folder of each session, found once.
    folders: HashMap<String, PathBuf>,
    /// The sessions read to their end since the start.
    counted: HashSet<String>,
    unsaved: bool,
    saved_at: Option<Instant>,
}

/// A session id that is a plain file name.
fn is_file_name(session: &str) -> bool {
    !session.is_empty() && !session.contains(['/', '\\', ':']) && !session.starts_with('.')
}

impl Reader {
    /// Reads what was added to one chat's files and hands on the result. A
    /// chat that is not on this PC has none.
    fn pass(&mut self, chat: &str, go_on: &dyn Fn() -> bool, publish: &dyn Fn(SessionStats)) {
        let host = Arc::clone(&self.host);
        let slot = |at_ms| host.local_slot(at_ms);
        let now = host.now_ms();
        let Some(session) = (self.session_of)(chat).filter(|id| is_file_name(id)) else {
            let missing = true;
            return publish(SessionStats {
                missing,
                ..SessionStats::default()
            });
        };
        let found = match self.folder(&session) {
            Some(folder) => files::of_session(&folder, &session),
            None => Vec::new(),
        };
        let Some(main) = found.first().map(|file| file.path.clone()) else {
            // Moved, or nothing was written yet.
            self.folders.remove(&session);
            let kept = self.book.sessions.get(&session);
            let missing = kept.is_none();
            let stats = kept.cloned().unwrap_or_default().stats(now, &slot, false);
            return publish(SessionStats { missing, ..stats });
        };
        let folder = main.parent().unwrap_or(Path::new("")).to_path_buf();
        let kept = self.book.sessions.entry(session.clone()).or_default();
        kept.used_ms = now;
        kept.find_plan(&main, &slot);
        let first = !self.counted.contains(&session);
        if kept.is_old(&folder, &found) {
            self.unsaved = true;
            if first {
                publish(at_once(kept, &main, found[0].size, now, &slot));
            }
            let started = Instant::now();
            match kept.read_main(&main, &slot, go_on) {
                Ok(true) => {}
                Ok(false) => return,
                Err(err) => log::debug!("Fleet session: could not read a transcript: {err}"),
            }
            if first {
                publish(kept.stats(now, &slot, true));
            }
            if !kept.read_subagents(&folder, &found, go_on) {
                return;
            }
            kept.facts.drop_old(now, &slot);
            if first {
                log::info!(
                    "Fleet session: {} files, {} MB, read in {} ms",
                    found.len(),
                    found.iter().map(|file| file.size).sum::<u64>() >> 20,
                    started.elapsed().as_millis()
                );
            }
        }
        publish(kept.stats(now, &slot, false));
        self.counted.insert(session);
    }

    fn folder(&mut self, session: &str) -> Option<PathBuf> {
        if let Some(folder) = self.folders.get(session) {
            return Some(folder.clone());
        }
        let folder = files::folder_of(&self.projects, session)?;
        self.folders.insert(session.to_string(), folder.clone());
        Some(folder)
    }

    fn save(&mut self) {
        if !self.unsaved {
            return;
        }
        match self.book.saved_text() {
            Ok(text) => self.host.save(&self.book_file, text, "Fleet session"),
            Err(err) => log::warn!("Fleet session: could not save: {err}"),
        }
        self.unsaved = false;
        self.saved_at = Some(Instant::now());
    }
}

/// What can be shown before the files are read: the saved sums, or of a
/// long transcript that was never read the plan near its end.
fn at_once(
    kept: &Kept,
    main: &Path,
    size: u64,
    now: u64,
    slot: &dyn Fn(u64) -> crate::time::Slot,
) -> SessionStats {
    // Also when a read stopped on its way: the plan it had reached is old.
    if size.saturating_sub(kept.main.offset) > kept::END {
        if let Ok(end) = kept::read_end(main, slot) {
            return SessionStats {
                counting: true,
                started_ms: kept.facts.started_ms.or(end.started_ms),
                plan: end.plan(),
                ..kept.stats(now, slot, true)
            };
        }
    }
    kept.stats(now, slot, true)
}

#[cfg(test)]
mod tests;
