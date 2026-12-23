//! Claude Projects, from the copy the desktop app keeps of them on this PC.
//! It is only read.

mod cursor;
mod keys;
mod leveldb;
mod moved;
mod scan;
mod snappy;
#[cfg(test)]
mod tests;
mod tree;
mod v8;

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::spaces::{Space, Spaces};
pub use moved::{moved_values, MovedValues};
use scan::{Look, Stamp};

/// For how many reads in a row the last good result stands in for a copy that
/// cannot be read: the app may be in the middle of writing it.
const PATIENCE: u32 = 3;
const TRIES: u32 = 3;

/// Reads the projects again only when the app wrote something new.
pub struct Reader {
    folder: PathBuf,
    /// What the files looked like when `last` was read from them.
    stamps: Option<Vec<Stamp>>,
    last: Look,
    good: Option<Spaces>,
    bad: u32,
    /// Each project's last good row, and how often in a row it could not be
    /// decoded since.
    kept: HashMap<String, (Option<Space>, u32)>,
}

impl Reader {
    /// `app` is the desktop app's folder of data (`%APPDATA%\Claude`).
    pub fn new(app: PathBuf) -> Reader {
        Reader {
            folder: app
                .join("IndexedDB")
                .join("https_claude.ai_0.indexeddb.leveldb"),
            stamps: None,
            last: nothing(),
            good: None,
            bad: 0,
            kept: HashMap::new(),
        }
    }

    /// The projects as they stand now. A slow disk makes this slow: never
    /// call it on the window's thread.
    pub fn read(&mut self) -> Spaces {
        self.look();
        match &self.last {
            Look::Found { spaces, failed } => {
                let found = Spaces::Found(rows(&mut self.kept, spaces, failed));
                self.bad = 0;
                self.good = Some(found.clone());
                found
            }
            Look::Unreadable(why) => {
                self.bad = self.bad.saturating_add(1);
                match &self.good {
                    Some(good) if self.bad <= PATIENCE => good.clone(),
                    _ => Spaces::Unreadable(why.clone()),
                }
            }
        }
    }

    /// Brings `last` up to date with the files.
    fn look(&mut self) {
        for attempt in 1..=TRIES {
            let read = scan::stamps(&self.folder).and_then(|stamps| {
                if self.stamps.as_ref() != Some(&stamps) {
                    self.last = scan::scan(&self.folder, &stamps, attempt < TRIES)?;
                    self.stamps = Some(stamps);
                }
                Ok(())
            });
            match read {
                Ok(()) => return,
                // The app took a file away between listing and opening.
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    if fs::metadata(&self.folder).is_err() {
                        self.stamps = None;
                        self.last = nothing();
                        return;
                    }
                }
                Err(error) => {
                    log::debug!("the projects' files cannot be read: {:?}", error.kind());
                    break;
                }
            }
        }
        self.stamps = None;
        self.last = Look::Unreadable("a database file cannot be opened".to_string());
    }
}

fn nothing() -> Look {
    Look::Found {
        spaces: Vec::new(),
        failed: Vec::new(),
    }
}

/// The rows to show: those that were decoded, and for a while the last good
/// row of a project that cannot be, so that it does not vanish among the rest.
fn rows(
    kept: &mut HashMap<String, (Option<Space>, u32)>,
    spaces: &[Space],
    failed: &[String],
) -> Vec<Space> {
    kept.retain(|id, _| failed.contains(id));
    let mut rows = spaces.to_vec();
    for id in failed {
        let (good, misses) = kept.entry(id.clone()).or_default();
        *misses = misses.saturating_add(1);
        if *misses <= PATIENCE {
            rows.extend(good.clone());
        } else if *misses == PATIENCE + 1 {
            log::debug!("one project cannot be decoded and is left out");
        }
    }
    for space in spaces {
        kept.insert(space.id.clone(), (Some(space.clone()), 0));
    }
    scan::sort(&mut rows);
    rows
}
