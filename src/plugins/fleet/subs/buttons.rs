//! A sub-session as a small button: its mark and its short name. Here are
//! the places of the buttons, one after the other in as many lines as they
//! need, how one looks, and the arrow keys between them.

use egui::{pos2, vec2, Color32, CursorIcon, Painter, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use deck_engine::list::outside::OutsideLine;

use crate::core::theme;
use crate::ui::widgets::text;

use super::super::family;
use super::super::marks;
use super::super::model::{ChatLine, Line};
use super::super::rows::{chevron, cut, put, Look, CHEVRON, NOTE};
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::super::MarkStyle;

pub const HIGH: f32 = 24.0;
const GAP: f32 = 6.0;
const LINE_GAP: f32 = 4.0;
pub const PAD: f32 = 8.0;
const MARK_GAP: f32 = 5.0;
const SMALL: f32 = 12.0;
/// A longer name is cut.
const MOST: f32 = 220.0;
const RADIUS: f32 = 5.0;
/// The frame of one that asks.
const FRAME: f32 = 1.5;

/// Where a button is, and which of the blocks of buttons it is in: each main
/// chat has a block of its own.
pub type Spot = (Pick, Rect, usize);

fn words(line: &Line) -> String {
    match line {
        Line::Chat(row) => name(row).to_string(),
        Line::Outside(more) => family::words::more(more.chats),
        _ => String::new(),
    }
}

fn name(row: &ChatLine) -> &str {
    row.subs.short.as_ref().unwrap_or(&row.chat.title)
}

/// How wide the button of the line is. The mark is not looked at, so a
/// question that comes moves nothing.
pub fn width(painter: &Painter, line: &Line) -> f32 {
    let before = match line {
        Line::Outside(_) => CHEVRON,
        _ => marks::SIZE,
    };
    let words = text::job(&words(line), theme::regular(SMALL), Color32::WHITE, None);
    let wide = painter.layout_job(words).size().x.ceil();
    (2.0 * PAD + before + MARK_GAP + wide).min(MOST)
}

/// Buttons one after the other, from their top left corner.
#[derive(Default)]
pub struct Flow {
    pub places: Vec<Rect>,
    /// The box of the note that is written on one of them.
    pub note: Option<Rect>,
    pub high: f32,
}

impl Flow {
    pub fn moved(mut self, by: Vec2) -> Flow {
        let rects = self.places.iter_mut().chain(self.note.as_mut());
        rects.for_each(|rect| *rect = rect.translate(by));
        self
    }
}

/// The places of buttons this wide. `room` is the width of the first line
/// and of the others; the box of the note on the button `noted` stands under
/// the line that button is in.
pub fn flow(widths: &[f32], room: (f32, f32), noted: Option<usize>) -> Flow {
    let mut flow = Flow::default();
    let (mut x, mut top, mut most) = (0.0, 0.0, room.0);
    for (at, wide) in widths.iter().enumerate() {
        if x > 0.0 && x + wide > most {
            let below = flow
                .note
                .map_or(top + HIGH, |note| note.bottom().max(top + HIGH));
            (x, top, most) = (0.0, below + LINE_GAP, room.1);
        }
        let wide = wide.min(most.max(HIGH));
        flow.places
            .push(Rect::from_min_size(pos2(x, top), vec2(wide, HIGH)));
        if noted == Some(at) {
            let size = vec2(room.0.max(room.1), NOTE);
            flow.note = Some(Rect::from_min_size(pos2(0.0, top + HIGH), size));
        }
        x += wide + GAP;
        let note = flow.note.map_or(0.0, |note| note.bottom());
        flow.high = note.max(top + HIGH);
    }
    flow
}

#[derive(Clone, Copy, Default)]
pub struct Looks {
    pub hovered: bool,
    /// The keyboard is on it.
    pub selected: bool,
    /// It is picked, and the keyboard is elsewhere.
    pub quiet: bool,
}

/// The ground and the frame of a button.
fn ground(painter: &Painter, rect: Rect, asks: Option<Color32>, looks: Looks, look: &Look) {
    let tokens = look.tokens;
    painter.rect_filled(rect, RADIUS, tokens.elevated_bg);
    if looks.selected || looks.quiet {
        painter.rect_filled(rect, RADIUS, tokens.selection_bg);
    } else if looks.hovered {
        painter.rect_filled(rect, RADIUS, tokens.hover_bg);
    }
    // A full frame says "it needs you" and nothing else.
    let (wide, colour) = match asks {
        Some(colour) => (FRAME, colour),
        None => (1.0, tokens.border),
    };
    painter.rect_stroke(rect, RADIUS, Stroke::new(wide, colour), StrokeKind::Inside);
    if looks.selected || looks.quiet {
        // The plain accent is too light on this ground in the light theme.
        let line = line_of(rect, asks.is_some(), looks);
        painter.rect_filled(line, 1.0, tokens.accent_hover);
    }
}

/// The line at the bottom of a picked button, thicker while the keyboard is
/// on it. It stands inside the frame of one that asks, so both show.
pub fn line_of(rect: Rect, asks: bool, looks: Looks) -> Rect {
    let high = if looks.selected { 3.0 } else { 2.0 };
    let bottom = rect.bottom() - if asks { FRAME } else { 0.0 };
    let line = rect.shrink2(vec2(RADIUS, 0.0));
    line.with_max_y(bottom).with_min_y(bottom - high)
}

/// The mark shows also while marks are off for the rows: a button has no
/// other word on its status.
pub fn chat(painter: &Painter, rect: Rect, row: &ChatLine, look: &Look, looks: Looks) {
    let tokens = look.tokens;
    let mark = row.chat.mark;
    let asks = mark.asks_user().then(|| marks::colour(mark, tokens));
    ground(painter, rect, asks, looks, look);
    let middle = rect.center().y;
    let at = pos2(rect.left() + PAD, middle - marks::SIZE / 2.0);
    marks::paint(painter, at, mark, MarkStyle::Shapes, tokens, look.clock);
    let left = at.x + marks::SIZE + MARK_GAP;
    let words = text::job(name(row), theme::regular(SMALL), tokens.text_primary, None);
    let words = cut(painter, words, rect.right() - PAD - left + 0.5);
    put(painter, left, middle, words);
}

/// "3 more, not in Fleet" as a button: a click shows them after it.
pub fn outside(ui: &Ui, rect: Rect, line: &OutsideLine, look: &Look, state: &mut DeckUi) {
    let tokens = look.tokens;
    let pick = Pick::Outside(line.main.clone());
    let id = ui.id().with(("cd-outside", &line.main));
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let picked = state.selected.as_ref() == Some(&pick);
    let selected = picked && super::has_keys(state);
    let looks = Looks {
        hovered: response.hovered(),
        selected,
        quiet: picked && !selected,
    };
    let painter = ui.painter();
    ground(painter, rect, None, looks, look);
    sizes::picked(ui, rect, picked, &mut state.scroll_to_selected);
    let middle = rect.center().y;
    let left = rect.left() + PAD;
    let arrow = pos2(left, middle - CHEVRON / 2.0);
    chevron(painter, arrow, !line.open, tokens.text_secondary);
    let left = left + CHEVRON + MARK_GAP;
    let words = family::words::more(line.chats);
    let words = text::job(&words, theme::regular(SMALL), tokens.text_secondary, None);
    let words = cut(painter, words, rect.right() - PAD - left + 0.5);
    put(painter, left, middle, words);
    if response.clicked() {
        family::fold(state, &pick, !line.open);
        state.selected = Some(pick);
    }
}

/// The button beside the picked one in its block, in reading order. None at
/// the ends, and when no button is picked.
pub fn beside(spots: &[Spot], picked: &Pick, right: bool) -> Option<Pick> {
    let at = spots.iter().position(|(pick, ..)| pick == picked)?;
    let next = if right { at + 1 } else { at.checked_sub(1)? };
    let (pick, _, block) = spots.get(next)?;
    (*block == spots[at].2).then(|| pick.clone())
}

/// The button above or below the picked one, the nearest in the next line of
/// its block. At the block's end it is the line of `picks` before or after
/// the block, and the picked one itself when there is none. None when no
/// button is picked.
pub fn above_or_below(spots: &[Spot], picks: &[Pick], picked: &Pick, up: bool) -> Option<Pick> {
    let (_, from, block) = spots.iter().find(|(pick, ..)| pick == picked)?;
    let own = || spots.iter().filter(|(.., of)| of == block);
    let far = |rect: &Rect| (rect.top() - from.top()) * if up { -1.0 } else { 1.0 };
    let next = own()
        .filter(|(_, rect, _)| far(rect) > 1.0)
        .min_by(|(_, a, _), (_, b, _)| {
            let aside = |rect: &Rect| (rect.center().x - from.center().x).abs();
            let lines = far(a).total_cmp(&far(b));
            lines.then(aside(a).total_cmp(&aside(b)))
        });
    if let Some((pick, ..)) = next {
        return Some(pick.clone());
    }
    let end = if up { own().next() } else { own().next_back() };
    let end = picks
        .iter()
        .position(|pick| Some(pick) == end.map(|(pick, ..)| pick))?;
    let past = if up {
        end.checked_sub(1)
    } else {
        Some(end + 1)
    };
    let past = past.and_then(|at| picks.get(at));
    Some(past.unwrap_or(picked).clone())
}
