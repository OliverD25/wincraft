//! The page Roadmap of the right part (stage D13): the map of the picked
//! chat's project, drawn from the project's own files. Fleet only reads
//! them. The page shows where the project stands: its goal, a row of stages
//! for each track, the points of the picked stage, and the work of now.
//!
//! Reading: on a short-lived thread, only while the page shows, every few
//! seconds by the files' times; a file is parsed again only when it
//! changed. While another page shows, only the roadmap and the goal plans
//! are looked at, for the name of the page and the flag beside it: whether
//! there is a roadmap, and whether a goal is active.
//!
//! - `text`: lines, headings, fields and dates (pure).
//! - `stages` (with `forms`), `goal`, `queue`: one file's text into data
//!   (pure); `plans` the goal plan that counts.
//! - `read`: the copy to read, the files, what is kept.
//! - `view`: what the page says, worked out without drawing.
//! - `words`: its words.
//! - `draw`: the page; `band` the goal, `no_goal` what stands there with
//!   none, `strip` the stage of now, `cards` all stages, `points` those of
//!   one stage, `lanes` the work of now.
//! - `keys`: the keyboard while the page has it.

mod band;
mod cards;
mod draw;
mod forms;
mod goal;
pub(super) mod keys;
mod lanes;
mod no_goal;
mod plans;
mod points;
mod queue;
pub(super) mod read;
mod stages;
mod strip;
mod text;
mod view;
pub(super) mod words;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use egui::Ui;

use crate::core::ui_bridge::HostChannel;

use super::page::walk;
use super::tasks;
use super::tasks::read::key;
use super::window::{viewport_id, DeckUi};
use read::Loaded;
use view::{UserTask, View};

pub(super) use draw::show;

/// While the page shows, its files' times are looked at this often.
const LOOK_EVERY: Duration = Duration::from_secs(3);
/// A file is being written.
const LOOK_SOON: Duration = Duration::from_millis(700);
/// Whether there is a roadmap and a goal, for the page's name.
const HAS_EVERY: Duration = Duration::from_secs(30);
/// A file that is replaced is gone for a moment.
const REPLACED: Duration = Duration::from_millis(250);

/// What the arrow keys stop on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Board,
    File,
    /// "Plan a goal".
    Plan,
    /// Another stage of now, by its place in "Also now".
    Also(usize),
    /// "Open the file" beside what cannot be read.
    Unread(usize),
    /// A stage, by its track and its id.
    Stage(usize, String),
    /// The user's task that a point waits for: the point and the task.
    Point(usize, u32),
    /// A task of "Work now", by its column.
    Task(usize, usize),
    /// "6 more" of a column.
    More(usize),
}

/// What a click or a key does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Board(String),
    File(PathBuf, usize),
    Pick(usize, String),
    /// Copies the command that plans a goal, and opens the chat for it.
    Plan,
    /// Opens a task of the user on the page Tasks.
    Task(u32),
    /// Opens the page Tasks at its list.
    Tasks,
}

/// A stop as it was drawn, and what it does.
#[derive(Clone, Debug)]
struct Spot {
    stop: Stop,
    act: Act,
    #[cfg(test)]
    rect: egui::Rect,
}

/// What a look is about.
#[derive(Clone, PartialEq, Eq)]
struct Want {
    /// `key` of the chat's folder.
    of: String,
    folder: PathBuf,
    /// The project's main folder, when the task list knows it.
    home: Option<PathBuf>,
    full: bool,
}

struct Answer {
    want: Want,
    has: bool,
    /// Whether a goal plan is active, when that is known.
    goal: Option<bool>,
    loaded: Option<Arc<Loaded>>,
    soon: bool,
}

#[derive(Default)]
struct Background {
    cache: read::Cache,
    latest: Option<Answer>,
}

/// What a built page is made of; with the same key it is the same page.
#[derive(PartialEq)]
struct Key {
    loaded: usize,
    projects: Option<usize>,
    hidden: tasks::hide::Hidden,
    minute: u64,
}

#[derive(Default)]
pub struct RoadmapUi {
    background: Arc<Mutex<Background>>,
    busy: Arc<AtomicBool>,
    asked: Option<(Want, Instant)>,
    soon: bool,
    /// Whether the project of a folder has a roadmap.
    has: HashMap<String, bool>,
    /// Whether it has an active goal; a folder where nobody knows is not in.
    goals: HashMap<String, bool>,
    /// What was read last, and for which folder.
    loaded: Option<(String, Arc<Loaded>)>,
    /// With what it was built from: while that is kept, no other read has
    /// the same place in memory, which is its mark in the key.
    view: Option<(Key, Arc<Loaded>, Arc<View>)>,
    /// The stage whose points show, of this folder; None for the current.
    picked: Option<(String, usize, String)>,
    /// Where the keys are.
    at: Option<Stop>,
    /// Every stop as drawn last.
    stops: Vec<Spot>,
    scroll_to_stop: bool,
    /// The points of a stage that was just picked come into view.
    scroll_to_points: bool,
    /// How far the keys ask the page to scroll down, in points.
    scroll: f32,
    /// When "Plan a goal" copied its command, and for which folder.
    planned: Option<(String, f64)>,
    /// What a test's clicks would have opened in the browser.
    #[cfg(test)]
    pub links: Vec<String>,
}

/// The project the page is about: the one opened on the Tasks tab, else the
/// picked chat's.
fn want(state: &DeckUi, full: bool) -> Option<Want> {
    if let Some(path) = walk::tab_project(state) {
        return Some(Want {
            of: key(path),
            folder: path.to_path_buf(),
            home: Some(path.to_path_buf()),
            full,
        });
    }
    let folder = super::page::shown_chat(state)?.folder?;
    let home = state.tasks.project_of(&folder).map(|p| p.path.clone());
    Some(Want {
        of: key(Path::new(&folder)),
        folder: PathBuf::from(folder),
        home,
        full,
    })
}

/// Whether the shown project has a roadmap; None while nobody looked.
pub(super) fn has(state: &DeckUi) -> Option<bool> {
    let Some(want) = want(state, false) else {
        return Some(false);
    };
    state.page.roadmap.has.get(&want.of).copied()
}

/// Whether the shown project has a roadmap and, as far as is known, no goal
/// that is active.
pub(super) fn has_no_goal(state: &DeckUi) -> bool {
    let page = &state.page.roadmap;
    want(state, false).is_some_and(|want| page.goals.get(&want.of) == Some(&false))
}

/// Once a frame of the right part: takes what was read, and looks again when
/// it is time. `rested`: the pick is not just passed over with a held key.
pub(super) fn follow(ui: &Ui, state: &mut DeckUi, full: bool, rested: bool) {
    let want = want(state, full);
    let page = &mut state.page.roadmap;
    page.take();
    let Some(want) = want else {
        return;
    };
    let every = match (full, page.soon) {
        (true, true) => LOOK_SOON,
        (true, false) => LOOK_EVERY,
        (false, _) => HAS_EVERY,
    };
    if full {
        ui.ctx().request_repaint_after(every);
    }
    let same = |(asked, at): &(Want, Instant)| {
        asked.of == want.of
            && asked.home == want.home
            && (asked.full || !full)
            && at.elapsed() < every
    };
    if page.asked.as_ref().is_some_and(same) || !rested || cfg!(test) {
        return;
    }
    if page.busy.swap(true, Ordering::AcqRel) {
        return;
    }
    page.asked = Some((want.clone(), Instant::now()));
    let ctx = ui.ctx().clone();
    page.look(want, move || ctx.request_repaint_of(viewport_id()));
}

impl RoadmapUi {
    /// Where the keys are.
    pub fn at(&self) -> Option<&Stop> {
        self.at.as_ref()
    }

    /// The right part does not show any more.
    pub fn let_go(&mut self) {
        self.asked = None;
    }

    /// Reads the files again at the next frame.
    pub fn read_now(&mut self) {
        self.asked = None;
    }

    fn look(&self, want: Want, wake: impl FnOnce() + Send + 'static) {
        let background = Arc::clone(&self.background);
        let busy = Arc::clone(&self.busy);
        let known = self.has.get(&want.of) == Some(&true);
        let started = deck_engine::workers::run(move || {
            let _done = Done(busy);
            let Ok(mut background) = background.lock() else {
                return;
            };
            let answer = answer(want, known, &mut background.cache);
            background.latest = Some(answer);
            drop(background);
            wake();
        });
        if started.is_err() {
            self.busy.store(false, Ordering::Release);
        }
    }

    /// Takes what the thread read, when it is through.
    fn take(&mut self) {
        let Ok(mut background) = self.background.try_lock() else {
            return;
        };
        let Some(answer) = background.latest.take() else {
            return;
        };
        drop(background);
        self.take_in(answer);
    }

    fn take_in(&mut self, answer: Answer) {
        self.soon = answer.soon;
        self.has.insert(answer.want.of.clone(), answer.has);
        self.keep_goal(&answer.want.of, answer.goal);
        if let Some(loaded) = answer.loaded {
            self.loaded = Some((answer.want.of, loaded));
        } else if answer.want.full || !answer.has {
            self.loaded = self.loaded.take().filter(|(of, _)| *of != answer.want.of);
        }
    }

    fn keep_goal(&mut self, of: &str, goal: Option<bool>) {
        match goal {
            Some(goal) => self.goals.insert(of.to_string(), goal),
            None => self.goals.remove(of),
        };
    }

    /// Sets what was read by hand, for tests and pictures.
    #[cfg(test)]
    pub(in crate::plugins::fleet) fn set(&mut self, folder: &str, loaded: Option<Loaded>) {
        let of = key(Path::new(folder));
        self.has.insert(of.clone(), loaded.is_some());
        self.keep_goal(&of, loaded.as_ref().and_then(Loaded::has_goal));
        self.loaded = loaded.map(|loaded| (of, Arc::new(loaded)));
    }
}

fn answer(want: Want, known: bool, cache: &mut read::Cache) -> Answer {
    let home = want.home.clone();
    let home = home.unwrap_or_else(|| read::home_of(&want.folder));
    if want.full {
        let found = read::read(&home, cache, SystemTime::now());
        return Answer {
            want,
            has: found.has,
            goal: found.loaded.as_ref().and_then(|loaded| loaded.has_goal()),
            loaded: found.loaded,
            soon: found.soon,
        };
    }
    let mut light = read::light(&home, cache, SystemTime::now());
    if known && !light.has {
        std::thread::sleep(REPLACED);
        light = read::light(&home, cache, SystemTime::now());
    }
    Answer {
        want,
        has: light.has,
        goal: light.goal,
        loaded: None,
        soon: false,
    }
}

/// Clears the busy flag when dropped, also when the thread panics.
struct Done(Arc<AtomicBool>);

impl Drop for Done {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// What the page shows now, built again only when something it is made of
/// changed. None while its files are read for the first time.
fn view_of(state: &mut DeckUi, now: u64) -> Option<(String, Arc<View>)> {
    let want = want(state, true)?;
    let (of, loaded) = state.page.roadmap.loaded.as_ref()?;
    if *of != want.of {
        return None;
    }
    let loaded = Arc::clone(loaded);
    let key = Key {
        loaded: Arc::as_ptr(&loaded) as usize,
        projects: state
            .tasks
            .projects
            .as_ref()
            .map(|p| Arc::as_ptr(p) as usize),
        hidden: state.tasks.hidden.clone(),
        minute: now / 60_000,
    };
    if let Some((built, _, view)) = &state.page.roadmap.view {
        if *built == key {
            return Some((want.of, Arc::clone(view)));
        }
    }
    let view = Arc::new(view::build(&loaded, &users(state), now));
    state.page.roadmap.view = Some((key, loaded, Arc::clone(&view)));
    Some((want.of, view))
}

/// The open tasks of the user in the shown project; None when it has no
/// task list.
fn users(state: &DeckUi) -> Option<Vec<UserTask>> {
    let project = walk::project(state)?;
    let shown =
        |task: &&tasks::parse::Task| !state.tasks.hidden.is_task_hidden(&project.path, task);
    let own = |task: &tasks::parse::Task| {
        let (title, minutes) = tasks::parse::title_and_minutes(&task.title);
        UserTask {
            number: task.number,
            title: title.to_string(),
            minutes,
            kind: task.kind.clone(),
            ready: task.ready,
        }
    };
    Some(project.tasks.iter().filter(shown).map(own).collect())
}

fn perform(ui: &Ui, act: Act, state: &mut DeckUi, to_host: &HostChannel) {
    match act {
        Act::Plan => {
            let project = walk::project(state);
            let copied = walk::copy_for_chat(state, project.as_ref(), words::PLAN_COMMAND, to_host);
            if let Some(want) = want(state, true).filter(|_| copied) {
                let at = ui.input(|i| i.time);
                state.page.roadmap.planned = Some((want.of, at));
            }
        }
        Act::Board(link) => {
            #[cfg(test)]
            state.page.roadmap.links.push(link.clone());
            crate::core::claude_app::open_link(&link);
        }
        Act::File(file, line) => {
            #[cfg(test)]
            state.page.opened.push((file.clone(), line));
            tasks::open::file(&file, line);
        }
        Act::Pick(track, id) => {
            if let Some(want) = want(state, true) {
                let page = &mut state.page.roadmap;
                page.at = Some(Stop::Stage(track, id.clone()));
                page.picked = Some((want.of, track, id));
                page.scroll_to_points = true;
            }
        }
        Act::Task(number) => {
            if let Some(project) = walk::project(state) {
                walk::open(state, &project.path, number);
            }
        }
        Act::Tasks => {
            if let Some(project) = walk::project(state) {
                walk::open_list(state, &project.path);
            }
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Board(_) | Act::File(..) | Act::Pick(..) | Act::Task(_) | Act::Tasks => to::no(to::LOOKS),
        Act::Plan => to::row("chats.open"),
    }
}
