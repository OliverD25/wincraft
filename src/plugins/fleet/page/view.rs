//! What the Stats page says about a chat, worked out without drawing. It
//! is built again only when something it is made of changed (`Key`), so a
//! frame of the window only draws it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use deck_engine::agent::session::{Day, SessionStats, Step, StepState};
use deck_engine::agent::tokens::{ChatUse, ModelUse, Snapshot, Span, Tokens};
use deck_engine::engine::Engine;

use crate::core::app::app;
use crate::core::{claude_usage, clock};

use super::super::labels;
use super::super::model::{group_name, Chat, Fill, Mark, NO_PROJECT};
use super::super::stats::split::{self, Hue};
use super::super::stats::view::{day_label, percent};
use super::super::tasks::hide::Hidden;
use super::super::tasks::progress::{self, Counts};
use super::super::tasks::read::Project;
use super::super::tasks::{self, TasksUi};
use super::walk;
use super::words;

const DAY_MIN: f32 = 24.0 * 60.0;
/// The days' lines start at this hour, or at an earlier one that is used.
const DAY_STARTS: u16 = 8;

/// What the page is made of.
pub struct Given<'a> {
    pub chat: &'a Chat,
    /// Whether the chat's agent reads its sessions at all.
    pub knows: bool,
    pub stats: Option<Arc<SessionStats>>,
    pub usage: Option<Arc<Snapshot>>,
    pub chat_of: &'a HashMap<String, String>,
    pub now: u64,
    /// The address of the project's Notion desk.
    pub desk: Option<String>,
}

/// What a built page depends on.
#[derive(PartialEq)]
pub struct Key {
    chat: Chat,
    knows: bool,
    stats: Option<usize>,
    usage: Option<usize>,
    projects: Option<usize>,
    hidden: Hidden,
    walked: Vec<Walked>,
    second: u64,
    desk: Option<String>,
}

/// What tells that the user went on in a task: its number, its last tick,
/// its report, and how many steps have a word of theirs.
type Walked = (u32, u64, Option<u64>, usize);

impl Given<'_> {
    pub fn key(&self, tasks: &TasksUi) -> Key {
        fn at<T>(shared: Option<&Arc<T>>) -> Option<usize> {
            shared.map(|shared| Arc::as_ptr(shared) as usize)
        }
        Key {
            chat: self.chat.clone(),
            knows: self.knows,
            stats: at(self.stats.as_ref()),
            usage: at(self.usage.as_ref()),
            projects: at(tasks.projects.as_ref()),
            hidden: tasks.hidden.clone(),
            walked: walked(self.chat, tasks),
            second: self.now / 1000,
            desk: self.desk.clone(),
        }
    }
}

fn walked(chat: &Chat, tasks: &TasksUi) -> Vec<Walked> {
    let project = chat.folder.as_deref().and_then(|at| tasks.project_of(at));
    let Some(project) = project else {
        return Vec::new();
    };
    let one = |task: &tasks::parse::Task| {
        let walk = tasks.walk(&project.path, task.number)?;
        Some((task.number, walk.last, walk.reported, walk.said.len()))
    };
    project.tasks.iter().filter_map(one).collect()
}

pub struct View {
    pub title: String,
    pub mark: Mark,
    /// "Asks you · 4 min".
    pub state: String,
    pub asks: bool,
    pub branch: Option<String>,
    /// The model's name, "Opus 5.6".
    pub model: Option<String>,
    /// The question, or the last thing the chat said.
    pub text: Option<String>,
    pub plan: Plan,
    pub tasks: Tasks,
    pub context: Context,
    pub used: Used,
    pub activity: Activity,
    pub week: Option<Week>,
    pub about: Vec<(&'static str, String)>,
    /// The address of the project's Notion desk, a checked one.
    pub desk: Option<String>,
    /// Held, so the addresses in the key stay theirs.
    _held: (Option<Arc<SessionStats>>, Option<Arc<Snapshot>>),
}

#[derive(Debug, PartialEq)]
pub enum Plan {
    Steps(Vec<Step>),
    /// Words instead of the steps.
    Words(&'static str),
}

#[derive(Debug, Default, PartialEq)]
pub struct Tasks {
    pub project: String,
    /// The project's folder; None when it has no task list.
    pub path: Option<PathBuf>,
    /// Ready first, then waiting, each in the file's order.
    pub rows: Vec<Task>,
    /// "12 min ago": when the task list changed.
    pub changed: Option<String>,
    /// The lists were not read yet.
    pub reading: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub number: u32,
    pub words: String,
    pub ready: bool,
    /// Its kind, what it waits for, or "Reported 21:52".
    pub side: String,
    /// How far the user or an agent went through its steps.
    pub begun: Option<Counts>,
    /// The user's own time for it, from the brackets of its heading.
    pub minutes: Option<u32>,
}

#[derive(Debug, PartialEq)]
pub enum Context {
    Known { fill: Fill, left: String },
    Words(&'static str),
}

#[derive(Debug, PartialEq)]
pub enum Used {
    NotKnown,
    Known {
        /// Today, 7 days and all time.
        rows: [(&'static str, String); 3],
        /// Each model family's part of the cost, biggest first.
        models: Vec<Model>,
        /// "Subagents 23%".
        subagents: Option<String>,
        other_model: bool,
    },
}

#[derive(Debug, PartialEq)]
pub struct Model {
    pub words: String,
    pub hue: Hue,
    pub part: f32,
}

/// A stretch of a line of the day, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: f32,
    pub to: f32,
    pub worked: bool,
}

#[derive(Debug, PartialEq)]
pub enum Activity {
    Words(&'static str),
    Today {
        pieces: Vec<Piece>,
        from: String,
        to: String,
        worked: String,
        waited: String,
        idle: String,
        answers: Option<String>,
    },
}

#[derive(Debug, PartialEq)]
pub struct Week {
    pub total: String,
    /// The day's name, its line and the time worked.
    pub days: Vec<(String, Vec<Piece>, String)>,
    pub hours: [String; 3],
}

pub fn build(given: &Given, tasks: &mut TasksUi, engine: &Engine) -> View {
    let Given { chat, now, .. } = *given;
    let stats = given.stats.as_deref().filter(|stats| !stats.missing);
    let knows = given.knows && !given.stats.as_ref().is_some_and(|stats| stats.missing);
    // The sums are not there before the whole file was read once.
    let read = stats.filter(|stats| !stats.counting);
    View {
        title: chat.title.clone(),
        mark: chat.mark,
        state: state_line(chat, now),
        asks: chat.mark.asks_user(),
        branch: chat.branch.clone(),
        model: model(chat, engine),
        text: said(chat),
        plan: plan(knows, stats),
        tasks: tasks_of(chat, tasks, now),
        context: context(chat, knows, read),
        used: used(given, knows, read, engine),
        activity: activity(knows, read, now),
        week: read.map(|stats| week(&stats.days, claude_usage::local_slot(now).0)),
        about: about(chat, stats, read.is_some(), now, engine),
        desk: given.desk.clone(),
        _held: (given.stats.clone(), given.usage.clone()),
    }
}

/// The question, or the last thing the chat said. Of a sub-session that
/// works it is the step it is at, as on its two rows.
fn said(chat: &Chat) -> Option<String> {
    let step = chat.parent.is_some() && chat.mark == Mark::Working;
    let (first, other) = match step {
        true => (&chat.text, &chat.full),
        false => (&chat.full, &chat.text),
    };
    first.as_ref().or(other.as_ref()).cloned()
}

fn model(chat: &Chat, engine: &Engine) -> Option<String> {
    let model = chat.model.as_deref()?;
    engine.agent(&chat.id)?;
    Some(engine.model_name(model))
}

/// "Asks you · 4 min", as the hover panel names the status.
fn state_line(chat: &Chat, now: u64) -> String {
    let status = match (chat.mark, &chat.job_on) {
        (Mark::ServerJob(_), Some(on)) => format!("job on {on}"),
        _ => labels::status_words(chat.mark).to_string(),
    };
    let mut letters = status.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    let words = format!("{}{}", first.unwrap_or_default(), letters.as_str());
    match chat.since {
        Some(_) => format!("{words} \u{b7} {}", labels::time_label(chat.since, now)),
        None => words,
    }
}

fn plan(knows: bool, stats: Option<&SessionStats>) -> Plan {
    let steps = stats.and_then(|stats| stats.plan.as_ref());
    match steps.filter(|steps| !steps.is_empty()) {
        Some(steps) => Plan::Steps(steps.clone()),
        None if !knows => Plan::Words(words::NOT_KNOWN),
        None if stats.is_none_or(|stats| stats.counting) => Plan::Words(words::READING),
        None => Plan::Words(words::NO_PLAN),
    }
}

pub fn done(steps: &[Step]) -> usize {
    steps.iter().filter(|s| s.state == StepState::Done).count()
}

fn tasks_of(chat: &Chat, tasks: &mut TasksUi, now: u64) -> Tasks {
    let folder = chat.folder.as_deref();
    let project = folder.and_then(|folder| tasks.project_of(folder)).cloned();
    let Some(project) = project else {
        return Tasks {
            project: folder.map_or_else(|| NO_PROJECT.to_string(), group_name),
            reading: tasks.projects.is_none(),
            ..Tasks::default()
        };
    };
    Tasks {
        rows: rows(&project, tasks, now),
        changed: walk::words::since(project.modified, now),
        project: project.name,
        path: Some(project.path),
        reading: false,
    }
}

/// The open tasks of a project without the hidden ones, ready first, each
/// in the chosen order.
pub fn rows(project: &Project, tasks: &mut TasksUi, now: u64) -> Vec<Task> {
    let shown = |task: &&tasks::parse::Task| !tasks.hidden.is_task_hidden(&project.path, task);
    let mut shown: Vec<&tasks::parse::Task> = project.tasks.iter().filter(shown).collect();
    tasks.order.apply(&mut shown, |task| task);
    let row = |task: &tasks::parse::Task| {
        let (title, minutes) = tasks::parse::title_and_minutes(&task.title);
        let body = tasks.body(project, task.number);
        let walk = tasks.walk(&project.path, task.number);
        let counts = body.map(|body| progress::counts(&body, walk));
        Task {
            number: task.number,
            words: format!("{}. {title}", task.number),
            ready: task.ready,
            side: match walk.and_then(|walk| walk.reported) {
                Some(at) => walk::words::reported(at, now),
                None if task.ready => task.kind.clone().unwrap_or_default(),
                None => words::reason(task.state.as_deref()),
            },
            begun: counts.filter(|counts| counts.done + counts.wrong > 0),
            minutes,
        }
    };
    let mut rows: Vec<Task> = shown.into_iter().map(row).collect();
    rows.sort_by_key(|task| !task.ready);
    rows
}

fn context(chat: &Chat, knows: bool, read: Option<&SessionStats>) -> Context {
    match chat.context {
        Some(fill) => {
            let compactions = read.map_or(0, |stats| stats.compactions);
            Context::Known {
                fill,
                left: words::left(fill, compactions.max(fill.compactions)),
            }
        }
        None if knows => Context::Words(words::NO_CONTEXT),
        None => Context::Words(words::NOT_KNOWN),
    }
}

/// What the chat used in a span; a chat can have more than one session.
fn use_of(span: &Span, chat: &Chat, chat_of: &HashMap<String, String>) -> ChatUse {
    let mut sum = ChatUse::default();
    let of_chat = |used: &&ChatUse| {
        chat_of
            .get(&used.session)
            .is_some_and(|id| id == chat.id.key())
    };
    for used in span.chats.iter().filter(of_chat) {
        sum.tokens.add(&used.tokens);
        sum.weight += used.weight;
        sum.subagent_weight += used.subagent_weight;
        sum.other_model |= used.other_model;
        for (model, weight) in &used.models {
            match sum.models.iter_mut().find(|(m, _)| m == model) {
                Some((_, all)) => *all += weight,
                None => sum.models.push((model.clone(), *weight)),
            }
        }
    }
    sum
}

fn used(given: &Given, knows: bool, read: Option<&SessionStats>, engine: &Engine) -> Used {
    let usage = given.usage.as_deref().filter(|u| u.counting.is_none());
    let of = |span: fn(&Snapshot) -> &Span| {
        usage.map(|usage| use_of(span(usage), given.chat, given.chat_of))
    };
    let (today, week) = (of(|u| &u.today_span), of(|u| &u.week));
    let counted = week.as_ref().is_some_and(|week| week.tokens.total() > 0);
    if !knows && !counted {
        return Used::NotKnown;
    }
    let words_of = |used: &Option<ChatUse>| match used {
        Some(used) => words::used(used.tokens.total(), used.weight),
        None => words::COUNTING.to_string(),
    };
    let all_time = match read {
        Some(stats) => words::used(stats.all_time.total(), stats.all_time_cost),
        None if knows => words::COUNTING.to_string(),
        None => "not known".to_string(),
    };
    let rows = [
        (words::TODAY, words_of(&today)),
        (words::WEEK, words_of(&week)),
        (words::ALL_TIME, all_time),
    ];
    let week = week.unwrap_or_default();
    let (models, whole, subagents, other_model) = match read {
        Some(stats) => (
            &stats.models,
            stats.all_time_cost,
            stats.subagents_cost,
            stats.other_model,
        ),
        None => (
            &week.models,
            week.weight,
            week.subagent_weight,
            week.other_model,
        ),
    };
    Used::Known {
        rows,
        models: families(models, engine),
        subagents: (subagents > 0.0).then(|| format!("Subagents {}", percent(subagents, whole))),
        other_model,
    }
}

/// The models by family, "Opus 82%": the versions of one model are one
/// piece, in the colour the Stats tab gives it.
fn families(models: &[(String, f64)], engine: &Engine) -> Vec<Model> {
    let mut sums: Vec<(String, ModelUse)> = Vec::new();
    for (model, weight) in models.iter().filter(|(_, weight)| *weight > 0.0) {
        let name = engine.model_name(model);
        let family = name.split(' ').next().unwrap_or(&name).to_string();
        match sums.iter_mut().find(|(known, _)| *known == family) {
            Some((_, sum)) => sum.weight += weight,
            None => {
                let first = ModelUse {
                    model: model.clone(),
                    weight: *weight,
                    tokens: Tokens::default(),
                    known: true,
                };
                sums.push((family, first));
            }
        }
    }
    sums.sort_by(|a, b| b.1.weight.total_cmp(&a.1.weight));
    let whole: f64 = sums.iter().map(|(_, sum)| sum.weight).sum();
    let span = Span {
        models: sums.iter().map(|(_, sum)| sum.clone()).collect(),
        ..Span::default()
    };
    let hues = split::hues(engine, &span);
    sums.into_iter()
        .map(|(family, sum)| Model {
            words: format!("{family} {}", percent(sum.weight, whole)),
            hue: hues
                .iter()
                .find(|(model, _)| *model == sum.model)
                .map_or(Hue::Grey, |(_, hue)| *hue),
            part: (sum.weight / whole) as f32,
        })
        .collect()
}

/// Minutes since the local midnight, and "08:00".
fn minute_of(at_ms: u64) -> (f32, String) {
    match clock::local((at_ms / 1000) as i64) {
        Some(time) => (
            f32::from(time.hour) * 60.0 + f32::from(time.minute),
            format!("{:02}:{:02}", time.hour, time.minute),
        ),
        None => (0.0, String::new()),
    }
}

fn activity(knows: bool, read: Option<&SessionStats>, now: u64) -> Activity {
    let Some(stats) = read else {
        return Activity::Words(if knows {
            app().list_label(words::FIRST_READ)
        } else {
            words::NOT_KNOWN
        });
    };
    let today = claude_usage::local_slot(now).0;
    let day = stats.days.iter().find(|day| day.day == today);
    let Some((day, first)) = day.and_then(|day| Some((day, day.stretches.first()?))) else {
        return Activity::Words(words::NO_ACTIVITY);
    };
    let start = first.from_ms;
    let end = day
        .stretches
        .iter()
        .map(|s| s.to_ms)
        .fold(now, u64::max)
        .max(start + 1);
    let whole = (end - start) as f32;
    let part = |at: u64| at.saturating_sub(start) as f32 / whole;
    let pieces = day.stretches.iter().map(|s| Piece {
        from: part(s.from_ms),
        to: part(s.to_ms),
        worked: s.worked,
    });
    Activity::Today {
        pieces: pieces.collect(),
        from: minute_of(start).1,
        to: minute_of(end).1,
        worked: format!("Worked {}", words::hours(day.worked_ms)),
        waited: format!("Waited for you {}", words::hours(day.waited_ms)),
        idle: format!(
            "Idle {}",
            words::hours((end - start).saturating_sub(day.worked_ms + day.waited_ms))
        ),
        answers: stats.answer_ms.map(words::answers),
    }
}

fn week(days: &[Day], today: i32) -> Week {
    let hour_of = |at: u64| (minute_of(at).0 / 60.0) as u16;
    let earliest = days
        .iter()
        .flat_map(|day| &day.stretches)
        .map(|s| hour_of(s.from_ms))
        .min();
    // An even hour, so the hour in the middle is a whole one.
    let start = earliest.unwrap_or(DAY_STARTS).min(DAY_STARTS) & !1;
    let first = f32::from(start) * 60.0;
    let part = |minute: f32| ((minute - first) / (DAY_MIN - first)).clamp(0.0, 1.0);
    let line = |day: &Day| {
        let pieces = day.stretches.iter().map(|s| {
            let from = minute_of(s.from_ms).0;
            Piece {
                from: part(from),
                to: part(from + s.to_ms.saturating_sub(s.from_ms) as f32 / 60_000.0),
                worked: s.worked,
            }
        });
        pieces.collect::<Vec<Piece>>()
    };
    Week {
        total: words::hours(days.iter().map(|day| day.worked_ms).sum()),
        days: days
            .iter()
            .map(|day| {
                (
                    day_label(day.day, today),
                    line(day),
                    words::hours(day.worked_ms),
                )
            })
            .collect(),
        hours: [start, start.midpoint(24), 24].map(|hour| format!("{hour:02}:00")),
    }
}

fn about(
    chat: &Chat,
    stats: Option<&SessionStats>,
    read: bool,
    now: u64,
    engine: &Engine,
) -> Vec<(&'static str, String)> {
    let joined = |first: String, second: Option<String>| match second {
        Some(second) => format!("{first} \u{b7} {second}"),
        None => first,
    };
    let folder = chat.folder.as_deref();
    let project = folder.map_or_else(|| NO_PROJECT.to_string(), group_name);
    let mut rows = vec![(words::PROJECT, project)];
    rows.extend(chat.branch.clone().map(|branch| (words::BRANCH, branch)));
    if let Some(agent) = engine.agent(&chat.id) {
        let name = agent.shown_name().to_string();
        rows.push((words::AGENT, joined(name, model(chat, engine))));
    }
    let started = stats.and_then(|stats| stats.started_ms);
    let started = started.unwrap_or(chat.created);
    let local = |at: u64| clock::local((at / 1000) as i64);
    if let (Some(then), Some(today)) = (local(started).filter(|_| started > 0), local(now)) {
        let month = deck_engine::time::MONTHS
            .get(usize::from(then.month).saturating_sub(1))
            .copied()
            .unwrap_or_default();
        let year = (then.year != today.year).then(|| format!(" {}", then.year));
        let day = format!("{} {month}{}", then.day, year.unwrap_or_default());
        rows.push((words::STARTED, day));
    }
    if let Some(stats) = stats.filter(|_| read) {
        rows.push((words::MESSAGES, format!("{} today", stats.messages_today)));
    }
    rows
}
