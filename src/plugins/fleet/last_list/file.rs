//! The last list on disk: a small file beside the list, with ids only, so
//! the list is the same after Fleet or the PC starts again. The window's
//! thread never waits for the disk.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};

use crate::core::{config, renamed};

use super::super::demo;
use super::super::window::DeckUi;
use super::LastList;

const PART: &str = "last-list";
/// The file is not written more often than this.
pub const WRITE_EVERY_MS: u64 = 30_000;

/// The ids of the last list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub app: BTreeSet<String>,
    pub terminals: BTreeSet<String>,
    /// The app's chats of the last list, when they left it already. They show
    /// only while no window of any kind is open.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub last: BTreeSet<String>,
}

/// The file as this run knows it.
#[derive(Default)]
pub struct File {
    path: Option<PathBuf>,
    /// "Only open windows" is on.
    on: bool,
    pub(super) written: Kept,
    /// When it was written last, by the list's clock; at first, when the windows were read.
    at: Option<u64>,
    writing: Option<JoinHandle<()>>,
}

/// An unreadable file counts as none.
fn read(path: &Path) -> Kept {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Kept::default();
    };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("Fleet: the file of its last list is broken, so it starts without one: {err}");
        Kept::default()
    })
}

fn write(path: &Path, kept: &Kept) {
    let text = serde_json::to_string(kept).map_err(|err| err.to_string());
    if let Err(err) = text.and_then(|text| config::write_atomic(path, &text)) {
        log::warn!("Fleet: could not save its last list: {err}");
    }
}

/// Reads the last list, once in a run, before the window opens.
pub fn load(state: &Mutex<DeckUi>) {
    if cfg!(test) || demo::on() {
        return;
    }
    if let Ok(mut state) = state.lock() {
        if state.last_list.file.path.is_none() {
            state.last_list = LastList::from_file(renamed::file(PART));
        }
    }
}

impl LastList {
    pub(super) fn from_file(path: PathBuf) -> LastList {
        let kept = read(&path);
        LastList {
            file: File {
                path: Some(path),
                written: kept.clone(),
                ..File::default()
            },
            ..LastList::new(kept)
        }
    }

    pub fn keep_on_disk(&mut self, on: bool) {
        self.file.on = on;
    }

    /// What to write now, if anything; `end`: this run stops looking.
    pub(super) fn take_write(&mut self, end: bool) -> Option<Kept> {
        if !self.file.on || !self.read && !end {
            return None;
        }
        let now = self.clock;
        let since = *self.file.at.get_or_insert(now);
        if !end && now.saturating_sub(since) < WRITE_EVERY_MS {
            return None;
        }
        let kept = self.to_keep().filter(|kept| *kept != self.file.written)?;
        self.file.written = kept.clone();
        self.file.at = Some(now);
        Some(kept)
    }

    /// Writes the file on a thread of its own when it is time.
    pub fn save(&mut self, end: bool) {
        let Some(path) = self.file.path.clone() else {
            return;
        };
        let Some(kept) = self.take_write(end) else {
            return;
        };
        let before = self.file.writing.take();
        let run = move || {
            // The older list must not land on the newer one.
            if let Some(before) = before {
                let _ = before.join();
            }
            write(&path, &kept);
        };
        let started = std::thread::Builder::new()
            .name("fleet-last-list".into())
            .spawn(run);
        match started {
            Ok(writing) => self.file.writing = Some(writing),
            Err(err) => log::warn!("Fleet: could not save its last list: {err}"),
        }
    }

    /// The app ends: writes the file and waits for it. Never on the window's
    /// thread.
    pub fn save_at_end(&mut self) {
        self.save(true);
        if let Some(writing) = self.file.writing.take() {
            let _ = writing.join();
        }
    }
}
