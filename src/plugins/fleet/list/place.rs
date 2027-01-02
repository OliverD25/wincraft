//! Where each line of the list stands. A line is a row of its own under the
//! one before; the sub-sessions of a chat can be small buttons beside one
//! another (`subs::buttons`).

use egui::{pos2, vec2, Painter, Rect, Vec2};

use super::super::favorites::draw::{room, shifted};
use super::super::model::Line;
use super::super::note;
use super::super::rows::{self, Look};
use super::super::subs::{buttons, view};

/// Above and under the buttons of a chat.
const OVER: f32 = 2.0;
const UNDER: f32 = 6.0;

pub(super) struct Place {
    /// Its gap above included.
    pub(super) rect: Rect,
    /// What a dragged line meets: a button's reach to the end of its block.
    pub(super) bottom: f32,
    /// For a button: which block of buttons it is in.
    pub(super) block: Option<usize>,
    /// The box of a note that is written on a button.
    pub(super) note: Option<Rect>,
}

/// The places from the list's top left corner, and how high they are
/// together.
pub(super) fn places(
    painter: &Painter,
    lines: &[Line],
    width: f32,
    noting: Option<&str>,
    look: &Look,
) -> (Vec<Place>, f32) {
    let mut all: Vec<Place> = Vec::with_capacity(lines.len());
    let mut top = 0.0;
    let mut blocks = 0;
    while let Some(line) = lines.get(all.len()) {
        let at = all.len();
        let rest = &lines[at..];
        let count = rest.iter().take_while(|line| is_button(line, look)).count();
        if count > 0 {
            top = block(
                painter,
                &rest[..count],
                (width, top),
                noting,
                &mut all,
                blocks,
            );
            blocks += 1;
            continue;
        }
        let high = rows::height(line, at == 0, look.settings) + note::extra(line, noting);
        let rect = Rect::from_min_size(pos2(0.0, top), vec2(width, high));
        top += high;
        all.push(Place {
            rect,
            bottom: top,
            block: None,
            note: None,
        });
    }
    (all, top)
}

fn is_button(line: &Line, look: &Look) -> bool {
    let view = match line {
        Line::Chat(row) => view::of(row, look.settings),
        Line::HiddenSubs(_) => Some(look.settings.subs_list),
        _ => None,
    };
    view == Some(view::View::Buttons)
}

/// Places one block of buttons; returns where it ends.
fn block(
    painter: &Painter,
    lines: &[Line],
    (width, top): (f32, f32),
    noting: Option<&str>,
    all: &mut Vec<Place>,
    block: usize,
) -> f32 {
    let row = Rect::from_min_size(pos2(0.0, top), vec2(width, buttons::HIGH));
    let left = match &lines[0] {
        Line::Chat(first) => shifted(row, first).left(),
        Line::HiddenSubs(line) => row.left() + room(line.badge.is_some()),
        _ => row.left(),
    };
    // The marks stand where those of the thin lines do.
    let left = left + rows::mark_left(1) - buttons::PAD;
    let wide = (width - rows::PAD_RIGHT - left).max(buttons::HIGH);
    let widths = lines.iter().map(|line| buttons::width(painter, line));
    let widths: Vec<f32> = widths.collect();
    let noted = lines
        .iter()
        .position(|line| matches!(line, Line::Chat(row) if noting == Some(row.chat.id.key())));
    let flow = buttons::flow(&widths, (wide, wide), noted);
    let end = top + OVER + flow.high + UNDER;
    let flow = flow.moved(Vec2::new(left, top + OVER));
    let count = flow.places.len();
    for (at, rect) in flow.places.into_iter().enumerate() {
        all.push(Place {
            rect,
            bottom: if at + 1 == count { end } else { rect.bottom() },
            block: Some(block),
            note: flow.note.filter(|_| noted == Some(at)),
        });
    }
    end
}
