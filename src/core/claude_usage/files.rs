//! The transcripts on disk and what was read of each: the byte offset, the
//! size and time seen, and the tokens found so far, in buckets by local
//! day, hour and model. A pass reads only the bytes after the offset; a
//! file that shrank is read again from the start, and its old buckets go.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

pub use deck_engine::claude::usage::state::{FileState, Slot};

use super::parse;

/// A transcript found on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub session: String,
    pub folder: String,
    pub subagent: bool,
    pub size: u64,
    pub modified_ms: u64,
}

fn modified_ms(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

/// The entry's metadata, following a link the way `fs::metadata` does. On
/// Windows the plain case comes from the folder listing itself, so the
/// about 5,000 transcripts need no call each.
fn meta_of(entry: &std::fs::DirEntry) -> Option<std::fs::Metadata> {
    let meta = entry.metadata().ok()?;
    if meta.file_type().is_symlink() {
        std::fs::metadata(entry.path()).ok()
    } else {
        Some(meta)
    }
}

/// The transcript at `path`, unless it was last changed before `since_ms`.
fn found(
    path: PathBuf,
    meta: &std::fs::Metadata,
    (session, folder, subagent): (&str, &str, bool),
    since_ms: u64,
) -> Option<Found> {
    let modified_ms = modified_ms(meta);
    (modified_ms >= since_ms).then(|| Found {
        session: session.to_string(),
        folder: folder.to_string(),
        subagent,
        size: meta.len(),
        modified_ms,
        path,
    })
}

fn is_jsonl(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "jsonl")
}

/// Every `.jsonl` under a chat's `subagents` folder, at any depth, changed
/// since `since_ms`.
fn subagent_files(dir: &Path, chat: (&str, &str), since_ms: u64, into: &mut Vec<Found>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let (session, folder) = chat;
    for entry in entries.flatten() {
        let Some(meta) = meta_of(&entry) else {
            continue;
        };
        let path = entry.path();
        if meta.is_dir() {
            subagent_files(&path, chat, since_ms, into);
        } else if is_jsonl(&path) {
            into.extend(found(path, &meta, (session, folder, true), since_ms));
        }
    }
}

/// The transcripts under `projects` changed since `since_ms`: each chat's
/// `<folder>\<session>.jsonl` and its subagents'
/// `<folder>\<session>\subagents\*.jsonl`.
pub fn list(projects: &Path, since_ms: u64) -> Vec<Found> {
    let mut all = Vec::new();
    let Ok(folders) = std::fs::read_dir(projects) else {
        return all;
    };
    for folder in folders.flatten() {
        if !meta_of(&folder).is_some_and(|meta| meta.is_dir()) {
            continue;
        }
        let folder_path = folder.path();
        let name = folder.file_name().to_string_lossy().into_owned();
        let Ok(entries) = std::fs::read_dir(&folder_path) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some(meta) = meta_of(&entry) else {
                continue;
            };
            let path = entry.path();
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if meta.is_dir() {
                // A chat folder older than the cut can still hold a
                // subagent written later, so it is always looked into.
                subagent_files(&path.join("subagents"), (&stem, &name), since_ms, &mut all);
            } else if is_jsonl(&path) {
                all.extend(found(path, &meta, (&stem, &name, false), since_ms));
            }
        }
    }
    all
}

/// Whether a file changed since it was last read.
pub fn changed(state: Option<&FileState>, file: &Found) -> bool {
    state.is_none_or(|s| s.size != file.size || s.modified_ms != file.modified_ms)
}

/// Reads the lines added to a file since its offset, and counts their
/// replies. `slot` turns a reply's time into its local day and hour. A
/// line not ended yet is left for the next pass.
pub fn read_new(
    path: &Path,
    state: &mut FileState,
    slot: &dyn Fn(u64) -> Slot,
) -> std::io::Result<()> {
    let mut file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    let size = meta.len();
    if size < state.offset {
        state.restart();
    }
    file.seek(SeekFrom::Start(state.offset))?;
    let mut reader = BufReader::with_capacity(256 * 1024, file);
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = reader.read_until(b'\n', &mut line)?;
        if read == 0 || line.last() != Some(&b'\n') {
            break;
        }
        state.offset += read as u64;
        if let Some(reply) = std::str::from_utf8(&line).ok().and_then(parse::reply) {
            state.count(&reply, slot(reply.at_ms));
        }
    }
    state.size = size;
    state.modified_ms = modified_ms(&meta);
    Ok(())
}

/// Everything that was read, by path. Saved so a restart does not read
/// the transcripts again.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub version: u32,
    pub files: BTreeMap<String, FileState>,
}

pub const BOOK_VERSION: u32 = 1;
