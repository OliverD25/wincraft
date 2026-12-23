//! Claude Projects, from the copy the desktop app keeps of them on this PC.
//! It is only read.

mod cursor;
mod keys;
mod leveldb;
mod scan;
mod snappy;
#[cfg(test)]
mod tests;
mod tree;
mod v8;

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::spaces::Spaces;
use scan::Stamp;

/// For how many reads in a row the last good result stands in for a copy that
/// cannot be read: the app may be in the middle of writing it.
const PATIENCE: u32 = 3;
const TRIES: u32 = 3;

/// Reads the projects again only when the app wrote something new.
pub struct Reader {
    folder: PathBuf,
    /// What the files looked like when `last` was read from them.
    stamps: Option<Vec<Stamp>>,
    last: Spaces,
    good: Option<Spaces>,
    bad: u32,
}

impl Reader {
    /// `app` is the desktop app's folder of data (`%APPDATA%\Claude`).
    pub fn new(app: PathBuf) -> Reader {
        Reader {
            folder: app
                .join("IndexedDB")
                .join("https_claude.ai_0.indexeddb.leveldb"),
            stamps: None,
            last: Spaces::Found(Vec::new()),
            good: None,
            bad: 0,
        }
    }

    /// The projects as they stand now. A slow disk makes this slow: never
    /// call it on the window's thread.
    pub fn read(&mut self) -> Spaces {
        self.look();
        if let Spaces::Found(_) = self.last {
            self.bad = 0;
            self.good = Some(self.last.clone());
        } else {
            self.bad = self.bad.saturating_add(1);
            if self.bad <= PATIENCE {
                if let Some(good) = &self.good {
                    return good.clone();
                }
            }
        }
        self.last.clone()
    }

    /// Brings `last` up to date with the files.
    fn look(&mut self) {
        for _ in 0..TRIES {
            let read = scan::stamps(&self.folder).and_then(|stamps| {
                if self.stamps.as_ref() != Some(&stamps) {
                    self.last = scan::scan(&self.folder, &stamps)?;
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
                        self.last = Spaces::Found(Vec::new());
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
        self.last = Spaces::Unreadable("a database file cannot be opened".to_string());
    }
}
