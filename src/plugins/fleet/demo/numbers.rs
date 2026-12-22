//! The invented numbers of the page about one chat: its plan, its tokens
//! and its days, and the summary the Stats tab counts. Each chat gets its
//! own from its place in the table.

use std::collections::HashMap;
use std::sync::Arc;

use deck_engine::agent::session::{Day, SessionBook, SessionStats, Step, StepState, Stretch};
use deck_engine::agent::tokens::{ChatUse, ModelUse, Snapshot, Span, Tokens};
use deck_engine::chats::ChatId;

use crate::core::{claude_usage, clock};

use super::chats::{Does, Row, HAIKU, HOUR, OPUS, ROWS, SONNET};

const MINUTE: u64 = HOUR / 60;
const DAY: u64 = 24 * HOUR;

/// The chat whose file is "read for the first time" as long as it is
/// looked at.
pub const COUNTING: &str = "agent:demo:geo";
/// The chat of an agent that keeps no plan, in a project with no tasks.
pub const EMPTY: &str = "agent:demo:rss";

pub struct Book;

impl SessionBook for Book {
    fn look(&self, _session: &str) {}

    fn latest(&self, session: &str) -> Option<Arc<SessionStats>> {
        let (at, row) = ROWS
            .iter()
            .enumerate()
            .find(|(_, row)| ChatId::from(row.id).id() == session)?;
        Some(Arc::new(stats(at, row, clock::now_ms())))
    }
}

/// What the page of a chat shows at `now`.
pub fn stats(at: usize, row: &Row, now: u64) -> SessionStats {
    if row.id == COUNTING {
        return SessionStats {
            counting: true,
            ..SessionStats::default()
        };
    }
    let cost = 40.0 + 1_040.0 / (at + 1) as f64;
    SessionStats {
        counting: false,
        missing: false,
        started_ms: Some(now.saturating_sub(40 * DAY + at as u64 * DAY)),
        messages_today: 14 - at as u32,
        compactions: (at % 4) as u32,
        all_time: Tokens {
            read: 1_240_000_000 / (at as u64 + 1),
            ..Tokens::default()
        },
        all_time_cost: cost,
        models: vec![
            (OPUS.to_string(), cost * 0.82),
            (SONNET.to_string(), cost * 0.14),
            (HAIKU.to_string(), cost * 0.04),
        ],
        subagents_cost: cost * 0.23,
        other_model: false,
        plan: plan(row),
        days: days(at as u64, now),
        answer_ms: Some(20 * MINUTE),
    }
}

fn plan(row: &Row) -> Option<Vec<Step>> {
    let texts: &[&str] = match row.does {
        Does::Asks => &[
            "Read how the forecast is stored now",
            "List what each storage costs to run",
            "Measure ten thousand forecasts in each",
            "Write down what a restart loses",
            "Compare the three on one page",
            "Choose the storage with you",
            "Move the cache to it",
            "Update the runbook",
            "Remove the old files",
        ],
        Does::Works(_) | Does::WantsOk => &[
            "Find why the test fails one time in ten",
            "Give the cache a clock the test can set",
            "Run it a thousand times",
            "Take the retry out",
        ],
        _ => return None,
    };
    // The step under way is a bit past the middle.
    let now = texts.len() * 5 / 9;
    let step = |(at, text): (usize, &&str)| Step {
        text: text.to_string(),
        state: match at.cmp(&now) {
            std::cmp::Ordering::Less => StepState::Done,
            std::cmp::Ordering::Equal => StepState::Now,
            std::cmp::Ordering::Greater => StepState::Next,
        },
    };
    Some(texts.iter().enumerate().map(step).collect())
}

/// When the chat worked and waited on each day, in minutes from 08:00.
const HOURS: [&[(u64, u64, bool)]; 7] = [
    &[(60, 110, true), (110, 118, false), (118, 193, true)],
    &[(20, 110, true), (110, 140, false), (340, 440, true)],
    &[
        (0, 120, true),
        (120, 132, false),
        (132, 192, true),
        (342, 442, true),
        (442, 482, false),
    ],
    &[(240, 390, true), (390, 405, false)],
    &[(90, 255, true), (255, 280, false), (280, 430, true)],
    &[
        (0, 110, true),
        (110, 124, false),
        (124, 254, true),
        (374, 409, false),
        (409, 469, true),
    ],
    &[
        (0, 70, true),
        (70, 80, false),
        (80, 140, true),
        (140, 161, false),
        (261, 336, true),
        (336, 356, false),
        (356, 401, true),
    ],
];

fn days(at: u64, now: u64) -> Vec<Day> {
    let today = claude_usage::local_slot(now).0;
    let local = clock::local((now / 1000) as i64);
    let since_midnight = local.map_or(0, |time| {
        u64::from(time.hour) * HOUR + u64::from(time.minute) * MINUTE
    });
    let midnight = now - now % MINUTE - since_midnight;
    let day = |(back, line): (u64, &&[(u64, u64, bool)])| {
        // Today's line ends now, whatever the time is.
        let start = if back == 0 {
            now.saturating_sub((405 + at * 3) * MINUTE).max(midnight)
        } else {
            midnight - back * DAY + 8 * HOUR + at * 11 * MINUTE
        };
        let end = if back == 0 { now } else { start + DAY };
        let stretch = |&(from, to, worked): &(u64, u64, bool)| Stretch {
            from_ms: (start + from * MINUTE).min(end),
            to_ms: (start + to * MINUTE).min(end),
            worked,
        };
        let stretches: Vec<Stretch> = line.iter().map(stretch).collect();
        let sum = |worked: bool| {
            let of_kind = stretches.iter().filter(|s| s.worked == worked);
            of_kind.map(|s| s.to_ms - s.from_ms).sum()
        };
        Day {
            day: today - back as i32,
            worked_ms: sum(true),
            waited_ms: sum(false),
            stretches,
        }
    };
    let backs = (0..HOURS.len() as u64).rev();
    backs.zip(&HOURS).map(day).collect()
}

/// The tokens of today and of 7 days, and the chat of each session.
pub fn usage(now: u64) -> (Snapshot, HashMap<String, String>) {
    let span = |tokens: u64, dollars: f64| {
        let part = |at: usize| 1.0 / (at + 1) as f64;
        let chats: Vec<ChatUse> = ROWS
            .iter()
            .enumerate()
            .map(|(at, row)| ChatUse {
                session: ChatId::from(row.id).id().to_string(),
                folder: row.project.to_string(),
                tokens: Tokens {
                    read: (tokens as f64 * part(at)) as u64,
                    ..Tokens::default()
                },
                weight: dollars * part(at),
                subagent_weight: dollars * part(at) * 0.2,
                models: vec![(row.model.to_string(), dollars * part(at))],
                ..ChatUse::default()
            })
            .collect();
        let weight = chats.iter().map(|chat| chat.weight).sum();
        let models = [(OPUS, 0.82), (SONNET, 0.14), (HAIKU, 0.04)];
        Span {
            models: models
                .iter()
                .map(|(model, part)| ModelUse {
                    model: model.to_string(),
                    weight: weight * part,
                    known: true,
                    ..ModelUse::default()
                })
                .collect(),
            weight,
            chats,
            ..Span::default()
        }
    };
    let snapshot = Snapshot {
        today: claude_usage::local_slot(now).0,
        today_span: span(120_000_000, 110.0),
        week: span(804_000_000, 723.0),
        counting: None,
    };
    let sessions = ROWS
        .iter()
        .map(|row| (ChatId::from(row.id).id().to_string(), row.id.to_string()));
    (snapshot, sessions.collect())
}
