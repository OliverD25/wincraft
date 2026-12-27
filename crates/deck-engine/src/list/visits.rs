//! When the user was last in each chat, for a list of the chats in that
//! order. An agent's app says when it had a chat in front
//! (`Chat::focused_at`), but it writes that down seconds later, or minutes,
//! and says nothing of a chat in a terminal. So the deck keeps its own
//! notes beside it: which window was in front and since when, and which
//! chat the deck had an app show.
//!
//! A window that shows one chat after another (`Turn::home`) does not say
//! which it shows now. It counts as the chat that was last in front there,
//! by the app's word or by the deck's. As the app's word comes late, what a
//! turn meant is worked out again for a while (`LATE_MS`) before it is kept.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::arrange::hidden_chats;
use super::chat::Chat;
use super::store::Saved;
use crate::chats::WindowRef;

/// So long after a turn ended an app may still say what it showed.
pub const LATE_MS: u64 = 60_000;
/// More turns than this are kept as they are, late word or not.
const MOST_TURNS: usize = 256;
/// The chats kept, the latest ones.
const MOST_CHATS: usize = 300;

/// A window came to the front.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub window: WindowRef,
    /// It shows one chat after another.
    pub home: bool,
    /// The deck had it show this chat then.
    pub shows: Option<String>,
    /// Unix ms.
    pub at: u64,
}

/// What the file holds, and the turns that are not worked out yet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Visits {
    chats: BTreeMap<String, u64>,
    #[serde(skip)]
    turns: Vec<Turn>,
}

/// A chat the user was in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visit {
    /// Its place among the chats.
    pub chat: usize,
    /// When the user was last in it, in Unix ms.
    pub at: u64,
}

impl Visits {
    pub fn turn(&mut self, turn: Turn) {
        let same = |last: &Turn| last.window == turn.window && turn.shows.is_none();
        if self.turns.last().is_some_and(same) {
            return;
        }
        self.turns.push(turn);
        // The deck hears of a chat it had shown after the window came.
        self.turns.sort_by_key(|turn| turn.at);
    }

    /// The chats the user was in by now, the latest first, and the one the
    /// window in front shows. Hidden chats, those marked "Not needed" and
    /// those gone from their app are left out.
    pub fn now(&self, chats: &[Chat], saved: &Saved, now: u64) -> (Vec<Visit>, Option<String>) {
        let mut all = self.clone();
        let current = all.work_out(chats, now);
        let hidden = hidden_chats(chats, &saved.hidden);
        let mut visits: Vec<Visit> = chats
            .iter()
            .enumerate()
            .filter(|(at, chat)| {
                chat.away.is_none()
                    && chat.server.is_none()
                    && !hidden.contains(at)
                    && !saved.not_needed.contains(chat.id.key())
            })
            .filter_map(|(at, chat)| {
                let last = all.last_in(chat, u64::MAX)?;
                Some(Visit {
                    chat: at,
                    at: last.min(now),
                })
            })
            .collect();
        visits.sort_by_key(|visit| {
            let chat = &chats[visit.chat];
            let current = current.as_deref() == Some(chat.id.key());
            // An app that starts gives all its windows the same time.
            (!current, Reverse(visit.at), Reverse(chat.since))
        });
        (visits, current)
    }

    /// Keeps what the turns meant that ended long enough ago, or with `all`
    /// every one. True when there is something new to write.
    pub fn keep(&mut self, chats: &[Chat], now: u64, all: bool) -> bool {
        let open = if all { 0 } else { 1 };
        let ended = |turns: &[Turn], at: usize| {
            let end = turns.get(at + 1).map_or(now, |next| next.at);
            all || end + LATE_MS < now || turns.len() - at > MOST_TURNS
        };
        let most = self.turns.len().saturating_sub(open);
        let done = (0..most).take_while(|at| ended(&self.turns, *at)).count();
        if done == 0 {
            return false;
        }
        let end = self.turns.get(done).map_or(now, |next| next.at);
        let later = self.turns.split_off(done);
        let before = self.chats.clone();
        self.work_out(chats, end.saturating_sub(1).max(self.turns[done - 1].at));
        self.turns = later;
        self.trim();
        self.chats != before
    }

    fn trim(&mut self) {
        if self.chats.len() <= MOST_CHATS {
            return;
        }
        let mut times: Vec<u64> = self.chats.values().copied().collect();
        times.sort_unstable_by_key(|at| Reverse(*at));
        let oldest = times[MOST_CHATS - 1];
        self.chats.retain(|_, at| *at >= oldest);
    }

    fn note(&mut self, chat: &str, at: u64) {
        let last = self.chats.entry(chat.to_string()).or_insert(at);
        *last = at.max(*last);
    }

    /// When the user was last in the chat, as far as was known `by` then.
    fn last_in(&self, chat: &Chat, by: u64) -> Option<u64> {
        let own = self.chats.get(chat.id.key()).copied();
        let times = [own, chat.focused_at].into_iter().flatten();
        times.filter(|at| *at <= by).max()
    }

    /// The chat of a window that shows one after another: the last one in
    /// front, of those with no window of their own. `shown` is the one the
    /// deck had it show, which may have one.
    fn at_home(&self, chats: &[Chat], shown: Option<&str>, by: u64) -> Option<String> {
        let could = chats.iter().filter(|chat| {
            shown == Some(chat.id.key())
                || (chat.window.is_none() && chat.focused_at.is_some() && chat.away.is_none())
        });
        could
            .filter_map(|chat| Some((self.last_in(chat, by)?, chat)))
            .max_by_key(|(at, _)| *at)
            .map(|(_, chat)| chat.id.to_string())
    }

    /// The chat of a window of its own. A terminal can hold several: then
    /// the one the user was in last, else the one last active.
    fn in_window(&self, chats: &[Chat], window: WindowRef, by: u64) -> Option<String> {
        chats
            .iter()
            .filter(|chat| chat.window == Some(window))
            .max_by_key(|chat| (self.last_in(chat, by), chat.since))
            .map(|chat| chat.id.to_string())
    }

    /// Notes the chats of all turns, the last of which goes on until `now`.
    /// Gives the chat of the last one.
    fn work_out(&mut self, chats: &[Chat], now: u64) -> Option<String> {
        let turns = std::mem::take(&mut self.turns);
        let mut current = None;
        let mut shown: Option<String> = None;
        for (at, turn) in turns.iter().enumerate() {
            let next = turns.get(at + 1).map(|next| next.at.saturating_sub(1));
            let end = next.unwrap_or(now).max(turn.at);
            if !turn.home {
                shown = None;
                current = self.in_window(chats, turn.window, end);
                if let Some(chat) = &current {
                    self.note(chat, end);
                }
                continue;
            }
            if let Some(chat) = &turn.shows {
                self.note(chat, turn.at);
                shown = Some(chat.clone());
            }
            if let Some(chat) = self.at_home(chats, shown.as_deref(), turn.at) {
                self.note(&chat, turn.at);
            }
            current = self.at_home(chats, shown.as_deref(), end);
            if let Some(chat) = &current {
                self.note(chat, end);
            }
        }
        self.turns = turns;
        current
    }
}
