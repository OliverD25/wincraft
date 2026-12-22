//! The status marks: how urgent each is, and its short word.

use crate::age::Age;

/// A chat's status, as its mark shows it. `Chat::new` gives Needs approval,
/// Asks you, Working, Background, Idle and Unknown. The app adds Done, not
/// seen, Stopped and Failed from the last turn, and the two server marks:
/// those are about where a job runs, not about the agent (`Doing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    NeedsApproval,
    AsksYou,
    DoneNotSeen,
    Working,
    /// A PC chat blocked on a foreground ssh command to a listed server.
    WaitsOnServer,
    /// A PC chat whose turn is over while a job it started runs on a
    /// server; true while the job uses CPU.
    ServerJob(bool),
    Background,
    Idle(Age),
    Stopped,
    Failed,
    Unknown,
}

impl Mark {
    /// Most urgent first, as on the design page. A folded chat or group
    /// shows the most urgent mark inside it.
    pub const URGENCY: [Mark; 11] = [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::DoneNotSeen,
        Mark::Working,
        Mark::WaitsOnServer,
        Mark::ServerJob(false),
        Mark::Background,
        Mark::Idle(Age::Fresh),
        Mark::Stopped,
        Mark::Failed,
        Mark::Unknown,
    ];

    /// 0 is the most urgent; every age of Idle ranks the same.
    pub fn rank(self) -> u8 {
        let kind = std::mem::discriminant(&self);
        Mark::URGENCY
            .iter()
            .position(|mark| std::mem::discriminant(mark) == kind)
            .unwrap_or(Mark::URGENCY.len()) as u8
    }

    /// The short word "Shapes and words" puts after the shape.
    pub fn word(self) -> &'static str {
        match self {
            Mark::NeedsApproval => "Approve",
            Mark::AsksYou => "Asks",
            Mark::DoneNotSeen => "Done",
            Mark::Working => "Working",
            Mark::WaitsOnServer => "Waits",
            Mark::ServerJob(_) => "Job",
            Mark::Background => "Bg",
            Mark::Idle(_) => "Idle",
            Mark::Stopped => "Stopped",
            Mark::Failed => "Failed",
            Mark::Unknown => "Unknown",
        }
    }

    /// Whether the chat waits for the user: it needs approval or asks.
    pub fn asks_user(self) -> bool {
        matches!(self, Mark::NeedsApproval | Mark::AsksYou)
    }

    /// Whether the word is bold: the statuses that want the user.
    pub fn bold(self) -> bool {
        matches!(self, Mark::NeedsApproval | Mark::AsksYou | Mark::Failed)
    }

    /// The marks the header counts, in its order.
    pub const COUNTED: [Mark; 4] = [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::Working,
        Mark::DoneNotSeen,
    ];
}
