//! When rows may move, and what keeps the picked chat in view. It stays
//! where it is when the rows get another height ("One line for each chat",
//! or the line of text on or off), for every row above it grows or shrinks.
//! When a new message gives the rows another order, the list scrolls only as
//! far as the picked chat needs to stay in view.

use std::time::Duration;

use egui::containers::scroll_area::{ScrollAreaOutput, State};
use egui::{Context, Popup, Rect, Ui};

use super::super::news::Tab;
use super::super::window::{DeckUi, Pick};

/// After a click the rows rest this long, so the second click of a
/// double-click meets the same row.
const AFTER_CLICK_S: f32 = 0.5;
/// How soon to look again whether rows that wait may move.
pub const LOOK_AGAIN: Duration = Duration::from_millis(500);

/// Whether no row may move now.
pub fn rests(ctx: &Context, state: &DeckUi) -> bool {
    let mouse =
        ctx.input(|i| i.pointer.any_down() || i.pointer.time_since_last_click() < AFTER_CLICK_S);
    let menu = state.menu_for.is_some() || Popup::is_any_open(ctx);
    let types_a_search = state.find.open && state.in_front && !state.page.focused;
    let answers = state.in_front && (state.answer_typing || state.answer_focus.is_some());
    let types = state.renaming.is_some() || state.noting.is_some() || types_a_search || answers;
    mouse || menu || types || state.drag.is_some() || state.icon_picker.is_some()
}

/// The picked row, as it was drawn last.
pub struct Held {
    pick: Pick,
    /// The Inbox keeps two lines, so another tab is not another height.
    tab: Tab,
    two_lines: bool,
    /// How often the rows got another order until then.
    sorted: u64,
    /// From the top of what shows of the list to the row's top.
    under: f32,
    in_view: bool,
    pass: u64,
    /// How far the list has to scroll so the row is where it was.
    scroll: f32,
}

/// Called for each row with its place, also for a row out of view.
pub fn picked(ui: &Ui, rect: Rect, pick: &Pick, two_lines: bool, state: &mut DeckUi) {
    if state.selected.as_ref() != Some(pick) {
        return;
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let view = ui.clip_rect().y_range();
    let sorted = state.cache.sorted + state.projects.listed.moved;
    let now = Held {
        pick: pick.clone(),
        tab: state.news.tab,
        two_lines,
        sorted,
        under: rect.top() - view.min,
        in_view: rect.bottom() > view.min && rect.top() < view.max,
        pass,
        scroll: 0.0,
    };
    let before = state.held.take().filter(|before| {
        before.pick == *pick
            && before.tab == state.news.tab
            && (before.two_lines != two_lines || before.sorted != sorted)
            && before.in_view
            && before.pass + 1 >= pass
    });
    let lowest = (view.span() - rect.height()).max(0.0);
    let scroll = before.map_or(0.0, |before| {
        if before.two_lines != two_lines {
            now.under - before.under.clamp(0.0, lowest)
        } else if now.in_view {
            0.0
        } else {
            now.under - now.under.clamp(0.0, lowest)
        }
    });
    state.held = Some(Held { scroll, ..now });
}

/// After the list was drawn: scrolls it at once and has egui draw the frame
/// once more, so the user sees one step and no jump. `out` holds where the
/// top of the rows was drawn: a list that got shorter is already scrolled
/// back to its new end in the kept state.
pub fn put_back(ui: &Ui, out: &ScrollAreaOutput<f32>, state: &DeckUi) {
    let pass = ui.ctx().cumulative_pass_nr();
    let held = state.held.as_ref().filter(|held| held.pass == pass);
    let scroll = held.map_or(0.0, |held| held.scroll);
    if scroll.abs() < 0.1 {
        return;
    }
    if let Some(mut area) = State::load(ui.ctx(), out.id) {
        let most = (out.content_size.y - out.inner_rect.height()).max(0.0);
        let drawn = out.inner_rect.top() - out.inner;
        area.offset.y = (drawn + scroll).clamp(0.0, most);
        area.store(ui.ctx(), out.id);
        ui.ctx().request_discard("the rows have another height");
    }
}
