//! Where each sub-session under the chat's title stands, in each view: the
//! one place that says how high the block is.

use std::sync::Arc;

use egui::{pos2, vec2, Painter, Rect, Ui};

use super::super::model::Line;
use super::super::note;
use super::super::rows::{self, Look};
use super::super::window::DeckUi;
use super::view::{View, ICONS};
use super::{buttons, has_keys, note_area, Family};

/// The line "Sub-sessions 3" with the icons.
pub const HEAD: f32 = 26.0;
/// The names and the buttons start under the chat's title.
pub const PAD: f32 = 20.0;
pub const PAD_RIGHT: f32 = 12.0;
const GAP: f32 = 8.0;
/// Between the block and the names of the pages.
const UNDER: f32 = 6.0;
/// It takes at most a third of the height, then it scrolls.
const PART: f32 = 3.0;

/// The block for what the right part shows.
pub struct Block {
    pub family: Arc<Family>,
    /// The place of each line, from the top left corner of what scrolls.
    pub places: Vec<Rect>,
    /// The box of the note that is written on a button.
    pub note: Option<Rect>,
    /// How high what scrolls is.
    pub inner: f32,
    /// How high the block is.
    pub high: f32,
}

/// The block and its places. None for a chat with no sub-sessions.
pub fn room(ui: &Ui, state: &mut DeckUi, page: Rect, look: &Look) -> Option<Block> {
    let Some(family) = super::family(state, look.now) else {
        state.subs.focused = false;
        state.subs.spots.clear();
        note_area(ui, state, None);
        return None;
    };
    let most = (page.height() / PART).floor();
    let noting = state.noting.as_ref().filter(|_| has_keys(state));
    let noting = noting.map(|noting| noting.id.as_str());
    let laid = match look.settings.subs_right {
        View::Buttons => as_buttons(ui.painter(), &family, page.width(), most, noting),
        _ => as_rows(&family, page.width(), noting, look),
    };
    let (places, note, inner) = laid;
    let head = match look.settings.subs_right {
        View::Buttons => 0.0,
        _ => HEAD,
    };
    let high = (head + inner + UNDER).min(most.max(head + rows::ROW_TWO));
    Some(Block {
        family,
        places,
        note,
        inner,
        high: high.ceil(),
    })
}

type Laid = (Vec<Rect>, Option<Rect>, f32);

fn as_rows(family: &Family, width: f32, noting: Option<&str>, look: &Look) -> Laid {
    let mut top = 0.0;
    let place = |line: &Line| {
        let high = rows::height(line, false, look.settings) + note::extra(line, noting);
        let row = Rect::from_min_size(pos2(0.0, top), vec2(width, high));
        top += high;
        row
    };
    let places = family.rows.iter().map(place).collect();
    (places, None, top)
}

fn as_buttons(
    painter: &Painter,
    family: &Family,
    width: f32,
    most: f32,
    noting: Option<&str>,
) -> Laid {
    let rows = &family.rows;
    let widths = rows.iter().map(|line| buttons::width(painter, line));
    let widths: Vec<f32> = widths.collect();
    let is_noted =
        |line: &Line| matches!(line, Line::Chat(row) if noting == Some(row.chat.id.key()));
    let noted = rows.iter().position(is_noted);
    let whole = width - PAD - PAD_RIGHT;
    let beside = whole - ICONS - GAP;
    let mut flow = buttons::flow(&widths, (beside, whole), noted);
    if flow.high + UNDER > most {
        // The icons stay where they are, so no button may scroll under them.
        flow = buttons::flow(&widths, (beside, beside), noted);
    }
    let high = flow.high;
    let flow = flow.moved(vec2(PAD, 0.0));
    (flow.places, flow.note, high)
}
