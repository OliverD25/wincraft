//! ClaudeDeck's Tasks tab: the tasks that wait for the user in each
//! project's `docs/my-tasks.md`, one row per project with "3 ready ·
//! 6 waiting"; a project unfolds to its tasks, a task to its text with
//! Open the file and Open the project's chat. It only reads: a task is
//! closed in the project's chat ("done N").
//!
//! The projects are the folders of the Claude Code chats, each mapped to
//! its repository's main folder, plus the "Task folders" setting. A
//! project with no open task is not listed (the agent command lists it,
//! with 0 and 0).
//!
//! Reading (Principle 5, Free and light): on a short-lived thread, only
//! while the window draws its tabs, at most every 30 s; a file is parsed
//! again only when its modification time changed. Nothing reads while
//! ClaudeDeck is hidden.
//!
//! - `parse`: one file's text into tasks (pure).
//! - `read`: the projects, their newest copy, the cache.
//! - `draw`, `keys`: the tab.
//! - `open`: the two buttons.
//! - `cli`: `wincraft tasks list`.

pub mod cli;
mod draw;
mod keys;
mod open;
pub mod parse;
pub mod read;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::core::claude_sessions;

pub(super) use draw::show;
pub(super) use keys::keys;
use read::Project;

pub const TAB: &str = "Tasks";
pub const EMPTY: &str = "Nothing waits for you in your projects.";
pub const READING: &str = "Reading the task lists of your projects\u{2026}";
pub const OPEN_FILE: &str = "Open the file";
pub const OPEN_CHAT: &str = "Open the project's chat";
pub const FOLDERS_KEY: &str = "task_folders";
pub const FOLDERS_LABEL: &str = "Task folders";
pub const FOLDERS_HELP: &str = "More folders with projects, split by semicolons, for example E:\\code; D:\\work. ClaudeDeck looks two folders deep in each for docs\\my-tasks.md. The folders of your Claude chats are always read.";

/// The task lists are read again at most this often.
const READ_EVERY: Duration = Duration::from_secs(30);
/// Sooner while the chats have not been read yet.
const READ_SOON: Duration = Duration::from_secs(3);

/// What the arrow keys stop on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Project(PathBuf),
    Task(PathBuf, u32),
    OpenFile(PathBuf, u32),
    OpenChat(PathBuf, u32),
}

/// A line of the tab, by the index of its project and task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Project(usize),
    Task(usize, usize),
    /// The open task's text.
    Text(usize, usize),
    /// The open task's two buttons.
    Buttons(usize, usize),
}

/// What the reading thread hands back.
#[derive(Default)]
struct Background {
    cache: read::Cache,
    latest: Option<Arc<Vec<Project>>>,
    /// The chats were not read yet: read again soon.
    soon: bool,
}

/// The tab's state.
#[derive(Default)]
pub struct TasksUi {
    background: Arc<Mutex<Background>>,
    busy: Arc<AtomicBool>,
    asked: Option<Instant>,
    every: Option<Duration>,
    roots: Vec<String>,
    /// Every project with a task list, by name; None before the first read.
    pub projects: Option<Arc<Vec<Project>>>,
    /// The projects the user unfolded, by folder.
    pub unfolded: BTreeSet<PathBuf>,
    /// The task whose text shows.
    pub open: Option<(PathBuf, u32)>,
    pub selected: Option<Pick>,
    pub scroll_to_selected: bool,
    /// The picks as drawn last, top to bottom.
    pub picks: Vec<Pick>,
}

impl TasksUi {
    /// Called each frame the tabs are drawn: takes what the thread read,
    /// and starts a read when one is due. `wake` repaints the window.
    pub fn tick(&mut self, roots: &[String], wake: impl Fn() + Send + 'static) {
        if let Ok(mut background) = self.background.try_lock() {
            if let Some(latest) = background.latest.take() {
                self.projects = Some(latest);
                self.every = Some(if background.soon {
                    READ_SOON
                } else {
                    READ_EVERY
                });
            }
        }
        if self.roots != roots {
            self.roots = roots.to_vec();
            self.asked = None;
        }
        let due = self
            .asked
            .is_none_or(|at| at.elapsed() >= self.every.unwrap_or(READ_EVERY));
        if cfg!(test) || !due || self.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        self.asked = Some(Instant::now());
        let background = Arc::clone(&self.background);
        let busy = Arc::clone(&self.busy);
        let roots = self.roots.clone();
        let started = std::thread::Builder::new()
            .name("claude-deck-tasks".into())
            .spawn(move || {
                let _done = Done(busy);
                let sessions = claude_sessions::sessions_where(|_| true);
                let Ok(mut background) = background.lock() else {
                    return;
                };
                let projects = read::read(&sessions, &roots, &mut background.cache);
                background.latest = Some(Arc::new(projects));
                background.soon = sessions.is_empty();
                drop(background);
                wake();
            });
        if started.is_err() {
            self.busy.store(false, Ordering::Release);
        }
    }

    /// Sets the projects by hand, for tests.
    #[cfg(test)]
    pub fn set_projects(&mut self, projects: Vec<Project>) {
        self.projects = Some(Arc::new(projects));
    }

    /// The listed projects: those with at least one open task.
    pub fn listed(&self) -> Vec<&Project> {
        self.projects
            .iter()
            .flat_map(|all| all.iter())
            .filter(|p| !p.tasks.is_empty())
            .collect()
    }

    /// The tab's count: every ready task.
    pub fn ready(&self) -> usize {
        self.listed().iter().map(|p| p.ready()).sum()
    }

    pub fn fold(&mut self, project: &Path, folded: bool) {
        if folded {
            self.unfolded.remove(project);
        } else {
            self.unfolded.insert(project.to_path_buf());
        }
    }

    pub fn toggle_task(&mut self, project: &Path, number: u32) {
        let key = (project.to_path_buf(), number);
        self.open = (self.open.as_ref() != Some(&key)).then_some(key);
    }
}

/// Clears the busy flag when dropped, also when the thread panics.
struct Done(Arc<AtomicBool>);

impl Drop for Done {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// The tab's lines: each project, its tasks when unfolded, and the open
/// task's text and buttons.
pub fn lines(
    projects: &[&Project],
    unfolded: &BTreeSet<PathBuf>,
    open: Option<&(PathBuf, u32)>,
) -> Vec<Line> {
    let mut lines = Vec::new();
    for (at, project) in projects.iter().enumerate() {
        lines.push(Line::Project(at));
        if !unfolded.contains(&project.path) {
            continue;
        }
        for (task_at, task) in project.tasks.iter().enumerate() {
            lines.push(Line::Task(at, task_at));
            if open.is_some_and(|(path, number)| *path == project.path && *number == task.number) {
                lines.push(Line::Text(at, task_at));
                lines.push(Line::Buttons(at, task_at));
            }
        }
    }
    lines
}

/// What the arrow keys stop on, top to bottom. Open the project's chat
/// only when the project has a chat.
pub fn picks(projects: &[&Project], lines: &[Line]) -> Vec<Pick> {
    let mut picks = Vec::new();
    for line in lines {
        match *line {
            Line::Project(at) => picks.push(Pick::Project(projects[at].path.clone())),
            Line::Task(at, task) => picks.push(Pick::Task(
                projects[at].path.clone(),
                projects[at].tasks[task].number,
            )),
            Line::Buttons(at, task) => {
                let (path, number) = (projects[at].path.clone(), projects[at].tasks[task].number);
                picks.push(Pick::OpenFile(path.clone(), number));
                if projects[at].chat.is_some() {
                    picks.push(Pick::OpenChat(path, number));
                }
            }
            Line::Text(..) => {}
        }
    }
    picks
}

/// "3 ready · 6 waiting".
pub fn counts_text(project: &Project) -> String {
    format!(
        "{} ready \u{b7} {} waiting",
        project.ready(),
        project.waiting()
    )
}

#[cfg(test)]
mod tests;
