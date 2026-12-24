//! The session files of Codex, and the cache of what was read of them.

use std::collections::{HashMap, HashSet};
use std::fs::{DirEntry, Metadata};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

use super::rollout::Rollout;
use super::tail::Tail;
use super::{EXEC_LINGER_MS, LISTED_MOST, LISTED_MS, READ_EVERY};
use crate::agent::Reply;
use crate::chats::{valid_id, STALE_MS};
use crate::host::Host;

/// The folder of the sessions in Codex's folder.
pub const SESSIONS: &str = "sessions";
/// The length of a session id in a file's name.
const ID_LEN: usize = 36;
/// `sessions/<year>/<month>/<day>/` is this deep.
const DEPTH: usize = 3;

/// One chat as last read.
#[derive(Debug)]
pub struct Chat {
    pub rollout: Rollout,
    pub archived: bool,
    /// Read to the file's end; until then its state is not told.
    pub caught_up: bool,
    /// When the file was last written, in Unix ms.
    modified: u64,
    pub replies: Arc<Vec<Reply>>,
}

impl Chat {
    pub fn last_activity(&self) -> u64 {
        match self.rollout.newest {
            Some(newest) if self.caught_up => newest,
            _ => self.modified,
        }
    }

    /// A turn is open and something moved not long ago. A killed Codex
    /// writes no end, so a silent turn counts as over (`STALE_MS`).
    pub fn works(&self, now: u64) -> bool {
        self.rollout.working == Some(true) && now <= self.last_activity() + STALE_MS
    }

    /// Whether the chat is a row of the list.
    pub fn listed(&self, now: u64) -> bool {
        let last = self.last_activity();
        !self.archived
            && !self.rollout.subagent
            && now <= last + LISTED_MS
            && (!self.rollout.exec || self.works(now) || now <= last + EXEC_LINGER_MS)
    }
}

/// What the last pass found.
#[derive(Debug, Default)]
pub struct Published {
    /// A pass has ended.
    pub read: bool,
    /// The ids of all session files, read or not.
    pub known: HashSet<String>,
    pub chats: HashMap<String, Arc<Chat>>,
}

impl Published {
    /// A chat that nothing new was read of is the same one in memory.
    fn is_same(&self, other: &Published) -> bool {
        let same = |id: &String, chat: &Arc<Chat>| {
            let known = other.chats.get(id);
            known.is_some_and(|known| Arc::ptr_eq(known, chat))
        };
        self.read == other.read
            && self.known == other.known
            && self.chats.len() == other.chats.len()
            && self.chats.iter().all(|(id, chat)| same(id, chat))
    }
}

struct Entry {
    path: PathBuf,
    size: (u64, u64),
    tail: Tail,
    rollout: Rollout,
    /// Only the head is wanted: the session is no row.
    parked: bool,
    shown: Option<Arc<Chat>>,
}

/// While nobody looks at the deck, a session file that was not written for
/// this long is looked at every `QUIET_EVERY`: the folder listing tells
/// when it is written again, only late for a file that stays open.
const QUIET_MS: u64 = 24 * 60 * 60 * 1000;
const QUIET_EVERY: Duration = Duration::from_secs(30);

/// A session file as it was looked at last.
struct Look {
    len: u64,
    modified: u64,
    /// What the folder listing said then.
    listed: Option<(u64, u64)>,
    /// The host's uptime.
    at: Duration,
}

/// The files looked at, and what decides whether one is looked at again.
#[derive(Default)]
struct Looks {
    known: HashMap<PathBuf, Look>,
    /// Nobody looks at the deck: only these sessions, those in a terminal
    /// now, are looked at each time however old they are.
    rests: Option<HashSet<String>>,
    now: u64,
    uptime: Duration,
}

/// One session file.
struct Found {
    path: PathBuf,
    /// Codex compresses old session files (`.jsonl.zst`). They are known,
    /// so their chats do not look gone, but not read.
    packed: bool,
    archived: bool,
    len: u64,
    modified: u64,
}

#[derive(Default)]
pub struct Store {
    /// What the reader has read so far. Only `read` touches it.
    work: Mutex<HashMap<String, Entry>>,
    shown: Mutex<Arc<Published>>,
    /// Chats asked for by id, read also when they are no row.
    asked: Mutex<HashSet<String>>,
    read_at: Mutex<Option<Duration>>,
    looks: Mutex<Looks>,
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The session id at the end of `rollout-<time>-<id>.jsonl`, and whether
/// the file is compressed.
fn id_of(name: &str) -> Option<(&str, bool)> {
    let name = name.strip_prefix("rollout-")?;
    let (name, packed) = match name.strip_suffix(".zst") {
        Some(name) => (name, true),
        None => (name, false),
    };
    let stem = name.strip_suffix(".jsonl")?;
    let id = stem.get(stem.len().checked_sub(ID_LEN)?..)?;
    valid_id(id).then_some((id, packed))
}

fn size_of(meta: &Metadata) -> (u64, u64) {
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_millis() as u64);
    (meta.len(), modified)
}

impl Looks {
    /// The length of a file and when it was written; None when it is gone.
    fn size(&mut self, id: &str, path: &Path, entry: &DirEntry) -> Option<(u64, u64)> {
        let listed = entry.metadata().ok().as_ref().map(size_of);
        let known = self.known.get(path).filter(|known| {
            self.rests.as_ref().is_some_and(|live| !live.contains(id))
                && known.listed == listed
                && self.now.saturating_sub(known.modified) >= QUIET_MS
                && self.uptime.saturating_sub(known.at) < QUIET_EVERY
        });
        if let Some(known) = known {
            return Some((known.len, known.modified));
        }
        // Not the folder listing's numbers: on Windows they lag behind a file
        // that is still open.
        let (len, modified) = size_of(&std::fs::metadata(path).ok()?);
        let look = Look {
            len,
            modified,
            listed,
            at: self.uptime,
        };
        self.known.insert(path.to_path_buf(), look);
        Some((len, modified))
    }
}

fn add(found: &mut HashMap<String, Found>, looks: &mut Looks, entry: &DirEntry, archived: bool) {
    let path = entry.path();
    let Some((id, packed)) = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(id_of)
        .map(|(id, packed)| (id.to_string(), packed))
    else {
        return;
    };
    let Some((len, modified)) = looks.size(&id, &path, entry) else {
        return;
    };
    let file = Found {
        path,
        packed,
        archived,
        len,
        modified,
    };
    let rank = |file: &Found| (!file.packed, !file.archived, file.modified);
    let better = found.get(&id).is_none_or(|known| rank(&file) > rank(known));
    if better {
        found.insert(id, file);
    }
}

fn walk(
    folder: &Path,
    depth: usize,
    archived: bool,
    found: &mut HashMap<String, Found>,
    looks: &mut Looks,
) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_dir() {
            add(found, looks, &entry, archived);
        } else if depth > 0 {
            walk(&entry.path(), depth - 1, archived, found, looks);
        }
    }
}

impl Store {
    /// When each file was looked at last.
    #[cfg(test)]
    pub(super) fn looks(&self) -> HashMap<PathBuf, Duration> {
        let looks = lock(&self.looks);
        let known = looks.known.iter();
        known.map(|(path, look)| (path.clone(), look.at)).collect()
    }

    pub fn published(&self) -> Arc<Published> {
        Arc::clone(&lock(&self.shown))
    }

    /// Names a chat that is wanted by its id: the next pass reads it.
    pub fn ask(&self, id: &str) {
        lock(&self.asked).insert(id.to_string());
    }

    /// The last pass is younger than `READ_EVERY`.
    pub fn fresh(&self, uptime: Duration) -> bool {
        lock(&self.read_at).is_some_and(|at| uptime.saturating_sub(at) < READ_EVERY)
    }

    /// One pass: finds the session files and reads what is new in those
    /// that are rows or were asked for. With `rests` some looks are left out
    /// (`Looks::rests`, `QUIET_MS`). `stop` ends it early, and then nothing
    /// new is shown. Whether it found something new.
    pub fn read(
        &self,
        home: &Path,
        host: &dyn Host,
        mut budget: u64,
        rests: Option<HashSet<String>>,
        stop: &AtomicBool,
    ) -> bool {
        let mut work = lock(&self.work);
        let now = host.now_ms();
        let mut found = HashMap::new();
        let mut looks = lock(&self.looks);
        looks.rests = rests;
        looks.now = now;
        looks.uptime = host.uptime();
        walk(&home.join(SESSIONS), DEPTH, false, &mut found, &mut looks);
        let archive = home.join("archived_sessions");
        walk(&archive, 0, true, &mut found, &mut looks);
        let uptime = looks.uptime;
        looks
            .known
            .retain(|_, look| uptime.saturating_sub(look.at) < 2 * QUIET_EVERY);
        drop(looks);
        let asked = lock(&self.asked).clone();
        let mut wanted: Vec<(&String, &Found)> = found
            .iter()
            .filter(|(id, file)| {
                !file.packed
                    && (asked.contains(*id) || (!file.archived && now <= file.modified + LISTED_MS))
            })
            .collect();
        wanted.sort_by(|a, b| b.1.modified.cmp(&a.1.modified).then(a.0.cmp(b.0)));
        let mut old = std::mem::take(&mut *work);
        let mut rows = 0;
        for (id, file) in wanted {
            if stop.load(Ordering::SeqCst) {
                work.extend(old);
                return false;
            }
            let by_id = asked.contains(id);
            if rows >= LISTED_MOST && !by_id {
                continue;
            }
            let mut entry = old
                .remove(id)
                .filter(|entry| entry.path == file.path)
                .unwrap_or_else(|| Entry {
                    path: file.path.clone(),
                    size: (0, 0),
                    tail: Tail::default(),
                    rollout: Rollout::default(),
                    parked: false,
                    shown: None,
                });
            read_entry(&mut entry, file, by_id, now, &mut budget);
            if !entry.parked {
                rows += 1;
            }
            work.insert(id.clone(), entry);
        }
        let chats = work
            .iter_mut()
            .filter(|(_, entry)| entry.tail.headed())
            .map(|(id, entry)| {
                let file = &found[id];
                let chat = entry.shown.get_or_insert_with(|| {
                    Arc::new(Chat {
                        rollout: entry.rollout.clone(),
                        archived: file.archived,
                        caught_up: entry.tail.caught_up,
                        modified: file.modified,
                        replies: Arc::new(entry.rollout.replies.iter().cloned().collect()),
                    })
                });
                (id.clone(), Arc::clone(chat))
            })
            .collect();
        let now = Published {
            read: true,
            known: found.into_keys().collect(),
            chats,
        };
        let before = std::mem::replace(&mut *lock(&self.shown), Arc::new(now));
        *lock(&self.read_at) = Some(host.uptime());
        !before.is_same(&self.published())
    }
}

/// Reads what is new in one file, unless nothing moved since the last pass.
fn read_entry(entry: &mut Entry, file: &Found, by_id: bool, now: u64, budget: &mut u64) {
    let size = (file.len, file.modified);
    let done = entry.tail.caught_up || (entry.parked && !by_id);
    if entry.size == size && done {
        return;
    }
    let old = now > file.modified + EXEC_LINGER_MS;
    let head_only = |rollout: &Rollout| !by_id && (rollout.subagent || (rollout.exec && old));
    let moved = entry.size != size;
    match entry.tail.read(
        &file.path,
        &mut entry.rollout,
        budget,
        head_only,
        &mut |_| {},
    ) {
        Ok(changed) => {
            if changed || moved {
                entry.shown = None;
            }
            entry.size = size;
            entry.parked = head_only(&entry.rollout);
        }
        Err(err) => log::debug!("could not read a session file: {err}"),
    }
}
