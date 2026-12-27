//! The rows of the quick jump: the status mark, the icon, the name, the
//! project in grey, and at the right the small words and the age.

use egui::{pos2, vec2, CursorIcon, Painter, Rect, ScrollArea, Sense, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::chat_tabs::rules;
use super::super::icons::draw as emoji;
use super::super::labels::time_label;
use super::super::marks;
use super::super::overlay::{job, lit, Act};
use super::super::page::lines;
use super::super::rows::{cut, put, Look};
use super::super::MarkStyle;
use super::sessions::Session;
use super::Jump;

pub const LINE: f32 = 30.0;
/// The mark on a session that has a tab.
pub const OPEN: &str = "open";

pub const IN: f32 = 10.0;
pub const GAP: f32 = 7.0;
pub const PART: f32 = 10.0;
pub const NAME: f32 = 14.0;
pub const SMALL: f32 = 12.0;
pub const AGE: f32 = 44.0;
const TAG_PAD: f32 = 5.0;
const TAG_HIGH: f32 = 17.0;
/// The name has the most room when the project does not fit after it.
pub const NAME_PART: f32 = 0.7;

/// "No session matches “zeta”."
pub fn none(text: &str) -> String {
    format!("No session matches \u{201c}{}\u{201d}.", text.trim())
}

pub fn rows(ui: &mut Ui, look: &Look, jump: &mut Jump) -> Option<Act> {
    let tokens = look.tokens;
    let room = ui.max_rect();
    if jump.found.is_empty() {
        let font = theme::regular(NAME);
        let words = none(&jump.text);
        let words = lines::cut(
            ui.painter(),
            &words,
            font,
            tokens.text_secondary,
            room.width() - 2.0 * IN,
        );
        put(ui.painter(), room.left() + IN, room.center().y, words);
        return None;
    }
    let marked = jump.at();
    if let Some(at) = marked.filter(|_| std::mem::take(&mut jump.reveal)) {
        let top = at as f32 * LINE;
        jump.scrolled = rules::reveal(jump.scrolled, (top, top + LINE), room.height());
    }
    let mut act = None;
    let out = ScrollArea::vertical()
        .id_salt("fleet-jump")
        .auto_shrink(false)
        .vertical_scroll_offset(jump.scrolled)
        .show_viewport(ui, |ui, view| {
            let area = ui.max_rect();
            ui.set_height(jump.found.len() as f32 * LINE);
            let first = (view.top() / LINE).floor().max(0.0) as usize;
            let last = (view.bottom() / LINE).ceil() as usize;
            for at in first..last.min(jump.found.len()) {
                let one = &jump.sessions[jump.found[at]];
                let min = pos2(area.left(), area.top() + at as f32 * LINE);
                let line = Rect::from_min_size(min, vec2(area.width(), LINE));
                let id = ui.id().with(("fleet-jump", one.chat.id.as_str()));
                let response = ui
                    .interact(line, id, Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let on = (marked == Some(at), response.hovered());
                row(ui.painter(), line, one, on, (&jump.text, look));
                if response.middle_clicked() {
                    act = Some(Act::Stay(one.chat.id.clone()));
                } else if response.clicked() {
                    act = Some(Act::Show(one.chat.id.clone()));
                }
            }
        });
    jump.scrolled = out.state.offset.y;
    act
}

fn row(
    painter: &Painter,
    line: Rect,
    one: &Session,
    (marked, hovered): (bool, bool),
    (typed, look): (&str, &Look),
) {
    let tokens = look.tokens;
    if marked {
        painter.rect(
            line,
            tokens.radius_row,
            tokens.selection_bg,
            theme::line(painter.ctx(), tokens.accent),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(line, tokens.radius_row, tokens.hover_bg);
    }
    let chat = &one.chat;
    let grey = tokens.text_secondary;
    let small = || theme::regular(SMALL);
    let middle = line.center().y;
    let mut x = line.left() + IN;
    let at = pos2(x, middle - marks::SIZE / 2.0);
    marks::paint(
        painter,
        at,
        chat.mark,
        MarkStyle::Shapes,
        tokens,
        look.clock,
    );
    x += marks::SIZE + GAP;
    x += emoji::row(painter, x, middle, &one.icon, tokens);

    let mut right = line.right() - IN;
    if chat.since.is_some() {
        let age = lines::cut(
            painter,
            &time_label(chat.since, look.now),
            small(),
            grey,
            AGE,
        );
        put(painter, right - age.size().x, middle, age);
    }
    right -= AGE + GAP;
    if one.open {
        right -= tag(painter, right, middle, marked, tokens) + GAP;
    }
    if let Some(word) = one.kind.word() {
        let word = lines::cut(painter, word, small(), grey, line.width() * 0.2);
        right -= word.size().x;
        put(painter, right, middle, word);
        right -= PART;
    }

    let room = (right - x).max(1.0);
    let lit_name = lit(&chat.title, typed);
    let project = chat.project.as_deref().unwrap_or_default();
    // A server's chat has the whole path of its folder.
    let project = project.rsplit('/').next().unwrap_or_default();
    // The search looks into the project only when the name does not match.
    let lit_project = if lit_name.is_empty() {
        lit(project, typed)
    } else {
        Vec::new()
    };
    let project = job(project, &lit_project, small(), grey, tokens);
    let project = cut(painter, project, room * (1.0 - NAME_PART));
    let beside = if project.is_empty() {
        0.0
    } else {
        PART + project.size().x
    };
    let name = job(
        &chat.title,
        &lit_name,
        theme::regular(NAME),
        tokens.text_primary,
        tokens,
    );
    let name = cut(painter, name, room - beside);
    x += put(painter, x, middle, name) + PART;
    put(painter, x, middle, project);
}

/// "open" in a small frame that ends at `right`; its width.
fn tag(painter: &Painter, right: f32, middle: f32, marked: bool, tokens: &Tokens) -> f32 {
    let job = text::job(OPEN, theme::regular(SMALL), tokens.text_secondary, None);
    let word = painter.layout_job(job);
    let size = vec2(word.size().x + 2.0 * TAG_PAD, TAG_HIGH);
    let frame = Rect::from_min_size(pos2(right - size.x, middle - size.y / 2.0), size);
    // The usual frame is lost on the marked row's own colour.
    let colour = if marked {
        tokens.text_disabled
    } else {
        tokens.border
    };
    let line = theme::line(painter.ctx(), colour);
    painter.rect_stroke(frame, 3.0, line, StrokeKind::Inside);
    put(painter, frame.left() + TAG_PAD, middle, word);
    size.x
}
