//! The row of tabs over the page of the right part. The picked tab has the
//! page's colour and a line of the accent colour on top, and the preview has
//! its name in italics. Tabs get narrower before the row scrolls.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Color32, Galley, Id, Painter, Rect, Response, Sense, Ui, UiBuilder};

use super::super::icons::draw as emoji;
use super::super::marks;
use super::super::menu_keys;
use super::super::rows::Look;
use super::super::scale::Tips;
use super::super::window::DeckUi;
use super::super::MarkStyle;
use super::face::{self, Face};
use super::rules::{dropped_at, reveal, widths};
use super::{list, menu, Act};
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};
use crate::ui::widgets::text;

const WIDEST: f32 = 230.0;
const LEAST: f32 = 120.0;
const PAD: f32 = 10.0;
const GAP: f32 = 7.0;
/// The cross, and the ground it has under the mouse.
const CROSS: f32 = 12.0;
const CROSS_BOX: f32 = 20.0;
const CROSS_RIGHT: f32 = 6.0;
const DOT: f32 = 7.0;
/// The line on the picked tab.
const LINE: f32 = 2.0;
const NAME: f32 = 13.0;
/// The button that lists all tabs.
const BUTTON: f32 = 46.0;
const ARROW: f32 = 12.0;
/// The mark of a pinned tab, before its status mark.
pub const PIN: f32 = 12.0;
const PIN_GAP: f32 = 5.0;

pub const CLOSE_TIP: &str = "Close (Ctrl+W)";
pub const ALL_TIP: &str = "Open tabs, and those closed lately (Ctrl+Shift+A)";
pub const PINNED_TIP: &str =
    "Pinned: it stands first and never closes by itself. Ctrl+Shift+P takes the pin off.";
pub const MOVE_TIP: &str = "Drag it to move it, or press Ctrl+Shift+PgUp or Ctrl+Shift+PgDn";
pub const PREVIEW_TIP: &str =
    "Temporary: the next chat you pick takes its place. Double-click it to keep it open, or press T in the list.";

/// The name of a tab, on one line no wider than `width`.
pub fn name_job(name: &str, preview: bool, colour: Color32, width: f32) -> LayoutJob {
    let mut job = text::job(name, theme::regular(NAME), colour, None);
    for section in &mut job.sections {
        section.format.italics = preview;
    }
    one_line(&mut job, width);
    job
}

pub fn one_line(job: &mut LayoutJob, width: f32) {
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
}

/// All of a tab but its name.
fn around(face: &Face) -> f32 {
    let icon = if face.icon.emoji().is_some() {
        emoji::EM + emoji::GAP
    } else {
        0.0
    };
    let pin = if face.pinned { PIN + PIN_GAP } else { 0.0 };
    // A pinned tab has no cross: its name gets the room, and no wrong click
    // closes it.
    let end = if face.pinned && !face.news {
        PAD
    } else {
        GAP + CROSS_BOX + CROSS_RIGHT
    };
    PAD + pin + marks::SIZE + GAP + icon + end
}

/// Draws the row in `strip`, and says what was clicked.
pub fn show(ui: &mut Ui, strip: Rect, look: &Look, state: &mut DeckUi) -> Option<Act> {
    let tokens = look.tokens;
    ui.painter().rect_filled(strip, 0.0, tokens.panel_bg);
    ui.painter().hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let faces = face::all(state);
    let room = strip.with_max_x(strip.right() - BUTTON);
    let wanted: Vec<f32> = faces
        .iter()
        .map(|face| {
            let job = name_job(&face.name, face.preview, Color32::PLACEHOLDER, WIDEST);
            let name = ui.painter().layout_job(job).size().x;
            (around(face) + name.ceil() + 1.0).min(WIDEST)
        })
        .collect();
    // The names keep their room beside a pin.
    let has_pin = faces.iter().any(|face| face.pinned);
    let least = LEAST + if has_pin { PIN + PIN_GAP } else { 0.0 };
    let wide = widths(&wanted, least, room.width());
    scroll(ui, room, &faces, &wide, state);
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-chat-tabs").max_rect(room));
    part.set_clip_rect(room.intersect(ui.clip_rect()));
    let mut act = None;
    let mut x = room.left() - state.chat_tabs.scrolled;
    for (face, width) in faces.iter().zip(&wide) {
        let rect = Rect::from_min_size(pos2(x, strip.top()), vec2(*width, strip.height()));
        x = rect.right();
        let response = tab(&part, rect, face, look, state, &mut act);
        if response.dragged() {
            if let Some(at) = response.interact_pointer_pos() {
                drag(state, face.slot, &faces, &wide, at.x - room.left());
            }
        }
    }
    let button = strip.with_min_x(room.right());
    if wide.iter().sum::<f32>() > room.width() {
        let line = theme::line(ui.ctx(), tokens.border);
        ui.painter().vline(button.left(), button.y_range(), line);
    }
    all_button(ui, button, &faces, look, state).or(act)
}

/// The wheel over the row, and the picked tab in view whenever another one
/// is picked or the row has other room.
fn scroll(ui: &Ui, room: Rect, faces: &[Face], wide: &[f32], state: &mut DeckUi) {
    let tabs = &mut state.chat_tabs;
    let all: f32 = wide.iter().sum();
    let most = (all - room.width()).max(0.0);
    if ui.rect_contains_pointer(room) {
        let wheel = ui.input(|i| i.smooth_scroll_delta);
        tabs.scrolled -= wheel.x + wheel.y;
    }
    let picked = faces.iter().position(|face| face.picked);
    if let Some(at) = picked {
        let now = (faces[at].slot, faces.len(), room.width().round() as u32);
        if tabs.revealed != Some(now) || tabs.drag == Some(now.0) {
            tabs.revealed = Some(now);
            let left: f32 = wide[..at].iter().sum();
            tabs.scrolled = reveal(tabs.scrolled, (left, left + wide[at]), room.width());
        }
    }
    tabs.scrolled = tabs.scrolled.clamp(0.0, most);
}

/// The dragged tab goes where the mouse is, a pinned one among the pinned
/// ones. The preview stays from then on.
fn drag(state: &mut DeckUi, slot: u64, faces: &[Face], wide: &[f32], x: f32) {
    let others: Vec<f32> = faces
        .iter()
        .zip(wide)
        .filter(|(face, _)| face.slot != slot && !face.preview)
        .map(|(_, width)| *width)
        .collect();
    let at = dropped_at(&others, x + state.chat_tabs.scrolled);
    state.chat_tabs.row.move_to(slot, at);
}

fn tab(
    ui: &Ui,
    rect: Rect,
    face: &Face,
    look: &Look,
    state: &mut DeckUi,
    act: &mut Option<Act>,
) -> Response {
    let (tokens, painter) = (look.tokens, ui.painter());
    let id = Id::new(("fleet-chat-tab", face.slot));
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let cross = Rect::from_center_size(
        pos2(
            rect.right() - CROSS_RIGHT - CROSS_BOX / 2.0,
            rect.center().y,
        ),
        vec2(CROSS_BOX, CROSS_BOX),
    );
    let close = (!face.pinned).then(|| ui.interact(cross, id.with("close"), Sense::click()));
    let on_cross = close.as_ref().is_some_and(Response::hovered);
    let dragged = state.chat_tabs.drag == Some(face.slot);
    let hovered = response.hovered() || on_cross || dragged;
    ground(ui, rect, face, hovered, tokens);
    let bright = face.picked || hovered;
    // The name has the room of a cross that does not show.
    let has_cross = bright && !face.pinned;
    let end = if has_cross || face.news {
        cross.left() - GAP
    } else {
        rect.right() - PAD
    };
    content(painter, rect, end, face, bright, look);
    if has_cross {
        if on_cross {
            painter.rect_filled(cross, 4.0, tokens.hover_bg);
        }
        let colour = if on_cross || face.picked {
            tokens.text_primary
        } else {
            tokens.text_secondary
        };
        let cross = Rect::from_center_size(cross.center(), vec2(CROSS, CROSS));
        icons::paint(painter, cross, Icon::Close, colour);
    } else if face.news {
        painter.circle_filled(cross.center(), DOT / 2.0, tokens.accent);
    }
    let closes = |close: &Response| close.clicked() || close.middle_clicked();
    if response.middle_clicked() || close.as_ref().is_some_and(closes) {
        *act = Some(Act::Close(face.slot));
    } else if response.double_clicked() {
        *act = Some(Act::Keep(face.slot));
    } else if response.clicked() {
        *act = Some(Act::Pick(face.slot));
    }
    if response.drag_started_by(egui::PointerButton::Primary) {
        state.chat_tabs.drag = Some(face.slot);
        super::keep_slot(state, face.slot);
    }
    if response.drag_stopped() {
        state.chat_tabs.drag = None;
    }
    let picked = menu::show(&response, face, state);
    if picked.is_some() {
        *act = picked;
    }
    // Over the cross the mouse is over the tab too.
    if let Some(close) = close.filter(Response::hovered) {
        close.tip(CLOSE_TIP);
    } else if !dragged {
        response.clone().tip(tip(face));
    }
    response
}

/// The whole name, the project, and what can be done.
fn tip(face: &Face) -> String {
    let more = match face {
        face if face.pinned => PINNED_TIP,
        face if face.preview => PREVIEW_TIP,
        _ => MOVE_TIP,
    };
    let more = if face.preview && !face.can_stay {
        ""
    } else {
        more
    };
    let lines = [&face.name, &face.project, more];
    let lines: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    lines.join("\n")
}

fn ground(ui: &Ui, rect: Rect, face: &Face, hovered: bool, tokens: &Tokens) {
    let painter = ui.painter();
    if face.picked {
        painter.rect_filled(rect, 0.0, tokens.window_bg);
        let top = rect.with_max_y(rect.top() + LINE);
        painter.rect_filled(top, 0.0, tokens.accent);
    } else if hovered {
        painter.rect_filled(rect.with_max_y(rect.bottom() - 1.0), 0.0, tokens.hover_bg);
    }
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        theme::line(ui.ctx(), tokens.border),
    );
}

fn content(painter: &Painter, rect: Rect, end: f32, face: &Face, bright: bool, look: &Look) {
    let tokens = look.tokens;
    let middle = rect.center().y;
    let mut x = rect.left() + PAD;
    if face.pinned {
        pin(painter, pos2(x, middle), tokens);
        x += PIN + PIN_GAP;
    }
    if let Some(mark) = face.mark {
        let at = pos2(x, middle - marks::SIZE / 2.0);
        marks::paint(painter, at, mark, MarkStyle::Shapes, tokens, look.clock);
    }
    x += marks::SIZE + GAP;
    if face.icon.emoji().is_some() {
        x += emoji::row(painter, x, middle, &face.icon, tokens);
    }
    let colour = if bright {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let name = painter.layout_job(name_job(&face.name, face.preview, colour, end - x));
    painter.galley(
        pos2(x, middle - name.size().y / 2.0),
        name,
        Color32::PLACEHOLDER,
    );
}

/// The mark of a pinned tab, its left end at `at`.
pub fn pin(painter: &Painter, at: egui::Pos2, tokens: &Tokens) {
    let rect = Rect::from_min_size(pos2(at.x, at.y - PIN / 2.0), vec2(PIN, PIN));
    icons::paint(painter, rect, Icon::Pin, tokens.text_secondary);
}

/// How many tabs there are, and in a menu all of them and those closed
/// lately. Ctrl+Shift+A opens it too.
fn all_button(ui: &Ui, rect: Rect, faces: &[Face], look: &Look, state: &mut DeckUi) -> Option<Act> {
    let tokens = look.tokens;
    let id = Id::new("fleet-all-chat-tabs");
    let response = ui.interact(rect.shrink2(vec2(4.0, 4.0)), id, Sense::click());
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(response.rect, tokens.radius_row, tokens.hover_bg);
    }
    let count: Arc<Galley> = painter.layout_job(text::job(
        &faces.len().to_string(),
        theme::regular(NAME),
        tokens.text_secondary,
        None,
    ));
    let whole = count.size().x + 3.0 + ARROW;
    let left = rect.center().x - whole / 2.0;
    let after = left + count.size().x + 3.0;
    let middle = rect.center().y;
    painter.galley(
        pos2(left, middle - count.size().y / 2.0),
        count,
        Color32::PLACEHOLDER,
    );
    let arrow = Rect::from_min_size(pos2(after, middle - ARROW / 2.0), vec2(ARROW, ARROW));
    icons::paint(painter, arrow, Icon::ChevronDown, tokens.text_secondary);
    let response = response.tip(ALL_TIP);
    let by_key = std::mem::take(&mut state.chat_tabs.list_asked);
    let is_open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
    let opens = by_key || response.clicked() && !is_open;
    if opens {
        // The list shows where the closed tab went.
        state.chat_tabs.notice = None;
    }
    let at = response.rect.left_bottom();
    menu_keys::popup_of(&response, opens, by_key, at, |ui| {
        list::menu(ui, faces, &face::closed(state), look)
    })
}
