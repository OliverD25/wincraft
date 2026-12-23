//! What the running app keeps between the hook's calls: how long it holds
//! now, the requests it agreed to hold that nobody took yet, and when each
//! chat was last answered.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::STALE_MS;

pub struct Desk {
    /// The hold time in seconds; 0 while holding is off.
    hold_s: AtomicU64,
    new: Mutex<Vec<String>>,
    /// Each chat's session id and when it was last answered, in Unix ms.
    answered: Mutex<BTreeMap<String, u64>>,
}

impl Default for Desk {
    fn default() -> Desk {
        Desk::new()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Desk {
    pub const fn new() -> Desk {
        Desk {
            hold_s: AtomicU64::new(0),
            new: Mutex::new(Vec::new()),
            answered: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn set_hold(&self, secs: u64) {
        self.hold_s.store(secs, Ordering::Relaxed);
    }

    pub fn hold(&self) -> u64 {
        self.hold_s.load(Ordering::Relaxed)
    }

    /// A request the app agreed to hold.
    pub fn push_new(&self, id: &str) {
        lock(&self.new).push(id.to_string());
    }

    /// The requests held since the last call.
    pub fn take_new(&self) -> Vec<String> {
        std::mem::take(&mut *lock(&self.new))
    }

    /// The hook said this chat was answered.
    pub fn note_answered(&self, session: &str, now: u64) {
        let mut answered = lock(&self.answered);
        answered.retain(|_, at| at.saturating_add(STALE_MS) >= now);
        answered.insert(session.to_string(), now);
    }

    /// When this chat was last answered, in Unix ms.
    pub fn answered_at(&self, session: &str) -> Option<u64> {
        lock(&self.answered).get(session).copied()
    }

    /// Every chat's session id and when it was last answered.
    pub fn answered(&self) -> Vec<(String, u64)> {
        let answered = lock(&self.answered);
        answered.iter().map(|(id, at)| (id.clone(), *at)).collect()
    }

    /// Whether this chat was answered at `since` or later.
    pub fn answered_since(&self, session: &str, since: u64) -> bool {
        self.answered_at(session).is_some_and(|at| at >= since)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answered_chats_and_new_requests_are_remembered() {
        let desk = Desk::new();
        desk.note_answered("chat-a", 5000);
        assert!(desk.answered_since("chat-a", 5000));
        assert!(!desk.answered_since("chat-a", 5001));
        assert!(!desk.answered_since("chat-b", 0));
        assert_eq!(desk.answered_at("chat-a"), Some(5000));
        assert_eq!(desk.answered_at("chat-b"), None);
        assert_eq!(desk.answered(), [("chat-a".to_string(), 5000)]);
        desk.push_new("x1");
        desk.push_new("x2");
        assert_eq!(desk.take_new(), ["x1", "x2"]);
        assert!(desk.take_new().is_empty(), "taken once");
        desk.set_hold(120);
        assert_eq!(desk.hold(), 120);
    }

    #[test]
    fn an_answer_is_forgotten_after_an_hour() {
        let desk = Desk::new();
        desk.note_answered("old", 5000);
        desk.note_answered("new", 5001 + STALE_MS);
        assert_eq!(desk.answered_at("old"), None);
    }
}
