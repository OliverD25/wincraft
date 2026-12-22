//! The user switched to the Claude app while a question waits on the
//! answer card: the app greys a held question out, so the held questions
//! of the chat that window shows go to the app at once, with nothing else
//! shown. A Claude window whose chat WinCraft cannot tell (the main
//! window titled "Claude") lets every held question go; one that shows
//! another chat lets none go, so a question from chat A stays on the card
//! while the user works in chat B. A window of the asking chat lets its
//! question go only with the mouse pointer on it too: after an answer
//! the chat keeps the keyboard while the user reads elsewhere. The window watch
//! (`core::front_watch`) runs only while something is held; the card's
//! one-second look checks too, in case a change was missed (a chat picked
//! inside the main window changes its title, not the window in front).

use std::sync::Arc;

use deck_engine::claude::AGENT;

use crate::core::claude_hold::{self, Release, Reply};
use crate::core::{clock, front_watch, host};

use super::super::answer::form::Done;
use super::super::ClaudeDeck;

/// The `host::post_to_plugins` id the window watch sends.
pub(super) const FRONT_POST_ID: usize = 0xC1A0_DEC6;
const WATCH: &str = "Fleet held questions";

impl ClaudeDeck {
    /// Watches the window in front while `on` (something is held).
    pub(in crate::plugins::claude_deck) fn watch_front(&mut self, on: bool) {
        if on {
            front_watch::listen(WATCH, Arc::new(|| host::post_to_plugins(FRONT_POST_ID)));
        } else if front_watch::listens(WATCH) {
            front_watch::stop(WATCH);
        }
    }

    /// Lets held questions go to the app when a Claude app window is in
    /// front: the ones of the chat it shows, or all of them.
    pub(in crate::plugins::claude_deck) fn front_check(&mut self) {
        // Tests run while the tester's own Claude app may be in front, and
        // so does a scene picture of the invented card.
        if cfg!(test) || super::super::demo::on() {
            return;
        }
        let holding = self
            .notice
            .answers
            .lock()
            .is_ok_and(|board| board.open().next().is_some());
        if !holding {
            return;
        }
        let away = crate::core::away::user_away();
        let now_front = claude_hold::front_now(&[], AGENT);
        let release = if away {
            claude_hold::away_releases(true)
        } else {
            claude_hold::releases(now_front.front, now_front.shows, now_front.mouse_on_it)
        };
        match &release {
            Release::Nothing => {}
            Release::All if away => {
                log::info!("Fleet: you are away from the PC; held questions go to the app");
                self.pass_all();
            }
            Release::All => {
                // The window's title tells the main window apart from a
                // chat window WinCraft could not name, the two causes of
                // a card that leaves early.
                let front =
                    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
                let title = crate::core::windows_list::raw_window_text(front);
                self.release(
                    &release,
                    &format!("the Claude app came to the front (\"{title}\")"),
                );
            }
            Release::Chat(chat) => {
                self.release(&release, &format!("chat {chat} came to the front"));
            }
        }
    }

    /// Lets the questions of Claude Code go that a window of the Claude app
    /// shows. Another agent's stay: that app never shows them.
    fn release(&mut self, release: &Release, why: &str) {
        let now = clock::now_ms();
        let Ok(mut board) = self.notice.answers.lock() else {
            return;
        };
        let ids = board.released(release, AGENT);
        if !ids.is_empty() {
            log::info!("Fleet: {why}; its held questions go to it");
        }
        for id in ids {
            board.finish(&id, Done::Reply(Reply::Pass), now);
        }
    }
}
