//! Fleet's Tasks tab: the tasks that wait for the user in each
//! project's `docs/my-tasks.md`, one row per project with "3 ready ·
//! 6 waiting"; a project unfolds to its tasks, a task to its text with
//! Open the file and Open the project's chat. The user walks through a
//! task step by step; a task is closed in the project's chat ("done N").
//!
//! The projects are the folders of the Claude Code chats, each mapped to
//! its repository's main folder, plus the "Task folders" setting. A
//! project with no open task is not listed (the agent command lists it,
//! with 0 and 0). A project with no live chat and a list unchanged for 14
//! days, and a project the user hid, go into a folded group at the bottom
//! and do not count. A task can be hidden too. Only WinCraft remembers
//! it (three Fleet settings).
//!
//! The task list is written in one case: the user ticks a step, and the
//! letter in the box of that step changes (`tick`).
//!
//! Reading (Principle 5, Free and light): on a short-lived thread, only
//! while the window draws its tabs, at most every 30 s; a file is parsed
//! again only when its modification time changed. Nothing reads while
//! Fleet is hidden.
//!
//! - `parse`: one file's text into tasks (pure).
//! - `read`: the projects, the copy to read, the cache.
//! - `hide`: what the user hid, and the "old project" rule (pure).
//! - `draw`, `draw_old`, `keys`: the tab; `draw_old` is the folded group
//!   at the bottom and the hide buttons.
//! - `sort`: the order of the projects and the "Sort:" button.
//! - `open`: the two buttons.
//! - `steps`: one task's text as steps, options and text (pure).
//! - `progress`: what the user did in each task, and the report.
//! - `tick`: changes one box in a task file.
//! - `walks`: the three above as the window uses them.
//! - `cli`: `wincraft tasks list`; `cli_steps`: `tasks steps` and `tick`.

pub mod cli;
pub mod cli_steps;
mod draw;
mod draw_old;
pub mod hide;
mod keys;
pub(super) mod open;
pub mod parse;
pub mod progress;
pub mod read;
pub mod sort;
pub mod steps;
pub mod tick;
pub mod walks;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use crate::core::{claude_sessions, clock};

use super::demo;

pub(super) use draw::show;
use hide::{Group, Hidden};
pub(super) use keys::keys;
use read::Project;
use sort::Sort;

pub const TAB: &str = "Tasks";
pub const EMPTY: &str = "Nothing waits for you in your projects.";
pub const READING: &str = "Reading the task lists of your projects\u{2026}";
pub const OPEN_FILE: &str = "Open the file";
pub const OPEN_CHAT: &str = "Open the project's chat";
pub const GROUP: &str = "Old and hidden projects";
pub const HIDE_TASK: &str = "Hide this task";
pub const SHOW_TASK: &str = "Show this task";
pub const HIDE_PROJECT: &str = "Hide project";
pub const SHOW_PROJECT: &str = "Show project";
pub const SHOW_HIDDEN: &str = "Show hidden tasks";
pub const CLOSE_HIDDEN: &str = "Close hidden tasks";
pub const FOLDERS_KEY: &str = "task_folders";
pub const FOLDERS_LABEL: &str = "Task folders";
pub const FOLDERS_HELP: &str = "More folders with projects, split by semicolons, for example E:\\code; D:\\work. Fleet looks two folders deep in each for docs\\my-tasks.md. The folders of your Claude chats are always read.";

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
    HideTask(PathBuf, u32),
    /// A hidden task's "Show this task".
    ShowTask(PathBuf, u32),
    /// "Hide project", or "Show project" in the bottom group.
    ProjectButton(PathBuf),
    /// "Show hidden tasks" of a project.
    HiddenToggle(PathBuf),
    /// The folded group at the bottom.
    Group,
}

/// A project as the tab shows it: its open tasks without the hidden ones.
#[derive(Clone, Debug)]
pub struct View {
    /// With the visible tasks only.
    pub project: Project,
    pub hidden_tasks: Vec<parse::Task>,
    pub group: Group,
    /// Old by the rule, hidden or not.
    pub old: bool,
}

/// A line of the tab, by the index of its project and task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Project(usize),
    /// "Hide project" and "Show hidden tasks", under an unfolded project.
    ProjectButtons(usize),
    /// A hidden task, with its "Show this task".
    HiddenTask(usize, usize),
    /// The bottom group's title; how many projects it holds.
    Group(usize),
    Task(usize, usize),
    /// The open task's text.
    Text(usize, usize),
    /// The open task's buttons.
    Buttons(usize, usize),
}

/// What the reading thread hands back.
#[derive(Default)]
struct Background {
    cache: read::Cache,
    latest: Option<(Arc<Vec<Project>>, read::Homes)>,
    /// What the user did in the tasks, when its file changed.
    memory: Option<walks::Fresh>,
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
    homes: read::Homes,
    /// What the user hid: the settings, plus the clicks not saved yet.
    pub hidden: Hidden,
    /// The settings as the last frame saw them.
    seen: Hidden,
    /// How the projects are ordered: the setting, or the pick not yet
    /// seen in it.
    pub sort: Sort,
    seen_sort: Sort,
    /// The bottom group is unfolded.
    pub group_open: bool,
    /// The projects whose hidden tasks are listed.
    pub hidden_open: BTreeSet<PathBuf>,
    /// The projects the user unfolded, by folder.
    pub unfolded: BTreeSet<PathBuf>,
    /// The task whose text shows.
    pub open: Option<(PathBuf, u32)>,
    pub selected: Option<Pick>,
    pub scroll_to_selected: bool,
    /// The picks as drawn last, top to bottom.
    pub picks: Vec<Pick>,
    /// What the user did in each task.
    pub walks: walks::Walks,
}

impl TasksUi {
    /// Called each frame the tabs are drawn: takes what the thread read,
    /// and starts a read when one is due. `wake` repaints the window.
    pub fn tick(
        &mut self,
        roots: &[String],
        hidden: &Hidden,
        sort: Sort,
        wake: impl Fn() + Send + 'static,
    ) {
        if self.seen_sort != sort {
            self.seen_sort = sort;
            self.sort = sort;
        }
        if self.seen != *hidden {
            self.seen = hidden.clone();
            self.hidden = hidden.clone();
        }
        let settled = self.walks.settle(wake);
        if let Ok(mut background) = self.background.try_lock() {
            if let Some((latest, homes)) = background.latest.take() {
                let memory = background.memory.take();
                self.walks.follow(&latest, memory, clock::now_ms());
                self.projects = Some(latest);
                self.homes = homes;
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
        let wake = match settled {
            // What is read now would be old in a moment; the thread wakes
            // the window when it is through.
            walks::Settled::Working => return,
            walks::Settled::Wrote(wake) => {
                self.asked = None;
                wake
            }
            walks::Settled::Quiet(wake) => wake,
        };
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
        let memory = self.walks.reading();
        let started = std::thread::Builder::new()
            .name("fleet-tasks".into())
            .spawn(move || {
                let _done = Done(busy);
                let sessions = if demo::on() {
                    Vec::new()
                } else {
                    claude_sessions::sessions_where(|_| true)
                };
                let Ok(mut background) = background.lock() else {
                    return;
                };
                let projects = read::read(&sessions, &roots, &mut background.cache);
                let homes = Arc::clone(&background.cache.homes);
                background.latest = Some((Arc::new(projects), homes));
                // One not taken yet stays: the file did not change since.
                if let Some(memory) = memory.read() {
                    background.memory = Some(memory);
                }
                background.soon = sessions.is_empty();
                drop(background);
                wake();
            });
        if started.is_err() {
            self.busy.store(false, Ordering::Release);
        }
    }

    /// Where the projects of the chats' folders are, when no reader finds
    /// them: the demo's chats run in folders that do not exist.
    pub(super) fn set_homes(&mut self, homes: read::Homes) {
        self.homes = homes;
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

    /// The project with a task list that a chat's folder belongs to. The
    /// reader found the repository of a worktree beside its project; any
    /// other folder is in the project it lies under.
    pub fn project_of(&self, folder: &str) -> Option<&Project> {
        let folder = read::key(Path::new(folder));
        let projects = self.projects.as_ref()?;
        if let Some(home) = self.homes.get(&folder) {
            let home = read::key(home);
            return projects.iter().find(|p| read::key(&p.path) == home);
        }
        let holds = |project: &&Project| {
            let path = read::key(&project.path);
            folder
                .strip_prefix(&path)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
        };
        projects
            .iter()
            .filter(holds)
            .max_by_key(|p| p.path.as_os_str().len())
    }

    /// Shows the tab's lines of one project, also when it is in the folded
    /// group at the bottom.
    pub fn reveal(&mut self, path: &Path) {
        self.fold(path, false);
        let view = self.views(SystemTime::now());
        let view = view.iter().find(|view| view.project.path == path);
        if view.is_some_and(|view| view.group != Group::Normal) {
            self.group_open = true;
        }
        self.selected = Some(Pick::Project(path.to_path_buf()));
        self.scroll_to_selected = true;
    }

    /// The listed projects as the tab shows them: the normal ones first,
    /// then the bottom group (old and hidden), each in the chosen order.
    pub fn views(&self, now: SystemTime) -> Vec<View> {
        let mut views: Vec<View> = self
            .listed()
            .into_iter()
            .map(|project| {
                let (hidden, visible): (Vec<_>, Vec<_>) = project
                    .tasks
                    .iter()
                    .cloned()
                    .partition(|task| self.hidden.is_task_hidden(&project.path, task));
                View {
                    group: self.hidden.group(project, now),
                    old: hide::is_old(project.chat.is_some(), project.modified, now),
                    project: Project {
                        tasks: Arc::new(visible),
                        ..project.clone()
                    },
                    hidden_tasks: hidden,
                }
            })
            .collect();
        sort::order(&mut views, self.sort);
        views.sort_by_key(|view| view.group != Group::Normal);
        views
    }

    /// The tab's count: every ready task that is not hidden, in a project
    /// that is not hidden or old.
    pub fn ready(&self) -> usize {
        self.views(SystemTime::now())
            .iter()
            .filter(|view| view.group == Group::Normal)
            .map(|view| view.project.ready())
            .sum()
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

/// The tab's lines: each normal project, then the bottom group's title
/// and, when it is open, its projects. A project unfolds to its buttons
/// and tasks; the open task's text and buttons follow it.
pub fn lines(
    views: &[View],
    unfolded: &BTreeSet<PathBuf>,
    open: Option<&(PathBuf, u32)>,
    hidden_open: &BTreeSet<PathBuf>,
    group_open: bool,
) -> Vec<Line> {
    let mut lines = Vec::new();
    let bottom = views.iter().filter(|v| v.group != Group::Normal).count();
    for (at, view) in views.iter().enumerate() {
        if view.group != Group::Normal && at == views.len() - bottom {
            lines.push(Line::Group(bottom));
        }
        if view.group != Group::Normal && !group_open {
            continue;
        }
        let project = &view.project;
        lines.push(Line::Project(at));
        if !unfolded.contains(&project.path) {
            continue;
        }
        lines.push(Line::ProjectButtons(at));
        for (task_at, task) in project.tasks.iter().enumerate() {
            lines.push(Line::Task(at, task_at));
            if open.is_some_and(|(path, number)| *path == project.path && *number == task.number) {
                lines.push(Line::Text(at, task_at));
                lines.push(Line::Buttons(at, task_at));
            }
        }
        if hidden_open.contains(&project.path) {
            for task_at in 0..view.hidden_tasks.len() {
                lines.push(Line::HiddenTask(at, task_at));
            }
        }
    }
    lines
}

/// What the arrow keys stop on, top to bottom. Open the project's chat
/// only when the project has a chat.
pub fn picks(views: &[View], lines: &[Line]) -> Vec<Pick> {
    let mut picks = Vec::new();
    for line in lines {
        match *line {
            Line::Project(at) => picks.push(Pick::Project(views[at].project.path.clone())),
            Line::Group(_) => picks.push(Pick::Group),
            Line::ProjectButtons(at) => {
                let path = views[at].project.path.clone();
                picks.push(Pick::ProjectButton(path.clone()));
                if !views[at].hidden_tasks.is_empty() {
                    picks.push(Pick::HiddenToggle(path));
                }
            }
            Line::Task(at, task) => picks.push(Pick::Task(
                views[at].project.path.clone(),
                views[at].project.tasks[task].number,
            )),
            Line::Buttons(at, task) => {
                let project = &views[at].project;
                let (path, number) = (project.path.clone(), project.tasks[task].number);
                picks.push(Pick::OpenFile(path.clone(), number));
                if project.chat.is_some() {
                    picks.push(Pick::OpenChat(path.clone(), number));
                }
                picks.push(Pick::HideTask(path, number));
            }
            Line::HiddenTask(at, task) => picks.push(Pick::ShowTask(
                views[at].project.path.clone(),
                views[at].hidden_tasks[task].number,
            )),
            Line::Text(..) => {}
        }
    }
    picks
}

/// "3 ready · 6 waiting", with " · 1 hidden" when tasks are hidden.
pub fn counts_text(project: &Project, hidden: usize) -> String {
    let mut text = format!(
        "{} ready \u{b7} {} waiting",
        project.ready(),
        project.waiting()
    );
    if hidden > 0 {
        text.push_str(&format!(" \u{b7} {hidden} hidden"));
    }
    text
}

#[cfg(test)]
mod tests;
