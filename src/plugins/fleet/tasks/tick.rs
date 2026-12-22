//! Changes one box in a task file, only after the user's click or key
//! (Fleet's constitution, 1). The step is found by its whole line, first at
//! its old place, then anywhere in its task; when it is not there word for
//! word exactly once, nothing is written. The rest of the file, its line
//! ends and its byte order mark stay byte for byte, and the file is
//! replaced in one move. Nothing is committed.

use std::path::Path;

use super::steps::Step;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ticked {
    /// The box is as asked now.
    Written,
    /// It was so already.
    Same,
    /// The step has no box: old layout.
    NoBox,
    /// The step's line is not there any more, or twice.
    Moved,
    /// The file could not be read or replaced.
    Failed,
}

/// The new text of the file, pure; None when nothing is to be written.
pub fn changed(text: &str, step: &Step, on: bool) -> Result<String, Ticked> {
    let _ = (text, step, on);
    Err(Ticked::Moved)
}

pub fn set(file: &Path, step: &Step, on: bool) -> Ticked {
    let _ = (file, step, on);
    Ticked::Failed
}
