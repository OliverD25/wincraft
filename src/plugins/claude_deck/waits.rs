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

use egui::Ui;

use crate::core::ui_bridge::HostChannel;

use super::find::unfolded;
use super::list;
use super::model::{self, Archived, Chat, ChatLine, Fold, Line, Mark, View};
use super::rows::Look;
use super::servers::aliases::group_name;
use super::servers::view::ServerLine;
use super::window::{empty_words, DeckUi, Pick};

pub const TAB: &str = "Waits for you";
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

/// A mark this tab lists.
pub fn waits(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::NeedsApproval | Mark::AsksYou | Mark::DoneNotSeen
    )
}

/// Needs approval, then Asks you, then Done; the oldest wait first, and a
/// chat with no time last.
fn order(chat: &Chat) -> (u8, u64) {
    (chat.mark.rank(), chat.since.unwrap_or(u64::MAX))
}

/// The tab's PC chats from the chats as the Chats tab lists them, with
/// every group, fork and the cold chats unfolded. It ignores **Only open
/// windows**: a chat whose window is closed still waits for the user.
pub fn build(chats: &[Chat], archived: &Archived, view: &View, now: u64) -> Waits {
    let open = View {
        saved: unfolded(&view.saved),
        hidden_open: false,
        only_open: false,
        ..view.clone()
    };
    let all = model::lines(chats, archived, &open, now);
    let mut waits = of_lines(&all);
    waits.open = all;
    waits
}

/// A chat's row as this tab draws it: flat, with nothing folded, and no
/// Favorites badge (the box after the mark shows its number here).
pub fn flat(line: &ChatLine) -> ChatLine {
    ChatLine {
        depth: 0,
        rails: Vec::new(),
        last: false,
        fold: Fold::None,
        badge: None,
        ..line.clone()
    }
}

/// The waiting chats of the Chats tab's lines, flat and in order.
pub fn of_lines(all: &[Line]) -> Waits {
    let mut group: Option<&str> = None;
    let mut groups = HashMap::new();
    let mut lines: Vec<ChatLine> = Vec::new();
    for line in all {
        match line {
            Line::Group(g) => group = Some(&g.key),
            Line::Cold(_) | Line::Hidden(_) | Line::Add(_) => group = None,
            Line::Chat(c) if !c.hidden && !c.stand_in => {
                // Every chat's group, for the rows of "Recently handled" too.
                if let (0, Some(group)) = (c.depth, group) {
                    groups.insert(c.chat.id.clone(), group.to_string());
                }
                if waits(c.chat.mark) {
                    lines.push(flat(c));
                }
            }
            Line::Chat(_) => {}
        }
    }
    lines.sort_by_key(|line| order(&line.chat));
    Waits {
        lines: Arc::new(
            lines
                .into_iter()
                .map(|line| Line::Chat(Box::new(line)))
                .collect(),
        ),
        groups,
        ..Waits::default()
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
        state.digit_rows.clear();
        empty_words(ui, look.tokens, EMPTY);
        return;
    }
    list::show(ui, &lines, look, state, to_host);
}
