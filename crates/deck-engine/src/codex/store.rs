//! The session files of Codex, and the cache of what was read of them.

use std::collections::{HashMap, HashSet};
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

struct Entry {
    path: PathBuf,
    size: (u64, u64),
    tail: Tail,
    rollout: Rollout,
    /// Only the head is wanted: the session is no row.
    parked: bool,
    shown: Option<Arc<Chat>>,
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

fn add(found: &mut HashMap<String, Found>, path: PathBuf, archived: bool) {
    let Some((id, packed)) = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(id_of)
        .map(|(id, packed)| (id.to_string(), packed))
    else {
        return;
    };
    // Not the folder listing's numbers: on Windows they lag behind a file
    // that is still open.
    let Ok(meta) = std::fs::metadata(&path) else {
        return;
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_millis() as u64);
    let file = Found {
        path,
        packed,
        archived,
        len: meta.len(),
        modified,
    };
    let rank = |file: &Found| (!file.packed, !file.archived, file.modified);
    let better = found.get(&id).is_none_or(|known| rank(&file) > rank(known));
    if better {
        found.insert(id, file);
    }
}

fn walk(folder: &Path, depth: usize, archived: bool, found: &mut HashMap<String, Found>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_dir() {
            add(found, entry.path(), archived);
        } else if depth > 0 {
            walk(&entry.path(), depth - 1, archived, found);
        }
    }
}

impl Store {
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
    /// that are rows or were asked for. `stop` ends it early, and then
    /// nothing new is shown.
    pub fn read(&self, home: &Path, host: &dyn Host, mut budget: u64, stop: &AtomicBool) {
        let mut work = lock(&self.work);
        let now = host.now_ms();
        let mut found = HashMap::new();
        walk(&home.join(SESSIONS), DEPTH, false, &mut found);
        walk(&home.join("archived_sessions"), 0, true, &mut found);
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
                return;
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
        *lock(&self.shown) = Arc::new(Published {
            read: true,
            known: found.into_keys().collect(),
            chats,
        });
        *lock(&self.read_at) = Some(host.uptime());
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
