//! The words of the page Roadmap.

use deck_engine::time::{civil_from_days, day_number, MONTHS};

use crate::core::clock;

use super::super::page;
use super::goal::{Goal, State};
use super::text::When;

pub const ROADMAP: &str = "Roadmap";
pub const ROADMAP_TIP: &str = "Roadmap (Ctrl+4)";
pub const NO_GOAL_TIP: &str = "Roadmap (Ctrl+4) \u{b7} no goal now";
pub const READING: &str = "Reading the roadmap\u{2026}";
pub const BOARD: &str = "Open the board";
pub const FILE: &str = "Open the file";
pub const GOAL: &str = "Goal now";
pub const NO_GOAL_NOW: &str = "No goal now";
const NO_PLAN: &str = "This project has no goal plan yet.";
pub const PLAN: &str = "Plan a goal";
/// What an agent takes as "make the next goal plan with me".
pub const PLAN_COMMAND: &str = "/roadmap-plan-next-goal";
pub const PLAN_TIP: &str = "Copy /roadmap-plan-next-goal for the agent and open the chat";
pub const PLAN_COPIED: &str = "Copied. Press Ctrl+V in the chat.";
pub const STAGE_NOW: &str = "Stage now";
pub const ALSO_NOW: &str = "Also now:";
pub const TASKS_DONE: &str = "tasks done";
pub const WAITS: &str = "waits for you";
pub const WAIT: &str = "wait for you";
pub const HERE: &str = "You are here";
pub const STAGES: &str = "Stages";
pub const LATER: &str = "Later";
pub const YOU_PICKED: &str = "the stage you picked";
pub const YOU_ARE: &str = "the stage you are at";
pub const NO_POINTS: &str = "This stage has no points in the file.";
pub const WORK: &str = "Work now";
pub const LANES: [&str; 4] = ["Ready", "In work", "Waits for you", "Done this week"];
pub const NO_STAGES: &str = "Fleet cannot read the stages in docs/roadmap.md.";
pub const NO_GOAL: &str = "Fleet cannot read the goal plan.";
pub const NO_QUEUE: &str = "Fleet cannot read the agents' tasks in docs/agents-tasks-queue.md.";
pub const NO_LOG: &str = "Fleet cannot read the finished tasks in docs/agents-tasks-log.";
pub const ODD_STATE: &str = "Fleet cannot read the state of 1 task in the queue.";

/// The same for more than one.
pub fn odd_states(count: usize) -> String {
    match count {
        1 => ODD_STATE.to_string(),
        count => format!("Fleet cannot read the state of {count} tasks in the queue."),
    }
}

/// The day and the minute of a moment on this PC.
pub fn local(at: u64) -> When {
    match clock::local((at / 1000) as i64) {
        Some(time) => When {
            day: day_number(i32::from(time.year), time.month.into(), time.day.into()),
            minute: Some(time.hour * 60 + time.minute),
        },
        None => When {
            day: (at / 86_400_000) as i32,
            minute: None,
        },
    }
}

/// "17 Dec", with the year when it is another one.
fn date(day: i32, today: i32) -> String {
    let (year, month, date) = civil_from_days(day.into());
    let month = MONTHS.get(month.saturating_sub(1) as usize).copied();
    let words = format!("{date} {}", month.unwrap_or_default());
    if civil_from_days(today.into()).0 == year {
        words
    } else {
        format!("{words} {year}")
    }
}

/// "2026-12", as the logs' files are named.
pub fn month(day: i32) -> String {
    let (year, month, _) = civil_from_days(day.into());
    format!("{year:04}-{month:02}")
}

fn clock_of(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// "Version 4 \u{b7} changed today at 14:20". The date is the file's own
/// "Updated:"; the time is the file's when both are of one day.
pub fn changed(version: Option<u32>, updated: Option<When>, file: When, now: When) -> String {
    let when = match updated {
        Some(updated) if updated.day != file.day => updated,
        _ => file,
    };
    let day = match now.day - when.day {
        0 => "today".to_string(),
        1 => "yesterday".to_string(),
        _ => date(when.day, now.day),
    };
    let time = when.minute.map(clock_of).filter(|_| now.day - when.day < 2);
    let time = time.map(|time| format!(" at {time}")).unwrap_or_default();
    match version {
        Some(version) => format!("Version {version} \u{b7} changed {day}{time}"),
        None => format!("Changed {day}{time}"),
    }
}

/// How long an agent holds a task: "40 min", "5 h", "3 days".
pub fn held(since: When, now: When) -> String {
    let days = now.day - since.day;
    let Some((from, to)) = since.minute.zip(now.minute) else {
        return ago(since.day, now.day);
    };
    let minutes = (i64::from(days) * 1440 + i64::from(to) - i64::from(from)).max(0);
    match minutes {
        0..60 => format!("{minutes} min"),
        60..2880 => format!("{} h", minutes / 60),
        _ => format!("{} days", minutes / 1440),
    }
}

/// "today", "yesterday", "3 days ago".
pub fn ago(day: i32, today: i32) -> String {
    match today - day {
        ..=0 => "today".to_string(),
        1 => "yesterday".to_string(),
        days => format!("{days} days ago"),
    }
}

/// "Stage 4 \u{b7} small".
pub fn ready(stage: Option<&str>, size: Option<&str>) -> String {
    let size = size.map(|size| match size {
        "XS" => "very small",
        "S" => "small",
        "M" => "medium",
        "L" => "large",
        _ => "very large",
    });
    match (stage, size) {
        (Some(stage), Some(size)) => format!("Stage {stage} \u{b7} {size}"),
        (Some(stage), None) => format!("Stage {stage}"),
        (None, Some(size)) => first_large(size),
        (None, None) => String::new(),
    }
}

/// What stands under "No goal now": the plan that waits, is paused or was
/// finished last.
pub fn resting(plan: Option<&Goal>, today: i32) -> String {
    let told = plan.and_then(|plan| Some((plan, plan.state?)));
    let Some((plan, state)) = told else {
        return NO_PLAN.to_string();
    };
    let name = if plan.name.is_empty() {
        &plan.id
    } else {
        &plan.name
    };
    let last = |word: &str, day: Option<i32>| {
        let when = day.map(|day| format!(" {}", ago(day, today)));
        format!("Last goal: {name}, {word}{}", when.unwrap_or_default())
    };
    match state {
        State::Waiting(Some(day)) => format!("Goal waits until {}: {name}", date(day, today)),
        State::Waiting(None) => format!("Goal waits: {name}"),
        State::Paused => format!("Goal paused: {name}"),
        State::Finished(day) => last("finished", day),
        State::Closed(day) => last("closed", day),
        State::Active | State::Dropped => NO_PLAN.to_string(),
    }
}

pub fn first_large(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    format!("{}{}", first.unwrap_or_default(), letters.as_str())
}

/// "about 10 min", else what kind of task it is.
pub fn own(minutes: Option<u32>, kind: Option<&str>) -> String {
    match minutes {
        Some(minutes) => format!("about {}", page::time(minutes)),
        None => first_large(kind.unwrap_or_default()),
    }
}

/// "3 of 6 stages done".
pub fn stages(done: usize, all: usize) -> String {
    let stages = if all == 1 { "stage" } else { "stages" };
    format!("{done} of {all} {stages} done")
}

fn points(count: usize) -> String {
    match count {
        1 => "1 point".to_string(),
        count => format!("{count} points"),
    }
}

/// "2 of 4 points".
pub fn through(met: usize, all: usize) -> String {
    format!("{met} of {}", points(all))
}

/// "Next \u{b7} 3 points", "Planned \u{b7} 1 of 3 points".
pub fn ahead(word: &str, met: usize, all: usize) -> String {
    match (met, all) {
        (_, 0) => word.to_string(),
        (0, all) => format!("{word} \u{b7} {}", points(all)),
        (met, all) => format!("{word} \u{b7} {}", through(met, all)),
    }
}

/// "Done 4/4", or only "Done" when the file ticks no point.
pub fn done(met: usize, all: usize) -> String {
    match met {
        0 => "Done".to_string(),
        met => format!("Done {met}/{all}"),
    }
}

/// "Stage 4: Orders from the site".
pub fn stage(id: &str, name: &str) -> String {
    format!("Stage {id}: {name}")
}

/// "waits for you: task 12".
pub fn waits(number: u32) -> String {
    format!("{WAITS}: task {number}")
}

pub fn more(count: usize) -> String {
    format!("{count} more")
}
