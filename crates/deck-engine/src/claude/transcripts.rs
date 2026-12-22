//! The transcripts of the chats that are shown, read from the end on: the
//! background jobs (`jobs`), the last turn and the finished replies
//! (`turns`), and the ssh calls (`launches`), all in one pass.
//!
//! A transcript can be hundreds of MB, so only its last `FIRST_WINDOW` is
//! read at first, and then only what was appended (Principle 5).

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::jobs::Scan;
use super::launches::{Launch, Launches};
use super::turns::{Replies, Reply, Tail, Turn};

mod quick;
#[cfg(test)]
mod tests;

/// A transcript is read this much at a time. A first read of a 200 MB
/// transcript must not hold all of it in memory at once (Principle 5).
const READ_CHUNK: usize = 1024 * 1024;

/// A transcript found on disk, with what was read of it.
#[derive(Default)]
struct Entry {
    path: Option<PathBuf>,
    scan: Scan,
    tail: Tail,
    /// The last turn, and the offset it was worked out at.
    turn: Option<(u64, Turn)>,
    replies: Replies,
    /// The finished replies, and the offset they were taken at.
    shown: Option<(u64, Arc<Vec<Reply>>)>,
    /// The ssh calls (`launches`), and those of the last week as
    /// taken at an offset.
    launches: Launches,
    sent: Option<(u64, Arc<Vec<Launch>>)>,
    /// The transcript has been read to its end. Until then its jobs,
    /// replies and turn are not shown: they would be those of an old part.
    caught_up: bool,
}

/// How much one refresh reads of transcripts not read to the end yet. The
/// session files are read again only after a refresh, so a first read of
/// all transcripts (3.4 GB on 2026-12-14) must not hold them for minutes.
const FIRST_READ_BUDGET: u64 = 64 * 1024 * 1024;

/// A first read starts this far before a transcript's end. Nothing older
/// is shown: a job is ignored after 3 hours (`MAX_JOB_AGE_MS`), News keeps
/// the last 21 replies, Servers the last week of ssh calls, and the status
/// needs the last few lines. Reading whole transcripts from the first byte
/// meant 3.4 GB after each start (2026-12-14); this window makes it about
/// 600 MB, and a busy chat writes far less than this in 3 hours.
pub const FIRST_WINDOW: u64 = 8 * 1024 * 1024;

/// What was read of the transcripts, and whose are read. The lists the UI
/// asks for are written whole after each read, so it never sees a read
/// half done and never waits for one.
#[derive(Default)]
pub struct Transcripts {
    /// What the reader thread has read so far. Only `refresh` touches it.
    read: Mutex<HashMap<String, Entry>>,
    /// The open jobs of each chat. A read of ClaudeDeck's ~300 chats can
    /// take seconds, and WindowDeck's Background chip must keep its count
    /// all that time.
    open: Mutex<HashMap<String, Scan>>,
    wanted: Mutex<Vec<String>>,
    wanted_by_deck: Mutex<Vec<String>>,
    /// The last turns of ClaudeDeck's chats.
    turns: Mutex<HashMap<String, Turn>>,
    /// The finished replies of ClaudeDeck's chats, for its News tab.
    replies: Mutex<HashMap<String, Arc<Vec<Reply>>>>,
    /// The ssh calls of ClaudeDeck's chats.
    launches: Mutex<HashMap<String, Arc<Vec<Launch>>>>,
}

/// What is behind the lock, also after a reader panicked: each list is
/// replaced whole, so it is never half written.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `<projects>\*\<cli_session_id>.jsonl`; the folder name can change, so
/// every folder is looked in.
fn find_transcript(projects: &Path, cli_session_id: &str) -> Option<PathBuf> {
    let name = format!("{cli_session_id}.jsonl");
    std::fs::read_dir(projects)
        .ok()?
        .flatten()
        .map(|folder| folder.path().join(&name))
        .find(|path| path.is_file())
}

impl Transcripts {
    /// Names the chats whose windows are shown now (their `cliSessionId`s);
    /// only these are read at the next `refresh`.
    pub fn want(&self, ids: Vec<String>) {
        *lock(&self.wanted) = ids;
    }

    /// The same as `want`, for ClaudeDeck's list. The two lists are kept
    /// apart, so neither window drops the other's chats.
    pub fn want_for_deck(&self, ids: Vec<String>) {
        *lock(&self.wanted_by_deck) = ids;
    }

    /// Both lists, each id once.
    fn wanted(&self) -> Vec<String> {
        let mut ids = lock(&self.wanted).clone();
        for id in lock(&self.wanted_by_deck).iter() {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids
    }

    /// Reads what was appended to the transcript of each wanted chat, and
    /// forgets the chats not wanted. Runs on the reader's thread. A missing
    /// transcript means no jobs. `stop` ends it early: what was read is kept
    /// and nothing new is shown.
    pub fn refresh(&self, projects: &Path, now: u64, stop: &AtomicBool) {
        let ids = self.wanted();
        let mut entries = std::mem::take(&mut *lock(&self.read));
        entries.retain(|id, _| ids.contains(id));
        self.first_look(projects, &mut entries);
        let mut budget = FIRST_READ_BUDGET;
        for id in ids.iter().filter(|id| !id.is_empty()) {
            if stop.load(Ordering::SeqCst) {
                *lock(&self.read) = entries;
                return;
            }
            let entry = entries.entry(id.clone()).or_default();
            if entry.path.as_ref().is_none_or(|path| !path.is_file()) {
                entry.path = find_transcript(projects, id);
                entry.scan.reset();
                entry.tail.reset();
                entry.turn = None;
                entry.replies.reset();
                entry.shown = None;
                entry.launches.reset();
                entry.sent = None;
                entry.caught_up = false;
            }
            let Some(path) = entry.path.clone() else {
                continue;
            };
            if let Err(err) = read_new(&path, entry, now, &mut budget) {
                log::debug!("Custom WindowDeck: could not read a chat transcript: {err}");
            }
        }
        let deck = lock(&self.wanted_by_deck).clone();
        let mut turns = HashMap::new();
        let mut replies = HashMap::new();
        let mut launches = HashMap::new();
        for id in &deck {
            let Some(entry) = entries.get_mut(id) else {
                continue;
            };
            if !entry.caught_up {
                if let Some(quick) = self.turn(id) {
                    turns.insert(id.clone(), quick);
                }
                continue;
            }
            let offset = entry.scan.offset();
            if entry.turn.as_ref().is_none_or(|(at, _)| *at != offset) {
                entry.turn = Some((offset, turn_or_known(&entry.tail, self.turn(id))));
            }
            if let Some((_, turn)) = &entry.turn {
                turns.insert(id.clone(), turn.clone());
            }
            if entry.shown.as_ref().is_none_or(|(at, _)| *at != offset) {
                entry.shown = Some((offset, Arc::new(entry.replies.all())));
            }
            if let Some((_, shown)) = &entry.shown {
                replies.insert(id.clone(), Arc::clone(shown));
            }
            if entry.sent.as_ref().is_none_or(|(at, _)| *at != offset) {
                entry.sent = Some((offset, Arc::new(entry.launches.recent(now))));
            }
            if let Some((_, sent)) = &entry.sent {
                launches.insert(id.clone(), Arc::clone(sent));
            }
        }
        self.publish_open(&entries);
        *lock(&self.read) = entries;
        *lock(&self.turns) = turns;
        *lock(&self.replies) = replies;
        *lock(&self.launches) = launches;
    }

    /// Shows the last turn of each of ClaudeDeck's chats not read yet, from
    /// the end of its transcript (`quick`), before the full read starts. A
    /// turn already shown is kept.
    fn first_look(&self, projects: &Path, entries: &mut HashMap<String, Entry>) {
        let deck = lock(&self.wanted_by_deck).clone();
        let started = std::time::Instant::now();
        let mut found = HashMap::new();
        for id in deck.iter().filter(|id| !id.is_empty()) {
            let entry = entries.entry(id.clone()).or_default();
            if entry.scan.offset() > 0 || self.turn(id).is_some() {
                continue;
            }
            if entry.path.as_ref().is_none_or(|path| !path.is_file()) {
                entry.path = find_transcript(projects, id);
            }
            if let Some(path) = &entry.path {
                if let Ok(Some(turn)) = quick::last_turn(path) {
                    found.insert(id.clone(), turn);
                }
            }
        }
        if found.is_empty() {
            return;
        }
        log::info!(
            "Fleet: first look at the end of {} chat transcripts took {} ms",
            found.len(),
            started.elapsed().as_millis()
        );
        lock(&self.turns).extend(found);
    }

    fn publish_open(&self, entries: &HashMap<String, Entry>) {
        let open = entries
            .iter()
            .filter(|(_, entry)| entry.caught_up)
            .map(|(id, entry)| (id.clone(), entry.scan.open_jobs()))
            .collect();
        *lock(&self.open) = open;
    }

    /// How the last turn of ClaudeDeck's chat with this `cliSessionId`
    /// ended, as read last. None before its transcript was read.
    pub fn turn(&self, cli_session_id: &str) -> Option<Turn> {
        lock(&self.turns).get(cli_session_id).cloned()
    }

    /// The finished replies of ClaudeDeck's chat with this `cliSessionId`,
    /// oldest first, as read last. None before its transcript was read.
    pub fn replies(&self, cli_session_id: &str) -> Option<Arc<Vec<Reply>>> {
        lock(&self.replies).get(cli_session_id).cloned()
    }

    /// The ssh calls of the last week of ClaudeDeck's chat with this
    /// `cliSessionId`, oldest first, as read last.
    pub fn launches(&self, cli_session_id: &str) -> Option<Arc<Vec<Launch>>> {
        lock(&self.launches).get(cli_session_id).cloned()
    }

    /// The running jobs of the chat with this `cliSessionId`, as read last:
    /// how many, and the start of the oldest.
    pub fn running(&self, cli_session_id: &str, now: u64) -> (usize, Option<u64>) {
        lock(&self.open)
            .get(cli_session_id)
            .map(|scan| scan.running(now))
            .unwrap_or((0, None))
    }
}

/// Reads what was appended to `path`. A transcript not read to the end yet
/// takes its bytes from `budget` and stops when it is used up; the next
/// refresh goes on from there.
fn read_new(path: &Path, entry: &mut Entry, now: u64, budget: &mut u64) -> std::io::Result<()> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    if len < entry.scan.offset() {
        entry.scan.reset();
        entry.tail.reset();
        entry.replies.reset();
        entry.launches.reset();
        entry.caught_up = false;
    }
    if len == entry.scan.offset() {
        entry.caught_up = true;
        return Ok(());
    }
    let limited = !entry.caught_up;
    if limited && *budget == 0 {
        return Ok(());
    }
    if entry.scan.offset() == 0 && len > FIRST_WINDOW {
        let at = line_start_after(&mut file, len - FIRST_WINDOW, len)?;
        entry.scan.start_at(at);
    }
    let from = entry.scan.offset();
    file.seek(SeekFrom::Start(from))?;
    let mut rest = file.take(len - from);
    let mut chunk = vec![0u8; READ_CHUNK];
    let tail = &mut entry.tail;
    let replies = &mut entry.replies;
    let launches = &mut entry.launches;
    loop {
        let got = rest.read(&mut chunk)?;
        if got == 0 {
            entry.caught_up = true;
            return Ok(());
        }
        if limited {
            *budget = budget.saturating_sub(got as u64);
        }
        entry.scan.feed_with(&chunk[..got], now, |line| {
            tail.line(line);
            replies.line(line);
            launches.line(line, now);
        });
        if limited && *budget == 0 {
            return Ok(());
        }
    }
}

/// The turn `tail` tells, or `known` while the tail has seen no line. That
/// happens when the transcript's last line is bigger than `FIRST_WINDOW`:
/// the read then starts at the file's end, and an empty turn would show
/// the chat as idle with no last line.
fn turn_or_known(tail: &Tail, known: Option<Turn>) -> Turn {
    match known {
        Some(known) if tail.is_empty() => known,
        _ => tail.turn(),
    }
}

/// The offset of the first line that starts after `from`, or `len` when
/// no line does.
fn line_start_after(file: &mut std::fs::File, from: u64, len: u64) -> std::io::Result<u64> {
    file.seek(SeekFrom::Start(from))?;
    let mut chunk = vec![0u8; 64 * 1024];
    let mut at = from;
    while at < len {
        let got = file.read(&mut chunk)?;
        if got == 0 {
            break;
        }
        if let Some(end) = chunk[..got].iter().position(|b| *b == b'\n') {
            return Ok(at + end as u64 + 1);
        }
        at += got as u64;
    }
    Ok(len)
}
