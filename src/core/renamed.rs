//! The Fleet tool was called ClaudeDeck, and its files were saved under
//! that name. At the start, before anything reads them, each old file is
//! copied to its new name. The old files are never changed or deleted, so
//! an older version put back by a failed update finds them as it left them.
//!
//! That older version then writes them again. A note keeps what each old
//! file looked like when it was copied; when one has changed since, the old
//! files are the newest, and all are copied again. What the new files held
//! goes to a folder of its own first.
//!
//! The move is whole or not at all: when one file fails, this run goes on
//! with the old files, and the next start tries again.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use crate::core::{config, sha256};

#[cfg(test)]
mod tests;

pub const OLD: &str = "claude_deck";
pub const NEW: &str = "fleet";

/// What a search finds the tool by too: it was ClaudeDeck, and then Fleet
/// until 2026-12-22, when "Fleet" became the name of the app alone.
pub const FORMER_NAME: &str = "Fleet ClaudeDeck claude deck";
/// A taskbar button pinned before starts the app with this flag.
pub const OLD_OPEN_FLAG: &str = "--open-claude-deck";

/// The files of the tool, by what stands between its name and ".json"; the
/// first one holds its settings and hotkeys.
const PARTS: [&str; 10] = [
    "",
    "list",
    "usage",
    "news",
    "place",
    "forks",
    "monitors",
    "server_jobs",
    "copy",
    "started",
];
const NOTE: &str = "moved";
const BEFORE: &str = "before-rename";

/// What an old file looked like when it was copied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Look {
    len: u64,
    modified_ms: u64,
    sha256: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Note {
    old: BTreeMap<String, Look>,
}

#[derive(Debug, PartialEq, Eq)]
enum Need {
    /// The new names are right: moved before, or never had the old ones.
    Nothing,
    /// The new files are right, only the note is missing.
    Note,
    Copy,
}

/// `plugins/<name>.<part>.json` in the data folder `data`.
fn path(data: &Path, name: &str, part: &str) -> PathBuf {
    let dot = if part.is_empty() { "" } else { "." };
    data.join("plugins").join(format!("{name}{dot}{part}.json"))
}

/// One of the tool's files in `data`, under the name that is right there.
pub fn file_in(data: &Path, part: &str) -> PathBuf {
    path(data, name_in(data), part)
}

/// One of the tool's files of this app.
pub fn file(part: &str) -> PathBuf {
    path(&config::data_dir(), name(), part)
}

/// A name that comes from outside with the tool's present id in it: an
/// agent's "claude_deck.open", a saved "commands:claude_deck/hotkey/5".
pub fn id(name: &str) -> Cow<'_, str> {
    let Some(at) = name.find(OLD) else {
        return Cow::Borrowed(name);
    };
    let (before, after) = (&name[..at], &name[at + OLD.len()..]);
    let whole = (before.is_empty() || before.ends_with(':'))
        && (after.is_empty() || after.starts_with(['.', '/']));
    if whole {
        Cow::Owned(format!("{before}{NEW}{after}"))
    } else {
        Cow::Borrowed(name)
    }
}

/// The present taskbar id of its window, which was "WinCraft.ClaudeDeck"
/// for windows saved, named or pinned before.
pub fn group(id: &str) -> Cow<'_, str> {
    const OLD: &str = ".claudedeck";
    let lower = id.to_ascii_lowercase();
    match lower.find(OLD) {
        Some(at) if ["wincraft", "fleet"].contains(&&lower[..at]) => {
            Cow::Owned(format!("{}.Fleet{}", &id[..at], &id[at + OLD.len()..]))
        }
        _ => Cow::Borrowed(id),
    }
}

static NAME: OnceLock<&'static str> = OnceLock::new();

/// The name this run's files have. A process that did not make the move,
/// such as a command for agents, looks which one is right.
pub fn name() -> &'static str {
    if cfg!(test) {
        return NEW;
    }
    NAME.get_or_init(|| name_in(&config::data_dir()))
}

/// The name of the newest files in `data`.
fn name_in(data: &Path) -> &'static str {
    match need(data) {
        Need::Copy => OLD,
        Need::Nothing | Need::Note => NEW,
    }
}

/// Moves the files of this app when they still have the old name. Once, at
/// the start, before anything reads one of them.
pub fn at_start() {
    let data = config::data_dir();
    let name = match run(&data) {
        Ok(()) => NEW,
        Err(err) => {
            log::error!(
                "Fleet: its saved files keep the old name in this run, the next start tries again: {err}"
            );
            OLD
        }
    };
    let _ = NAME.set(name);
}

fn run(data: &Path) -> Result<(), String> {
    match need(data) {
        Need::Nothing => Ok(()),
        Need::Note => write_note(data, &looks(data)?),
        Need::Copy => copy(data, &replace),
    }
}

fn need(data: &Path) -> Need {
    let old: Vec<&str> = there(data, OLD);
    if old.is_empty() {
        return Need::Nothing;
    }
    if let Some(note) = read_note(data) {
        let same = |part: &str| {
            note.old
                .get(part)
                .is_some_and(|look| looks_like(&path(data, OLD, part), look))
        };
        return if old.iter().all(|part| same(part)) {
            Need::Nothing
        } else {
            Need::Copy
        };
    }
    // No note: never moved, stopped in the middle of the first move (the
    // new files are copies then), or somebody deleted it.
    let new = there(data, NEW);
    let used = new.iter().any(|part| {
        let read = |name| fs::read(path(data, name, part)).ok();
        read(NEW) != read(OLD)
    });
    let newest = |name, parts: &[&str]| {
        let times = parts.iter().map(|part| modified(&path(data, name, part)));
        times.max().unwrap_or(0)
    };
    if used && newest(NEW, &new) > newest(OLD, &old) {
        Need::Note
    } else {
        Need::Copy
    }
}

/// The parts that have a file under this name.
fn there(data: &Path, name: &str) -> Vec<&'static str> {
    PARTS
        .into_iter()
        .filter(|part| path(data, name, part).is_file())
        .collect()
}

fn modified(file: &Path) -> u64 {
    let at = fs::metadata(file).and_then(|meta| meta.modified());
    let since = at.ok().and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    since.map_or(0, |since| since.as_millis() as u64)
}

/// Whether the file still is what `look` says. Its content is read only
/// when its size is the same and its time is not.
fn looks_like(file: &Path, look: &Look) -> bool {
    let len = fs::metadata(file).map_or(0, |meta| meta.len());
    len == look.len
        && (modified(file) == look.modified_ms
            || sha256::of_file(file).is_ok_and(|sum| sum == look.sha256))
}

fn look(file: &Path, bytes: &[u8]) -> Result<Look, String> {
    Ok(Look {
        len: bytes.len() as u64,
        modified_ms: modified(file),
        sha256: sha256::of_bytes(bytes)?,
    })
}

fn looks(data: &Path) -> Result<Note, String> {
    let mut note = Note::default();
    for part in there(data, OLD) {
        let file = path(data, OLD, part);
        note.old.insert(part.into(), look(&file, &read(&file)?)?);
    }
    Ok(note)
}

fn read_note(data: &Path) -> Option<Note> {
    let text = fs::read_to_string(path(data, NEW, NOTE)).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_note(data: &Path, note: &Note) -> Result<(), String> {
    let text = serde_json::to_string_pretty(note).map_err(|err| err.to_string())?;
    config::write_atomic(&path(data, NEW, NOTE), &text)
}

fn read(file: &Path) -> Result<Vec<u8>, String> {
    fs::read(file).map_err(|err| format!("cannot read {}: {err}", file.display()))
}

/// Writes `bytes` and reads them back.
fn write_checked(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |err| format!("cannot write {}: {err}", file.display());
    fs::write(file, bytes).map_err(failed)?;
    if read(file)? != bytes {
        return Err(format!("{} is not what was written", file.display()));
    }
    Ok(())
}

fn replace(from: &Path, to: &Path) -> Result<(), String> {
    if config::replace_file(from, to) {
        return Ok(());
    }
    let err = std::io::Error::last_os_error();
    Err(format!("cannot write {}: {err}", to.display()))
}

/// One file on its way to its new name.
struct Going {
    /// The checked copy, next to where it goes.
    copy: PathBuf,
    to: PathBuf,
    /// What was there, to put it back.
    before: Option<Vec<u8>>,
}

/// Copies all the old files over the new names, or none. `replace` puts the
/// checked copy in its place.
fn copy(data: &Path, replace: &dyn Fn(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    let mut going = Vec::new();
    let done = prepare(data, &mut going).and_then(|note| {
        for at in 0..going.len() {
            let put = replace(&going[at].copy, &going[at].to);
            if let Err(err) = put {
                put_back(&going[..at]);
                return Err(err);
            }
        }
        write_note(data, &note).inspect_err(|_| put_back(&going))
    });
    for file in &going {
        let _ = fs::remove_file(&file.copy);
    }
    if done.is_ok() {
        log::info!(
            "Fleet: {} saved files have the new name now; the old ones stay as they are",
            going.len()
        );
    }
    done
}

/// Everything that can fail before a new file is touched.
fn prepare(data: &Path, going: &mut Vec<Going>) -> Result<Note, String> {
    let kept = there(data, NEW);
    if !kept.is_empty() {
        keep(data, &kept)?;
    }
    let mut note = Note::default();
    for part in there(data, OLD) {
        let from = path(data, OLD, part);
        let to = path(data, NEW, part);
        let bytes = read(&from)?;
        note.old.insert(part.into(), look(&from, &bytes)?);
        let before = to.is_file().then(|| read(&to)).transpose()?;
        going.push(Going {
            copy: to.with_extension("json.moving"),
            to,
            before,
        });
        write_checked(&going[going.len() - 1].copy, &bytes)?;
    }
    Ok(note)
}

/// Copies the new files so far to `before-rename-1`, or the next number
/// that is free.
fn keep(data: &Path, parts: &[&str]) -> Result<(), String> {
    let mut folders = (1..).map(|number| data.join(format!("{BEFORE}-{number}")));
    let Some(folder) = folders.find(|folder| !folder.exists()) else {
        return Err("no free folder name".into());
    };
    fs::create_dir_all(folder.join("plugins"))
        .map_err(|err| format!("cannot create {}: {err}", folder.display()))?;
    for part in parts {
        write_checked(&path(&folder, NEW, part), &read(&path(data, NEW, part))?)?;
    }
    log::warn!(
        "Fleet: an older version changed its files, so they are taken again; what was newer before is in {}",
        folder.display()
    );
    Ok(())
}

fn put_back(files: &[Going]) {
    for file in files {
        let back = match &file.before {
            Some(bytes) => fs::write(&file.to, bytes),
            None => fs::remove_file(&file.to),
        };
        if let Err(err) = back {
            log::error!("Fleet: could not put {} back: {err}", file.to.display());
        }
    }
}
