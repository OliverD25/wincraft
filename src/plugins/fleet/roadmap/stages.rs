//! Reading `docs/roadmap.md` (the projects-roadmap format of the user's
//! Claude config) into its tracks and stages. Pure: text in, data out.
//!
//! Real files differ, so a stage is known by what it has, not by one form:
//! - `## Stage 4: Name`, `## Stage T1: Name` at any level of heading;
//! - `#### K8: Name`, `### K2 Name (now)`, `## K0 Name — done 2026-12-01`:
//!   an id alone counts when it, or another heading of the same letters and
//!   level, says a status, in its `Status:` line or in the heading.
//!
//! The points of a stage are the list under `Done when:`; with no such list,
//! its check boxes. A point is met with `[x]` or a check mark before it.
//! A status that is none of the known words is kept as it is written: the
//! page then shows those words, and no guess.

use std::collections::BTreeMap;

use super::forms::{
    board, done_when, first_words, goal_line, id, ids, is_finished, known, name_of, tail,
    track_name, without_proof,
};
use super::goal::State;
use super::text::{self, date, fields, heading, indent, item, plain, When};

/// More stages than this are not a roadmap.
pub const MOST: usize = 300;
/// The points of a stage that are kept; all are counted.
const POINTS: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Done,
    Current,
    Planned,
    Draft,
    Dropped,
    /// Other words of the file; empty when it says nothing.
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    pub words: String,
    pub met: bool,
    /// The user's tasks it names.
    pub tasks: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    /// "4", "T1" or "PL5b".
    pub id: String,
    pub name: String,
    pub status: Status,
    pub goal: Option<String>,
    pub delivered: Option<String>,
    pub points: Vec<Point>,
    pub met: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Track {
    /// None for the stages of a roadmap with one track.
    pub name: Option<String>,
    /// In the order of the work: done, now, then what comes.
    pub stages: Vec<Stage>,
}

/// A goal plan of the roadmap's own list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoalLine {
    pub id: String,
    pub words: String,
    /// The name of its file in `docs/goal-plans`.
    pub file: Option<String>,
    pub state: State,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roadmap {
    pub tracks: Vec<Track>,
    pub board: Option<String>,
    pub updated: Option<When>,
    /// The goal plan that the list calls active.
    pub goal: Option<GoalLine>,
    /// Those that rest.
    pub rests: Vec<GoalLine>,
}

impl Roadmap {
    pub fn stages(&self) -> impl Iterator<Item = &Stage> {
        self.tracks.iter().flat_map(|track| &track.stages)
    }
}

/// A stage while it is read.
struct Block {
    stage: Stage,
    level: usize,
    letters: String,
    /// "Stage" stands in the heading, or a status was found.
    sure: bool,
    /// The words of the heading's end, should it be no stage without them.
    tail: Option<(String, String)>,
    group: Group,
    finished: bool,
    list: Option<List>,
    boxes: Vec<(usize, Point)>,
    /// Its `Status:` line was read.
    said: bool,
    /// The day its status names.
    day: Option<i32>,
    /// A point that stands right after "Done when:".
    inline: Option<Point>,
    text: Text,
    blank: bool,
}

/// The list under "Done when:": how far its items are moved, and how far
/// what opened it was.
struct List {
    items: Option<usize>,
    opened: Option<usize>,
}

/// The text a line without a name goes on with.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Text {
    None,
    Goal,
    Delivered,
    Point,
    Box,
    Inline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Group {
    Track(usize),
    /// Outside of the tracks, under this heading.
    Under(Option<String>),
}

#[derive(Default)]
struct Reader {
    tracks: Vec<String>,
    track: Option<(usize, usize)>,
    above: Vec<(usize, String)>,
    /// The level of the heading "Finished stages" while it goes on.
    finished: Option<usize>,
    blocks: Vec<Block>,
    open: Option<Block>,
    out: Roadmap,
    /// The stages that the line "Current stage:" names.
    current: Vec<String>,
    goals: bool,
}

/// The roadmap a text holds. With no stage it is empty; the page then says
/// that it cannot be read.
pub fn read(text: &str) -> Roadmap {
    let mut reader = Reader::default();
    for (_, line) in text::lines(text) {
        if reader.blocks.len() > MOST {
            return Roadmap::default();
        }
        match heading(line) {
            Some((level, words)) => reader.heading(level, words),
            None => reader.line(line),
        }
    }
    reader.close();
    reader.finish()
}

impl Reader {
    fn heading(&mut self, level: usize, words: &str) {
        self.goals = false;
        self.above.retain(|(above, _)| *above < level);
        let block = track_name(words)
            .is_none()
            .then(|| self.block(level, words))
            .flatten();
        let under = self.open.as_ref().map(|open| (open.level, open.sure));
        if let Some((open, sure)) = under {
            let is_part = block.as_ref().is_none_or(|new| sure && !new.sure);
            if level > open && is_part {
                self.part(words);
                return;
            }
        }
        self.close();
        if let Some(block) = block {
            self.open = Some(block);
            return;
        }
        if self.track.is_some_and(|(_, track)| level <= track) {
            self.track = None;
        }
        if self.finished.is_none_or(|section| level <= section) {
            self.finished = is_finished(words).then_some(level);
        }
        if let Some(name) = track_name(words) {
            self.track = Some((self.tracks.len(), level));
            self.tracks.push(name);
        }
        self.goals = plain(words).eq_ignore_ascii_case("goal plans");
        self.above.push((level, plain(words)));
    }

    /// A heading inside a stage's block: only "Done when" means something.
    fn part(&mut self, words: &str) {
        let Some(open) = &mut self.open else {
            return;
        };
        open.text = Text::None;
        open.list = done_when(words).map(|_| List {
            items: None,
            opened: None,
        });
    }

    fn block(&self, level: usize, words: &str) -> Option<Block> {
        let words = plain(words);
        let named = words
            .strip_prefix("Stage ")
            .or_else(|| words.strip_prefix("stage "));
        let (id, rest) = id(named.unwrap_or(&words))?;
        let (gap, name) = name_of(rest)?;
        if named.is_none() && id.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let tail = tail(name);
        let known = tail.as_ref().and_then(|(_, said)| known(said));
        let sure = named.is_some() && (gap || known.is_some());
        let (name, status) = match (&tail, known) {
            (Some((name, _)), Some(status)) => (name.clone(), Some(status)),
            _ => (name.to_string(), None),
        };
        let finished = self.finished.is_some_and(|section| level >= section);
        let group = match self.track {
            Some((at, _)) => Group::Track(at),
            None => {
                let mut above = self.above.iter().rev();
                let near = above.find(|(level, words)| *level > 1 && !is_finished(words));
                Group::Under(near.map(|(_, words)| words.clone()))
            }
        };
        let day = tail.as_ref().and_then(|(_, said)| date(said));
        Some(Block {
            day: day.map(|(when, _)| when.day),
            letters: id.chars().take_while(char::is_ascii_uppercase).collect(),
            sure: sure || status.is_some(),
            tail: tail.filter(|_| status.is_none()),
            stage: Stage {
                id: id.to_string(),
                name,
                status: status.unwrap_or(Status::Other(String::new())),
                goal: None,
                delivered: None,
                points: Vec::new(),
                met: 0,
                total: 0,
            },
            level,
            group,
            finished,
            list: None,
            boxes: Vec::new(),
            said: false,
            inline: None,
            text: Text::None,
            blank: false,
        })
    }

    fn close(&mut self) {
        if let Some(mut block) = self.open.take() {
            block.settle();
            self.blocks.push(block);
        }
    }

    fn line(&mut self, line: &str) {
        if let Some(open) = &mut self.open {
            return open.line(line);
        }
        if self.goals {
            match goal_line(line) {
                Some(line) if line.state != State::Active => {
                    if self.out.rests.len() < MOST {
                        self.out.rests.push(line);
                    }
                }
                Some(line) if self.out.goal.is_none() => self.out.goal = Some(line),
                _ => {}
            }
            return;
        }
        for (name, value) in fields(line) {
            match name.as_str() {
                "board" if self.out.board.is_none() => self.out.board = board(value),
                "updated" if self.out.updated.is_none() => {
                    self.out.updated = date(value).map(|(when, _)| when);
                }
                "current stage" | "current stages" if self.current.is_empty() => {
                    self.current = ids(value);
                }
                _ => {}
            }
        }
    }

    fn finish(mut self) -> Roadmap {
        // An id alone is a stage when one of its kind has a status.
        let sure: Vec<(usize, String)> = self
            .blocks
            .iter()
            .filter(|block| block.sure)
            .map(|block| (block.level, block.letters.clone()))
            .collect();
        let kind = |block: &Block| sure.contains(&(block.level, block.letters.clone()));
        self.blocks.retain(|block| block.sure || kind(block));
        for block in &mut self.blocks {
            if let (Status::Other(said), Some((name, tail))) =
                (&mut block.stage.status, block.tail.take())
            {
                if said.is_empty() && !block.sure {
                    *said = first_words(&tail);
                    block.stage.name = name;
                }
            }
        }
        self.name_current();
        let mut out = std::mem::take(&mut self.out);
        out.tracks = self.grouped();
        out
    }

    /// The stages the head line names are the current ones, when no stage
    /// says so itself.
    fn name_current(&mut self) {
        let mut all = self.blocks.iter();
        if all.any(|block| block.stage.status == Status::Current) {
            return;
        }
        for id in &self.current {
            let mut all = self.blocks.iter_mut();
            let named = all.find(|block| block.stage.id == *id);
            if let Some(block) = named {
                if !matches!(block.stage.status, Status::Done | Status::Dropped) {
                    block.stage.status = Status::Current;
                }
            }
        }
    }

    /// The stages by track. A finished one stands at the end of the file, so
    /// its letters say the track: the one that has most of them.
    fn grouped(self) -> Vec<Track> {
        let Self { tracks, blocks, .. } = self;
        let mut letters: BTreeMap<(String, usize), usize> = BTreeMap::new();
        for block in blocks.iter().filter(|block| !block.finished) {
            if let (Group::Track(at), false) = (&block.group, block.letters.is_empty()) {
                *letters.entry((block.letters.clone(), *at)).or_default() += 1;
            }
        }
        let mut groups: Vec<(Group, Vec<Block>, Vec<Block>)> = Vec::new();
        for mut block in blocks {
            if block.finished {
                let own = letters.iter().filter(|((own, _), _)| *own == block.letters);
                if let Some(((_, at), _)) = own.rev().max_by_key(|(_, count)| **count) {
                    block.group = Group::Track(*at);
                }
            }
            let at = groups.iter().position(|(group, ..)| *group == block.group);
            let at = at.unwrap_or_else(|| {
                groups.push((block.group.clone(), Vec::new(), Vec::new()));
                groups.len() - 1
            });
            let known = |blocks: &[Block]| blocks.iter().any(|b| b.stage.id == block.stage.id);
            if known(&groups[at].1) || known(&groups[at].2) {
                continue;
            }
            if block.finished {
                groups[at].1.push(block);
            } else {
                groups[at].2.push(block);
            }
        }
        let track = |(group, finished, open): (Group, Vec<Block>, Vec<Block>)| {
            // The newest stands first in the finished ones, so they are
            // turned round; the days are better, when all have one.
            let mut all: Vec<Block> = finished.into_iter().rev().chain(open).collect();
            let is_done = |block: &&Block| block.stage.status == Status::Done;
            let dated = all.iter().filter(is_done).all(|block| block.day.is_some());
            all.sort_by_key(|block| match block.stage.status {
                Status::Done => (0, block.day.filter(|_| dated)),
                Status::Current => (1, None),
                _ => (2, None),
            });
            let stages = all.into_iter().map(|block| block.stage).collect();
            let name = match group {
                Group::Track(at) => tracks.get(at).cloned(),
                Group::Under(name) => name,
            };
            Track { name, stages }
        };
        groups.into_iter().map(track).collect()
    }
}

impl Block {
    fn line(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            self.blank = true;
            return;
        }
        let blank = std::mem::take(&mut self.blank);
        let far = indent(line);
        let listed = item(trimmed);
        let words = listed.unwrap_or(trimmed);
        let boxed = text::mark(words).filter(|_| listed.is_some());
        if boxed.is_none() {
            if let Some(rest) = done_when(words) {
                self.list = Some(List {
                    items: None,
                    opened: listed.map(|_| far),
                });
                let alone = !rest.is_empty() && !rest.ends_with(':');
                self.text = if alone { Text::Inline } else { Text::None };
                if let Some(before) = self.inline.take() {
                    self.add(before);
                }
                self.inline = alone.then(|| point(false, rest));
                return;
            }
        }
        if let Some(words) = listed {
            return self.item(words, boxed, far);
        }
        let inside = self.list.as_ref().and_then(|list| list.items);
        let goes_on = self.text != Text::None && !blank || inside.is_some_and(|at| far > at);
        let named = fields(line);
        if goes_on && (named.is_empty() || inside.is_some_and(|at| far > at)) {
            return self.more(trimmed);
        }
        self.list = None;
        self.text = Text::None;
        for (name, value) in named {
            self.field(&name, value);
        }
    }

    fn item(&mut self, words: &str, boxed: Option<(bool, &str)>, far: usize) {
        self.text = Text::None;
        let (met, words) = boxed.unwrap_or((false, words));
        if boxed.is_some() {
            let least = self.boxes.first().map_or(far, |(far, _)| *far);
            if far <= least {
                self.boxes.push((far, point(met, words)));
                self.text = Text::Box;
            }
        }
        let Some(list) = &mut self.list else {
            return;
        };
        let first = list.opened.is_none_or(|opened| far > opened);
        match list.items {
            None if first => list.items = Some(far),
            Some(at) if far > at + 1 => {
                // A part of the point above it.
                self.text = Text::None;
                return;
            }
            Some(at) if far + 1 >= at => {}
            _ => {
                self.list = None;
                return;
            }
        }
        self.inline = None;
        self.add(point(met, words));
        self.text = Text::Point;
    }

    fn add(&mut self, point: Point) {
        self.stage.total += 1;
        self.stage.met += usize::from(point.met);
        if self.stage.points.len() < POINTS {
            self.stage.points.push(point);
        }
    }

    fn more(&mut self, words: &str) {
        let more = |have: &mut String| {
            if have.len() < 600 {
                have.push(' ');
                have.push_str(&plain(words));
            }
        };
        match self.text {
            Text::Goal => self.stage.goal.iter_mut().for_each(more),
            Text::Delivered => self.stage.delivered.iter_mut().for_each(more),
            Text::Point => {
                if self.stage.total == self.stage.points.len() {
                    let last = self.stage.points.last_mut();
                    last.map(|point| &mut point.words)
                        .into_iter()
                        .for_each(more);
                }
            }
            Text::Box => {
                let last = self.boxes.last_mut();
                last.map(|(_, point)| &mut point.words)
                    .into_iter()
                    .for_each(more);
            }
            Text::Inline => {
                let last = self.inline.as_mut();
                last.map(|point| &mut point.words)
                    .into_iter()
                    .for_each(more);
            }
            Text::None => {}
        }
    }

    fn field(&mut self, name: &str, value: &str) {
        let words = plain(value);
        match name {
            "status" if !self.said => {
                self.said = true;
                self.sure = true;
                self.tail = None;
                self.day = date(&words).map(|(when, _)| when.day).or(self.day);
                self.stage.status =
                    known(&words).unwrap_or_else(|| Status::Other(first_words(&words)));
            }
            "goal" if self.stage.goal.is_none() && !words.is_empty() => {
                self.stage.goal = Some(words);
                self.text = Text::Goal;
            }
            "delivered" if self.stage.delivered.is_none() && !words.is_empty() => {
                self.stage.delivered = Some(words);
                self.text = Text::Delivered;
            }
            _ => {}
        }
    }

    fn settle(&mut self) {
        if let Some(point) = self.inline.take() {
            self.add(point);
        }
        if self.stage.total == 0 {
            let least = self.boxes.iter().map(|(far, _)| *far).min();
            for (far, point) in std::mem::take(&mut self.boxes) {
                if Some(far) == least {
                    self.add(point);
                }
            }
        }
        for point in &mut self.stage.points {
            point.tasks = text::tasks_named(&point.words);
            point.words = without_proof(&point.words);
        }
    }
}

fn point(met: bool, words: &str) -> Point {
    Point {
        words: plain(words),
        met,
        tasks: Vec::new(),
    }
}
