//! The rows of an agent's spaces (`crate::spaces`): what one holds, what it
//! is picked by and what it opens.

use crate::age::Age;
use crate::spaces::{Doing, Space, Thread};

use super::model::Mark;

/// The group of the spaces that a search finds. Until 2026-12-30 it stood in
/// the list, so an older file can hold it; `arrange` lets go of it.
pub const GROUP_ID: &str = "spaces";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpaceLine {
    Space(Space),
    Thread(ThreadLine),
}

/// A thread, and what its row needs of the space it stands under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadLine {
    pub thread: Thread,
    pub space: String,
    pub space_id: String,
    pub as_of: u64,
}

impl ThreadLine {
    pub fn new(space: &Space, thread: &Thread) -> ThreadLine {
        ThreadLine {
            thread: thread.clone(),
            space: space.name.clone(),
            space_id: space.id.clone(),
            as_of: space.as_of,
        }
    }
}

impl SpaceLine {
    /// What the row is picked by.
    pub fn key(&self) -> String {
        match self {
            SpaceLine::Space(space) => space.id.clone(),
            SpaceLine::Thread(line) => format!("{}/{}", line.space_id, line.thread.id),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            SpaceLine::Space(space) => &space.name,
            SpaceLine::Thread(line) => &line.thread.name,
        }
    }

    pub fn link(&self) -> &str {
        match self {
            SpaceLine::Space(space) => &space.link,
            SpaceLine::Thread(line) => &line.thread.link,
        }
    }
}

/// The status mark of what a space or a thread does.
pub fn mark(doing: Doing) -> Mark {
    match doing {
        Doing::Idle => Mark::Idle(Age::Fresh),
        Doing::Works => Mark::Working,
        Doing::Asks => Mark::AsksYou,
    }
}
