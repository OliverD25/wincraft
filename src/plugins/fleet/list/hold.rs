//! When rows may move, and what keeps the picked chat in view. It stays
//! where it is when the rows get another height ("One line for each chat",
//! the line of text on or off, or another view of the sub-sessions), for
//! every row above it grows or shrinks.
//! When a new message gives the rows another order, the list scrolls only as
//! far as the picked chat needs to stay in view.

use std::time::Duration;

use egui::containers::scroll_area::{ScrollAreaOutput, State};
use egui::{Context, Popup, Rect, Ui};

use super::super::news::Tab;
use super::super::subs::view::View;
use super::super::window::{DeckUi, Pick};
use super::super::{edit, note, subs};

/// After a click the rows rest this long, so the second click of a
/// double-click meets the same row.
const AFTER_CLICK_S: f32 = 0.5;
/// How soon to look again whether rows that wait may move.
pub const LOOK_AGAIN: Duration = Duration::from_millis(500);

/// A field that was asked for is drawn on the next frame. One that is not on
/// this many frames has no row any more.
const FIELD_COMES: u8 = 1;

/// Ends what is no longer on the screen, so that nothing the user cannot see
/// holds the rows or the keys. Called at the start of each frame.
pub fn let_go(ctx: &Context, state: &mut DeckUi, mini: bool) {
    let tab = state.news.tab;
    if mini || tab != Tab::Inbox {
        state.answer_typing = false;
        state.answer_focus = None;
    }
    if mini || tab != Tab::Chats {
        state.drag = None;
        state.subs.thin.clear();
    }
    let has_menus = matches!(tab, Tab::Chats | Tab::Inbox | Tab::Projects);
    if mini || !(has_menus || subs::has_keys(state)) {
        state.menu_for = None;
    }
    if state.renaming.is_none() && state.noting.is_none() {
        state.edit_missed = 0;
        return;
    }
    if state.edit_missed <= FIELD_COMES {
        state.edit_missed += 1;
        ctx.request_repaint();
        return;
    }
    // As when the row is scrolled out of view: what was typed is saved.
    if let Some(rename) = state.renaming.take() {
        edit::rename(&mut state.saved, &rename.id, &rename.text);
    }
    if let Some(edit) = state.noting.take() {
        note::set(&mut state.saved, &edit.id, &edit.text);
    }
}

/// Whether no row may move now. Each reason is something on the screen:
/// `let_go` ended the others.
pub fn rests(ctx: &Context, state: &DeckUi) -> bool {
    let mouse =
        ctx.input(|i| i.pointer.any_down() || i.pointer.time_since_last_click() < AFTER_CLICK_S);
    let menu = state.menu_for.is_some() || Popup::is_any_open(ctx);
    let at_right = state.page.focused || subs::has_keys(state);
    let at_the_search = state.find.open && state.news.tab == Tab::Chats && !at_right;
    let types_a_search = at_the_search && state.in_front;
    let answers = state.in_front && (state.answer_typing || state.answer_focus.is_some());
    let types = state.renaming.is_some() || state.noting.is_some() || types_a_search || answers;
    mouse || menu || types || state.drag.is_some() || state.icon_picker.is_some()
}

/// What gives the rows their heights: the line of text, and the view of the
/// sub-sessions.
pub type Shape = (bool, View);

/// The picked row, as it was drawn last.
pub struct Held {
    pick: Pick,
    /// The Inbox keeps two lines, so another tab is not another height.
    tab: Tab,
    shape: Shape,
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
pub fn picked(ui: &Ui, rect: Rect, pick: &Pick, shape: Shape, state: &mut DeckUi) {
    if state.selected.as_ref() != Some(pick) {
        return;
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let view = ui.clip_rect().y_range();
    let sorted = state.cache.sorted + state.projects.listed.moved;
    let now = Held {
        pick: pick.clone(),
        tab: state.news.tab,
        shape,
        sorted,
        under: rect.top() - view.min,
        in_view: rect.bottom() > view.min && rect.top() < view.max,
        pass,
        scroll: 0.0,
    };
    let before = state.held.take().filter(|before| {
        before.pick == *pick
            && before.tab == state.news.tab
            && (before.shape != shape || before.sorted != sorted)
            && before.in_view
            && before.pass + 1 >= pass
    });
    let lowest = (view.span() - rect.height()).max(0.0);
    let scroll = before.map_or(0.0, |before| {
        if before.shape != shape {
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
