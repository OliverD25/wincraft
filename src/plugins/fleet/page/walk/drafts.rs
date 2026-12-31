//! The notes about a step that were begun and not saved, in a small file of
//! Fleet's own. They are the user's own words, so nothing but the user takes
//! one away: not another chat, not a tab that closes, not a restart. A note
//! belongs to the step it is about, whichever chat of the project shows it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::{config, renamed};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Draft {
    project: PathBuf,
    task: u32,
    /// The key of the step.
    step: String,
    text: String,
}

impl Draft {
    fn is_of(&self, (project, task): Of) -> bool {
        self.task == task && self.project == *project
    }
}

/// A task: its project and its number.
type Of<'a> = (&'a Path, u32);

#[derive(Default)]
pub struct Drafts {
    all: Vec<Draft>,
    /// None until the file was read, and in tests and in a demo.
    file: Option<PathBuf>,
    /// Grows with each change.
    pub rev: u64,
    saved_rev: u64,
}

impl Drafts {
    pub fn load(&mut self) {
        self.load_from(renamed::file("drafts"));
    }

    pub fn load_from(&mut self, file: PathBuf) {
        // With no file nothing is saved in this run, so nothing is written
        // over the words that are still in it.
        if let Some(all) = read(&file) {
            self.all = all;
            self.file = Some(file);
        }
    }

    pub fn save(&mut self) {
        let Some(file) = &self.file else {
            return;
        };
        if self.rev == self.saved_rev {
            return;
        }
        let Ok(text) = serde_json::to_string(&self.all) else {
            return;
        };
        match config::write_atomic(file, &text) {
            Ok(()) => self.saved_rev = self.rev,
            Err(err) => log::warn!("Fleet: could not save the unfinished notes: {err}"),
        }
    }

    /// Whether a note about a step of this task was begun.
    pub fn has(&self, of: Of) -> bool {
        self.all.iter().any(|draft| draft.is_of(of))
    }

    pub(super) fn text(&self, of: Of, step: &str) -> Option<&str> {
        let mut all = self.all.iter();
        let own = all.find(|draft| draft.is_of(of) && draft.step == step);
        own.map(|draft| draft.text.as_str())
    }

    /// The step of a note that no step of the task has any more: an agent
    /// wrote the step anew.
    pub(super) fn lost(&self, of: Of, has: impl Fn(&str) -> bool) -> Option<String> {
        let mut all = self.all.iter();
        let lost = all.find(|draft| draft.is_of(of) && !has(&draft.step));
        lost.map(|draft| draft.step.clone())
    }

    /// Keeps the text as it is now.
    pub(super) fn keep(&mut self, of: Of, step: &str, text: &str) {
        if self.text(of, step) == Some(text) {
            return;
        }
        self.drop(of, step);
        self.all.push(Draft {
            project: of.0.to_path_buf(),
            task: of.1,
            step: step.to_string(),
            text: text.to_string(),
        });
        self.rev += 1;
    }

    /// The user saved the note, cancelled it or cleared its text.
    pub(super) fn drop(&mut self, of: Of, step: &str) {
        let before = self.all.len();
        self.all
            .retain(|draft| draft.step != step || !draft.is_of(of));
        if self.all.len() != before {
            self.rev += 1;
        }
    }
}

/// The notes of the file. One that cannot be read is put aside, so that the
/// next save does not write over the user's words; None when that failed too.
fn read(file: &Path) -> Option<Vec<Draft>> {
    let failed = match std::fs::read_to_string(file) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(all) => return Some(all),
            Err(err) => err.to_string(),
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(err) => err.to_string(),
    };
    log::warn!("Fleet: could not read the unfinished notes: {failed}");
    if let Err(err) = std::fs::rename(file, file.with_extension("json.unread")) {
        log::warn!("Fleet: could not put their file aside: {err}");
        return None;
    }
    Some(Vec::new())
}
