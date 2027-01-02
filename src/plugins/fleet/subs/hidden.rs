//! "2 hidden by you": the last line, or the last button, under a chat while
//! the user hides some of its sub-sessions. A click, Enter or Space brings
//! all of them back. A single one is brought back at the right.

use egui::{pos2, vec2, CursorIcon, Painter, Rect, Response, Sense, Ui};

use deck_engine::list::subs::{block_of, choice, Choice, Eye, HiddenSubs};

use crate::core::theme;
use crate::ui::widgets::text;

use super::super::favorites::draw::room;
use super::super::marks;
use super::super::rows::{self, cut, put, Look};
use super::super::scale::Tips;
use super::super::sections;
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::buttons::{self, Looks};
use super::{eye, in_order, words};

const GAP: f32 = 5.0;
const PAD_RIGHT: f32 = 10.0;
const SMALL: f32 = 12.0;

pub(in crate::plugins::fleet) fn pick_of(line: &HiddenSubs) -> Pick {
    Pick::HiddenSubs(line.main.clone())
}

/// What a click, Enter and Space do: every hidden sub-session of the chat
/// has its line again, and the first one of them is picked.
pub(in crate::plugins::fleet) fn bring_back(state: &mut DeckUi, main: &str) {
    let Some(block) = block_of(&state.cache.blocks, main) else {
        return;
    };
    let mut ids = in_order(state, &block.rows, state.cache.steady());
    ids.retain(|id| choice(&state.saved, id) == Choice::Hide);
    for id in &ids {
        super::set(state, id, Choice::Show);
    }
    if let Some(first) = ids.into_iter().next() {
        state.selected = Some(Pick::Chat(first));
        state.scroll_to_selected = true;
    }
}

/// Draws it in the place of a thin line, or as a button.
pub(in crate::plugins::fleet) fn show(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    (line, as_button): (&HiddenSubs, bool),
    look: &Look,
    state: &mut DeckUi,
) {
    let id = ui.id().with(("cd-hidden-subs", &line.main));
    let response = ui
        .interact(row, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let pick = pick_of(line);
    let selected = state.selected.as_ref() == Some(&pick);
    let (left, right) = if as_button {
        let looks = Looks {
            hovered: response.hovered(),
            selected,
            quiet: false,
        };
        buttons::ground(painter, row, None, looks, look);
        (row.left() + buttons::PAD, row.right() - buttons::PAD + 0.5)
    } else {
        let looks = (response.hovered(), selected);
        sections::ground(painter, row, looks, look.tokens);
        let left = row.left() + room(line.badge.is_some()) + rows::mark_left(1);
        (left, row.right() - PAD_RIGHT)
    };
    label(
        painter,
        (left, right, row.center().y),
        line,
        look,
        &response,
    );
    sizes::picked(ui, row, selected, &mut state.scroll_to_selected);
    let clicked = response.clicked();
    response.tip(words::hidden_tip(line.chats));
    if clicked {
        bring_back(state, &line.main);
    }
}

/// The struck eye in the place of a mark, and the words, dimmed.
fn label(
    painter: &Painter,
    (left, right, middle): (f32, f32, f32),
    line: &HiddenSubs,
    look: &Look,
    response: &Response,
) {
    let tokens = look.tokens;
    let size = vec2(marks::SIZE, marks::SIZE);
    let at = Rect::from_min_size(pos2(left, middle - marks::SIZE / 2.0), size);
    let shut = Eye {
        open: false,
        hidden: false,
    };
    eye::paint(painter, at, shut, response.hovered(), tokens);
    let colour = if response.hovered() {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let words = words::hidden(line.chats);
    let words = text::job(&words, theme::regular(SMALL), colour, None);
    let left = left + marks::SIZE + GAP;
    put(painter, left, middle, cut(painter, words, right - left));
}
