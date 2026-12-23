//! What the rows and the page of the projects say.

use deck_engine::spaces::{Doing, Space};

use crate::core::app::app;

pub const BETA: &str = "beta";
pub const NEEDS_ANSWER: &str = "Needs your answer";
pub const WAITS: &str = "It waits for your answer. The question is in the Claude app.";
pub const OPEN_THREAD: &str = "Open the thread in the Claude app";
pub const OPEN_PROJECT: &str = "Open the project in the Claude app";
pub const PROJECT: &str = "Project";
pub const THREADS: &str = "Threads";
pub const STATE: &str = "State";
const UNREADABLE: &str = "Fleet cannot read Claude Projects now";
const NONE: &str = "No projects yet. Open one in the Claude app.";

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

pub fn unreadable() -> String {
    app().list_words(UNREADABLE).to_string()
}

pub fn none() -> String {
    NONE.to_string()
}

fn counted(count: u64, one: &str) -> String {
    match count {
        1 => format!("1 {one}"),
        n => format!("{n} {one}s"),
    }
}

/// "as of 8 minutes ago": how old the app's copy is.
pub fn as_of(at: u64, now: u64) -> String {
    let age = now.saturating_sub(at);
    let age = match age {
        ..MINUTE => "less than a minute".to_string(),
        MINUTE..HOUR => counted(age / MINUTE, "minute"),
        HOUR..DAY => counted(age / HOUR, "hour"),
        _ => counted(age / DAY, "day"),
    };
    format!("as of {age} ago")
}

pub fn state(doing: Doing) -> &'static str {
    match doing {
        Doing::Asks => "Asks you",
        Doing::Works => "Working",
        Doing::Idle => "Idle",
    }
}

/// The line of text under a thread's name. The copy does not say what a
/// waiting thread needs.
pub fn thread(doing: Doing) -> &'static str {
    match doing {
        Doing::Asks => NEEDS_ANSWER,
        other => state(other),
    }
}

/// "1 asks you, 1 works".
pub fn threads(space: &Space) -> String {
    let count = |doing: Doing| {
        let all = space.threads.iter();
        all.filter(|thread| thread.doing == doing).count()
    };
    let mut parts = Vec::new();
    match count(Doing::Asks) {
        0 => {}
        1 => parts.push("1 asks you".to_string()),
        n => parts.push(format!("{n} ask you")),
    }
    match count(Doing::Works) {
        0 => {}
        1 => parts.push("1 works".to_string()),
        n => parts.push(format!("{n} work")),
    }
    if parts.is_empty() {
        return "None is active".to_string();
    }
    parts.join(", ")
}

/// "2 projects", the header's count while the group is folded.
pub fn projects(count: usize) -> String {
    counted(count as u64, "project")
}
