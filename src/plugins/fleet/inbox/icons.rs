//! What Fleet's icons say of the Inbox: the number on the tray icon and on
//! the taskbar button, its colour, and the same in words. The chats that ask
//! come first; only when none does, the number is the new replies.

use deck_engine::view::inbox::Counts;

use crate::core::app::app;
use crate::core::plugin_tray::Badge;

use super::super::window::DeckUi;

/// The colour of the mark "Asks you" on the light theme: white digits are
/// easy to read on it, and not on the one of the dark theme.
pub const ASKS: [u8; 3] = [0xb4, 0x5f, 0x14];
pub const REPLIES: [u8; 3] = [0x18, 0x5f, 0xa5];

pub fn counts(state: &DeckUi) -> Counts {
    state.inbox.now.counts()
}

/// The number on both icons; None when nothing is new.
pub fn badge(counts: Counts) -> Option<Badge> {
    let (number, colour) = match counts {
        Counts { asks: 0, replies } => (replies, REPLIES),
        Counts { asks, .. } => (asks, ASKS),
    };
    (number > 0).then_some(Badge { number, colour })
}

fn asks_words(asks: usize) -> String {
    match asks {
        1 => "1 chat asks you".to_string(),
        n => format!("{n} chats ask you"),
    }
}

/// The number of the badge in words, for a screen reader.
pub fn badge_words(counts: Counts) -> String {
    match (counts.asks, counts.replies) {
        (0, 1) => "1 chat with a new reply".to_string(),
        (0, n) => format!("{n} chats with new replies"),
        (asks, _) => asks_words(asks),
    }
}

/// "2 chats ask you, 11 with new replies"; a half that is 0 is left out.
fn words(counts: Counts) -> String {
    match (counts.asks, counts.replies) {
        (0, _) | (_, 0) => badge_words(counts),
        (asks, 1) => format!("{}, 1 with a new reply", asks_words(asks)),
        (asks, n) => format!("{}, {n} with new replies", asks_words(asks)),
    }
}

/// The tray's tooltip. It always names the app; None leaves the plain one.
pub fn tray_tip(on: bool, counts: Counts) -> Option<String> {
    let new = on && counts != Counts::default();
    new.then(|| format!("{} \u{2014} {}", app().name, words(counts)))
}

#[cfg(test)]
mod tests;
