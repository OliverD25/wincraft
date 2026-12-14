//! Reading the session files from disk on a thread of their own, and the
//! cache of what was read.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

use super::{now_ms, parse_fast, parse_popouts, Popout, Session, READ_EVERY};
use crate::core::claude_jobs;

/// The sessions read so far, and the files they came from.
#[derive(Default)]
struct Cache {
    files: HashMap<PathBuf, (SystemTime, Option<Session>)>,
    /// The sessions of `files` without archived ones, built once per read
    /// that changed something, so callers share it instead of cloning.
    live: Arc<Vec<Session>>,
    popouts: Arc<Vec<Popout>>,
    read_at: Option<Instant>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);
static READING: AtomicBool = AtomicBool::new(false);

/// The Claude app's folder under `%APPDATA%`.
fn app_folder() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|folder| PathBuf::from(folder).join("Claude"))
}

/// The sessions read last, without archived ones, and the popped-out
/// windows. Empty until the first read has finished.
pub fn sessions() -> (Arc<Vec<Session>>, Arc<Vec<Popout>>) {
    CACHE
        .lock()
        .ok()
        .and_then(|cache| {
            cache
                .as_ref()
                .map(|cache| (Arc::clone(&cache.live), Arc::clone(&cache.popouts)))
        })
        .unwrap_or_default()
}

/// Every session read last, archived ones too: ClaudeDeck names the
/// archived chat a fork came from.
pub fn sessions_with_archived() -> Vec<Session> {
    CACHE
        .lock()
        .ok()
        .and_then(|cache| {
            cache.as_ref().map(|cache| {
                cache
                    .files
                    .values()
                    .filter_map(|(_, session)| session.clone())
                    .collect()
            })
        })
        .unwrap_or_default()
}

/// The sessions read last, archived ones too, that `wanted` picks. Only
/// those are cloned: ClaudeDeck asks every second for kept chats that may
/// stay missing for good.
pub fn sessions_where(wanted: impl Fn(&Session) -> bool) -> Vec<Session> {
    CACHE
        .lock()
        .ok()
        .and_then(|cache| {
            cache.as_ref().map(|cache| {
                cache
                    .files
                    .values()
                    .filter_map(|(_, session)| session.as_ref())
                    .filter(|session| wanted(session))
                    .cloned()
                    .collect()
            })
        })
        .unwrap_or_default()
}

/// Clears the flag when dropped, also when the thread panics.
pub(super) struct ClearOnDrop<'a>(pub(super) &'a AtomicBool);

impl Drop for ClearOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Starts reading the files again on a thread of its own, unless a read
/// runs now or the last one is younger than `READ_EVERY`. Never waits.
pub fn read_soon() {
    let recent = CACHE
        .lock()
        .ok()
        .and_then(|cache| cache.as_ref().and_then(|c| c.read_at))
        .is_some_and(|at| at.elapsed() < READ_EVERY);
    if recent || READING.swap(true, Ordering::AcqRel) {
        return;
    }
    let Some(folder) = app_folder() else {
        READING.store(false, Ordering::Release);
        return;
    };
    let started = std::thread::Builder::new()
        .name("claude-sessions".into())
        .spawn(move || {
            // Release builds unwind on a panic; without the guard a panic
            // here would leave `READING` set and stop every later read.
            let _done = ClearOnDrop(&READING);
            read_all(&folder);
            claude_jobs::refresh(now_ms());
        });
    if started.is_err() {
        READING.store(false, Ordering::Release);
    }
}

/// Reads every session file whose modified time changed, and the popouts.
fn read_all(folder: &Path) {
    let started = Instant::now();
    let known: HashMap<PathBuf, SystemTime> = CACHE
        .lock()
        .ok()
        .and_then(|cache| {
            cache.as_ref().map(|c| {
                c.files
                    .iter()
                    .map(|(path, (modified, _))| (path.clone(), *modified))
                    .collect()
            })
        })
        .unwrap_or_default();
    let mut files: HashMap<PathBuf, (SystemTime, Option<Option<Session>>)> = HashMap::new();
    let mut parsed = 0usize;
    for (path, modified) in session_files(&folder.join("claude-code-sessions")) {
        if known.get(&path) == Some(&modified) {
            files.insert(path, (modified, None));
            continue;
        }
        let session = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| parse_fast(&text));
        parsed += 1;
        files.insert(path, (modified, Some(session)));
    }
    let popouts = std::fs::read_to_string(folder.join("session-popouts.json"))
        .map(|text| parse_popouts(&text))
        .unwrap_or_default();
    let Ok(mut cache) = CACHE.lock() else {
        return;
    };
    let cache = cache.get_or_insert_with(Cache::default);
    let mut old = std::mem::take(&mut cache.files);
    for (path, (modified, fresh)) in files {
        let session = match fresh {
            Some(session) => session,
            None => old.remove(&path).and_then(|(_, session)| session),
        };
        cache.files.insert(path, (modified, session));
    }
    // `old` now holds only the files that are gone.
    if parsed > 0 || !old.is_empty() || cache.read_at.is_none() {
        cache.live = Arc::new(
            cache
                .files
                .values()
                .filter_map(|(_, session)| session.clone())
                .filter(|session| !session.archived)
                .collect(),
        );
    }
    cache.popouts = Arc::new(popouts);
    cache.read_at = Some(Instant::now());
    if parsed > 0 {
        log::info!(
            "Custom WindowDeck: read {parsed} changed Claude session files of {} in {} ms",
            cache.files.len(),
            started.elapsed().as_millis()
        );
    }
}

/// `<root>\*\*\local_*.json`, with the modified time of each. The time
/// comes from the folder listing, so the about 200 files need no call
/// each to read it.
fn session_files(root: &Path) -> Vec<(PathBuf, SystemTime)> {
    let folders = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
                    .map(|entry| entry.path())
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut found = Vec::new();
    for account in folders(root) {
        for space in folders(&account) {
            let Ok(entries) = std::fs::read_dir(&space) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !(name.starts_with("local_") && name.ends_with(".json")) {
                    continue;
                }
                let path = entry.path();
                let modified = entry
                    .metadata()
                    .or_else(|_| std::fs::metadata(&path))
                    .and_then(|m| m.modified());
                if let Ok(modified) = modified {
                    found.push((path, modified));
                }
            }
        }
    }
    found
}
