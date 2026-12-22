//! The "Waits for you" tab: only the chats that need approval, ask the
//! user, or have a reply the user has not opened, in one flat list. The PC
//! chats come from every part of the Chats tab (folded groups, the cold
//! chats, folded forks), but not the hidden ones; the server chats that
//! need approval or ask follow them. Needs approval first, then Asks you,
//! then Done; in each, the chat that waits longest first. The rows are the
//! Chats tab's rows (`list::show`), with its click, menu and keys. Under
//! them, the "Recently handled" part (`handled_rows`).

use std::collections::HashMap;
use std::sync::Arc;

pub use deck_engine::view::waits::flat;
use deck_engine::view::waits::{self, order};
use egui::Ui;

use crate::core::ui_bridge::HostChannel;

use super::list;
use super::model::{Archived, Chat, Line, View};
use super::rows::Look;
use super::servers::aliases::group_name;
use super::servers::view::ServerLine;
use super::window::{empty_words, DeckUi, Pick};

pub const TAB: &str = "Waits for you";
/// The same in a list too narrow for all tabs.
pub const TAB_SHORT: &str = "Waits";
pub const EMPTY: &str = "Nothing waits for you.\nChats that ask you, need your OK or have a reply you have not opened show here.";

/// The tab's PC chats, built with the Chats tab's lines.
#[derive(Debug, Default)]
pub struct Waits {
    pub lines: Arc<Vec<Line>>,
    /// The group of each listed chat that heads its family in a group, so
    /// its menu has Pin and Move to group as on the Chats tab.
    pub groups: HashMap<String, String>,
    /// Every line of the Chats tab with nothing folded, for the PC chats
    /// of "Recently handled".
    pub open: Vec<Line>,
    /// How many server chats wait, as looked at last (`handled_rows::track`).
    pub servers: usize,
    /// The PC rows of "Recently handled", and the chats they were made for.
    pub handled: Arc<Vec<Line>>,
    pub handled_for: Vec<String>,
    /// The rows "Recently handled" draws, PC and server, top to bottom.
    pub order: Vec<Pick>,
}

/// The tab's PC chats from the chats as the Chats tab lists them.
pub fn build(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Waits {
    waits::build(chats, archived, view, now).into()
}

impl From<waits::Waits> for Waits {
    fn from(waits: waits::Waits) -> Waits {
        Waits {
            lines: Arc::new(waits.lines),
            groups: waits.groups,
            open: waits.open,
            ..Waits::default()
        }
    }
}

/// The server chats of the Chats tab's server lines, without the server
/// lines, in the tab's order. With no server line above it, a row names its
/// server first in its project tag: "home2 · main".
pub fn server_chats(lines: Vec<ServerLine>) -> Vec<ServerLine> {
    let mut chats: Vec<ServerLine> = lines.into_iter().filter_map(tagged).collect();
    chats.sort_by_key(|line| match line {
        ServerLine::Chat { chat, .. } => order(chat),
        _ => (u8::MAX, u64::MAX),
    });
    chats
}

/// A server chat with its server named first in its project tag; None
/// for any other line.
pub fn tagged(line: ServerLine) -> Option<ServerLine> {
    let ServerLine::Chat {
        mut chat,
        server,
        greyed,
        pinned,
        hidden,
        kept,
    } = line
    else {
        return None;
    };
    let name = group_name(&server);
    chat.branch = Some(match chat.branch.take() {
        Some(branch) => format!("{name} \u{b7} {branch}"),
        None => name,
    });
    Some(ServerLine::Chat {
        chat,
        server,
        greyed,
        pinned,
        hidden,
        kept,
    })
}

/// The tab's count: every chat that waits; "Recently handled" is not
/// counted.
pub fn count(state: &DeckUi) -> usize {
    state.waits.lines.len() + state.waits.servers
}

/// Draws the tab: the chats as the Chats tab draws them, then "Recently
/// handled"; the empty words when both are empty. A chat whose question
/// or approval WinCraft holds unfolds to its answer controls.
pub(super) fn show(
    ui: &mut Ui,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
    waiting: usize,
) {
    let lines = Arc::clone(&state.waits.lines);
    if super::answer::tab::show(ui, &lines, look, state, to_host) {
        return;
    }
    if waiting == 0 && state.waits.order.is_empty() {
        state.servers.keyed.clear();
        empty_words(ui, look.tokens, EMPTY);
        return;
    }
    list::show(ui, &lines, look, state, to_host);
}
