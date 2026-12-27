//! Fleet's own notes of which session the user is in. While the switcher
//! has a key, `core::front_watch` tells when another window comes to the
//! front; which session that window shows is worked out in the engine
//! (`deck_engine::list::visits`). The notes are ids and times, in a small
//! file beside the list's own, so the order outlives an update.

use std::path::Path;
use std::sync::Arc;

use deck_engine::list::visits::{Turn, Visit, Visits};

use crate::core::clock::now_ms;
use crate::core::{claude_app, claude_windows, front_watch, host, renamed, write_later};

use super::super::demo;
use super::super::model::Chat;
use super::super::store::Saved;

/// The `host::post_to_plugins` id of the watch.
pub const FRONT_POST_ID: usize = 0xC1A0_DECB;
const WATCH: &str = "Fleet switcher";

#[derive(Default)]
pub struct Notes {
    visits: Visits,
    on: bool,
    /// When the chat was shown by a link that is in the notes already.
    linked: u64,
}

fn load(path: &Path) -> Visits {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

impl Notes {
    /// Starts or stops to note. The file is read at the start.
    pub fn watch(&mut self, on: bool) {
        // A unit test and a scene never touch the user's own notes.
        if on == self.on || cfg!(test) || demo::on() {
            return;
        }
        self.on = on;
        if on {
            self.visits = load(&renamed::file("visits"));
            front_watch::listen(WATCH, Arc::new(|| host::post_to_plugins(FRONT_POST_ID)));
            self.look();
        } else {
            front_watch::stop(WATCH);
        }
    }

    /// Notes the window in front, and what a link had the Claude app show.
    pub fn look(&mut self) {
        if cfg!(test) || demo::on() {
            return;
        }
        let now = now_ms();
        let front = claude_windows::foreground();
        if let Some((chat, at)) = claude_app::linked().filter(|(_, at)| *at != self.linked) {
            self.linked = at;
            let window = claude_app::home_chat().map_or(0, |(window, _)| window);
            // Without a chat it is another page of the app.
            if !chat.is_empty() {
                self.visits.turn(Turn {
                    window: window.into(),
                    home: true,
                    shows: Some(chat),
                    at,
                });
            }
        }
        if front != 0 {
            self.visits.turn(Turn {
                window: front.into(),
                home: claude_app::is_main_window(front),
                shows: None,
                at: now,
            });
        }
    }

    pub fn now(&self, chats: &[Chat], saved: &Saved, now: u64) -> (Vec<Visit>, Option<String>) {
        self.visits.now(chats, saved, now)
    }

    /// Writes what is sure by now; at the `end` all of it.
    pub fn keep(&mut self, chats: &[Chat], end: bool) {
        // Without chats nothing says yet what the windows show.
        if !self.on || chats.is_empty() || !self.visits.keep(chats, now_ms(), end) {
            return;
        }
        let Ok(text) = serde_json::to_string(&self.visits) else {
            return;
        };
        let path = renamed::file("visits");
        if !end {
            write_later::write_later(path, text, "the notes of sessions");
        } else if let Err(err) = write_later::write_now(&path, &text) {
            log::warn!("Fleet: could not save the notes of sessions: {err}");
        }
    }
}
