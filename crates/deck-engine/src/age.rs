//! How old a chat is: the age buckets and the time texts.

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
    /// The age with a cold time of 1 day.
    pub fn of(elapsed_ms: u64) -> Age {
        Age::of_with(elapsed_ms, DAY)
    }

    /// The age when a chat turns cold after `cold_ms` (the "Cold after"
    /// setting): Fresh under 1 hour, Cooling until `cold_ms`, Cold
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

    /// Idle for the cold time or more.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_steps_change_at_their_borders() {
        assert_eq!(Age::of(59 * MINUTE), Age::Fresh);
        assert_eq!(Age::of(HOUR), Age::Cooling);
        assert_eq!(Age::of(23 * HOUR + 59 * MINUTE), Age::Cooling);
        assert_eq!(Age::of(DAY), Age::Cold);
        assert_eq!(Age::of(3 * DAY - 1), Age::Cold);
        assert_eq!(Age::of(3 * DAY), Age::Frozen);
        assert!(!Age::Cooling.is_cold());
        assert!(Age::Cold.is_cold() && Age::Frozen.is_cold());
        assert_eq!(Age::Fresh.picture_opacity(), 1.0);
        assert_eq!(Age::Frozen.picture_opacity(), 0.4);
    }

    #[test]
    fn age_with_a_cold_time_moves_cold_and_frozen_with_it() {
        for cold in [DAY, 2 * DAY] {
            assert_eq!(Age::of_with(59 * MINUTE, cold), Age::Fresh);
            assert_eq!(Age::of_with(HOUR, cold), Age::Cooling);
            assert_eq!(Age::of_with(cold - 1, cold), Age::Cooling);
            assert_eq!(Age::of_with(cold, cold), Age::Cold);
            assert_eq!(Age::of_with(cold + 2 * DAY - 1, cold), Age::Cold);
            assert_eq!(Age::of_with(cold + 2 * DAY, cold), Age::Frozen);
        }
        assert_eq!(Age::of_with(30 * HOUR, 2 * DAY), Age::Cooling);
        assert_eq!(Age::of_with(30 * HOUR, DAY), Age::Cold);
        for elapsed in [0, HOUR, DAY, 3 * DAY - 1, 3 * DAY, 9 * DAY] {
            assert_eq!(Age::of(elapsed), Age::of_with(elapsed, DAY));
        }
    }

    #[test]
    fn age_and_duration_texts_are_short_and_plain() {
        assert_eq!(age_text(30_000), "now");
        assert_eq!(age_text(12 * MINUTE), "12 min");
        assert_eq!(age_text(59 * MINUTE + 59_000), "59 min");
        assert_eq!(age_text(5 * HOUR + 10 * MINUTE), "5 h");
        assert_eq!(age_text(DAY), "1 day");
        assert_eq!(age_text(2 * DAY + HOUR), "2 days");
        assert_eq!(duration_text(40_000), "40 s");
        assert_eq!(duration_text(4 * MINUTE), "4 min");
        assert_eq!(duration_text(0), "0 s");
    }
}
