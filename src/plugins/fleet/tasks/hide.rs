//! What the user hid on the Tasks tab, and which projects are old. Only
//! WinCraft remembers it, in three Fleet settings; a project's
//! hiding writes nothing into `docs\my-tasks.md`.
//!
//! The setting text uses `|` between entries, because Windows does not
//! allow that character in a path (a `;` can be in one). A task is
//! `<folder>#<number>#<hash of its title>`: when the title changes, the
//! hash no longer matches and the task shows again by itself.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::parse::Task;
use super::read::{key, Project};

pub const PROJECTS_KEY: &str = "hidden_projects";
pub const PROJECTS_LABEL: &str = "Hidden projects";
pub const SHOWN_KEY: &str = "shown_projects";
pub const SHOWN_LABEL: &str = "Old projects shown";
pub const TASKS_KEY: &str = "hidden_tasks";
pub const TASKS_LABEL: &str = "Hidden tasks";
pub const PROJECTS_HELP: &str = "Projects hidden on the Tasks tab, as folders split by |. Hide or show them on the tab itself; they stay in the bottom group there.";
pub const SHOWN_HELP: &str = "Old projects (no open chat, task list unchanged for 14 days) that you brought back on the Tasks tab, as folders split by |.";
pub const TASKS_HELP: &str = "Tasks hidden on the Tasks tab, as folder#number#code split by |. A task whose title changes shows again. Only WinCraft remembers them; hiding changes nothing in your task list.";

/// A project with no live chat and a task list this old is "old".
pub const OLD_AFTER: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// Where a project sits on the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Normal,
    /// The folded group at the bottom: hidden by the user or old.
    Bottom {
        hidden: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hidden {
    projects: BTreeSet<String>,
    shown: BTreeSet<String>,
    tasks: BTreeSet<(String, u32, String)>,
}

/// The old rule: no live chat and the task file unchanged for 14 days or
/// more. `now` is passed in so tests can fix it.
pub fn is_old(has_chat: bool, modified: SystemTime, now: SystemTime) -> bool {
    !has_chat
        && now
            .duration_since(modified)
            .is_ok_and(|age| age >= OLD_AFTER)
}

/// A short code of a title (FNV-1a, 32 bits, 8 hex digits).
pub fn title_hash(title: &str) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in title.trim().bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    format!("{hash:08x}")
}

fn split(text: &str) -> impl Iterator<Item = &str> {
    text.split('|')
        .map(|entry| entry.trim().trim_matches('"').trim())
        .filter(|entry| !entry.is_empty())
}

fn folders(text: &str) -> BTreeSet<String> {
    split(text).map(|folder| key(Path::new(folder))).collect()
}

fn join<'a>(entries: impl Iterator<Item = &'a String>) -> String {
    entries.map(String::as_str).collect::<Vec<_>>().join("|")
}

impl Hidden {
    /// From the three settings' texts.
    pub fn parse(projects: &str, shown: &str, tasks: &str) -> Self {
        let tasks = split(tasks)
            .filter_map(|entry| {
                let mut parts = entry.rsplitn(3, '#');
                let hash = parts.next()?;
                let number = parts.next()?.parse().ok()?;
                let folder = parts.next()?;
                Some((key(Path::new(folder)), number, hash.to_string()))
            })
            .collect();
        Hidden {
            projects: folders(projects),
            shown: folders(shown),
            tasks,
        }
    }

    pub fn projects_text(&self) -> String {
        join(self.projects.iter())
    }

    pub fn shown_text(&self) -> String {
        join(self.shown.iter())
    }

    pub fn tasks_text(&self) -> String {
        self.tasks
            .iter()
            .map(|(folder, number, hash)| format!("{folder}#{number}#{hash}"))
            .collect::<Vec<_>>()
            .join("|")
    }

    /// Where the project sits: hidden by the user wins, then old, unless
    /// the user brought the old project back.
    pub fn group(&self, project: &Project, now: SystemTime) -> Group {
        let at = key(&project.path);
        if self.projects.contains(&at) {
            Group::Bottom { hidden: true }
        } else if is_old(project.chat.is_some(), project.modified, now) && !self.shown.contains(&at)
        {
            Group::Bottom { hidden: false }
        } else {
            Group::Normal
        }
    }

    pub fn hide_project(&mut self, path: &Path) {
        let at = key(path);
        self.shown.remove(&at);
        self.projects.insert(at);
    }

    /// `old`: the project is old by the rule, so it must be pinned shown or
    /// it would drop into the group again.
    pub fn show_project(&mut self, path: &Path, old: bool) {
        let at = key(path);
        self.projects.remove(&at);
        if old {
            self.shown.insert(at);
        }
    }

    pub fn is_task_hidden(&self, path: &Path, task: &Task) -> bool {
        self.tasks
            .contains(&(key(path), task.number, title_hash(&task.title)))
    }

    pub fn hide_task(&mut self, path: &Path, task: &Task) {
        self.tasks
            .insert((key(path), task.number, title_hash(&task.title)));
    }

    pub fn show_task(&mut self, path: &Path, task: &Task) {
        self.tasks
            .remove(&(key(path), task.number, title_hash(&task.title)));
    }

    /// Hidden tasks of a project with the same number but an old title
    /// are dead entries; they stay harmlessly until shown or reset.
    pub fn hidden_count(&self, project: &Project) -> usize {
        project
            .tasks
            .iter()
            .filter(|task| self.is_task_hidden(&project.path, task))
            .count()
    }
}
