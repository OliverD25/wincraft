//! What a Claude window's card in WindowDeck shows: the chat's activity
//! (`deck_engine`), the wait of its window, and its job on a server.

use deck_engine::agent::AgentChat;
use deck_engine::chats::Doing;

/// What a chat is doing now, as its card says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The chat asked the user something (the attention hook said so).
    Waiting,
    /// Claude works on the user's last message.
    Working,
    /// The turn ended, but a background job (a command or a subagent) still runs.
    Background,
    /// Idle here, but a job it started runs on a server (`core::server_jobs`).
    ServerJob,
    /// The turn ended and nothing waits.
    Idle,
}

impl From<Doing> for Status {
    fn from(doing: Doing) -> Status {
        match doing {
            Doing::Working => Status::Working,
            Doing::Background => Status::Background,
            Doing::Idle => Status::Idle,
        }
    }
}

/// Where a chat's job runs, as its card shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnServer {
    /// "home2", or "2 servers".
    pub place: String,
    pub busy: bool,
}

/// What a Claude window's card shows: status, since when (Unix ms), activity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub status: Option<Status>,
    /// When the status began (the wait, the user's message, a job); None for idle.
    pub since: Option<u64>,
    pub last_activity: Option<u64>,
    /// Running jobs; only a Background or a ServerJob card has any.
    pub jobs: usize,
    pub server_job: Option<OnServer>,
}

/// The card for a window that shows `chat` (None when no match), with
/// `waiting_since` when the attention hook marked it as waiting. Priority:
/// Waiting, Working, Background, Idle.
pub fn card_after(chat: Option<&AgentChat>, waiting_since: Option<u64>) -> Card {
    let last_activity = chat.and_then(|chat| chat.record.last_activity);
    if let Some(since) = waiting_since {
        return Card {
            status: Some(Status::Waiting),
            since: Some(since),
            last_activity,
            ..Card::default()
        };
    }
    let now = chat.map(|chat| chat.told.activity).unwrap_or_default();
    Card {
        status: now.doing.map(Status::from),
        since: now.since,
        last_activity,
        jobs: now.jobs,
        server_job: None,
    }
}

#[cfg(test)]
mod tests {
    use deck_engine::chats::Activity;

    use super::*;

    fn chat(doing: Doing, since: Option<u64>, jobs: usize) -> AgentChat {
        let mut chat = AgentChat::default();
        chat.record.last_activity = Some(10);
        chat.told.activity = Activity {
            doing: Some(doing),
            since,
            jobs,
        };
        chat
    }

    #[test]
    fn a_waiting_mark_wins_over_working_and_idle() {
        let working = chat(Doing::Working, Some(200), 0);
        let card_now = card_after(Some(&working), Some(150));
        assert_eq!(card_now.status, Some(Status::Waiting));
        assert_eq!(card_now.since, Some(150));
        assert_eq!(card_now.last_activity, Some(10));

        let card_now = card_after(Some(&working), None);
        assert_eq!(card_now.status, Some(Status::Working));
        assert_eq!(card_now.since, Some(200));

        let idle = card_after(Some(&chat(Doing::Idle, None, 0)), None);
        assert_eq!(idle.status, Some(Status::Idle));
        assert_eq!(idle.since, None);
        // No chat, but the hook said it waits.
        assert_eq!(card_after(None, Some(5)).status, Some(Status::Waiting));
        assert_eq!(card_after(None, None), Card::default());
    }

    #[test]
    fn a_wait_wins_over_background_and_hides_its_jobs() {
        let busy = chat(Doing::Background, Some(7_000), 2);
        let got = card_after(Some(&busy), None);
        assert_eq!(got.status, Some(Status::Background));
        assert_eq!(got.since, Some(7_000));
        assert_eq!(got.jobs, 2);
        assert_eq!(got.last_activity, Some(10));
        let got = card_after(Some(&busy), Some(9_000));
        assert_eq!(got.status, Some(Status::Waiting));
        assert_eq!(got.since, Some(9_000));
        assert_eq!(got.jobs, 0);
    }
}
