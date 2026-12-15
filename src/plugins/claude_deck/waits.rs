//! The "Waits for you" tab: only the chats that need approval, ask the
//! user, or have a reply the user has not opened, in one flat list. The PC
//! chats come from every part of the Chats tab (folded groups, the cold
//! chats, folded forks), but not the hidden ones; the server chats that
//! need approval or ask follow them. Needs approval first, then Asks you,
//! then Done; in each, the chat that waits longest first. The rows are the
//! Chats tab's rows (`list::show`), with its click, menu and keys.

use std::collections::HashMap;
use std::sync::Arc;

use egui::Ui;

use crate::core::ui_bridge::HostChannel;

use super::find::unfolded;
use super::list;
use super::model::{self, Archived, Chat, ChatLine, Fold, Line, Mark, View};
use super::rows::Look;
use super::servers::aliases::group_name;
use super::servers::draw::{draw_lines, lines_of};
use super::servers::view::ServerLine;
use super::window::{empty_words, DeckUi};

pub const TAB: &str = "Waits for you";
pub const EMPTY: &str = "Nothing waits for you.\nChats that ask you, need your OK or have a reply you have not opened show here.";

/// The tab's PC chats, built with the Chats tab's lines.
#[derive(Debug, Default)]
pub struct Waits {
    pub lines: Arc<Vec<Line>>,
    /// The group of each listed chat that heads its family in a group, so
    /// its menu has Pin and Move to group as on the Chats tab.
    pub groups: HashMap<String, String>,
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
    of_lines(&model::lines(chats, archived, &open, now))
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
            Line::Chat(c) if waits(c.chat.mark) && !c.hidden && !c.stand_in => {
                if let (0, Some(group)) = (c.depth, group) {
                    groups.insert(c.chat.id.clone(), group.to_string());
                }
                lines.push(ChatLine {
                    depth: 0,
                    rails: Vec::new(),
                    last: false,
                    fold: Fold::None,
                    ..(**c).clone()
                });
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
    }
}

/// The server chats of the Chats tab's server lines, without the server
/// lines, in the tab's order. With no server line above it, a row names its
/// server first in its project tag: "home2 · main".
pub fn server_chats(lines: Vec<ServerLine>) -> Vec<ServerLine> {
    let mut chats: Vec<ServerLine> = lines
        .into_iter()
        .filter_map(|line| match line {
            ServerLine::Chat {
                mut chat,
                server,
                greyed,
                pinned,
                hidden,
                kept,
            } => {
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
            _ => None,
        })
        .collect();
    chats.sort_by_key(|line| match line {
        ServerLine::Chat { chat, .. } => order(chat),
        _ => (u8::MAX, u64::MAX),
    });
    chats
}

/// How many server chats wait for the user now.
fn servers_waiting(state: &DeckUi, look: &Look) -> usize {
    if !state.servers.is_on() {
        return 0;
    }
    server_chats(lines_of(state, look).1).len()
}

/// The tab's count: every chat it lists.
pub fn count(state: &DeckUi, look: &Look) -> usize {
    state.waits.lines.len() + servers_waiting(state, look)
}

/// Draws the tab: the chats as the Chats tab draws them, or the empty
/// words when none waits.
pub(super) fn show(
    ui: &mut Ui,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
    waiting: usize,
) {
    if waiting == 0 {
        state.servers.keyed.clear();
        state.digit_rows.clear();
        empty_words(ui, look.tokens, EMPTY);
        return;
    }
    let lines = Arc::clone(&state.waits.lines);
    list::show(ui, &lines, look, state, to_host);
}

/// The server chats under the PC chats, drawn as on the Chats tab.
pub(super) fn server_rows(ui: &mut Ui, look: &Look, state: &mut DeckUi) {
    state.servers.keyed.clear();
    if !state.servers.is_on() {
        return;
    }
    let (views, lines) = lines_of(state, look);
    let chats = server_chats(lines);
    if !chats.is_empty() {
        draw_lines(ui, look, state, &views, &chats);
    }
}
