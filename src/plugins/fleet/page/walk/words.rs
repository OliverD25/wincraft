//! The words of the Tasks page, and how it says when something was.

use std::time::{SystemTime, UNIX_EPOCH};

use deck_engine::age::duration_text;
use deck_engine::time::{days_from_civil, LocalTime, MONTHS};

use crate::core::clock;

use super::super::super::tasks::progress::Counts;
use super::super::words::minutes as time;

pub const ALL: &str = "\u{2039} All tasks";
pub const ALL_KEY: &str = "Esc";
pub const NEXT_LINK: &str = "Next task \u{203a}";
pub const NEXT: &str = "Next task";
pub const NEXT_KEY: &str = "N";
pub const CHECK: &str = "Check with the agent";
pub const CHECK_TIP: &str =
    "Copies /my-tasks and opens the project's chat. Paste it there with Ctrl+V.";
pub const NO_CHAT_TIP: &str = "This project has no chat to open.";
pub const CONTINUE: &str = "Continue";
pub const ENTER: &str = "Enter";
pub const DONE: &str = "Done";
pub const UNDO: &str = "Take the tick back";
pub const SPACE: &str = "Space";
pub const WRONG: &str = "Looks wrong";
pub const WRONG_KEY: &str = "W";
pub const COPY: &str = "Copy";
pub const COPY_KEY: &str = "C";
pub const COPIED: &str = "Copied";
pub const OPEN: &str = "Open";
pub const OPEN_KEY: &str = "O";
pub const YOU_SEE: &str = "You see: ";
pub const YOU_WROTE: &str = "You wrote: ";
pub const DONE_WHEN: &str = "Done when: ";
pub const WHY: &str = "Why and history";
pub const RECOMMENDED: &str = "recommended";
pub const CLEAR_TIP: &str = "Click again to clear";
pub const NOTE_HINT: &str = "What did you see instead?";
pub const SAVE: &str = "Save and go on";
pub const SEND: &str = "Send the report now";
pub const SEND_ALONE: &str = "Copy the report now";
pub const SEND_KEY: &str = "Ctrl+Enter";
pub const CANCELS: &str = "Esc cancels";
pub const THROUGH: &str = "You went through every step.";
pub const PICKED: &str = "Your answer is ready.";
pub const MARKED: &str = "You marked this task as done.";
pub const REPORTS: &str =
    "Fleet copies this report and opens the chat. Press Ctrl+V and Enter there.";
pub const REPORTS_ALONE: &str =
    "Fleet copies this report. Paste it in a chat of this project with Ctrl+V.";
pub const REPORT: &str = "Copy the report and open the chat";
pub const REPORT_ALONE: &str = "Copy the report";
pub const AFTER: &str = "After it the list shows Reported at the task until an agent closes it.";
pub const MARK: &str = "Mark as done";
pub const NO_BOX: &str = "This list has no boxes, so the tick is kept in Fleet only.";
pub const MOVED: &str = "An agent changed this step, so the tick is kept in Fleet only.";
pub const FAILED: &str = "The file could not be changed, so the tick is kept in Fleet only.";
pub const REMARK_STEP: &str = "Copy this step and open the chat for a remark (R)";
pub const REMARK_TASK: &str = "Copy this task and open the chat for a remark (R)";
/// What an agent takes as "check the user's tasks".
pub const COMMAND: &str = "/my-tasks";

const MINUTE: u64 = 60_000;

/// "12 min ago", or "just now" in the first minute, so it needs no seconds.
pub fn ago(at: u64, now: u64) -> String {
    match now.saturating_sub(at) {
        ms if ms < MINUTE => "just now".to_string(),
        ms => format!("{} ago", duration_text(ms)),
    }
}

/// The age of a file; None for a time Windows does not know.
pub fn since(modified: SystemTime, now: u64) -> Option<String> {
    let at = modified.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
    (at > 0).then(|| ago(at, now))
}

/// "21:41" today, else "21 Dec".
pub fn moment(at: u64, now: u64) -> String {
    let local = |ms: u64| clock::local((ms / 1000) as i64);
    match (local(at), local(now)) {
        (Some(at), Some(now)) if days(at) == days(now) => {
            format!("{:02}:{:02}", at.hour, at.minute)
        }
        (Some(at), _) => day(at),
        _ => "earlier".to_string(),
    }
}

/// "Reported 21:52".
pub fn reported(at: u64, now: u64) -> String {
    format!("Reported {}", moment(at, now))
}

fn day(at: LocalTime) -> String {
    let month = usize::from(at.month).saturating_sub(1);
    format!("{} {}", at.day, MONTHS.get(month).copied().unwrap_or(""))
}

fn days(at: LocalTime) -> i64 {
    days_from_civil(i64::from(at.year), at.month.into(), at.day.into())
}

/// The day at the start of what an agent wrote, and what follows it.
fn written_day(words: &str) -> Option<(LocalTime, &str)> {
    let date = words.get(..10)?;
    let mut parts = date.split('-').map(str::parse::<u16>);
    let mut next = || parts.next()?.ok();
    let (year, month, day) = (next()?, next()?, next()?);
    let at = LocalTime {
        year,
        month,
        day,
        hour: 0,
        minute: 0,
    };
    ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some((at, &words[10..]))
}

/// "checked by an agent today 21:23" or "checked 3 days ago", from
/// "2026-12-22, 21:23" or "2026-12-22"; None for other words.
pub fn checked(written: &str, now: u64) -> Option<String> {
    let (at, rest) = written_day(written.trim())?;
    let today = clock::local((now / 1000) as i64)?;
    let time = rest.trim_start_matches([',', ' ']);
    let time = time.get(..5).filter(|time| time.as_bytes()[2] == b':');
    let time = time.map(|time| format!(" {time}")).unwrap_or_default();
    Some(match days(today) - days(at) {
        ..=0 => format!("checked by an agent today{time}"),
        1 => format!("checked by an agent yesterday{time}"),
        days => format!("checked {days} days ago"),
    })
}

/// Who ticked a step in the file: "by an agent, 21 Dec" from its proof.
pub fn by_agent(proof: Option<&str>) -> String {
    match proof.and_then(|proof| written_day(proof.trim())) {
        Some((at, _)) => format!("by an agent, {}", day(at)),
        None => "by an agent".to_string(),
    }
}

/// "4 of 9 done · about 3 min left", and at the end "9 of 9 · 1 looks
/// wrong". The time is the title's, for the part that is open.
pub fn progress(counts: Counts, minutes: Option<u32>) -> String {
    let through = counts.done + counts.wrong;
    let open = counts.total.saturating_sub(through);
    let wrong = match counts.wrong {
        0 => None,
        1 => Some("1 looks wrong".to_string()),
        n => Some(format!("{n} look wrong")),
    };
    let first = match (&wrong, open) {
        (Some(_), 0) => format!("{through} of {}", counts.total),
        _ => format!("{} of {} done", counts.done, counts.total),
    };
    let left = minutes.filter(|_| open > 0).map(|minutes| {
        let part = f64::from(minutes) * open as f64 / counts.total as f64;
        format!("about {} left", time((part.round() as u32).max(1)))
    });
    let parts = [Some(first), wrong, left];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(" \u{b7} ")
}

/// "You are at step 5 of 9 · last tick 14 min ago".
pub fn at_step(step: usize, total: usize, last: u64, now: u64) -> String {
    let at = format!("You are at step {step} of {total}");
    match last {
        0 => at,
        last => format!("{at} \u{b7} last tick {}", ago(last, now)),
    }
}

/// Under the report once it was copied.
pub fn was_reported(at: u64, now: u64) -> String {
    format!(
        "{}. The list shows it until an agent closes the task.",
        reported(at, now)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * MINUTE;

    #[test]
    fn an_age_needs_no_seconds() {
        assert_eq!(ago(1_000, 50_000), "just now");
        assert_eq!(ago(0, 12 * MINUTE), "12 min ago");
        assert_eq!(ago(0, 3 * DAY), "3 days ago");
        assert_eq!(since(UNIX_EPOCH, 9), None);
    }

    #[test]
    fn what_an_agent_wrote_is_said_in_days() {
        let now = 1_797_940_800_000;
        let today = clock::local(now as i64 / 1000).expect("local time");
        let written = |back: u64| {
            let at = clock::local((now - back * DAY) as i64 / 1000).expect("local time");
            format!("{}-{:02}-{:02}", at.year, at.month, at.day)
        };
        let said = |words: &str| checked(words, now);
        assert_eq!(
            said(&format!("{}, 21:23", written(0))).as_deref(),
            Some("checked by an agent today 21:23")
        );
        assert_eq!(
            said(&written(0)).as_deref(),
            Some("checked by an agent today")
        );
        assert_eq!(
            said(&written(1)).as_deref(),
            Some("checked by an agent yesterday")
        );
        assert_eq!(said(&written(3)).as_deref(), Some("checked 3 days ago"));
        for odd in [
            "",
            "soon",
            "2026-99-01",
            "\u{447}\u{435}\u{43a}\u{430}\u{454}",
        ] {
            assert_eq!(said(odd), None, "{odd}");
        }
        assert_eq!(
            by_agent(Some("2026-12-21, seen in the log")),
            "by an agent, 21 Dec"
        );
        assert_eq!(by_agent(Some("seen")), "by an agent");
        let time = format!("{:02}:{:02}", today.hour, today.minute);
        assert_eq!(moment(now, now), time);
        assert_eq!(reported(now, now), format!("Reported {time}"));
        assert!(!moment(now - 3 * DAY, now).contains(':'));
    }

    #[test]
    fn the_progress_counts_what_is_left() {
        let counts = |done, wrong| Counts {
            done,
            wrong,
            total: 9,
        };
        assert_eq!(
            progress(counts(4, 0), Some(5)),
            "4 of 9 done \u{b7} about 3 min left"
        );
        assert_eq!(
            progress(counts(8, 0), Some(5)),
            "8 of 9 done \u{b7} about 1 min left"
        );
        assert_eq!(progress(counts(4, 0), None), "4 of 9 done");
        assert_eq!(
            progress(counts(4, 1), Some(9)),
            "4 of 9 done \u{b7} 1 looks wrong \u{b7} about 4 min left"
        );
        assert_eq!(
            progress(counts(8, 1), Some(5)),
            "9 of 9 \u{b7} 1 looks wrong"
        );
        assert_eq!(progress(counts(9, 0), Some(5)), "9 of 9 done");
        assert_eq!(at_step(5, 9, 0, 9), "You are at step 5 of 9");
        assert_eq!(
            at_step(5, 9, 1, 1 + 14 * MINUTE),
            "You are at step 5 of 9 \u{b7} last tick 14 min ago"
        );
    }
}
