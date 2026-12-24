//! Finding a project's roadmap and reading it and the files beside it. Runs
//! on a short thread, never on the drawing one. A file is read and parsed
//! again only when its time or its length changed; one that is being
//! written keeps what it said before.
//!
//! The copy that is read is the main folder's or a worktree's, as for the
//! task list: the roadmap with the newest "Updated:" date, then the queue
//! with the newest one, then the file that changed last. All files come from
//! that one copy.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crate::core::clock;

use super::super::tasks::read::{repo_root, worktrees};
use super::goal::{self, Goal};
use super::plans::{self, Plan};
use super::queue::{self, Log, Queue};
use super::stages::{self, Roadmap};
use super::text::{self, date, heading, When};

pub const FILE: &str = "docs\\roadmap.md";
pub const QUEUE: &str = "docs\\agents-tasks-queue.md";
const HISTORY: &str = "docs\\roadmap-history.md";
pub const LOGS: &str = "docs\\agents-tasks-log";
const GOALS: &str = "docs\\goal-plans";
/// A larger file is not read; the page says so.
pub const LARGEST: u64 = 4 * 1024 * 1024;
/// A file younger than this can still be written.
const SETTLES: Duration = Duration::from_millis(1500);
/// The copies are compared again after this.
const COPY_EVERY: Duration = Duration::from_secs(30);
/// The newest goal plans that are read.
const PLANS: usize = 40;
const HEAD_LINES: usize = 20;
/// The projects whose files are kept.
const KEPT: usize = 6;
/// "This week" is today and the six days before it.
pub const WEEK: i32 = 7;

/// A part of the page: a file that is not there leaves it out, one that
/// cannot be read has a sentence in its place.
#[derive(Clone, Debug, PartialEq)]
pub enum Part<T> {
    Missing,
    Unread,
    Is(T),
}

impl<T> Part<T> {
    pub fn get(&self) -> Option<&T> {
        match self {
            Part::Is(part) => Some(part),
            _ => None,
        }
    }
}

/// All that was read of one project.
#[derive(Debug)]
pub struct Loaded {
    pub file: PathBuf,
    /// When the roadmap's file changed.
    pub modified: SystemTime,
    pub roadmap: Part<Arc<Roadmap>>,
    /// "10" of the history's newest "v10".
    pub version: Option<u32>,
    /// The active goal plan. Missing: no plan is active.
    pub goal: Part<Goal>,
    /// With no active one, the plan that rests and is told instead.
    pub rests: Option<Goal>,
    pub queue: Part<Arc<Queue>>,
    /// The logs of the months of this week, with their files.
    pub logs: Part<Vec<(Arc<Log>, PathBuf)>>,
}

impl Loaded {
    /// Whether a goal plan is active; None when that cannot be read.
    pub fn has_goal(&self) -> Option<bool> {
        knows_goal(&self.roadmap, &self.goal)
    }
}

fn knows_goal(roadmap: &Part<Arc<Roadmap>>, goal: &Part<Goal>) -> Option<bool> {
    match (goal, roadmap) {
        (Part::Is(_), _) => Some(true),
        // Without the roadmap's own list nobody knows.
        (Part::Missing, Part::Is(_)) => Some(false),
        _ => None,
    }
}

/// What tells one state of a file from another.
type Stamp = (SystemTime, u64);

#[derive(Clone)]
enum Parsed {
    Roadmap(Arc<Roadmap>),
    Goal(Arc<Goal>),
    Queue(Arc<Queue>),
    Log(Arc<Log>),
    Version(Option<u32>),
}

struct Kept {
    stamp: Stamp,
    /// None: it could not be read.
    parsed: Option<Parsed>,
    /// It was gone at the last look: a file that is replaced is, for a
    /// moment.
    gone: bool,
}

#[derive(Default)]
struct Project {
    copy: Option<(PathBuf, Instant)>,
    files: HashMap<PathBuf, Kept>,
    loaded: Option<Arc<Loaded>>,
    /// A light look read something that `loaded` does not have yet.
    behind: bool,
    used: u64,
}

/// What is kept between two reads.
#[derive(Default)]
pub struct Cache {
    projects: HashMap<PathBuf, Project>,
    turn: u64,
    /// How many files were parsed, for the tests.
    pub parsed: usize,
}

/// The answer to one look.
pub struct Found {
    /// The project has a roadmap.
    pub has: bool,
    /// None when only `has` was asked for.
    pub loaded: Option<Arc<Loaded>>,
    /// A file is being written: look again soon.
    pub soon: bool,
}

/// The answer to a light look.
pub struct Light {
    pub has: bool,
    /// As `Loaded::has_goal`.
    pub goal: Option<bool>,
}

/// The project of a chat's folder, as the task list finds it.
pub fn home_of(folder: &Path) -> PathBuf {
    repo_root(folder).unwrap_or_else(|| folder.to_path_buf())
}

impl Cache {
    fn project(&mut self, home: &Path) -> &mut Project {
        self.turn += 1;
        let project = self.projects.entry(home.to_path_buf()).or_default();
        project.used = self.turn;
        project
    }

    /// Lets go of the project that was not looked at for longest.
    fn trim(&mut self) {
        if self.projects.len() > KEPT {
            let all = self.projects.iter();
            let oldest = all.min_by_key(|(_, project)| project.used);
            if let Some(oldest) = oldest.map(|(home, _)| home.clone()) {
                self.projects.remove(&oldest);
            }
        }
    }
}

impl Project {
    /// The folder to read, compared with the other copies now and then.
    fn copy(&self, home: &Path) -> Option<PathBuf> {
        let fresh = |(_, at): &&(PathBuf, Instant)| at.elapsed() < COPY_EVERY;
        match self.copy.as_ref().filter(fresh) {
            Some((copy, _)) => Some(copy.clone()),
            None => best_copy(home),
        }
    }

    fn look(&mut self, now: SystemTime) -> Look<'_> {
        Look {
            changed: self.loaded.is_none() || self.behind,
            files: &mut self.files,
            now,
            soon: false,
            parsed: 0,
        }
    }
}

/// Whether the project has a roadmap, in its main folder or a worktree, and
/// whether one of its goal plans is active. Reads only those files, and only
/// what changed.
pub fn light(home: &Path, cache: &mut Cache, now: SystemTime) -> Light {
    let project = cache.project(home);
    let mut parsed = 0;
    let mut light = Light {
        has: false,
        goal: None,
    };
    // Once more when the copy is gone, for example with its worktree.
    for _ in 0..2 {
        let Some(copy) = project.copy(home) else {
            break;
        };
        let mut look = project.look(now);
        look.changed = false;
        let mut seen = Vec::new();
        let roadmap = look.roadmap(&copy, &mut seen);
        if let Some(roadmap) = roadmap {
            let plans = look.plans(&copy, &mut seen);
            let goal = plans::active(roadmap.get().map(|roadmap| &**roadmap), &plans);
            light = Light {
                has: true,
                goal: knows_goal(&roadmap, &goal),
            };
        }
        let changed = look.changed;
        parsed += look.parsed;
        project.behind |= changed;
        if light.has {
            break;
        }
        project.copy = None;
    }
    cache.parsed += parsed;
    cache.trim();
    light
}

/// Reads what changed. `now` is the time of this look.
pub fn read(home: &Path, cache: &mut Cache, now: SystemTime) -> Found {
    let project = cache.project(home);
    let Some(copy) = project.copy(home) else {
        let had = project.loaded.take();
        project.copy = None;
        // Once more what it said: the file may only be replaced now.
        return Found {
            has: had.is_some(),
            soon: had.is_some(),
            loaded: had,
        };
    };
    if project
        .copy
        .as_ref()
        .is_none_or(|(known, _)| *known != copy)
    {
        project.copy = Some((copy.clone(), Instant::now()));
    }
    let mut look = project.look(now);
    let loaded = look.all(&copy);
    let (changed, soon, parsed) = (look.changed, look.soon, look.parsed);
    project.behind = false;
    match loaded {
        Some(loaded) if changed => project.loaded = Some(Arc::new(loaded)),
        Some(_) => {}
        None => {
            // The copy is gone, for example with its worktree.
            project.copy = None;
            project.loaded = None;
        }
    }
    let loaded = project.loaded.clone();
    cache.parsed += parsed;
    cache.trim();
    Found {
        has: loaded.is_some(),
        soon: soon || loaded.is_none(),
        loaded,
    }
}

struct Look<'a> {
    files: &'a mut HashMap<PathBuf, Kept>,
    now: SystemTime,
    changed: bool,
    soon: bool,
    parsed: usize,
}

impl Look<'_> {
    /// None when the roadmap is gone.
    fn roadmap(&mut self, copy: &Path, seen: &mut Vec<PathBuf>) -> Option<Part<Arc<Roadmap>>> {
        let roadmap = self.file(&copy.join(FILE), seen, |text| {
            Parsed::Roadmap(Arc::new(stages::read(text)))
        });
        Some(match roadmap {
            Part::Missing => return None,
            Part::Is(Parsed::Roadmap(roadmap)) if roadmap.stages().next().is_some() => {
                Part::Is(roadmap)
            }
            _ => Part::Unread,
        })
    }

    /// Every file of a copy; None when its roadmap is gone.
    fn all(&mut self, copy: &Path) -> Option<Loaded> {
        let mut seen = Vec::new();
        let file = copy.join(FILE);
        let roadmap = self.roadmap(copy, &mut seen)?;
        let modified = self.files.get(&file).map(|kept| kept.stamp.0);
        let history = self.file(&copy.join(HISTORY), &mut seen, |text| {
            Parsed::Version(newest_version(text))
        });
        let version = match history {
            Part::Is(Parsed::Version(version)) => version,
            _ => None,
        };
        let queue = self.file(&copy.join(QUEUE), &mut seen, |text| {
            Parsed::Queue(Arc::new(queue::read(text)))
        });
        let queue = match queue {
            Part::Missing => Part::Missing,
            Part::Is(Parsed::Queue(queue)) if queue.known => Part::Is(queue),
            _ => Part::Unread,
        };
        let plans = self.plans(copy, &mut seen);
        let own = roadmap.get().map(|roadmap| &**roadmap);
        let (goal, rests) = (plans::active(own, &plans), plans::resting(own, &plans));
        let logs = self.logs(copy, &mut seen);
        let before = self.files.len();
        self.files.retain(|file, _| seen.contains(file));
        self.changed |= self.files.len() != before;
        Some(Loaded {
            file,
            modified: modified.unwrap_or(self.now),
            roadmap,
            version,
            goal,
            rests,
            queue,
            logs,
        })
    }

    /// The newest goal plans, the newest first.
    fn plans(&mut self, copy: &Path, seen: &mut Vec<PathBuf>) -> Vec<Plan> {
        let folder = std::fs::read_dir(copy.join(GOALS)).into_iter();
        let files = folder.flatten().flatten().map(|entry| entry.path());
        let is_plan = |file: &PathBuf| file.extension().is_some_and(|kind| kind == "md");
        let mut files: Vec<PathBuf> = files.filter(is_plan).collect();
        files.sort();
        let mut plans = Vec::new();
        for file in files.into_iter().rev().take(PLANS) {
            let goal = self.file(&file, seen, |text| Parsed::Goal(Arc::new(goal::read(text))));
            let goal = match goal {
                Part::Is(Parsed::Goal(goal)) => Some(goal),
                Part::Missing => continue,
                _ => None,
            };
            let name = file.file_name().unwrap_or_default();
            plans.push(Plan {
                file: name.to_string_lossy().into_owned(),
                goal,
            });
        }
        plans
    }

    fn logs(&mut self, copy: &Path, seen: &mut Vec<PathBuf>) -> Part<Vec<(Arc<Log>, PathBuf)>> {
        let folder = copy.join(LOGS);
        if !folder.is_dir() {
            return Part::Missing;
        }
        let mut logs = Vec::new();
        let mut unread = false;
        for month in months(self.now) {
            let file = folder.join(format!("{month}.md"));
            match self.file(&file, seen, |text| Parsed::Log(Arc::new(queue::log(text)))) {
                Part::Is(Parsed::Log(log)) => logs.push((log, file)),
                Part::Missing => {}
                _ => unread = true,
            }
        }
        let silent = |(log, _): &(Arc<Log>, PathBuf)| log.done.is_empty() && log.undated > 0;
        if unread || logs.iter().any(silent) {
            return Part::Unread;
        }
        Part::Is(logs)
    }

    /// A file's contents, parsed again only when it changed.
    fn file(
        &mut self,
        file: &Path,
        seen: &mut Vec<PathBuf>,
        parse: impl FnOnce(&str) -> Parsed,
    ) -> Part<Parsed> {
        seen.push(file.to_path_buf());
        let kept = self.files.get_mut(file);
        let last = |kept: &Kept| match &kept.parsed {
            Some(parsed) => Part::Is(parsed.clone()),
            None => Part::Unread,
        };
        let stamp = match stamp_of(file) {
            Ok(stamp) => stamp,
            Err(gone) => {
                let Some(kept) = kept else {
                    return if gone { Part::Missing } else { Part::Unread };
                };
                if gone && kept.gone {
                    self.files.remove(file);
                    self.changed = true;
                    return Part::Missing;
                }
                kept.gone = gone;
                self.soon = true;
                return last(kept);
            }
        };
        if let Some(kept) = kept {
            kept.gone = false;
            if kept.stamp == stamp {
                return last(kept);
            }
            let age = self.now.duration_since(stamp.0);
            if kept.parsed.is_some() && age.is_ok_and(|age| age < SETTLES) {
                self.soon = true;
                return last(kept);
            }
        }
        let parsed = if stamp.1 > LARGEST {
            None
        } else {
            std::fs::read(file)
                .ok()
                .map(|bytes| parse(&String::from_utf8_lossy(&bytes)))
        };
        // Written while it was read: what was read may be half of it.
        let whole = stamp_of(file).is_ok_and(|after| after == stamp);
        if !whole {
            self.soon = true;
            if let Some(kept) = self.files.get(file).filter(|kept| kept.parsed.is_some()) {
                return last(kept);
            }
        }
        self.parsed += 1;
        self.changed = true;
        let stamp = if whole { stamp } else { (stamp.0, u64::MAX) };
        let kept = Kept {
            stamp,
            parsed,
            gone: false,
        };
        let part = last(&kept);
        self.files.insert(file.to_path_buf(), kept);
        part
    }
}

/// A file's time and length. Err: whether it is not there at all.
fn stamp_of(file: &Path) -> Result<Stamp, bool> {
    let gone = |err: std::io::Error| err.kind() == std::io::ErrorKind::NotFound;
    let data = std::fs::metadata(file).map_err(gone)?;
    Ok((data.modified().map_err(gone)?, data.len()))
}

/// The folder of the copy to read: the main one or a worktree.
fn best_copy(home: &Path) -> Option<PathBuf> {
    let has = |copy: &PathBuf| copy.join(FILE).is_file();
    let copies = std::iter::once(home.to_path_buf()).chain(worktrees(home));
    let mut copies: Vec<PathBuf> = copies.filter(has).collect();
    if copies.len() > 1 {
        copies.sort_by_cached_key(|copy| {
            let changed = |file: &str| stamp_of(&copy.join(file)).ok().map(|(at, _)| at);
            let last = changed(FILE).max(changed(QUEUE));
            (updated(&copy.join(FILE)), updated(&copy.join(QUEUE)), last)
        });
    }
    copies.pop()
}

/// The "Updated" date of a file's first lines.
fn updated(file: &Path) -> Option<When> {
    let file = std::fs::File::open(file).ok()?;
    let lines = BufReader::new(file).lines().take(HEAD_LINES);
    lines.map_while(Result::ok).find_map(|line| {
        let named = line.trim().to_lowercase().starts_with("updated");
        date(&line).filter(|_| named).map(|(when, _)| when)
    })
}

/// The newest "## v10" of the roadmap's history.
fn newest_version(text: &str) -> Option<u32> {
    let version = |(_, line)| {
        let (_, words) = heading(line)?;
        let digits = words.strip_prefix(['v', 'V'])?;
        let end = digits.bytes().take_while(u8::is_ascii_digit).count();
        digits[..end].parse::<u32>().ok()
    };
    text::lines(text).filter_map(version).max()
}

/// The months, "2026-12", of today and the week before it, newest first.
fn months(now: SystemTime) -> Vec<String> {
    let month = |back: u64| {
        let at = now.checked_sub(Duration::from_secs(back * 86_400))?;
        clock::local_iso(at).get(..7).map(str::to_string)
    };
    let mut all: Vec<String> = [0, WEEK as u64 - 1].into_iter().filter_map(month).collect();
    all.dedup();
    all
}

/// The parts as text, for the pictures and the tests.
#[cfg(test)]
pub struct Texts<'a> {
    pub roadmap: &'a str,
    pub version: Option<u32>,
    pub goal: Option<&'a str>,
    pub queue: Option<&'a str>,
    pub log: Option<&'a str>,
}

#[cfg(test)]
impl Loaded {
    /// As if `home` held files with these texts.
    pub fn of(home: &Path, texts: &Texts, modified: SystemTime) -> Self {
        fn part<T>(text: Option<&str>) -> Part<T> {
            text.map_or(Part::Missing, |_| Part::Unread)
        }
        let roadmap = stages::read(texts.roadmap);
        let queue = texts.queue.map(queue::read);
        let plan = |text| Plan {
            file: "plan.md".to_string(),
            goal: Some(Arc::new(goal::read(text))),
        };
        let plans: Vec<Plan> = texts.goal.map(plan).into_iter().collect();
        let log = texts.log.map(queue::log);
        let known = roadmap.stages().next().is_some();
        let own = known.then_some(&roadmap);
        Self {
            file: home.join(FILE),
            modified,
            goal: plans::active(own, &plans),
            rests: plans::resting(own, &plans),
            version: texts.version,
            roadmap: if known {
                Part::Is(Arc::new(roadmap))
            } else {
                Part::Unread
            },
            queue: match queue {
                Some(queue) if queue.known => Part::Is(Arc::new(queue)),
                _ => part(texts.queue),
            },
            logs: match log {
                Some(log) if !log.done.is_empty() || log.undated == 0 => {
                    Part::Is(vec![(Arc::new(log), home.join(LOGS).join("month.md"))])
                }
                _ => part(texts.log),
            },
        }
    }
}
