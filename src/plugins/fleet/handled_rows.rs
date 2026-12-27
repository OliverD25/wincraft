//! "Recently handled" on the Waits for you tab: which chats left the
//! waiting part (looked at on every frame, on every tab, `track`), and the
//! part drawn under the waiting chats. Its header is drawn like a group's,
//! without a fold arrow; its rows are the Chats tab's rows, PC and server
//! chats newest first, with their click, menu and keys. A × at the right of
//! the row under the mouse, or the Delete key on the picked row, takes a
//! chat out of the part; the chat itself never changes.

use std::sync::Arc;

use egui::{pos2, vec2, Key, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::handled::{self, REMOVE, TITLE};
use super::list;
use super::model::{Chat, ChatLine, Line};
use super::rows::{put, Look, ROW};
use super::scale::Tips;
use super::sections::{group_rule, GROUP_GAP, GROUP_NAME, HEADER};
use super::servers::draw::{draw_rows, lines_of, short_lines, GAP};
use super::servers::view::ServerLine;
use super::servers::{HostView, Target};
use super::waits::{flat, server_chats, tagged};
use super::window::{DeckUi, Pick};

/// The line over the part when no chat waits.
pub const NOTHING: &str = "Nothing waits for you.";
const PAD: f32 = 10.0;
const COUNT: f32 = 12.0;
const NOTHING_SIZE: f32 = 13.0;
const NOTHING_LINE: f32 = 30.0;
const BOTTOM: f32 = 6.0;
const CROSS: f32 = 18.0;
const CROSS_RIGHT: f32 = 6.0;
const CROSS_ARM: f32 = 3.5;

/// Looks which chats left the waiting part since the last look, and keeps
/// the part's rows. Runs on every frame while the chats are read, so a chat
/// answered while another tab is on is caught too.
pub(super) fn track(state: &mut DeckUi, fold_cold: bool, now: u64) {
    let views = if state.servers.is_on() {
        state.servers.views()
    } else {
        Vec::new()
    };
    let servers = server_chats(short_lines(state, &views, (fold_cold, now)));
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
    // Nothing is read yet: every chat would seem to have left.
    if state.chats.is_empty() {
        return;
    }
    let mut waiting: Vec<String> = state
        .waits
        .lines
        .iter()
        .filter_map(|line| match line {
            Line::Chat(c) => Some(c.chat.id.to_string()),
            _ => None,
        })
        .collect();
    waiting.extend(servers.iter().filter_map(|line| match line {
        ServerLine::Chat { chat, .. } => Some(chat.id.to_string()),
        _ => None,
    }));
    let (waits, saved) = (&state.waits, &state.saved);
    let on_server = |id: &str| server_chat(&views, id).is_some() && !saved.hidden.contains(id);
    let listed = |id: &str| pc_line(&waits.open, id).is_some() || on_server(id);
    state
        .handled
        .update(&waiting, listed, |id| saved.hidden.contains(id));
    let ids = state.handled.ids();
    if state.waits.handled_for != ids {
        let lines: Vec<Line> = ids
            .iter()
            .filter_map(|id| pc_line(&state.waits.open, id))
            .map(|line| Line::Chat(Box::new(flat(line))))
            .collect();
        state.waits.handled = Arc::new(lines);
        state.waits.handled_for = ids.to_vec();
    }
    let pcs = &state.waits.handled;
    let order: Vec<Pick> = ids
        .iter()
        .filter(|id| pc_of(pcs, id).is_some() || on_server(id))
        .map(|id| Pick::Chat(id.clone()))
        .collect();
    state.waits.order = order;
}

/// The PC chat's line among the Chats tab's open lines, when it is listed
/// and not hidden.
fn pc_line<'a>(open: &'a [Line], id: &str) -> Option<&'a ChatLine> {
    open.iter().find_map(|line| match line {
        Line::Chat(c) if c.chat.id == id && !c.hidden && !c.stand_in => Some(&**c),
        _ => None,
    })
}

/// The part's row of a PC chat.
fn pc_of<'a>(lines: &'a [Line], id: &str) -> Option<&'a Line> {
    lines
        .iter()
        .find(|line| matches!(line, Line::Chat(c) if c.chat.id == id))
}

/// The server and the chat, on whichever server has it.
fn server_chat<'a>(
    views: &'a [(String, HostView)],
    id: &str,
) -> Option<(&'a str, &'a HostView, &'a Chat)> {
    views.iter().find_map(|(server, view)| {
        let chat = view.chats.iter().find(|chat| chat.id == id)?;
        Some((server.as_str(), view, chat))
    })
}

/// A server chat's row, its server named in its tag as in the waiting part.
fn server_row(views: &[(String, HostView)], id: &str, state: &DeckUi) -> Option<ServerLine> {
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

/// Rows next to each other that one call draws.
enum Run {
    Pc(Vec<Line>),
    Server(Vec<ServerLine>),
}

/// Draws the server chats that wait, then the part. True when the line
/// the keys asked a menu for is among the part's rows.
pub(super) fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) -> bool {
    state.servers.keyed.clear();
    let (views, lines) = if state.servers.is_on() {
        lines_of(state, look)
    } else {
        Default::default()
    };
    let waiting = server_chats(lines);
    if !waiting.is_empty() {
        draw_rows(ui, look, state, &waiting, GAP);
    }
    if state.waits.order.is_empty() {
        return false;
    }
    let spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    if state.waits.lines.is_empty() && waiting.is_empty() {
        nothing(ui, look.tokens);
    }
    header(ui, look.tokens, state.waits.order.len());
    let mut runs: Vec<Run> = Vec::new();
    let pcs = Arc::clone(&state.waits.handled);
    for pick in &state.waits.order {
        let Pick::Chat(id) = pick else { continue };
        if let Some(line) = pc_of(&pcs, id) {
            match runs.last_mut() {
                Some(Run::Pc(run)) => run.push(line.clone()),
                _ => runs.push(Run::Pc(vec![line.clone()])),
            }
        } else if let Some(line) = server_row(&views, id, state) {
            match runs.last_mut() {
                Some(Run::Server(run)) => run.push(line),
                _ => runs.push(Run::Server(vec![line])),
            }
        }
    }
    let mut found = false;
    let mut placed: Vec<(Rect, String)> = Vec::new();
    for run in runs {
        match run {
            Run::Pc(lines) => {
                let (menu, rects) = list::rows_of(ui, &lines, look, state, to_host, (0.0, 0.0));
                found |= menu;
                placed.extend(rects.into_iter().zip(lines.iter().filter_map(id_of)));
            }
            Run::Server(lines) => {
                let rects = draw_rows(ui, look, state, &lines, 0.0);
                let ids = lines.iter().filter_map(|line| match line {
                    ServerLine::Chat { chat, .. } => Some(chat.id.to_string()),
                    _ => None,
                });
                placed.extend(rects.into_iter().zip(ids));
            }
        }
    }
    ui.allocate_exact_size(vec2(ui.available_width(), BOTTOM), Sense::hover());
    ui.spacing_mut().item_spacing.y = spacing;
    for (row, id) in placed {
        if ui.rect_contains_pointer(row) {
            let selected = state.selected.as_ref() == Some(&Pick::Chat(id.clone()));
            if cross(ui, row, &id, look.tokens, selected) {
                state.handled.remove(&id);
                state
                    .waits
                    .order
                    .retain(|pick| pick != &Pick::Chat(id.clone()));
            }
        }
    }
    found
}

fn id_of(line: &Line) -> Option<String> {
    match line {
        Line::Chat(c) => Some(c.chat.id.to_string()),
        _ => None,
    }
}

/// The waiting part's short words when no chat waits but the part has rows.
fn nothing(ui: &mut Ui, tokens: &Tokens) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), NOTHING_LINE), Sense::hover());
    let painter = ui.painter_at(rect);
    let words = painter.layout_job(text::job(
        NOTHING,
        theme::regular(NOTHING_SIZE),
        tokens.text_secondary,
        None,
    ));
    put(&painter, rect.left() + PAD + 2.0, rect.center().y, words);
}

/// The part's header, drawn like an open group's: the line across its top,
/// "Recently handled", and at the right how many chats it lists.
fn header(ui: &mut Ui, tokens: &Tokens, chats: usize) {
    let (whole, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), HEADER + GROUP_GAP),
        Sense::hover(),
    );
    let rect = Rect::from_min_max(pos2(whole.left(), whole.bottom() - HEADER), whole.max);
    let painter = ui.painter_at(whole);
    group_rule(&painter, rect, tokens);
    let middle = rect.center().y;
    let name = painter.layout_job(text::job(
        TITLE,
        theme::semibold(GROUP_NAME),
        tokens.text_primary,
        None,
    ));
    put(&painter, rect.left() + PAD + 2.0, middle, name);
    let count = painter.layout_job(text::job(
        &chats.to_string(),
        theme::regular(COUNT),
        tokens.text_secondary,
        None,
    ));
    let left = rect.right() - PAD - count.size().x;
    put(&painter, left, middle, count);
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
fn cross(ui: &mut Ui, row: Rect, id: &str, tokens: &Tokens, selected: bool) -> bool {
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

/// The Delete key on a picked row of the part takes it out and picks the
/// next row (else the one above).
pub(super) fn delete_key(ui: &Ui, state: &mut DeckUi) {
    if !ui.input(|i| i.key_pressed(Key::Delete) && !i.modifiers.any()) {
        return;
    }
    let Some(pick) = state.selected.clone() else {
        return;
    };
    let Pick::Chat(id) = &pick else {
        return;
    };
    if !state.waits.order.contains(&pick) {
        return;
    }
    let next = handled::neighbour(&state.waits.order, &pick);
    state.handled.remove(id);
    state.waits.order.retain(|kept| kept != &pick);
    state.selected = next;
    state.scroll_to_selected = true;
    state.keyboard = true;
}
