//! The user switched to the Claude app while a question waits on the
//! answer card: the app greys a held question out, so every held question
//! goes to the app at once and the card closes, with nothing else shown.
//! The window watch (`core::front_watch`) runs only while something is
//! held; the card's one-second look checks too, in case a change was
//! missed.

use std::sync::Arc;

use crate::core::{claude_hold, front_watch, host};

use super::super::ClaudeDeck;

/// The `host::post_to_plugins` id the window watch sends.
pub(super) const FRONT_POST_ID: usize = 0xC1A0_DEC6;
const WATCH: &str = "ClaudeDeck held questions";

impl ClaudeDeck {
    /// Watches the window in front while `on` (something is held).
    pub(in crate::plugins::claude_deck) fn watch_front(&mut self, on: bool) {
        if on {
            front_watch::listen(WATCH, Arc::new(|| host::post_to_plugins(FRONT_POST_ID)));
        } else if front_watch::listens(WATCH) {
            front_watch::stop(WATCH);
        }
    }

    /// Lets every held question go to the app when the Claude app came
    /// to the front.
    pub(in crate::plugins::claude_deck) fn front_check(&mut self) {
        let holding = self
            .notice
            .answers
            .lock()
            .is_ok_and(|board| board.open().next().is_some());
        // Tests run while the tester's own Claude app may be in front.
        if cfg!(test) || !holding || !claude_hold::releases(claude_hold::front_now(&[])) {
            return;
        }
        log::info!("ClaudeDeck: the Claude app came to the front; held questions go to it");
        self.pass_all();
    }
}
