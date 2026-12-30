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
use std::time::{SystemTime, UNIX_EPOCH};

use super::jobs::Scan;
use super::launches::{Launch, Launches};
use super::turns::{End, Replies, Reply, Tail, Turn};
use crate::files::{line_start_after, FIRST_WINDOW};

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
    /// When its file was looked at last, and when it was written last.
    looked_at: u64,
    written_at: u64,
    /// The transcript has been read to its end. Until then its jobs,
    /// replies and turn are not shown: they would be those of an old part.
    caught_up: bool,
}

/// When its app used each session last, by its `cliSessionId`. The time moves
/// whenever a message is sent or a turn starts or ends.
pub type Lives = HashMap<String, u64>;

/// While nobody looks at the deck, a transcript whose session was not used for
/// `QUIET_MS` is looked at every `QUIET_EVERY_MS` only: a look is a call to
/// the disk, for each of hundreds. One the app says nothing of is always
/// looked at.
const QUIET_MS: u64 = 10 * 60 * 1000;
const QUIET_EVERY_MS: u64 = 30 * 1000;

impl Entry {
    /// Forgets what was read and where the file is.
    fn reset(&mut self) {
        *self = Entry::default();
    }

    /// Its last turn is open: a tool can run for long and then write.
    fn turn_is_open(&self) -> bool {
        let end = self.turn.as_ref().map(|(_, turn)| turn.end);
        matches!(
            end,
            Some(End::UserMessage | End::ToolCalled | End::ToolDone)
        )
    }

    /// Nothing can be new in it: see `QUIET_MS`.
    fn is_quiet(&self, used_at: Option<u64>, now: u64) -> bool {
        let long_ago = |at: u64| now.saturating_sub(at) >= QUIET_MS;
        self.caught_up
            && used_at.is_some_and(long_ago)
            && long_ago(self.written_at)
            && self.scan.running(now).0 == 0
            && !self.turn_is_open()
            && (self.looked_at..self.looked_at + QUIET_EVERY_MS).contains(&now)
    }
}

/// How much one refresh reads of transcripts not read to the end yet. The
/// session files are read again only after a refresh, so a first read of
/// all transcripts (3.4 GB on 2026-12-14) must not hold them for minutes.
const FIRST_READ_BUDGET: u64 = 64 * 1024 * 1024;

/// What was read of the transcripts, and whose are read. The lists the UI
/// asks for are written whole after each read, so it never sees a read
/// half done and never waits for one.
#[derive(Default)]
pub struct Transcripts {
    /// What the reader thread has read so far. Only `refresh` touches it.
    read: Mutex<HashMap<String, Entry>>,
    /// The open jobs of each chat. A read of Fleet's ~300 chats can
    /// take seconds, and WindowDeck's Background chip must keep its count
    /// all that time.
    open: Mutex<HashMap<String, Scan>>,
    wanted: Mutex<Vec<String>>,
    wanted_by_deck: Mutex<Vec<String>>,
    /// The last turns of Fleet's chats.
    turns: Mutex<HashMap<String, Turn>>,
    /// The finished replies of Fleet's chats, for its tab Inbox.
    replies: Mutex<HashMap<String, Arc<Vec<Reply>>>>,
    /// The ssh calls of Fleet's chats.
    launches: Mutex<HashMap<String, Arc<Vec<Launch>>>>,
    /// How far each wanted transcript was read when the lists above were
    /// written, and whether that was its end.
    reached: Mutex<Vec<(String, u64, bool)>>,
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

    /// The same as `want`, for Fleet's list. The two lists are kept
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
    /// and nothing new is shown. With `lives` the quiet ones are left out
    /// (`QUIET_MS`). Whether it found something new.
    pub fn refresh(
        &self,
        projects: &Path,
        now: u64,
        lives: Option<&Lives>,
        stop: &AtomicBool,
    ) -> bool {
        let ids = self.wanted();
        let mut entries = std::mem::take(&mut *lock(&self.read));
        entries.retain(|id, _| ids.contains(id));
        let mut new = self.first_look(projects, &mut entries);
        // Another window shows the jobs of these.
        let in_windows = lock(&self.wanted).clone();
        let mut budget = FIRST_READ_BUDGET;
        for id in ids.iter().filter(|id| !id.is_empty()) {
            if stop.load(Ordering::SeqCst) {
                *lock(&self.read) = entries;
                return new;
            }
            let entry = entries.entry(id.clone()).or_default();
            let rests = lives.is_some_and(|lives| {
                entry.is_quiet(lives.get(id).copied(), now) && !in_windows.contains(id)
            });
            if rests {
                continue;
            }
            entry.looked_at = now;
            if let Err(err) = look_at(projects, id, entry, now, &mut budget) {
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
        let reached: Vec<(String, u64, bool)> = ids
            .iter()
            .filter_map(|id| {
                let entry = entries.get(id)?;
                Some((id.clone(), entry.scan.offset(), entry.caught_up))
            })
            .collect();
        self.publish_open(&entries);
        *lock(&self.read) = entries;
        *lock(&self.turns) = turns;
        *lock(&self.replies) = replies;
        *lock(&self.launches) = launches;
        new |= *lock(&self.reached) != reached;
        *lock(&self.reached) = reached;
        new
    }

    /// Shows the last turn of each of Fleet's chats not read yet, from
    /// the end of its transcript (`quick`), before the full read starts. A
    /// turn already shown is kept. Whether there was one to show.
    fn first_look(&self, projects: &Path, entries: &mut HashMap<String, Entry>) -> bool {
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
            return false;
        }
        log::info!(
            "Fleet: first look at the end of {} chat transcripts took {} ms",
            found.len(),
            started.elapsed().as_millis()
        );
        lock(&self.turns).extend(found);
        true
    }

    fn publish_open(&self, entries: &HashMap<String, Entry>) {
        let open = entries
            .iter()
            .filter(|(_, entry)| entry.caught_up)
            .map(|(id, entry)| (id.clone(), entry.scan.open_jobs()))
            .collect();
        *lock(&self.open) = open;
    }

    /// How the last turn of Fleet's chat with this `cliSessionId`
    /// ended, as read last. None before its transcript was read.
    pub fn turn(&self, cli_session_id: &str) -> Option<Turn> {
        lock(&self.turns).get(cli_session_id).cloned()
    }

    /// The finished replies of Fleet's chat with this `cliSessionId`,
    /// oldest first, as read last. None before its transcript was read.
    pub fn replies(&self, cli_session_id: &str) -> Option<Arc<Vec<Reply>>> {
        lock(&self.replies).get(cli_session_id).cloned()
    }

    /// The ssh calls of the last week of Fleet's chat with this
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

fn ms_of(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

/// Reads what is new in this chat's transcript, and looks for it when it is
/// not where it was. The file is asked for once: with hundreds of chats that
/// is what a refresh costs.
fn look_at(
    projects: &Path,
    id: &str,
    entry: &mut Entry,
    now: u64,
    budget: &mut u64,
) -> std::io::Result<()> {
    if let Some(path) = entry.path.clone() {
        match read_new(&path, entry, now, budget) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => entry.reset(),
            read => return read,
        }
        entry.looked_at = now;
    }
    entry.path = find_transcript(projects, id);
    match entry.path.clone() {
        Some(path) => read_new(&path, entry, now, budget),
        None => Ok(()),
    }
}

/// Reads what was appended to `path`. A transcript not read to the end yet
/// takes its bytes from `budget` and stops when it is used up; the next
/// refresh goes on from there.
fn read_new(path: &Path, entry: &mut Entry, now: u64, budget: &mut u64) -> std::io::Result<()> {
    let mut file = std::fs::File::open(path)?;
    let known = file.metadata()?;
    let len = known.len();
    entry.written_at = known.modified().map_or(0, ms_of);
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
