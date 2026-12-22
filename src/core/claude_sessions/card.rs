//! What a Claude window's card in WindowDeck shows: the chat's activity
//! (`deck_engine`), the wait of its window, and its job on a server.

use deck_engine::chats::Doing;
use deck_engine::claude::sessions::{activity, Session, Transcript};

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

/// The card for a window that shows `session` (None when no match), with
/// `waiting_since` when the attention hook marked it as waiting, `jobs`, its
/// running background jobs (how many, the oldest's start), and what its
/// transcript tells. Priority: Waiting, Working, Background, Idle.
pub fn card_after(
    session: Option<&Session>,
    waiting_since: Option<u64>,
    jobs: (usize, Option<u64>),
    transcript: Transcript,
) -> Card {
    let last_activity = session.and_then(|s| s.last_activity);
    if let Some(since) = waiting_since {
        return Card {
            status: Some(Status::Waiting),
            since: Some(since),
            last_activity,
            ..Card::default()
        };
    }
    let now = session
        .map(|session| activity(session, jobs, transcript))
        .unwrap_or_default();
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
    use super::*;

    fn card(
        session: Option<&Session>,
        waiting_since: Option<u64>,
        jobs: (usize, Option<u64>),
    ) -> Card {
        card_after(session, waiting_since, jobs, Transcript::default())
    }

    fn session(user: u64, edge: u64) -> Session {
        Session {
            latest_user: Some(user),
            last_turn_edge: Some(edge),
            last_activity: Some(10),
            ..Session::default()
        }
    }

    #[test]
    fn a_waiting_mark_wins_over_working_and_idle() {
        let working = session(200, 100);
        let card_now = card(Some(&working), Some(150), (0, None));
        assert_eq!(card_now.status, Some(Status::Waiting));
        assert_eq!(card_now.since, Some(150));
        assert_eq!(card_now.last_activity, Some(10));

        let card_now = card(Some(&working), None, (0, None));
        assert_eq!(card_now.status, Some(Status::Working));
        assert_eq!(card_now.since, Some(200));

        let idle = session(1, 10_000);
        assert_eq!(
            card(Some(&idle), None, (0, None)).status,
            Some(Status::Idle)
        );
        assert_eq!(card(Some(&idle), None, (0, None)).since, None);
        // No session, but the hook said it waits.
        assert_eq!(card(None, Some(5), (0, None)).status, Some(Status::Waiting));
        assert_eq!(card(None, None, (0, None)), Card::default());
    }

    #[test]
    fn a_wait_wins_over_background_and_hides_its_jobs() {
        let idle = session(1_000, 20_000);
        let got = card(Some(&idle), None, (2, Some(7_000)));
        assert_eq!(got.status, Some(Status::Background));
        assert_eq!(got.since, Some(7_000));
        assert_eq!(got.jobs, 2);
        assert_eq!(got.last_activity, Some(10));
        let got = card(Some(&idle), Some(9_000), (1, Some(5)));
        assert_eq!(got.status, Some(Status::Waiting));
        assert_eq!(got.since, Some(9_000));
        assert_eq!(got.jobs, 0);
    }

    #[test]
    fn a_waiting_mark_wins_over_what_the_transcript_says() {
        let ended = Transcript {
            ended: Some(300),
            ..Transcript::default()
        };
        let got = card_after(Some(&session(200, 100)), Some(9), (0, None), ended);
        assert_eq!(got.status, Some(Status::Waiting));
    }
}
