//! The picked chat stays where it is when the rows get another height ("One
//! line for each chat", or the line of text on or off). Every row above it
//! grows or shrinks, so without this it would jump out of view.

use egui::containers::scroll_area::{ScrollAreaOutput, State};
use egui::{Rect, Ui};

use super::super::news::Tab;
use super::super::window::{DeckUi, Pick};

/// The picked row, as it was drawn last.
pub struct Held {
    pick: Pick,
    /// Waits for you keeps two lines, so another tab is not another height.
    tab: Tab,
    two_lines: bool,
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
    let now = Held {
        pick: pick.clone(),
        tab: state.news.tab,
        two_lines,
        under: rect.top() - view.min,
        in_view: rect.bottom() > view.min && rect.top() < view.max,
        pass,
        scroll: 0.0,
    };
    let before = state.held.take().filter(|before| {
        before.pick == *pick
            && before.tab == state.news.tab
            && before.two_lines != two_lines
            && before.in_view
            && before.pass + 1 >= pass
    });
    let lowest = (view.span() - rect.height()).max(0.0);
    let scroll = before.map_or(0.0, |before| now.under - before.under.clamp(0.0, lowest));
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
