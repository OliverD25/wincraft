//! The short texts of a row and the header, in plain words.

use deck_engine::agent::Tool;

use crate::core::claude_sessions;

use super::model::Mark;

#[cfg(test)]
pub use deck_engine::list::listed::add_label;

/// "2 hidden chats", "1 hidden chat".
pub fn hidden_label(chats: usize) -> String {
    match chats {
        1 => "1 hidden chat".to_string(),
        n => format!("{n} hidden chats"),
    }
}

/// "2 jobs", "1 job".
pub fn jobs_label(jobs: usize) -> String {
    match jobs {
        1 => "1 job".to_string(),
        n => format!("{n} jobs"),
    }
}

/// "3 forks", "1 fork".
pub fn forks_label(forks: usize) -> String {
    match forks {
        1 => "1 fork".to_string(),
        n => format!("{n} forks"),
    }
}

/// "3 chats", "1 chat".
pub fn chats_label(chats: usize) -> String {
    match chats {
        1 => "1 chat".to_string(),
        n => format!("{n} chats"),
    }
}

/// "1 – 9 days", or "3 days" when all are as old.
pub fn days_label((least, most): (u64, u64)) -> String {
    if least == most && least == 1 {
        "1 day".to_string()
    } else if least == most {
        format!("{least} days")
    } else {
        format!("{least} \u{2013} {most} days")
    }
}

/// The time in the status at the right edge: "40 s", "4 min", "2 h", or a
/// dash when WinCraft cannot tell.
pub fn time_label(since: Option<u64>, now: u64) -> String {
    match since {
        Some(at) => claude_sessions::duration_text(now.saturating_sub(at)),
        None => "\u{2013}".to_string(),
    }
}

/// The status in words for the hover panel: "asks you", "done, not seen".
pub fn status_words(mark: Mark) -> &'static str {
    match mark {
        Mark::NeedsApproval => "needs approval",
        Mark::AsksYou => "asks you",
        Mark::DoneNotSeen => "done, not seen",
        Mark::Working => "working",
        Mark::WaitsOnServer => "waits on a server",
        Mark::ServerJob(_) => "job on a server",
        Mark::Background => "background",
        Mark::Idle(_) => "idle",
        Mark::Stopped => "stopped",
        Mark::Failed => "failed",
        Mark::Unknown => "unknown",
    }
}

/// "Waits for your OK to run a command".
pub fn approval_line(tool: Option<&Tool>) -> String {
    match tool {
        Some(tool) => format!("Waits for your OK to {}", tool.to),
        None => "Waits for your OK".to_string(),
    }
}

pub const THINKING: &str = "Thinking";
pub const STOPPED_LINE: &str = "You stopped it";
pub const FAILED_LINE: &str = "The last request failed";
pub const UNKNOWN_LINE: &str = "WinCraft cannot read this chat's state";
pub const LAST: &str = "Last: ";
pub const NO_WINDOW: &str = "No open window";
