//! The walks as the window uses them (stage D10): the memory with the tab's
//! projects. The window changes the memory at once; the file box and the
//! saved memory follow on a short thread, so no frame waits for the disk.
//! The thread takes one job after the other and ends with the last one, so
//! two quick ticks cannot overtake each other.
//!
//! `wincraft tasks tick` changes the same memory file. The reader of the
//! task lists reads it again when its time changed.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use crate::core::renamed;

use super::super::demo;
use super::files::Files;
use super::progress::{self, Memory, Stand, Walk};
use super::read::Project;
use super::steps::{self, Block, Body, Step};
use super::tick::{self, Ticked};
use super::TasksUi;

/// What the user does with the step they are on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Say {
    Done,
    Wrong(String),
    /// Takes the tick or the note back.
    Open,
}

/// A task's body with the time of its file and the files it was marked with.
type Kept = (SystemTime, Arc<Files>, Arc<Body>);

/// The walks' part of `TasksUi`.
#[derive(Default)]
pub struct Walks {
    pub memory: Memory,
    /// What happened to the last box, for one line under the step when it
    /// is not `Written` or `Same`.
    pub last_box: Option<Ticked>,
    /// Another memory file than Fleet's own, for tests.
    path: Option<PathBuf>,
    /// The time of the memory file that was read last.
    seen: Option<SystemTime>,
    /// Goes up with each change here: what was read before it is old.
    changes: u64,
    bodies: HashMap<(PathBuf, u32), Kept>,
    work: Arc<Mutex<Work>>,
}

/// What the reader of the task lists finds out about the memory file.
pub(super) struct Reading {
    path: Option<PathBuf>,
    seen: Option<SystemTime>,
    changes: u64,
}

/// A memory file that changed, and the `changes` when its read began.
pub(super) struct Fresh {
    memory: Memory,
    time: SystemTime,
    changes: u64,
}

impl Reading {
    /// Runs on the reader's thread.
    pub(super) fn read(self) -> Option<Fresh> {
        let path = self.path?;
        let time = std::fs::metadata(&path).ok()?.modified().ok()?;
        (self.seen != Some(time)).then(|| Fresh {
            memory: progress::load(&path),
            time,
            changes: self.changes,
        })
    }
}

/// The jobs of the writing thread.
#[derive(Default)]
struct Work {
    jobs: VecDeque<Job>,
    running: bool,
    outcome: Option<Ticked>,
    wake: Option<Box<dyn Fn() + Send>>,
}

enum Job {
    Box {
        file: PathBuf,
        task: u32,
        step: Step,
        on: bool,
    },
    Save {
        path: PathBuf,
        project: PathBuf,
        task: u32,
        walk: Walk,
    },
    Forget {
        path: PathBuf,
        projects: Arc<Vec<Project>>,
        now: u64,
    },
}

impl Job {
    fn run(self) -> Option<Ticked> {
        match self {
            Job::Box {
                file,
                task,
                step,
                on,
            } => return Some(tick::set(&file, task, &step, on)),
            Job::Save {
                path,
                project,
                task,
                walk,
            } => progress::put(&path, &project, task, walk),
            Job::Forget {
                path,
                projects,
                now,
            } => {
                let mut memory = progress::load(&path);
                if memory.forget(&projects, now) {
                    progress::save(&path, &memory);
                }
            }
        }
        None
    }
}

/// Does the jobs until none is left.
fn work(shared: &Mutex<Work>) {
    let mut outcome = None;
    loop {
        let job = {
            let Ok(mut work) = shared.lock() else {
                return;
            };
            work.outcome = outcome.take().or(work.outcome);
            match work.jobs.pop_front() {
                Some(job) => job,
                None => {
                    work.running = false;
                    if let Some(wake) = work.wake.take() {
                        wake();
                    }
                    return;
                }
            }
        };
        outcome = job.run();
    }
}

impl Walks {
    /// None where nothing may be written: in a demo and in tests.
    fn store(&self) -> Option<PathBuf> {
        let own = !cfg!(test) && !demo::on();
        self.path
            .clone()
            .or_else(|| own.then(|| renamed::file("tasks")))
    }

    pub(super) fn reading(&self) -> Reading {
        Reading {
            path: self.store(),
            seen: self.seen,
            changes: self.changes,
        }
    }

    /// Takes what the writing thread did. Some: it still works, and wakes
    /// the window when it is through.
    pub(super) fn settle<W: Fn() + Send + 'static>(&mut self, wake: W) -> Settled<W> {
        let Ok(mut work) = self.work.lock() else {
            return Settled::Quiet(wake);
        };
        if work.running {
            work.wake = Some(Box::new(wake));
            return Settled::Working;
        }
        let Some(outcome) = work.outcome.take() else {
            return Settled::Quiet(wake);
        };
        drop(work);
        self.last_box = Some(outcome);
        if !matches!(outcome, Ticked::Written | Ticked::Same) {
            // They were changed as if the box had been written.
            self.bodies.clear();
        }
        Settled::Wrote(wake)
    }

    /// The projects were read, and the memory file when it changed.
    pub(super) fn follow(&mut self, projects: &Arc<Vec<Project>>, fresh: Option<Fresh>, now: u64) {
        if let Some(fresh) = fresh.filter(|fresh| fresh.changes == self.changes) {
            self.memory = fresh.memory;
            self.seen = Some(fresh.time);
        }
        self.bodies.retain(|(file, number), _| {
            let mut same = projects.iter().filter(|project| project.file == *file);
            same.any(|project| project.tasks.iter().any(|task| task.number == *number))
        });
        if self.memory.forget(projects, now) {
            if let Some(path) = self.store() {
                self.push(Job::Forget {
                    path,
                    projects: Arc::clone(projects),
                    now,
                });
            }
        }
    }

    /// The walk of a task changed here: it is saved.
    fn changed(&mut self, project: &Path, task: u32) {
        self.changes += 1;
        let walk = self.memory.walk(project, task).cloned();
        if let (Some(path), Some(walk)) = (self.store(), walk) {
            self.push(Job::Save {
                path,
                project: project.to_path_buf(),
                task,
                walk,
            });
        }
    }

    fn push(&mut self, job: Job) {
        let Ok(mut work) = self.work.lock() else {
            return;
        };
        if let Job::Save { project, task, .. } = &job {
            // The arrow keys save the place at each step: the last one counts.
            work.jobs.retain(|old| {
                !matches!(old, Job::Save { project: p, task: t, .. } if p == project && t == task)
            });
        }
        work.jobs.push_back(job);
        if std::mem::replace(&mut work.running, true) {
            return;
        }
        let shared = Arc::clone(&self.work);
        let started = deck_engine::workers::run(move || self::work(&shared));
        if started.is_err() {
            work.running = false;
        }
    }
}

/// What `settle` found; it gives the wake-up back when it did not need it.
pub(super) enum Settled<W> {
    Quiet(W),
    /// A box was changed or not: the task files are worth a read.
    Wrote(W),
    Working,
}

/// The body with a step's box as it will be in the file.
fn with_box(body: &mut Arc<Body>, key: &str, on: bool) {
    for block in &mut Arc::make_mut(body).blocks {
        if let Block::Step(step) = block {
            if step.key == key {
                step.ticked = Some(on);
            }
        }
    }
}

impl TasksUi {
    /// A task's body, read once per version of its file.
    pub fn body(&mut self, project: &Project, number: u32) -> Option<Arc<Body>> {
        let at = (project.file.clone(), number);
        let old = self.walks.bodies.get_mut(&at);
        if let Some((modified, files, body)) = old {
            if *modified == project.modified {
                if *files != project.files {
                    Arc::make_mut(body).mark_files(&project.files);
                    *files = Arc::clone(&project.files);
                }
                return Some(Arc::clone(body));
            }
        }
        let old = self.walks.bodies.get(&at);
        let old = old.map(|(_, _, body)| Arc::clone(body));
        let task = project.tasks.iter().find(|task| task.number == number)?;
        let mut body = steps::read(&task.raw, task.line);
        body.mark_files(&project.files);
        let body = Arc::new(body);
        if let Some(old) = old {
            self.go_on(&project.path, number, &old, &body);
        }
        let kept = (
            project.modified,
            Arc::clone(&project.files),
            Arc::clone(&body),
        );
        self.walks.bodies.insert(at, kept);
        Some(body)
    }

    /// The step the user is on was ticked by an agent meanwhile: the frame
    /// goes to the next open one.
    fn go_on(&mut self, project: &Path, number: u32, old: &Body, new: &Body) {
        let Some(walk) = self.walks.memory.walk(project, number) else {
            return;
        };
        let Some(key) = walk.on.clone() else {
            return;
        };
        let in_old = |body: &Body, stands: Stand| {
            let mut steps = body.steps();
            steps.any(|step| step.key == key && progress::stand(step, Some(walk)) == stands)
        };
        if in_old(old, Stand::Open) && in_old(new, Stand::Agent) {
            let next = progress::next_open(new, walk, &key).map(|step| step.key.clone());
            self.walks.memory.walk_mut(project, number).on = next;
            self.walks.changed(project, number);
        }
    }

    pub fn walk(&self, project: &Path, number: u32) -> Option<&Walk> {
        self.walks.memory.walk(project, number)
    }

    /// Says it about a step and, after `Done` or `Wrong`, goes on to the
    /// next open step after it (else the first open one).
    pub fn say(&mut self, project: &Project, number: u32, key: &str, say: Say, now: u64) {
        let Some(body) = self.body(project, number) else {
            return;
        };
        let Some(step) = body.steps().find(|step| step.key == key).cloned() else {
            return;
        };
        self.walks.last_box = None;
        let walk = self.walks.memory.walk_mut(&project.path, number);
        let set = walk.say(&body, key, say, now);
        self.walks.changed(&project.path, number);
        let Some(on) = set else {
            return;
        };
        if step.ticked.is_none() {
            self.walks.last_box = Some(Ticked::NoBox);
            return;
        }
        let at = (project.file.clone(), number);
        if let Some((_, _, body)) = self.walks.bodies.get_mut(&at) {
            with_box(body, key, on);
        }
        if self.walks.store().is_some() {
            self.walks.push(Job::Box {
                file: project.file.clone(),
                task: number,
                step,
                on,
            });
        }
    }

    /// Puts the frame on a step.
    pub fn stand_on(&mut self, project: &Path, number: u32, key: &str) {
        let walk = self.walks.memory.walk_mut(project, number);
        if walk.on.as_deref() != Some(key) {
            walk.on = Some(key.to_string());
            self.walks.changed(project, number);
        }
    }

    /// Picks an option; the picked one is cleared.
    pub fn choose(&mut self, project: &Path, number: u32, choice: &str, now: u64) {
        let walk = self.walks.memory.walk_mut(project, number);
        walk.choose(choice, now);
        self.walks.changed(project, number);
    }

    /// The report was copied.
    pub fn reported(&mut self, project: &Path, number: u32, now: u64) {
        self.walks.memory.walk_mut(project, number).reported = Some(now);
        self.walks.changed(project, number);
    }

    /// The task to continue in this project.
    pub fn continues(&mut self, project: &Project) -> Option<u32> {
        let begun: Vec<u32> = project
            .tasks
            .iter()
            .map(|task| task.number)
            .filter(|number| {
                let walk = self.walk(&project.path, *number);
                walk.is_some_and(|walk| walk.last > 0 && walk.reported.is_none())
            })
            .collect();
        let open: Vec<(u32, Body)> = begun
            .into_iter()
            .filter_map(|number| Some((number, Body::clone(&*self.body(project, number)?))))
            .collect();
        progress::to_continue(&self.walks.memory, &project.path, &open)
    }

    /// Reads the task files again at the next frame.
    pub fn read_now(&mut self) {
        self.asked = None;
    }

    /// Whether a read runs now, to turn the update icon.
    pub fn reading(&self) -> bool {
        self.busy.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests;
