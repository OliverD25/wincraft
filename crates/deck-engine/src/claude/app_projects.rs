//! Claude Projects, from the copy the desktop app keeps of them on this PC.
//! It is only read.

use std::path::PathBuf;

use crate::spaces::Spaces;

/// Reads the projects again only when the app wrote something new.
pub struct Reader {
    folder: PathBuf,
}

impl Reader {
    /// `app` is the desktop app's folder of data (`%APPDATA%\Claude`).
    pub fn new(app: PathBuf) -> Reader {
        Reader {
            folder: app
                .join("IndexedDB")
                .join("https_claude.ai_0.indexeddb.leveldb"),
        }
    }

    /// The projects as they stand now. A slow disk makes this slow: never
    /// call it on the window's thread.
    pub fn read(&mut self) -> Spaces {
        Spaces::Unreadable(format!("not built yet: {}", self.folder.display()))
    }
}
