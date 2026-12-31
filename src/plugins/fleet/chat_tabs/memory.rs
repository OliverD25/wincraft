//! What is remembered of a chat that has no tab now: the page and the step
//! its tab was on, and the tabs that were closed lately. A preview leaves its
//! place here when another chat replaces it, but only when the user did
//! something on it: a chat that the arrow keys only passed has no place.

use super::rules::Place;

/// So many closed tabs can be opened again.
pub const REOPENS: usize = 20;
/// The places of so many chats are kept.
const PLACES: usize = 60;

/// A tab that was closed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Closed {
    pub chat: String,
    /// Where it stood in the row.
    pub at: usize,
    /// Its number, by which egui still knows how far it was scrolled; None for
    /// one of an earlier run.
    pub slot: Option<u64>,
    pub closed_ms: u64,
    pub pinned: bool,
    /// Its chat was in the list at least once in this run.
    pub known: bool,
}

#[derive(Default)]
pub struct Memory {
    /// The newest at the end.
    closed: Vec<Closed>,
    /// The newest at the end.
    places: Vec<(String, Place)>,
}

impl Memory {
    pub fn place(&self, chat: &str) -> Option<&Place> {
        let mut places = self.places.iter();
        places.find(|(of, _)| of == chat).map(|(_, place)| place)
    }

    pub fn places(&self) -> &[(String, Place)] {
        &self.places
    }

    pub fn keep_place(&mut self, chat: &str, place: Place) {
        self.places.retain(|(of, _)| of != chat);
        self.places
            .push((chat.to_string(), Place { own: true, ..place }));
        while self.places.len() > PLACES {
            // A closed tab can still come back: its place goes last.
            let is_free = |(of, _): &(String, Place)| !self.is_closed(of);
            let Some(at) = self.places.iter().position(is_free) else {
                return;
            };
            self.places.remove(at);
        }
    }

    /// The tabs closed lately, the newest at the end.
    pub fn closed(&self) -> &[Closed] {
        &self.closed
    }

    pub fn closed_mut(&mut self) -> &mut [Closed] {
        &mut self.closed
    }

    fn is_closed(&self, chat: &str) -> bool {
        self.closed.iter().any(|closed| closed.chat == chat)
    }

    pub fn close(&mut self, closed: Closed) {
        self.closed.retain(|old| old.chat != closed.chat);
        self.closed.push(closed);
        let old = self.closed.len().saturating_sub(REOPENS);
        self.closed.drain(..old);
    }

    /// Takes a chat off the closed ones; its place stays.
    pub fn take_closed(&mut self, chat: &str) -> Option<Closed> {
        let at = self.closed.iter().position(|closed| closed.chat == chat)?;
        Some(self.closed.remove(at))
    }

    /// The chat is gone: it never comes back.
    pub fn forget(&mut self, chat: &str) {
        self.closed.retain(|closed| closed.chat != chat);
        self.places.retain(|(of, _)| of != chat);
    }
}
