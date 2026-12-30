//! The servers on the Chats tab, drawn under the PC chats in the same
//! scroll area: the line all servers share (`line`), and under it their
//! chats that wait for the user, as ordinary rows. A click on a chat opens a terminal there; its menu has "Open a terminal there",
//! pin, hide, and the copy items. The row drawing here is shared with the
//! Servers tab (`tab`).

use std::time::Duration;

use egui::{pos2, vec2, Color32, Painter, Rect, Response, Sense, Ui};
use windows_sys::Win32::Foundation::HWND;

use crate::core::clipboard;
use crate::core::theme;
use crate::plugins::fleet::hover;
use crate::plugins::fleet::inbox;
use crate::plugins::fleet::keep;
use crate::plugins::fleet::list::hold;
use crate::plugins::fleet::menu::{COPY, FORK, HIDE, PIN, SHOW, UNPIN};
use crate::plugins::fleet::model::{ChatLine, Fold, HiddenLine, Line};
use crate::plugins::fleet::parts;
use crate::plugins::fleet::rows::{self, Look, FOLD_GAP, FOLD_LINE, ROW, ROW_TWO};
use crate::plugins::fleet::sections;
use crate::plugins::fleet::waits;
use crate::plugins::fleet::window::{DeckUi, Pick};

use super::super::sizes;
use super::jobs::text as job_text;
use super::terminal;
use super::view::{self, ServerLine, Shape};

pub const OPEN_TERMINAL: &str = "Open a terminal there";
pub const COPY_PATH: &str = "Copy the folder path";
/// Rows of a server that does not answer are drawn this see-through.
pub const OFFLINE_OPACITY: f32 = 0.55;
pub(super) const PAD: f32 = 10.0;
pub(super) const DOT: f32 = 7.0;
const ICON: f32 = 14.0;
/// Between two parts of a line, and under the servers' part.
pub const GAP: f32 = 6.0;
pub(super) const SMALL: f32 = 12.0;

/// The height of a line, its gap above included.
pub(super) fn height(line: &ServerLine, two: bool) -> f32 {
    match line {
        ServerLine::Chat { .. } if two => ROW_TWO,
        ServerLine::Chat { .. } => ROW,
        _ => FOLD_LINE + FOLD_GAP,
    }
}

/// The servers' lines, as the window's state gives them.
pub fn lines_of(state: &DeckUi, look: &Look) -> (Vec<(String, super::HostView)>, Vec<ServerLine>) {
    let mut views = state.servers.views();
    super::busy::warn_servers(&state.chats, &mut views);
    let lines = short_lines(state, &views, look.now);
    (views, lines)
}

/// The servers' short lines of `views`, as the window's state shapes them.
pub fn short_lines(
    state: &DeckUi,
    views: &[(String, super::HostView)],
    now: u64,
) -> Vec<ServerLine> {
    let shape = Shape {
        pinned: &state.saved.pinned,
        hidden: &state.saved.hidden,
        kept: &state.saved.kept,
        quiet_open: &state.servers.quiet_open,
        hidden_open: &state.servers.hidden_open,
        now,
    };
    view::short_lines(views, &shape)
}

/// A server's hover words with its jobs from the PC after them.
pub fn with_job_lines(words: String, jobs: &[&super::jobs::Job], now: u64) -> String {
    let lines = job_text::server_hover(jobs, now);
    if lines.is_empty() {
        words
    } else {
        format!("{words}\n{lines}")
    }
}

/// Goes to a PC chat on the Chats tab and picks it.
pub fn show_chat(state: &mut DeckUi, id: &str) {
    state.news.tab = crate::plugins::fleet::news::Tab::Chats;
    state.selected = Some(Pick::Chat(id.to_string()));
    state.scroll_to_selected = true;
    state.keyboard = true;
}

/// Opens the Servers tab at a server's card.
pub fn open_card(state: &mut DeckUi, server: &str) {
    state.news.tab = crate::plugins::fleet::news::Tab::Servers;
    state.servers.tab.focus(server);
    state.keyboard = true;
}

/// Draws the server groups below what the list drew so far.
pub fn section(ui: &mut Ui, look: &Look, state: &mut DeckUi) {
    state.servers.keyed.clear();
    if !state.servers.is_on() {
        return;
    }
    let (views, lines) = lines_of(state, look);
    super::line::show(ui, look, state, &views);
    // Under the line of all servers a row has to say which one it is on.
    let chats: Vec<ServerLine> = lines.into_iter().filter_map(waits::tagged).collect();
    draw_rows(ui, look, state, &chats, GAP);
}

/// Draws rows of servers' chats below what the list drew so far, with `gap`
/// below them, and keeps their picks for the keys. Returns each row's place.
pub fn draw_rows(
    ui: &mut Ui,
    look: &Look,
    state: &mut DeckUi,
    lines: &[ServerLine],
    gap: f32,
) -> Vec<Rect> {
    let two = look.settings.two_lines();
    let width = ui.available_width();
    let total: f32 = lines.iter().map(|line| height(line, two)).sum::<f32>() + gap;
    let (area, _) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
    let painter = ui.painter_at(area);
    let mut top = area.top();
    let mut resting = None;
    let mut rects = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        let whole = Rect::from_min_size(pos2(area.left(), top), vec2(width, height(line, two)));
        top += whole.height();
        let rect = match line {
            ServerLine::Chat { .. } => whole,
            _ => Rect::from_min_max(pos2(whole.left(), whole.bottom() - FOLD_LINE), whole.max),
        };
        rects.push(rect);
        if let ServerLine::Chat { chat, .. } = line {
            let pick = Pick::Chat(chat.id.to_string());
            hold::picked(ui, rect, &pick, two, state);
        }
        if !ui.is_rect_visible(rect) {
            continue;
        }
        // A chat's id stays the same when the Inbox draws the rows in
        // more than one call.
        let id = match line {
            ServerLine::Chat { chat, .. } => ui.id().with(("cd-server-chat", &chat.id)),
            _ => ui.id().with(("cd-server-line", at)),
        };
        match line {
            ServerLine::Server(_) => {}
            ServerLine::Chat { chat, server, .. } => {
                let pick = Pick::Chat(chat.id.to_string());
                let selected = state.selected.as_ref() == Some(&pick);
                state.servers.keyed.push((
                    pick.clone(),
                    super::Target {
                        server: server.clone(),
                        folder: chat.folder.clone(),
                        title: chat.title.clone(),
                    },
                ));
                sizes::picked(ui, rect, selected, &mut state.scroll_to_selected);
                let response = row(ui, &painter, (rect, id), line, look, state, selected);
                if response.clicked() {
                    state.selected = Some(pick);
                }
                if response.hovered() {
                    resting = Some((rect, chat.clone()));
                }
            }
            ServerLine::Quiet { .. } | ServerLine::Hidden { .. } => {
                row(ui, &painter, (rect, id), line, look, state, false);
            }
        }
    }
    rest_hover(ui, look, resting);
    rects
}

/// The hover panel of the server chat the pointer rests on.
pub(super) fn rest_hover(
    ui: &Ui,
    look: &Look,
    resting: Option<(Rect, Box<crate::plugins::fleet::model::Chat>)>,
) {
    let menu_open = egui::Popup::is_any_open(ui.ctx());
    if let Some((row, mut chat)) = resting.filter(|_| !menu_open) {
        let still = ui.ctx().input(|i| i.pointer.time_since_last_movement());
        if still >= hover::DELAY {
            // A click opens a terminal, so the panel must not say "No open
            // window"; the window number is never used for a server chat.
            chat.window = Some(0.into());
            hover::show(ui, row, ui.clip_rect(), &chat, look, None);
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(hover::DELAY - still));
        }
    }
}

/// Draws a server chat row, or a server's quiet or hidden chats' line, and
/// does what a click on it asks: a chat opens a terminal in its folder and
/// has the chat menu; the other lines fold and unfold. Used by the Chats
/// tab and the Servers tab.
pub(super) fn row(
    ui: &mut Ui,
    painter: &Painter,
    (rect, id): (Rect, egui::Id),
    line: &ServerLine,
    look: &Look,
    state: &mut DeckUi,
    selected: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    match line {
        ServerLine::Chat {
            chat,
            server,
            greyed,
            pinned,
            hidden,
            kept,
        } => {
            let mut row = ChatLine {
                chat: (**chat).clone(),
                stand_in: false,
                depth: 0,
                rails: Vec::new(),
                last: false,
                fold: Fold::None,
                // A server chat is never a favorite; its pin is its own.
                favorite: false,
                badge: None,
                kept: *kept,
                hidden: false,
                adding: false,
                icon: Default::default(),
                inbox: state.inbox.server_row(&chat.id),
                no_window: false,
                note: None,
            };
            row.chat.news = row.inbox.is_none() && state.news.unseen_chats.contains(chat.id.key());
            let mut row_painter = painter.clone();
            if *greyed {
                row_painter.multiply_opacity(OFFLINE_OPACITY);
            }
            rows::chat(&row_painter, rect, &row, look, response.hovered(), selected);
            if parts::click_opens(ui, &response, look.settings) {
                terminal::open(server, chat.folder.as_deref());
                inbox::opened(state, &chat.id);
            }
            keep::tip(&response, &row);
            chat_menu(&response, state, server, chat, (*pinned, *hidden, *kept));
        }
        ServerLine::Quiet {
            server,
            chats,
            days,
            open,
        } => {
            let cold = sections::ColdLine {
                chats: *chats,
                days: *days,
                open: *open,
            };
            let hovered = response.hovered() || selected;
            sections::cold(painter, rect, &cold, look, hovered, false);
            if response.clicked() {
                toggle(&mut state.servers.quiet_open, server);
            }
        }
        ServerLine::Hidden {
            server,
            chats,
            open,
        } => {
            let hidden = HiddenLine {
                chats: *chats,
                open: *open,
            };
            rows::hidden(painter, rect, &hidden, look, response.hovered() || selected);
            if response.clicked() {
                toggle(&mut state.servers.hidden_open, server);
            }
        }
        ServerLine::Server(_) => {}
    }
    response
}

/// Adds the server to the set, or takes it out when it is there.
pub(super) fn toggle(set: &mut std::collections::BTreeSet<String>, server: &str) {
    if !set.remove(server) {
        set.insert(server.to_string());
    }
}

/// The right-click menu of a server chat.
fn chat_menu(
    response: &Response,
    state: &mut DeckUi,
    server: &str,
    chat: &crate::plugins::fleet::model::Chat,
    (pinned, hidden, kept): (bool, bool, bool),
) {
    let window = state.window;
    let saved = &mut state.saved;
    super::super::scale::context_menu(response, |ui| {
        let item = |ui: &mut Ui, label: &str, keys: &str| {
            let mut button = egui::Button::new(label);
            if !keys.is_empty() {
                button = button.shortcut_text(keys);
            }
            ui.add(button).clicked()
        };
        if item(ui, OPEN_TERMINAL, "Enter") {
            terminal::open(server, chat.folder.as_deref());
            ui.close();
        }
        if let Some(fork) = &chat.fork {
            if item(ui, FORK, "") {
                terminal::open_fork(server, fork, &chat.id, &chat.title);
                ui.close();
            }
        }
        if item(ui, if pinned { UNPIN } else { PIN }, "") {
            if pinned {
                saved.pinned.remove(chat.id.key());
            } else {
                saved.pinned.insert(chat.id.to_string());
            }
            ui.close();
        }
        if item(ui, if kept { keep::STOP } else { keep::KEEP }, "K") {
            keep::set(saved, &chat.id, &chat.title, !kept);
            ui.close();
        }
        if item(ui, if hidden { SHOW } else { HIDE }, "") {
            if hidden {
                saved.hidden.remove(chat.id.key());
            } else {
                saved.hidden.insert(chat.id.to_string());
            }
            ui.close();
        }
        if item(ui, COPY, "Ctrl+C") {
            copy(window, &chat.title);
            ui.close();
        }
        ui.separator();
        let path = chat.folder.clone();
        if ui
            .add_enabled(path.is_some(), egui::Button::new(COPY_PATH))
            .clicked()
        {
            copy(window, path.as_deref().unwrap_or_default());
            ui.close();
        }
    });
}

pub(super) fn copy(window: isize, words: &str) {
    if !clipboard::put_text(window as HWND, words) {
        log::warn!("Fleet: could not open the clipboard");
    }
}

/// The server icon of a server's line and its hover panel: two stacked
/// rounded boxes with a short line in each, in a 14 px square.
pub(crate) fn server_icon(painter: &Painter, at: egui::Pos2, colour: Color32) {
    let stroke = egui::Stroke::new(1.3, colour);
    for top in [2.0, 7.4] {
        let rect = Rect::from_min_size(pos2(at.x + 2.0, at.y + top), vec2(10.0, 4.6));
        painter.rect_stroke(rect, 1.2, stroke, egui::StrokeKind::Middle);
        let y = rect.center().y;
        painter.line_segment(
            [pos2(rect.left() + 2.2, y), pos2(rect.left() + 4.6, y)],
            stroke,
        );
    }
}

/// The icon's colour and the status dot's: online or not.
pub(super) fn colours(online: bool, tokens: &theme::Tokens) -> (Color32, Color32) {
    if online {
        (tokens.text_secondary, tokens.success)
    } else {
        (tokens.text_disabled, tokens.text_disabled)
    }
}

/// The hover panel of a server's line: the icon, the first line and the
/// status dot, then the other lines.
pub(super) fn server_hover(ui: &mut Ui, host: &super::HostView, words: &str) {
    let tokens = theme::Tokens::get(ui.ctx());
    let (icon, dot) = colours(host.online, &tokens);
    let mut lines = words.lines();
    let first = lines.next().unwrap_or_default();
    // "home2 · online", the dot, then "· checked 20 s ago".
    let parts: Vec<&str> = first.splitn(3, " \u{b7} ").collect();
    let (head, rest) = match parts.as_slice() {
        [name, state, rest] => (format!("{name} \u{b7} {state}"), Some(*rest)),
        _ => (first.to_string(), None),
    };
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
        server_icon(ui.painter(), rect.min, icon);
        ui.label(head);
        let (rect, _) = ui.allocate_exact_size(vec2(DOT, ICON), Sense::hover());
        ui.painter().circle_filled(rect.center(), DOT / 2.0, dot);
        if let Some(rest) = rest {
            ui.label(format!("\u{b7} {rest}"));
        }
    });
    for line in lines {
        ui.label(line);
    }
}

/// Whether the list has anything to show: PC lines or server groups.
pub fn has_lines(lines: &[Line], state: &DeckUi) -> bool {
    !lines.is_empty() || state.servers.is_on()
}
