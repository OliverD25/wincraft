//! The deck's list as one picture: the chats of every agent with their
//! windows, their waits and their full status, the kept chats that are gone
//! from their app, and the user's arrangement brought up to date. The app
//! gives what only it can see, and may add rows of its own.

use std::collections::HashSet;

use crate::agent::{AgentChat, Last};
use crate::chats::{ChatId, Wait, WindowRef};
use crate::engine::Engine;
use crate::list::arrange::arrange;
use crate::list::chat::{Archived, Chat};
use crate::list::keep;
use crate::list::order;
use crate::list::outside::Attic;
use crate::list::status::{refine, Seen};
use crate::list::store::Saved;

/// A chat the app shows in a window, or knows to wait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub chat: ChatId,
    /// None for a chat that waits and has no window of its own.
    pub window: Option<WindowRef>,
    pub wait: Option<Wait>,
}

/// What the app gives for one picture.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    /// The chats with a window first, then those that only wait.
    pub shown: &'a [Shown],
    pub seen: &'a Seen,
    /// The arrangement as it was.
    pub saved: &'a Saved,
    /// Now and the cold time ("Cold after"), in ms.
    pub times: (u64, u64),
}

/// What the app adds to the chats the agents tell. It may do nothing.
pub trait Adds {
    /// One chat as it was built, with its last turn: the app may change it
    /// before anything else looks at it.
    fn chat(&mut self, chat: Chat, _last: Option<&Last>) -> Chat {
        chat
    }

    /// The whole list, before the kept chats and the arrangement: the app
    /// adds rows and changes chats.
    fn rows(&mut self, _chats: &mut Vec<Chat>) {}
}

/// Adds nothing.
impl Adds for () {}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    /// What the agents told, for what is built beside the list. Empty until
    /// their files were read once.
    pub known: Vec<AgentChat>,
    pub chats: Vec<Chat>,
    /// The titles of archived chats that forks hang under.
    pub archived: Archived,
    /// The archived chats that came from another chat.
    pub attic: Attic,
    pub saved: Saved,
}

/// The chat of the list with its window, its wait and its full status.
fn chat_of(known: &AgentChat, given: &Given, adds: &mut dyn Adds) -> Chat {
    let shown = given
        .shown
        .iter()
        .find(|shown| shown.chat == known.record.id);
    let chat = with_window(known, shown, given.times);
    let evidence = given.seen.evidence(known.record.id.key());
    let chat = refine(chat, known, &evidence);
    adds.chat(chat, known.told.last.as_ref())
}

/// The chat as its agent tells it, with its window and its wait.
pub fn with_window(known: &AgentChat, shown: Option<&Shown>, times: (u64, u64)) -> Chat {
    let told = &known.told;
    let wait = shown.and_then(|shown| shown.wait.as_ref());
    Chat {
        window: shown.and_then(|shown| shown.window),
        fork: told.fork.clone(),
        terminal: told.terminal.clone(),
        context: told.context,
        focused_at: told.focused_at,
        ..Chat::new(&known.record, &told.activity, wait, times)
    }
}

impl Engine {
    /// The list now, from what was read last.
    pub fn snapshot(&self, given: Given, adds: &mut dyn Adds) -> Snapshot {
        let (now, _) = given.times;
        let known = self.chats(now);
        let mut chats: Vec<Chat> = known
            .iter()
            .map(|known| chat_of(known, &given, adds))
            .collect();
        adds.rows(&mut chats);
        // Before the first read every kept chat would look deleted.
        if !known.is_empty() {
            self.add_kept(&mut chats, &given, adds);
        }
        let archived = self.archived_parents(&chats, now);
        // Before the first read there are no chats yet; arranging then would
        // count every saved chat as gone.
        let saved = if chats.is_empty() {
            given.saved.clone()
        } else {
            let mut saved = arrange(given.saved, &chats, now);
            order::note(&mut saved, &known, given.shown, now);
            keep::note_names(&mut saved, &chats);
            saved
        };
        Snapshot {
            known,
            chats,
            archived,
            attic: self.attic(),
            saved,
        }
    }

    /// The rows of the kept chats their app archived or no longer has. The
    /// archived chats are read only when a kept chat is missing.
    fn add_kept(&self, chats: &mut Vec<Chat>, given: &Given, adds: &mut dyn Adds) {
        let kept = &given.saved.kept;
        let missing = keep::missing(self, chats, given.saved);
        if missing.is_empty() {
            return;
        }
        let rows = keep::archived_chats(self, &missing, given.times.0)
            .iter()
            .map(|known| chat_of(known, given, adds))
            .collect();
        keep::add_rows(chats, rows, &missing, kept);
    }

    /// The titles of archived chats that forks hang under. Read only when a
    /// fork's chat is not in the list.
    pub fn archived_parents(&self, chats: &[Chat], now: u64) -> Archived {
        let listed: HashSet<&str> = chats.iter().map(|chat| chat.id.key()).collect();
        let missing: HashSet<&str> = chats
            .iter()
            .filter_map(|chat| chat.parent.as_deref())
            .filter(|parent| !listed.contains(parent))
            .collect();
        if missing.is_empty() {
            return Archived::new();
        }
        self.find(|id| missing.contains(id), now)
            .into_iter()
            .map(|known| (known.record.id.to_string(), known.record.title))
            .collect()
    }
}
