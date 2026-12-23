//! The rows of an agent's spaces (`crate::spaces`) in the list, in one
//! group of their own. The app puts them between the groups; here is what
//! a row holds, and the group's place in the user's arrangement.

use crate::age::Age;
use crate::spaces::{Doing, Space, Thread};

use super::model::Mark;
use super::store::{Group, Saved};

/// The id of the group in the saved arrangement. It holds no chat; the
/// arrangement only keeps its place and whether it is folded.
pub const GROUP_ID: &str = "spaces";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpaceLine {
    Space(Space),
    Thread(ThreadLine),
    /// Words in the place of all spaces. It cannot be picked.
    Says(String),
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
    /// What the row is picked by; None for a row of words.
    pub fn key(&self) -> Option<String> {
        match self {
            SpaceLine::Space(space) => Some(space.id.clone()),
            SpaceLine::Thread(line) => Some(format!("{}/{}", line.space_id, line.thread.id)),
            SpaceLine::Says(_) => None,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            SpaceLine::Space(space) => &space.name,
            SpaceLine::Thread(line) => &line.thread.name,
            SpaceLine::Says(words) => words,
        }
    }

    pub fn link(&self) -> Option<&str> {
        match self {
            SpaceLine::Space(space) => Some(&space.link),
            SpaceLine::Thread(line) => Some(&line.thread.link),
            SpaceLine::Says(_) => None,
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

/// Gives the group a place in the arrangement, at the end, when it has none
/// yet. `name` is only for a person who reads the file.
pub fn place(saved: &mut Saved, name: &str) {
    if !saved.groups.iter().any(|group| group.id == GROUP_ID) {
        saved.groups.push(Group {
            id: GROUP_ID.to_string(),
            name: name.to_string(),
            ..Group::default()
        });
    }
}
