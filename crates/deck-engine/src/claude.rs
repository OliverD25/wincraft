//! The adapter for Claude Code: how its files are read. Its name and its
//! formats stay inside this module.
//!
//! `Claude` owns everything read: the desktop app's session files, the
//! transcripts of the shown chats, the user's compaction setting and the
//! counted tokens. Nothing is read until someone asks, and the files are
//! read on a thread of their own.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// The short name of this agent in a `ChatId`.
pub const AGENT: &str = "claude-code";

/// The file in the folder of `Places::book` with what was read of single
/// sessions.
const SESSIONS_FILE: &str = "fleet.sessions.json";

mod adapter;
pub mod app_projects;
mod bell;
mod card;
mod hook;
pub mod jobs;
pub mod launches;
mod links;
mod session_book;
pub mod sessions;
mod setting;
pub mod tail;
mod terminals;
#[cfg(test)]
mod tests;
mod tools;
pub mod transcript;
pub mod transcripts;
pub mod turns;
pub mod usage;

pub use adapter::told;
pub use links::chat_link;

use crate::host::Host;
use crate::terminal;
use session_book::Sessions;
use sessions::files::{folders, SessionFiles};
use sessions::{Popout, Session};
use setting::Setting;
use terminals::Terminals;
use transcripts::Transcripts;
use usage::reader::Reader;

/// Where Claude Code and its desktop app keep their files on this machine.
/// A place that is None is never read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// The desktop app's folder, with the session files.
    pub app: Option<PathBuf>,
    /// A newer desktop app has its folder in this one, named after its
    /// package (`Claude-Data\claude_pzs8sxrjxfjjc`, seen with 19.28495).
    pub app_data: Option<PathBuf>,
    /// The `projects` folder, with the transcripts.
    pub projects: Option<PathBuf>,
    /// The user's `settings.json`.
    pub settings: Option<PathBuf>,
    /// The files the hook writes for sessions in a terminal.
    pub terminals: Vec<PathBuf>,
    /// The engine's own file with the tokens counted so far.
    pub book: Option<PathBuf>,
}

pub struct Claude {
    places: Places,
    host: Arc<dyn Host>,
    files: Arc<SessionFiles>,
    terminals: Terminals,
    pub transcripts: Transcripts,
    setting: Setting,
    /// The one reader of tokens, while someone holds it.
    tokens: Mutex<Weak<Reader>>,
    /// The one reader of single sessions, while someone holds it.
    book: Mutex<Weak<Sessions>>,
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

impl Claude {
    pub fn new(places: Places, host: Arc<dyn Host>) -> Claude {
        Claude {
            places,
            host,
            files: Arc::default(),
            terminals: Terminals::default(),
            transcripts: Transcripts::default(),
            setting: Setting::default(),
            tokens: Mutex::new(Weak::new()),
            book: Mutex::new(Weak::new()),
            changes: AtomicU64::new(0),
            unwatched: AtomicBool::new(false),
            reading: AtomicBool::new(false),
            stop: AtomicBool::new(false),
        }
    }

    /// The sessions read last, without archived ones, and the popped-out
    /// windows. Empty until the first read has finished.
    pub fn sessions(&self) -> (Arc<Vec<Session>>, Arc<Vec<Popout>>) {
        self.files.sessions()
    }

    /// The sessions read last, archived ones too, that `wanted` picks.
    pub fn sessions_where(&self, wanted: impl Fn(&Session) -> bool) -> Vec<Session> {
        self.files.sessions_where(wanted)
    }

    /// The `cliSessionId` of the chat with this session id, which names its
    /// transcript. None when the chat is not known or has none yet.
    fn cli_of(&self, id: &str) -> Option<String> {
        cli_of(&self.files, id)
    }

    /// Starts reading the files again on a thread of its own, unless a read
    /// runs now or the last one is younger than `READ_EVERY`. Never waits.
    pub fn read_soon(self: &Arc<Self>) {
        if self.places.app.is_none() && self.places.app_data.is_none()
            || self.stop.load(Ordering::SeqCst)
            || self.files.fresh(self.host.uptime())
            || self.reading.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let me = Arc::clone(self);
        let started = crate::workers::run(move || {
            // Release builds unwind on a panic; without the guard a
            // panic here would leave `reading` set and stop every later
            // read.
            let _done = ClearOnDrop(&me.reading);
            let new = me.read_files();
            // The first read of long transcripts takes a while; any later
            // one is told as one change with the session files.
            let first = me.changes.load(Ordering::SeqCst) == 0;
            me.note(new && first);
            me.note(me.read_lines() || new && !first);
        });
        if started.is_err() {
            self.reading.store(false, Ordering::Release);
        }
    }

    /// Reads the session files on this thread and waits for it: for a
    /// command line that runs once (`wincraft tasks list`), never for the UI.
    pub fn read_now(&self) {
        self.note(self.read_files());
    }

    /// Whether it found something new.
    fn read_files(&self) -> bool {
        let mut new = false;
        if self.places.app.is_some() || self.places.app_data.is_some() {
            // Looked up each time: the app can be installed, or move its
            // folder, while this runs.
            let inside = self.places.app_data.as_deref().map(folders);
            let app = self.places.app.iter().cloned();
            let apps: Vec<PathBuf> = app.chain(inside.into_iter().flatten()).collect();
            new |= self.files.read(&apps, &*self.host, &self.stop);
        }
        if !self.places.terminals.is_empty() {
            let (in_app, _) = self.sessions();
            new |= self
                .terminals
                .read(&self.places.terminals, &*self.host, &in_app);
        }
        new
    }

    /// Called after what a read found can be asked for.
    fn note(&self, new: bool) {
        if new {
            self.changes.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Reads what was appended to the transcripts of the wanted chats, on
    /// this thread.
    pub fn read_transcripts(&self) {
        self.note(self.read_lines());
    }

    /// Whether it found something new.
    fn read_lines(&self) -> bool {
        let Some(projects) = &self.places.projects else {
            return false;
        };
        let rests = self.unwatched.load(Ordering::SeqCst).then(|| self.lives());
        let now = self.host.now_ms();
        self.transcripts
            .refresh(projects, now, rests.as_ref(), &self.stop)
    }

    /// When the app used each session last. A session in a terminal is not
    /// among them: nothing but its transcript tells soon enough.
    fn lives(&self) -> transcripts::Lives {
        let (sessions, _) = self.sessions();
        sessions
            .iter()
            .map(|session| (session.cli_session_id.clone(), session.moved_at()))
            .collect()
    }

    /// Ends a read that runs now, and starts none any more.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// The user's `autoCompactWindow`, read at most once a minute.
    pub fn compact_setting(&self) -> Option<u64> {
        self.setting
            .get(self.places.settings.as_deref(), self.host.uptime())
    }

    /// The reader that counts tokens. It runs while someone holds it: all
    /// who ask share one, and it stops when the last one lets go.
    pub fn tokens(&self) -> Option<Arc<Reader>> {
        let mut shared = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(reader) = shared.upgrade() {
            return Some(reader);
        }
        let projects = self.places.projects.clone()?;
        let book = self.places.book.clone()?;
        let reader = Arc::new(Reader::start(projects, book, Arc::clone(&self.host)));
        *shared = Arc::downgrade(&reader);
        Some(reader)
    }

    /// The reader of one session at a time, shared in the same way. What it
    /// read is kept next to the counted tokens.
    pub fn session_book(&self) -> Option<Arc<Sessions>> {
        let mut shared = self.book.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(book) = shared.upgrade() {
            return Some(book);
        }
        let projects = self.places.projects.clone()?;
        let kept = self.places.book.as_ref()?.with_file_name(SESSIONS_FILE);
        let files = Arc::clone(&self.files);
        let book = Arc::new(Sessions::start(
            projects,
            kept,
            Box::new(move |id| cli_of(&files, id)),
            Arc::clone(&self.host),
        ));
        *shared = Arc::downgrade(&book);
        Some(book)
    }
}

fn cli_of(files: &SessionFiles, id: &str) -> Option<String> {
    if let Some(session) = id.strip_prefix(terminal::PREFIX) {
        return Some(session.to_string());
    }
    files.cli_of(id)
}
