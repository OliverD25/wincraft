//! The window's title bar (design section 31). In a window wide enough it
//! holds the list's tabs too, and the list starts right under it; in a
//! narrower one the tabs keep a row of their own at the top of the list.
//!
//! Which of the two it is depends only on the window's width, on the list's
//! text size and on which tabs there are. The room is measured with a number
//! of two digits on every tab that can have one, and with the update button
//! at its smallest, so a new question or a new version never moves the list.
//! Under the bar stands the red strip of an old copy (`ui::old_strip`).

use egui::{pos2, vec2, Rect, Ui};

use crate::core::ui_bridge::HostChannel;
use crate::ui::old_strip;

use super::chat_tabs;
use super::find;
use super::header::{self, Click};
use super::model::Mark;
use super::news::draw::Strip;
use super::news::Tab;
use super::overlay;
use super::parts;
use super::rows::Look;
use super::scale;
use super::sizes::Part;
use super::tab_keys;
use super::waits;
use super::window::DeckUi;

/// The bar with the tabs, and the space at both sides of a tab's words, in
/// the points of the list: the tabs keep its text size.
pub const HEIGHT: f32 = 32.0;
const TAB_PAD: f32 = 9.0;

/// How high the bar is with the tabs in it; None when the window has no room
/// for them.
fn with_tabs(ui: &Ui, width: f32, look: &Look, state: &DeckUi) -> Option<f32> {
    let factor = state.sizes.factor(Part::List);
    let tabs = in_list_pixels(ui, factor, || {
        Strip::widest(ui.painter(), state.servers.is_on(), TAB_PAD, look.tokens)
    });
    let needs = header::TABS_LEFT + (tabs + find::ICON_ROOM) * factor + header::AFTER_TABS;
    (needs <= width).then(|| (HEIGHT * factor).round())
}

/// Lays text out for the pixels it gets on the list's layer, where it can be
/// a little wider or narrower.
fn in_list_pixels<R>(ui: &Ui, factor: f32, add: impl FnOnce() -> R) -> R {
    scale::with_pixels(ui.ctx(), scale::natural(ui.ctx()) * factor, add)
}

/// Draws the bar at the top of `full`. What was clicked, and the rest of the
/// window under it.
pub(super) fn show(
    ui: &mut Ui,
    full: Rect,
    counts: &[(Mark, usize)],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
    window: header::Window,
) -> (Option<Click>, Rect) {
    state.sizes.agree(look.settings);
    tab_keys::frame(ui, state);
    chat_tabs::keys::frame(ui, state);
    overlay::frame(ui, look, state, to_host);
    let height = |state: &DeckUi| {
        let bar = with_tabs(ui, full.width(), look, state).unwrap_or(header::HEIGHT);
        full.top() + bar + old_strip::height()
    };
    // A step of the text size makes the bar higher, so it comes first.
    let before = full.with_min_y(height(state));
    parts::input(ui, before, look, state, &height);
    let rest = full.with_min_y(height(state));
    let under = pos2(full.right(), rest.top() - old_strip::height());
    let top = Rect::from_min_max(full.min, under);
    let strip = Rect::from_min_max(top.left_bottom(), rest.right_top());
    let renew = old_strip::show(ui, strip).then_some(Click::RenewOld);
    let factor = state.sizes.factor(Part::List);
    state.parts.one_bar = with_tabs(ui, full.width(), look, state).is_some();
    if !state.parts.one_bar {
        let quick = &mut state.quick;
        let clicked = header::show(ui, top, counts, look.settings, look.tokens, quick, window);
        return (clicked.or(renew), rest);
    }
    let waiting = waits::count(state);
    let room = (full.width() - header::TABS_LEFT - header::AFTER_TABS) / factor - find::ICON_ROOM;
    let strip = in_list_pixels(ui, factor, || {
        Strip::lay(
            ui.painter(),
            state,
            look.tokens,
            waiting,
            (room, TAB_PAD),
            factor,
        )
    });
    let left = top.left() + header::TABS_LEFT;
    let end = left + strip.width() * factor;
    // The magnifier has its place on every tab, so nothing moves.
    let after = end + find::ICON_ROOM * factor;
    let window = header::Window {
        tabs: Some(after),
        ..window
    };
    let quick = &mut state.quick;
    let clicked = header::show(ui, top, counts, look.settings, look.tokens, quick, window);
    let searches = state.news.tab == Tab::Chats;
    // No wider than what is in it: the rest of the bar drags the window.
    let right = if searches { after } else { end };
    let area = Rect::from_min_size(pos2(left, top.top()), vec2(right - left, top.height()));
    scale::show(ui, "fleet-tabs", area, factor, |ui| {
        let whole = ui.max_rect();
        if searches {
            find::icon(ui, whole, state, look.tokens);
        }
        strip.show(ui, whole, whole.left(), state, look.tokens);
    });
    (clicked.or(renew), rest)
}
