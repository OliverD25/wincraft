//! What the page says, worked out without drawing from what was read and
//! from the user's own tasks.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use super::queue::{Done, State, Task};
use super::read::{Loaded, Part, LOGS, QUEUE, WEEK};
use super::stages::{Point, Stage, Status, Track};
use super::text::When;
use super::words;
use super::Act;

/// The tasks a column shows; the rest are "6 more".
pub const SHOWN: usize = 4;

/// An open task of the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserTask {
    pub number: u32,
    pub title: String,
    pub minutes: Option<u32>,
    pub kind: Option<String>,
    pub ready: bool,
}

/// How a stage's card looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Done,
    Now,
    /// The stage that comes next, and every planned one.
    Next,
    Later,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub id: String,
    pub name: String,
    pub goal: Option<String>,
    pub kind: Kind,
    /// "Done 4/4", "2 of 4 points", "Next \u{b7} 3 points", "Later".
    pub foot: String,
    pub met: usize,
    /// The pieces of its bar; 0 for no bar.
    pub total: usize,
    pub delivered: Option<String>,
    pub points: Vec<PointRow>,
    /// The points that are not in `points`.
    pub more: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointRow {
    pub words: String,
    pub met: bool,
    /// The user's open task it waits for.
    pub waits: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub note: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub name: String,
    pub words: Option<String>,
    pub done: Option<(u32, u32)>,
    pub waits: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub code: String,
    pub words: String,
    pub note: String,
    pub act: Act,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ready,
    Work,
    Waits,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    pub name: &'static str,
    pub tone: Tone,
    pub count: usize,
    pub items: Vec<Item>,
    /// What "6 more" opens.
    pub more: Option<Act>,
}

/// A part that cannot be read: its sentence, and the file to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub words: String,
    pub file: PathBuf,
    pub line: usize,
}

#[derive(Debug, PartialEq)]
pub struct View {
    pub head: String,
    pub board: Option<String>,
    pub file: PathBuf,
    pub goal: Option<Goal>,
    /// The line under "No goal now", when it is known that no plan is
    /// active.
    pub idle: Option<String>,
    pub no_goal: Option<Unread>,
    pub rows: Vec<Row>,
    pub no_stages: Option<Unread>,
    pub lanes: Vec<Lane>,
    pub no_work: Vec<Unread>,
}

/// A stage of now with its track.
pub type Now<'a> = (usize, &'a Card);

impl View {
    /// The stages of now in the order of the file, by their track. The one
    /// the user picked comes first, when it is one of them.
    pub fn now(&self, picked: Option<(usize, &str)>) -> Vec<Now<'_>> {
        let rows = self.rows.iter().enumerate();
        let cards = rows.flat_map(|(at, row)| row.cards.iter().map(move |card| (at, card)));
        let mut all: Vec<_> = cards.filter(|(_, card)| card.kind == Kind::Now).collect();
        let is = |(track, card): &(usize, &Card)| picked == Some((*track, &card.id));
        if let Some(at) = all.iter().position(is) {
            all[..=at].rotate_right(1);
        }
        all
    }

    /// The stage the user picked, else the first one of now.
    pub fn shown(&self, picked: Option<(usize, &str)>) -> Option<(usize, &Card, bool)> {
        let is = |(track, id): (usize, &str)| {
            let row = self.rows.get(track)?;
            let card = row.cards.iter().find(|card| card.id == id)?;
            Some((track, card, true))
        };
        picked.and_then(is).or_else(|| {
            let mut rows = self.rows.iter().enumerate();
            rows.find_map(|(at, row)| {
                let card = row.cards.iter().find(|card| card.kind == Kind::Now)?;
                Some((at, card, false))
            })
        })
    }
}

pub fn build(loaded: &Loaded, users: &Option<Vec<UserTask>>, now: u64) -> View {
    let own = users.as_deref().unwrap_or_default();
    let today = words::local(now);
    let roadmap = loaded.roadmap.get();
    let queue = loaded.queue.get().map(|queue| &queue.tasks[..]);
    let changed = loaded.modified.duration_since(UNIX_EPOCH);
    let changed = words::local(changed.map_or(0, |at| at.as_millis() as u64));
    let copy = copy_of(&loaded.file);
    let mut no_work = Vec::new();
    let lanes = lanes(loaded, users.as_deref(), today, &mut no_work);
    View {
        head: words::changed(
            loaded.version,
            roadmap.and_then(|roadmap| roadmap.updated),
            changed,
            today,
        ),
        board: roadmap.and_then(|roadmap| roadmap.board.clone()),
        file: loaded.file.clone(),
        goal: loaded.goal.get().map(|goal| Goal {
            name: goal.name.clone(),
            words: goal.words.as_deref().map(words::first_large),
            done: goal.done,
            waits: goal.waits.iter().filter(|n| is_open(own, **n)).count(),
        }),
        idle: (loaded.has_goal() == Some(false))
            .then(|| words::resting(loaded.rests.as_ref(), today.day)),
        no_goal: matches!(loaded.goal, Part::Unread).then(|| Unread {
            words: words::NO_GOAL.to_string(),
            file: loaded.file.clone(),
            line: 1,
        }),
        rows: roadmap.map_or_else(Vec::new, |roadmap| {
            let row = |track| row(track, queue.unwrap_or_default(), own);
            let rows = roadmap.tracks.iter().map(row);
            rows.filter(|row| !row.cards.is_empty()).collect()
        }),
        no_stages: matches!(loaded.roadmap, Part::Unread).then(|| Unread {
            words: words::NO_STAGES.to_string(),
            file: loaded.file.clone(),
            line: 1,
        }),
        lanes,
        no_work: no_work
            .into_iter()
            .map(|(words, file, line)| Unread {
                words,
                file: copy.join(file),
                line,
            })
            .collect(),
    }
}

/// The folder a "docs\\roadmap.md" is in.
fn copy_of(file: &Path) -> PathBuf {
    let up = file.parent().and_then(Path::parent);
    up.unwrap_or(file).to_path_buf()
}

fn is_open(users: &[UserTask], number: u32) -> bool {
    users.iter().any(|task| task.number == number)
}

fn row(track: &Track, queue: &[Task], users: &[UserTask]) -> Row {
    let on_map = || {
        let all = track.stages.iter();
        all.filter(|stage| stage.status != Status::Dropped)
    };
    let done = on_map().filter(|s| s.status == Status::Done).count();
    let opens = |stage: &&Stage| !matches!(stage.status, Status::Done | Status::Current);
    let next = on_map().find(opens).map(|stage| &stage.id);
    let cards: Vec<Card> = on_map()
        .map(|stage| card(stage, next == Some(&stage.id), queue, users))
        .collect();
    Row {
        name: track.name.clone().unwrap_or(words::STAGES.to_string()),
        note: words::stages(done, cards.len()),
        cards,
    }
}

fn card(stage: &Stage, is_next: bool, queue: &[Task], users: &[UserTask]) -> Card {
    let (met, total) = (stage.met, stage.total);
    let (kind, foot) = match &stage.status {
        Status::Done => (Kind::Done, words::done(met, total)),
        Status::Current if total == 0 => (Kind::Now, String::new()),
        Status::Current => (Kind::Now, words::through(met, total)),
        Status::Other(said) if !said.is_empty() => (
            Kind::Next,
            words::ahead(&words::first_large(said), met, total),
        ),
        _ if is_next => (Kind::Next, words::ahead("Next", met, total)),
        Status::Planned => (Kind::Next, words::ahead("Planned", met, total)),
        _ => (Kind::Later, words::LATER.to_string()),
    };
    let row = |point: &Point| PointRow {
        words: point.words.clone(),
        met: point.met,
        waits: waits(stage, point, queue, users).filter(|_| !point.met),
    };
    Card {
        id: stage.id.clone(),
        name: stage.name.clone(),
        goal: stage.goal.as_deref().map(words::first_large),
        kind,
        foot,
        met,
        total: match kind {
            Kind::Now => total,
            Kind::Done if met > 0 => total,
            _ => 0,
        },
        delivered: stage.delivered.clone(),
        points: stage.points.iter().map(row).collect(),
        more: total - stage.points.len(),
    }
}

/// The open task of the user that a point waits for: the one it names, or
/// the one an agents' task for this point waits for.
fn waits(stage: &Stage, point: &Point, queue: &[Task], users: &[UserTask]) -> Option<u32> {
    let named = point.tasks.iter().copied();
    let same = |task: &&Task| {
        let words = task.point.as_deref().unwrap_or_default();
        let start = |a: &str, b: &str| a.len() > 11 && b.starts_with(a);
        task.stage.as_ref() == Some(&stage.id)
            && (start(words, &point.words) || start(&point.words, words))
    };
    let queued = queue
        .iter()
        .filter(same)
        .filter_map(|task| match task.state {
            State::User(number) => number,
            _ => None,
        });
    named.chain(queued).find(|number| is_open(users, *number))
}

type Odd = (String, PathBuf, usize);

fn lanes(loaded: &Loaded, users: Option<&[UserTask]>, now: When, odd: &mut Vec<Odd>) -> Vec<Lane> {
    let copy = copy_of(&loaded.file);
    let queue_file = copy.join(QUEUE);
    let mut lanes = Vec::new();
    match &loaded.queue {
        Part::Missing => {}
        Part::Unread => odd.push((words::NO_QUEUE.to_string(), QUEUE.into(), 1)),
        Part::Is(queue) => {
            let unread = |task: &&Task| task.state == State::Unread;
            let strange = queue.tasks.iter().filter(unread).count();
            if let Some(first) = queue.tasks.iter().find(unread) {
                odd.push((words::odd_states(strange), QUEUE.into(), first.line));
            }
            lanes.extend(of_agents(&queue.tasks, &queue_file, now));
        }
    }
    if let Some(users) = users {
        let ready = || users.iter().filter(|task| task.ready);
        let item = |task: &UserTask| Item {
            code: task.number.to_string(),
            words: task.title.clone(),
            note: words::own(task.minutes, task.kind.as_deref()),
            act: Act::Task(task.number),
        };
        let count = ready().count();
        lanes.push(Lane {
            name: words::LANES[2],
            tone: Tone::Waits,
            count,
            items: ready().take(SHOWN).map(item).collect(),
            more: (count > SHOWN).then_some(Act::Tasks),
        });
    }
    if let Part::Unread = loaded.logs {
        let file = Path::new(LOGS).join(format!("{}.md", words::month(now.day)));
        odd.push((words::NO_LOG.to_string(), file, 1));
    }
    lanes.extend(finished(loaded, &queue_file, now));
    lanes
}

fn of_agents(tasks: &[Task], file: &Path, now: When) -> [Lane; 2] {
    let lane = |name, tone, of: fn(&State) -> bool| {
        let all: Vec<&Task> = tasks.iter().filter(|task| of(&task.state)).collect();
        let item = |task: &&Task| Item {
            code: task.id.clone(),
            words: task.name.clone(),
            note: match &task.state {
                State::Held(by, since) => {
                    let since = since.map(|since| words::held(since, now));
                    let parts = [Some(words::first_large(by)), since];
                    let parts: Vec<String> = parts.into_iter().flatten().collect();
                    let said = parts.iter().filter(|part| !part.is_empty());
                    said.cloned().collect::<Vec<_>>().join(" \u{b7} ")
                }
                _ => words::ready(task.stage.as_deref(), task.size.as_deref()),
            },
            act: Act::File(file.to_path_buf(), task.line),
        };
        Lane {
            name,
            tone,
            count: all.len(),
            items: all.iter().take(SHOWN).map(item).collect(),
            more: all
                .get(SHOWN)
                .map(|task| Act::File(file.to_path_buf(), task.line)),
        }
    };
    [
        lane(words::LANES[0], Tone::Ready, |s| *s == State::Ready),
        lane(words::LANES[1], Tone::Work, |s| {
            matches!(s, State::Held(..))
        }),
    ]
}

/// The tasks that were finished this week: the log's, and those of the
/// queue's own list that the log does not have.
fn finished(loaded: &Loaded, queue_file: &Path, now: When) -> Option<Lane> {
    let logs = loaded.logs.get();
    let queue = loaded.queue.get().map(|queue| &queue.done[..]);
    if logs.is_none() && queue.is_none_or(<[Done]>::is_empty) {
        return None;
    }
    let mut all: Vec<(&Done, &Path)> = Vec::new();
    let logged = logs.into_iter().flatten();
    for (log, file) in logged {
        all.extend(log.done.iter().map(|done| (done, file.as_path())));
    }
    let has_log = !all.is_empty();
    for done in queue.unwrap_or_default() {
        let known = done.id.is_none() && has_log
            || done.id.is_some() && all.iter().any(|(own, _)| own.id == done.id);
        if !known {
            all.push((done, queue_file));
        }
    }
    all.retain(|(done, _)| (0..WEEK).contains(&(now.day - done.when.day)));
    // The newest first; of one time, the one that stands last in its file.
    all.sort_by_key(|(done, _)| std::cmp::Reverse((done.when, done.line)));
    let item = |(done, file): &(&Done, &Path)| Item {
        code: done.id.clone().unwrap_or_default(),
        words: done.name.clone(),
        note: words::ago(done.when.day, now.day),
        act: Act::File(file.to_path_buf(), done.line),
    };
    Some(Lane {
        name: words::LANES[3],
        tone: Tone::Done,
        count: all.len(),
        items: all.iter().take(SHOWN).map(item).collect(),
        more: all
            .get(SHOWN)
            .map(|(done, file)| Act::File(file.to_path_buf(), done.line)),
    })
}
