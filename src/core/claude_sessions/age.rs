//! How old a chat is: the age buckets, the time texts and the clock.

use std::sync::OnceLock;
use std::time::Instant;

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// How old a chat is, by the time since its last activity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    /// Under 1 hour: the picture as always.
    Fresh,
    /// 1 hour to the cold time (1 day in `of`): the picture at 85 %.
    Cooling,
    /// The cold time to 2 days after it: the picture at 60 %, a light blue
    /// tint.
    Cold,
    /// 2 days after the cold time or more: the picture at 40 %, a
    /// snowflake.
    Frozen,
}

impl Age {
    /// The age with a cold time of 1 day, as WindowDeck shows it.
    pub fn of(elapsed_ms: u64) -> Age {
        Age::of_with(elapsed_ms, DAY)
    }

    /// The age when a chat turns cold after `cold_ms` (ClaudeDeck's "Cold
    /// after" setting): Fresh under 1 hour, Cooling until `cold_ms`, Cold
    /// for 2 days from then, Frozen after that.
    pub fn of_with(elapsed_ms: u64, cold_ms: u64) -> Age {
        match elapsed_ms {
            ms if ms < HOUR => Age::Fresh,
            ms if ms < cold_ms => Age::Cooling,
            ms if ms < cold_ms.saturating_add(2 * DAY) => Age::Cold,
            _ => Age::Frozen,
        }
    }

    /// The picture's opacity.
    pub fn picture_opacity(self) -> f32 {
        match self {
            Age::Fresh => 1.0,
            Age::Cooling => 0.85,
            Age::Cold => 0.6,
            Age::Frozen => 0.4,
        }
    }

    /// Idle for the cold time or more: WindowDeck's "Cold" counter and its
    /// Board's Cold column, and ClaudeDeck's Cold chats.
    pub fn is_cold(self) -> bool {
        matches!(self, Age::Cold | Age::Frozen)
    }
}

/// The age under a card's title: "now", "12 min", "5 h", "1 day", "2 days".
pub fn age_text(elapsed_ms: u64) -> String {
    if elapsed_ms < MINUTE {
        "now".to_string()
    } else {
        span_text(elapsed_ms)
    }
}

/// How long a status has lasted, for the chip: "40 s", "4 min", "2 h",
/// "1 day".
pub fn duration_text(elapsed_ms: u64) -> String {
    if elapsed_ms < MINUTE {
        format!("{} s", elapsed_ms / 1000)
    } else {
        span_text(elapsed_ms)
    }
}

fn span_text(elapsed_ms: u64) -> String {
    match elapsed_ms {
        ms if ms < HOUR => format!("{} min", ms / MINUTE),
        ms if ms < DAY => format!("{} h", ms / HOUR),
        ms if ms < 2 * DAY => "1 day".to_string(),
        ms => format!("{} days", ms / DAY),
    }
}

pub use crate::core::clock::now_ms;

/// An `Instant` as Unix milliseconds, always the same number for the same
/// `Instant`: ClaudeDeck knows a question by this time, so a number that
/// moved by 1 ms between two looks showed its card again. The clock is read
/// once, because "now minus how long ago" rounds twice and moves.
pub fn instant_ms(at: Instant) -> u64 {
    static CLOCK: OnceLock<(Instant, u64)> = OnceLock::new();
    let (then, ms) = *CLOCK.get_or_init(|| (Instant::now(), now_ms()));
    match at.checked_duration_since(then) {
        Some(after) => ms + after.as_millis() as u64,
        None => ms.saturating_sub(then.duration_since(at).as_millis() as u64),
    }
}
