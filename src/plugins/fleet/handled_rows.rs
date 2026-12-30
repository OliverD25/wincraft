//! Which chats stopped waiting: looked at on every frame, on every tab
//! (`track`), so a chat answered while another tab is on is caught too. And
//! the × that takes a row out of the last part of the Inbox; the chat itself
//! never changes.

use egui::{pos2, vec2, Rect, Sense, Stroke, Ui};

use crate::core::theme::Tokens;

use super::handled::REMOVE;
use super::model::{Chat, Line};
use super::rows::ROW;
use super::scale::Tips;
use super::servers::draw::short_lines;
use super::servers::view::ServerLine;
use super::servers::{HostView, Target};
use super::waits::{server_chats, tagged};
use super::window::DeckUi;

const CROSS: f32 = 18.0;
const CROSS_RIGHT: f32 = 6.0;
const CROSS_ARM: f32 = 3.5;

/// Looks which chats stopped waiting since the last look, and sorts the
/// Inbox. Runs on every frame while the chats are read, so a chat
/// answered while another tab is on is caught too.
pub(super) fn track(state: &mut DeckUi, now: u64) {
    let views = if state.servers.is_on() {
        state.servers.views()
    } else {
        Vec::new()
    };
    let servers = server_chats(short_lines(state, &views, now));
    state.waits.servers = servers
        .iter()
        .filter_map(|line| match line {
            ServerLine::Chat { chat, server, .. } => {
                let target = Target {
                    server: server.clone(),
                    folder: chat.folder.clone(),
                    title: chat.title.clone(),
                };
                Some((chat.id.to_string(), target))
            }
            _ => None,
        })
        .collect();
    // Before the first read every chat would seem to have left.
    if !state.chats.is_empty() {
        look_who_left(state, &views, &servers);
    }
    super::inbox::track(state, &servers, &views);
}

fn look_who_left(state: &mut DeckUi, views: &[(String, HostView)], servers: &[ServerLine]) {
    let pc = state.waits.lines.iter().filter_map(|line| match line {
        Line::Chat(c) => Some(c.chat.id.to_string()),
        _ => None,
    });
    let on_servers = servers.iter().filter_map(|line| match line {
        ServerLine::Chat { chat, .. } => Some(chat.id.to_string()),
        _ => None,
    });
    let waiting: Vec<String> = pc.chain(on_servers).collect();
    let (waits, saved) = (&state.waits, &state.saved);
    let on_server = |id: &str| server_chat(views, id).is_some() && !saved.hidden.contains(id);
    let listed = |id: &str| waits.row(id).is_some() || on_server(id);
    state
        .handled
        .update(&waiting, listed, |id| saved.hidden.contains(id));
    let handled = state.handled.ids().iter();
    state.waits.handled = handled.filter(|id| listed(id)).cloned().collect();
}

/// The server and the chat, on whichever server has it.
pub(super) fn server_chat<'a>(
    views: &'a [(String, HostView)],
    id: &str,
) -> Option<(&'a str, &'a HostView, &'a Chat)> {
    views.iter().find_map(|(server, view)| {
        let chat = view.chats.iter().find(|chat| chat.id == id)?;
        Some((server.as_str(), view, chat))
    })
}

/// A server chat's row, its server named in its tag.
pub(super) fn server_row(
    views: &[(String, HostView)],
    id: &str,
    state: &DeckUi,
) -> Option<ServerLine> {
    let (server, view, chat) = server_chat(views, id)?;
    tagged(ServerLine::Chat {
        chat: Box::new(chat.clone()),
        server: server.to_string(),
        greyed: view.checked.is_some() && !view.online,
        pinned: state.saved.pinned.contains(id),
        hidden: false,
        kept: state.saved.kept.contains_key(id),
    })
}

/// Where the × sits on a row: at the right, level with the name.
pub fn cross_rect(row: Rect) -> Rect {
    Rect::from_center_size(
        pos2(
            row.right() - CROSS_RIGHT - CROSS / 2.0,
            row.top() + ROW / 2.0,
        ),
        vec2(CROSS, CROSS),
    )
}

/// The × on the row under the mouse, over the row's time. True when it
/// was clicked.
pub(super) fn cross(ui: &mut Ui, row: Rect, id: &str, tokens: &Tokens, selected: bool) -> bool {
    let rect = cross_rect(row);
    let response = ui
        .interact(rect, ui.id().with(("cd-handled-x", id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    let ground = if selected {
        tokens.selection_bg
    } else {
        tokens.hover_bg
    };
    // The row's time is under the ×: an opaque ground hides it.
    painter.rect_filled(rect.expand2(vec2(4.0, 0.0)), 3.0, tokens.window_bg);
    painter.rect_filled(rect.expand2(vec2(4.0, 0.0)), 3.0, ground);
    let colour = if response.hovered() {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let c = rect.center();
    let stroke = Stroke::new(1.5, colour);
    painter.line_segment(
        [
            c + vec2(-CROSS_ARM, -CROSS_ARM),
            c + vec2(CROSS_ARM, CROSS_ARM),
        ],
        stroke,
    );
    painter.line_segment(
        [
            c + vec2(-CROSS_ARM, CROSS_ARM),
            c + vec2(CROSS_ARM, -CROSS_ARM),
        ],
        stroke,
    );
    response.tip(REMOVE).clicked()
}
