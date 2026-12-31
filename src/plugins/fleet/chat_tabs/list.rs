//! All open tabs in a list: over the page while Ctrl+Tab is held, the tab
//! used last first, and under the button at the end of the row, in the order
//! of the row, with when each was used and the tabs closed lately under them.

use egui::{
    pos2, vec2, Align2, Color32, CursorIcon, Painter, Rect, Response, ScrollArea, Sense,
    StrokeKind, Ui,
};

use super::super::icons::draw as emoji;
use super::super::marks;
use super::super::menu_keys;
use super::super::page::walk::words;
use super::super::rows::Look;
use super::super::scale;
use super::super::window::DeckUi;
use super::super::MarkStyle;
use super::draw::{name_job, pin, PIN};
use super::face::{self, Face, Gone};
use super::Act;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

pub const HEAD: &str = "Open tabs, last used first";
/// Over the open tabs under the button, and over the closed ones.
pub const OPEN: &str = "Open tabs";
pub const CLOSED: &str = "Closed lately";
/// The keys of the list under the button.
pub const KEYS: &str = "Ctrl+Shift+A";
/// In place of the time, for the preview, a pinned tab and the picked one.
pub const PREVIEW: &str = "temporary";
pub const PINNED: &str = "pinned";
pub const NOW: &str = "now";
const YESTERDAY: &str = "yesterday";
const DAY_MS: u64 = 24 * 60 * 60 * 1000;

const WIDTH: f32 = 430.0;
const MENU_WIDTH: f32 = 360.0;
const LINE: f32 = 30.0;
const HEAD_HEIGHT: f32 = 28.0;
const PAD: f32 = 6.0;
const IN: f32 = 10.0;
const GAP: f32 = 7.0;
const SMALL: f32 = 12.0;
/// The list is so far below the row of tabs, where there is room.
const TOP: f32 = 80.0;

/// The list of Ctrl+Tab. The tab that was clicked in it.
pub fn switcher(ui: &mut Ui, page: Rect, look: &Look, state: &mut DeckUi) -> Option<u64> {
    let switch = state.chat_tabs.switch.as_ref().filter(|it| it.shows)?;
    let row = &state.chat_tabs.row;
    let marked = switch.order.get(switch.at).copied();
    let tabs = switch.order.iter().filter_map(|slot| row.get(*slot));
    let faces: Vec<Face> = tabs.filter_map(|tab| face::of(state, tab)).collect();
    if faces.is_empty() {
        return None;
    }
    let tokens = look.tokens;
    let width = WIDTH.min(page.width() - 2.0 * PAD);
    let around = HEAD_HEIGHT + 2.0 * PAD;
    let room = page.height() - around - 2.0 * PAD;
    let fits = ((room / LINE).floor().max(1.0) as usize).min(faces.len());
    let height = around + fits as f32 * LINE;
    let top = (page.top() + TOP).min(page.bottom() - height - PAD);
    let left = page.center().x - width / 2.0;
    let rect = Rect::from_min_size(pos2(left, top.max(page.top())), vec2(width, height));
    let painter = scale::over(ui, "fleet-open-tabs");
    let radius = tokens.radius_tile;
    painter.add(theme::window_shadow(tokens).as_shape(rect, radius));
    painter.rect(
        rect,
        radius,
        tokens.elevated_bg,
        theme::line(ui.ctx(), tokens.border),
        StrokeKind::Inside,
    );
    painter.text(
        pos2(rect.left() + PAD + IN, rect.top() + PAD + HEAD_HEIGHT / 2.0),
        Align2::LEFT_CENTER,
        HEAD,
        theme::regular(SMALL),
        tokens.text_secondary,
    );
    // Over the page's own widgets: nothing under the list is clicked.
    ui.interact(rect, ui.id().with("fleet-open-tabs"), Sense::click());
    let at = faces.iter().position(|face| Some(face.slot) == marked);
    let first = at.map_or(0, |at| (at + 1).saturating_sub(fits));
    let mut clicked = None;
    for (place, face) in faces.iter().skip(first).take(fits).enumerate() {
        let min = pos2(
            rect.left() + PAD,
            rect.top() + PAD + HEAD_HEIGHT + place as f32 * LINE,
        );
        let line = Rect::from_min_size(min, vec2(width - 2.0 * PAD, LINE));
        let id = ui.id().with(("fleet-open-tab", face.slot));
        let response = ui.interact(line, id, Sense::click());
        let is_marked = Some(face.slot) == marked;
        let when = kind(face).unwrap_or_default();
        let on = (is_marked, response.hovered());
        paint(&painter, line, (face, when), on, look);
        if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            clicked = Some(face.slot);
        }
    }
    clicked
}

/// The word for a pinned tab and for the preview.
fn kind(face: &Face) -> Option<&'static str> {
    match face {
        face if face.pinned => Some(PINNED),
        face if face.preview => Some(PREVIEW),
        _ => None,
    }
}

/// When an open tab was used last.
fn used(face: &Face, now: u64) -> String {
    match kind(face) {
        Some(kind) => kind.to_string(),
        None if face.picked => NOW.to_string(),
        None => ago(face.used_ms, now),
    }
}

fn ago(at: u64, now: u64) -> String {
    match now.saturating_sub(at) / DAY_MS {
        1 => YESTERDAY.to_string(),
        _ => words::ago(at, now),
    }
}

/// What the button's menu opens: the open tabs and those closed lately, each
/// under its heading. What was picked in it.
pub fn menu(ui: &mut Ui, faces: &[Face], closed: &[Gone], look: &Look) -> Option<Act> {
    let mut chosen = None;
    let mut rows: Vec<Response> = Vec::new();
    let most = ui.ctx().content_rect().height() / scale::factor(ui).max(1.0) - 80.0;
    let mut row = |ui: &mut Ui, face: &Face, when: &str, act: Act| {
        let (line, response) = ui.allocate_exact_size(vec2(MENU_WIDTH, LINE), Sense::click());
        let on = response.hovered() || response.has_focus();
        if response.has_focus() {
            response.scroll_to_me(None);
        }
        paint(ui.painter(), line, (face, when), (face.picked, on), look);
        if response.clicked() {
            chosen = Some(act);
        }
        rows.push(response);
    };
    ScrollArea::vertical()
        .max_height(most.max(LINE))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            heading(ui, OPEN, look);
            for face in faces {
                row(ui, face, &used(face, look.now), Act::Pick(face.slot));
            }
            if !closed.is_empty() {
                heading(ui, CLOSED, look);
            }
            for gone in closed {
                let when = ago(gone.closed_ms, look.now);
                row(ui, &gone.face, &when, Act::Back(gone.chat.clone()));
            }
        });
    menu_keys::walk(ui, &rows);
    if chosen.is_some() {
        ui.close();
    }
    chosen
}

fn heading(ui: &mut Ui, words: &str, look: &Look) {
    let (line, _) = ui.allocate_exact_size(vec2(MENU_WIDTH, HEAD_HEIGHT), Sense::hover());
    ui.painter().text(
        pos2(line.left() + IN, line.center().y),
        Align2::LEFT_CENTER,
        words,
        theme::regular(SMALL),
        look.tokens.text_secondary,
    );
}

/// A row: the marks and the name of the tab, its project, and `when`.
fn paint(
    painter: &Painter,
    line: Rect,
    (face, when): (&Face, &str),
    (marked, on): (bool, bool),
    look: &Look,
) {
    let tokens: &Tokens = look.tokens;
    let radius = tokens.radius_row;
    if marked {
        painter.rect(
            line,
            radius,
            tokens.selection_bg,
            theme::line(painter.ctx(), tokens.accent),
            StrokeKind::Inside,
        );
    } else if on {
        painter.rect_filled(line, radius, tokens.hover_bg);
    }
    let middle = line.center().y;
    let mut x = line.left() + IN;
    if face.pinned {
        pin(painter, pos2(x, middle), tokens);
        x += PIN + GAP;
    }
    if let Some(mark) = face.mark {
        let at = pos2(x, middle - marks::SIZE / 2.0);
        marks::paint(painter, at, mark, MarkStyle::Shapes, tokens, look.clock);
    }
    x += marks::SIZE + GAP;
    if face.icon.emoji().is_some() {
        x += emoji::row(painter, x, middle, &face.icon, tokens);
    }
    let mut end = line.right() - IN;
    let grey = tokens.text_secondary;
    // Never cut: the project gives way to it.
    let mut when = when.to_string();
    if !when.is_empty() && !face.project.is_empty() {
        when.insert_str(0, " \u{b7} ");
    }
    let when = cut(painter, &when, theme::regular(SMALL), grey, 200.0);
    end -= when.size().x;
    let place = pos2(end, middle - when.size().y / 2.0);
    painter.galley(place, when, Color32::PLACEHOLDER);
    // The name has the most room, but never all of it.
    let whole = (end - x - GAP).max(1.0);
    let small = theme::regular(SMALL);
    let project = cut(painter, &face.project, small, grey, whole * 0.45);
    let left = whole - project.size().x;
    let name = painter.layout_job(name_job(
        &face.name,
        face.preview,
        tokens.text_primary,
        left,
    ));
    let place = pos2(end - project.size().x, middle - project.size().y / 2.0);
    painter.galley(place, project, Color32::PLACEHOLDER);
    let place = pos2(x, middle - name.size().y / 2.0);
    painter.galley(place, name, Color32::PLACEHOLDER);
}

fn cut(
    painter: &Painter,
    words: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = text::job(words, font, colour, None);
    super::draw::one_line(&mut job, width);
    painter.layout_job(job)
}
