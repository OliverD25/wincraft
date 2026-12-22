//! The walks as the window uses them (stage D10): the memory with the tab's
//! projects. The window changes the memory at once; the file box and the
//! saved memory follow on a short thread, so no frame waits for the disk.

use std::path::Path;
use std::sync::Arc;

use super::progress::{Memory, Walk};
use super::read::Project;
use super::steps::Body;
use super::tick::Ticked;
use super::TasksUi;

/// What the user does with the step they are on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Say {
    Done,
    Wrong(String),
    /// Takes the tick or the note back.
    Open,
}

/// The walks' part of `TasksUi`.
#[derive(Default)]
pub struct Walks {
    pub memory: Memory,
    /// What happened to the last box, for one line under the step when it
    /// is not `Written` or `Same`.
    pub last_box: Option<Ticked>,
}

impl TasksUi {
    /// A task's body, read once per version of its file.
    pub fn body(&mut self, project: &Project, number: u32) -> Option<Arc<Body>> {
        let _ = (project, number);
        None
    }

    pub fn walk(&self, project: &Path, number: u32) -> Option<&Walk> {
        let _ = (project, number);
        None
    }

    /// Says it about a step and, after `Done` or `Wrong`, goes on to the
    /// next open step after it (else the first open one).
    pub fn say(&mut self, project: &Project, number: u32, key: &str, say: Say, now: u64) {
        let _ = (project, number, key, say, now);
    }

    /// Puts the frame on a step.
    pub fn stand_on(&mut self, project: &Path, number: u32, key: &str) {
        let _ = (project, number, key);
    }

    pub fn choose(&mut self, project: &Path, number: u32, choice: &str, now: u64) {
        let _ = (project, number, choice, now);
    }

    /// The report was copied.
    pub fn reported(&mut self, project: &Path, number: u32, now: u64) {
        let _ = (project, number, now);
    }

    /// The task to continue in this project.
    pub fn continues(&mut self, project: &Project) -> Option<u32> {
        let _ = project;
        None
    }

    /// Reads the task files again at the next frame.
    pub fn read_now(&mut self) {}

    /// Whether a read runs now, to turn the update icon.
    pub fn reading(&self) -> bool {
        false
    }
}
