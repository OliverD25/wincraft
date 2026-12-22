//! The words and the short numbers of the page about one chat.

use deck_engine::list::chat::Fill;

use super::super::context;

pub const STATS: &str = "Stats";
pub const PICK: &str = "Pick a chat at the left\nto see its stats here.";
pub const OPEN: &str = "Open the chat";
pub const OPEN_KEY: &str = "Enter";
pub const PLAN: &str = "The session works on";
pub const NO_PLAN: &str = "This session has no plan right now.";
pub const NOW: &str = "now";
pub const NO_TASKS: &str = "Nothing waits for you in this project.";
pub const SHOW_ALL: &str = "Show all on the Tasks tab";
pub const WAITING: &str = "waiting";
pub const CONTEXT: &str = "Context";
pub const NO_CONTEXT: &str = "Context size not known yet";
pub const TOKENS: &str = "Tokens";
pub const TODAY: &str = "Today";
pub const WEEK: &str = "7 days";
pub const ALL_TIME: &str = "All time";
pub const COUNTING: &str = "counting\u{2026}";
pub const READING: &str = "Reading this chat\u{2026}";
pub const FIRST_READ: &str =
    "Fleet reads this chat for the first time. The rest of the page is ready.";
pub const ESTIMATE: &str = "Cost at API prices, an estimate.";
pub const OTHER_MODEL: &str = "Some tokens are of a model with no known price.";
pub const ACTIVITY: &str = "Activity today";
pub const NO_ACTIVITY: &str = "Nothing yet today.";
pub const YOU_ANSWER: &str = "You answer";
pub const ABOUT: &str = "About";
pub const PROJECT: &str = "Project";
pub const AGENT: &str = "Agent";
pub const STARTED: &str = "Started";
pub const MESSAGES: &str = "Messages";
pub const NOT_KNOWN: &str = "Not known for this agent.";

/// A chat on a server: its files are there, so no page can be made of it.
pub fn elsewhere(server: &str) -> String {
    format!("This chat runs on {server}.\nIts stats are not known here.")
}

const MINUTE: u64 = 60_000;
const HOUR: u64 = 60 * MINUTE;

/// "4 h 10 min", "55 min"; minutes have two digits after an hour, so a
/// column of them lines up.
pub fn hours(ms: u64) -> String {
    let minutes = (ms + MINUTE / 2) / MINUTE;
    match minutes / 60 {
        0 => format!("{minutes} min"),
        hours => format!("{hours} h {:02} min", minutes % 60),
    }
}

/// The usual time to an answer: "after 20 min, usually".
pub fn answers(ms: u64) -> String {
    let time = match ms {
        ms if ms < MINUTE => "less than a minute".to_string(),
        ms if ms < 48 * HOUR => hours(ms),
        ms => format!("{} days", ms / (24 * HOUR)),
    };
    format!("after {time}, usually")
}

/// Tokens in three digits: "950", "34k", "9.4M", "268M", "1.24B".
pub fn tokens(n: u64) -> String {
    let short = |value: f64, unit: &str| {
        let digits = match value {
            v if v >= 99.95 => 0,
            v if v >= 9.995 => 1,
            _ => 2,
        };
        format!("{value:.digits$}{unit}")
    };
    match n {
        0..1_000 => n.to_string(),
        1_000..999_500 => format!("{}k", (n + 500) / 1_000),
        999_500..10_000_000 => format!("{:.1}M", n as f64 / 1e6),
        10_000_000..999_500_000 => short(n as f64 / 1e6, "M"),
        _ => short(n as f64 / 1e9, "B"),
    }
}

/// An estimate in whole dollars: "about $38", "about $1,080", "less than
/// $1". From a thousand on the last digit would only look exact.
pub fn money(dollars: f64) -> String {
    if dollars < 1.0 {
        return "less than $1".to_string();
    }
    let whole = if dollars < 999.5 {
        dollars.round() as u64
    } else {
        (dollars / 10.0).round() as u64 * 10
    };
    let digits = whole.to_string();
    let mut shown = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            shown.push(',');
        }
        shown.push(digit);
    }
    format!("about ${shown}")
}

/// "41.2M · about $38"; nothing used is only "0".
pub fn used(count: u64, dollars: f64) -> String {
    if count == 0 {
        return "0".to_string();
    }
    format!("{} \u{b7} {}", tokens(count), money(dollars))
}

/// "318k of 500k (64%)".
pub fn fill(fill: Fill) -> String {
    format!(
        "{} of {} ({}%)",
        context::thousands(fill.tokens),
        context::thousands(fill.limit),
        context::percent(fill)
    )
}

/// "182k left before it compacts · compacted 2 times".
pub fn left(fill: Fill, compactions: u32) -> String {
    let mut line = match fill.limit.saturating_sub(fill.tokens) {
        0 => "It compacts soon".to_string(),
        left => format!("{} left before it compacts", context::thousands(left)),
    };
    match compactions {
        0 => {}
        1 => line.push_str(" \u{b7} compacted 1 time"),
        n => line.push_str(&format!(" \u{b7} compacted {n} times")),
    }
    line
}

/// "The session works on · 5 of 9 done".
pub fn plan(done: usize, steps: usize) -> String {
    format!("{PLAN} \u{b7} {done} of {steps} done")
}

/// "Worked in 7 days · 26 h 50 min".
pub fn worked(total: &str) -> String {
    format!("Worked in 7 days \u{b7} {total}")
}

/// "Your tasks in WinCraft · 6 ready, 2 waiting".
pub fn tasks(project: &str, ready: usize, waiting: usize) -> String {
    match (ready, waiting) {
        (0, 0) => format!("Your tasks in {project}"),
        (ready, 0) => format!("Your tasks in {project} \u{b7} {ready} ready"),
        (0, waiting) => format!("Your tasks in {project} \u{b7} {waiting} waiting"),
        _ => format!("Your tasks in {project} \u{b7} {ready} ready, {waiting} waiting"),
    }
}

/// What a waiting task waits for, from its State line: "Wait: until 15
/// Feb" says "until 15 Feb".
pub fn reason(state: Option<&str>) -> String {
    let state = state.unwrap_or_default().trim();
    let after = ["waiting for", "waiting", "wait for", "wait"]
        .iter()
        .find_map(|start| {
            let head = state.get(..start.len())?;
            head.eq_ignore_ascii_case(start)
                .then(|| state[start.len()..].trim_start_matches([':', ' ']))
        });
    let reason = after.unwrap_or(state).trim_end_matches('.').trim();
    if reason.is_empty() {
        WAITING.to_string()
    } else {
        reason.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_have_three_digits() {
        let shown = [
            (0, "0"),
            (950, "950"),
            (34_400, "34k"),
            (999_499, "999k"),
            (999_500, "1.0M"),
            (9_400_000, "9.4M"),
            (41_200_000, "41.2M"),
            (268_000_000, "268M"),
            (999_600_000, "1.00B"),
            (1_240_000_000, "1.24B"),
            (31_260_000_000, "31.3B"),
        ];
        for (count, words) in shown {
            assert_eq!(tokens(count), words, "{count}");
        }
    }

    #[test]
    fn money_is_about_whole_dollars() {
        assert_eq!(money(0.004), "less than $1");
        assert_eq!(money(0.99), "less than $1");
        assert_eq!(money(1.6), "about $2");
        assert_eq!(money(38.4), "about $38");
        assert_eq!(money(999.4), "about $999");
        assert_eq!(money(1_083.2), "about $1,080");
        assert_eq!(money(1_234_567.0), "about $1,234,570");
        assert_eq!(used(0, 0.0), "0");
        assert_eq!(used(41_200_000, 38.0), "41.2M \u{b7} about $38");
        assert_eq!(used(2_100, 0.01), "2k \u{b7} less than $1");
    }

    #[test]
    fn time_reads_in_hours_and_minutes() {
        assert_eq!(hours(0), "0 min");
        assert_eq!(hours(55 * MINUTE), "55 min");
        assert_eq!(hours(2 * HOUR + 5 * MINUTE), "2 h 05 min");
        assert_eq!(hours(26 * HOUR + 50 * MINUTE), "26 h 50 min");
        assert_eq!(answers(20 * MINUTE), "after 20 min, usually");
        assert_eq!(answers(9_000), "after less than a minute, usually");
        assert_eq!(answers(72 * HOUR), "after 3 days, usually");
    }

    #[test]
    fn the_context_line_says_what_is_left() {
        let half = Fill {
            tokens: 318_000,
            limit: 500_000,
            compactions: 2,
        };
        assert_eq!(fill(half), "318k of 500k (64%)");
        assert_eq!(
            left(half, 2),
            "182k left before it compacts \u{b7} compacted 2 times"
        );
        assert_eq!(left(half, 0), "182k left before it compacts");
        let over = Fill {
            tokens: 510_000,
            ..half
        };
        assert_eq!(left(over, 1), "It compacts soon \u{b7} compacted 1 time");
    }

    #[test]
    fn a_waiting_task_says_for_what() {
        assert_eq!(reason(Some("Wait: until 15 Feb")), "until 15 Feb");
        assert_eq!(reason(Some("Waiting for the key.")), "the key");
        assert_eq!(reason(Some("wait")), "waiting");
        assert_eq!(reason(Some("Ready to test")), "Ready to test");
        assert_eq!(reason(None), "waiting");
        assert_eq!(
            reason(Some("\u{447}\u{435}\u{43a}\u{430}\u{454}")),
            "\u{447}\u{435}\u{43a}\u{430}\u{454}"
        );
    }

    #[test]
    fn the_headings_count() {
        assert_eq!(plan(5, 9), "The session works on \u{b7} 5 of 9 done");
        assert_eq!(
            tasks("A", 6, 2),
            "Your tasks in A \u{b7} 6 ready, 2 waiting"
        );
        assert_eq!(tasks("A", 0, 2), "Your tasks in A \u{b7} 2 waiting");
        assert_eq!(tasks("A", 3, 0), "Your tasks in A \u{b7} 3 ready");
        assert_eq!(tasks("A", 0, 0), "Your tasks in A");
    }
}
