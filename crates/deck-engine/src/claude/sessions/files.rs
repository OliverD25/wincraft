//! Reading the Claude app's session files, and the cache of what was read.
//!
//! The files are `<app>/claude-code-sessions/*/*/local_*.json`, and
//! `<app>/session-popouts.json` for the titles of popped-out windows. `<app>`
//! is one of several folders, depending on the app's version. They
//! are big (some hold hundreds of KB of tool lists), so they are read on a
//! thread of their own. A file is parsed again only when its modified time
//! changed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use super::{parse_fast, parse_popouts, Popout, Session};
use crate::host::Host;

/// The files are read again at most this often.
pub const READ_EVERY: Duration = Duration::from_secs(3);

/// The sessions read so far, and the files they came from.
#[derive(Default)]
struct Cache {
    files: HashMap<PathBuf, (SystemTime, Option<Session>)>,
    /// The sessions of `files` without archived ones, built once per read
    /// that changed something, so callers share it instead of cloning.
    live: Arc<Vec<Session>>,
    /// The `cliSessionId` of each session that has one, by session id.
    cli: HashMap<String, String>,
    popouts: Arc<Vec<Popout>>,
    /// The app's folder that was read last.
    folder: Option<PathBuf>,
    /// The host's uptime at the end of the last read.
    read_at: Option<Duration>,
}

#[derive(Default)]
pub struct SessionFiles {
    cache: Mutex<Cache>,
}

impl SessionFiles {
    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The sessions read last, without archived ones, and the popped-out
    /// windows. Empty until the first read has finished.
    pub fn sessions(&self) -> (Arc<Vec<Session>>, Arc<Vec<Popout>>) {
        let cache = self.cache();
        (Arc::clone(&cache.live), Arc::clone(&cache.popouts))
    }

    /// The sessions read last, archived ones too, that `wanted` picks. Only
    /// those are cloned: Fleet asks every second for kept chats that
    /// may stay missing for good.
    pub fn sessions_where(&self, wanted: impl Fn(&Session) -> bool) -> Vec<Session> {
        self.cache()
            .files
            .values()
            .filter_map(|(_, session)| session.as_ref())
            .filter(|session| wanted(session))
            .cloned()
            .collect()
    }

    /// The `cliSessionId` of a session, archived ones too.
    pub fn cli_of(&self, id: &str) -> Option<String> {
        self.cache().cli.get(id).cloned()
    }

    /// The last read is younger than `READ_EVERY`.
    pub fn fresh(&self, uptime: Duration) -> bool {
        self.cache()
            .read_at
            .is_some_and(|at| uptime.saturating_sub(at) < READ_EVERY)
    }

    /// Reads every session file whose modified time changed, and the popouts.
    /// `apps` are the folders the Claude app may have; the one it wrote to
    /// last counts. An app that moved leaves old copies of the same chats
    /// behind, so two are never mixed. `stop` ends it early, and then nothing
    /// changes. Whether it found something new.
    pub fn read(&self, apps: &[PathBuf], host: &dyn Host, stop: &AtomicBool) -> bool {
        let started = Instant::now();
        let known: HashMap<PathBuf, SystemTime> = self
            .cache()
            .files
            .iter()
            .map(|(path, (modified, _))| (path.clone(), *modified))
            .collect();
        let mut files: HashMap<PathBuf, (SystemTime, Option<Option<Session>>)> = HashMap::new();
        let mut parsed = 0usize;
        let (folder, found) = last_used(apps);
        for (path, modified) in found {
            if known.get(&path) == Some(&modified) {
                files.insert(path, (modified, None));
                continue;
            }
            if stop.load(Ordering::SeqCst) {
                return false;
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
        let mut cache = self.cache();
        let cache = &mut *cache;
        let mut old = std::mem::take(&mut cache.files);
        for (path, (modified, fresh)) in files {
            let session = match fresh {
                Some(session) => session,
                None => old.remove(&path).and_then(|(_, session)| session),
            };
            cache.files.insert(path, (modified, session));
        }
        // `old` now holds only the files that are gone.
        let mut new = parsed > 0 || !old.is_empty() || cache.read_at.is_none();
        if new {
            cache.live = Arc::new(
                cache
                    .files
                    .values()
                    .filter_map(|(_, session)| session.clone())
                    .filter(|session| !session.archived)
                    .collect(),
            );
            cache.cli = cache
                .files
                .values()
                .filter_map(|(_, session)| session.as_ref())
                .filter(|session| !session.cli_session_id.is_empty())
                .map(|session| (session.id.clone(), session.cli_session_id.clone()))
                .collect();
        }
        new |= *cache.popouts != popouts;
        cache.popouts = Arc::new(popouts);
        if cache.folder.as_deref() != Some(folder) {
            log::info!("the Claude app's folder is {}", folder.display());
            cache.folder = Some(folder.to_path_buf());
        }
        cache.read_at = Some(host.uptime());
        if parsed > 0 {
            log::info!(
                "Custom WindowDeck: read {parsed} changed Claude session files of {} in {} ms",
                cache.files.len(),
                started.elapsed().as_millis()
            );
        }
        new
    }
}

/// The folder with the newest session file, and its files. The first one
/// when none has any.
fn last_used(apps: &[PathBuf]) -> (&Path, Vec<(PathBuf, SystemTime)>) {
    let mut best: (&Path, Vec<(PathBuf, SystemTime)>) = (Path::new(""), Vec::new());
    let mut newest = None;
    for app in apps {
        let files = session_files(&app.join("claude-code-sessions"));
        let last = files.iter().map(|(_, modified)| *modified).max();
        if best.0.as_os_str().is_empty() || last > newest {
            newest = last;
            best = (app, files);
        }
    }
    best
}

/// The folders in this one.
pub fn folders(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default()
}

/// `<root>\*\*\local_*.json`, with the modified time of each. The time
/// comes from the folder listing, so the about 200 files need no call
/// each to read it.
fn session_files(root: &Path) -> Vec<(PathBuf, SystemTime)> {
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
