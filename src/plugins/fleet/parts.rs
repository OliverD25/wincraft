//! Fleet's window in two parts (design section 27): the list at the left,
//! as wide as the user drags it, and the page of the picked chat at the
//! right (`page`). The right part shows while the setting is on and the
//! window is at least 800 points wide, never in mini mode. Its header
//! button and Ctrl+E switch it; in a narrow window they also make the
//! window wide enough, and hiding gives the old width back. The picked chat
//! is at the right, also when a click opened it. Ctrl+Right takes the
//! keyboard to the right part (and shows it first), Ctrl+Left back to the
//! list; F6 takes it to the other part, Esc back to the list.

use egui::{pos2, CursorIcon, Key, Order, Pos2, Rect, Response, Sense, Ui, UiBuilder};
use serde_json::Value;
use windows_sys::Win32::Foundation::HWND;

use crate::core::monitors;
use crate::core::theme;
use crate::core::ui_bridge::{HostChannel, HostRequest};

use super::chat_tabs;
use super::keys::{self, Asked};
use super::maximize;
use super::model::Line;
use super::news;
use super::next_wait;
use super::page;
use super::place::{self, Place};
use super::projects;
use super::rows::Look;
use super::scale;
use super::sizes::{self, Part};
use super::subs;
use super::window::{keep_place, DeckUi};
use super::{Settings, ID, LIST_WIDTH_KEY};

/// The window's least width with two parts.
pub(super) const TWO: f32 = 800.0;
/// The list's width until the user drags the line.
pub(super) const LIST: u32 = 360;
const LIST_LEAST: f32 = 260.0;
const PAGE_LEAST: f32 = 420.0;
const LINE: f32 = 1.0;
/// Where the mouse takes the line. Most of it is right of the line, so the
/// list's scroll bar stays free.
const GRAB: (f32, f32) = (2.0, 4.0);
/// The setting is not trusted beyond this.
const LIST_MOST: u64 = 4000;

#[derive(Default)]
pub struct PartsUi {
    /// The list's width as dragged, until the setting holds it.
    dragged: Option<f32>,
    /// The window as it was before the button made it wide, and after.
    made_wide: Option<(Place, Place)>,
    /// Where the list is, under its tabs.
    rows: Option<Rect>,
    /// The title bar holds the tabs (`title_bar`).
    pub one_bar: bool,
}

impl PartsUi {
    /// Where the list beside the page is in the window, under its tabs.
    pub fn rows(&self) -> Rect {
        self.rows.unwrap_or(Rect::NOTHING)
    }
}

pub(super) fn read_width(value: Option<&Value>) -> u32 {
    value
        .and_then(Value::as_u64)
        .map_or(LIST, |width| width.min(LIST_MOST) as u32)
}

/// How wide the list is in a window `width` wide, None for no right part.
pub(super) fn list_width(width: f32, wanted: f32) -> Option<f32> {
    // A width in whole pixels is not always whole points.
    (width >= TWO - 0.5).then(|| wanted.clamp(LIST_LEAST, width - PAGE_LEAST - LINE))
}

/// The choices of the setting "Open a chat with".
pub const ONE_CLICK: &str = "One click";
pub const DOUBLE_CLICK: &str = "Double-click";

/// Whether the click on a chat's row opens the chat; every click picks it.
/// The same on every tab, at every width and in mini mode. With One click
/// the second click of a double-click does nothing, so the chat opens once.
pub(super) fn click_opens(ui: &Ui, response: &Response, settings: &Settings) -> bool {
    let again = response.double_clicked() || response.triple_clicked();
    response.clicked()
        && !ui.input(|i| i.modifiers.command)
        && if settings.double_click {
            response.double_clicked()
        } else {
            !again
        }
}

/// How wide the list is beside the page in `rest`, None while there is only
/// the list.
fn list_beside(rest: Rect, look: &Look, state: &DeckUi) -> Option<f32> {
    let kept = look.settings.list_width as f32;
    let wanted = state.parts.dragged.unwrap_or(kept);
    let shows = look.settings.right_part;
    shows.then(|| list_width(rest.width(), wanted)).flatten()
}

/// The two parts of `rest`, or the list alone.
fn split(rest: Rect, list: Option<f32>) -> Vec<(Part, Rect)> {
    let Some(list) = list else {
        return vec![(Part::List, rest)];
    };
    let left = Rect::from_min_max(rest.min, pos2(rest.left() + list, rest.bottom()));
    let right = Rect::from_min_max(pos2(left.right() + LINE, rest.top()), rest.max);
    vec![(Part::List, left), (Part::Page, right)]
}

/// What the wheel and the keys ask of the text sizes, before anything is
/// drawn. `rest` is what is under the title bar now, and `top` where that
/// starts at another size.
pub(super) fn input(
    ui: &Ui,
    rest: Rect,
    look: &Look,
    state: &mut DeckUi,
    top: &dyn Fn(&DeckUi) -> f32,
) {
    let parts = split(rest, list_beside(rest, look, state));
    sizes::input(ui, state, &parts, top);
}

/// Draws what is under the title bar: the list, and the page beside it.
pub(super) fn body(
    ui: &mut Ui,
    rest: Rect,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    page::select::keys(ui, state);
    state.page.walk.stop_typing();
    let list = list_beside(rest, look, state);
    if state.page.shown != list.is_some() {
        // The header drew its button before this was known.
        ui.ctx().request_repaint();
    }
    let parts = split(rest, list);
    let [(_, left), (_, right)] = parts[..] else {
        state.page.let_go();
        state.chat_tabs.let_go();
        list_part(ui, rest, lines, look, state, to_host);
        sizes::after(ui, state, &parts, look.tokens, to_host);
        return;
    };
    state.page.shown = true;
    page::keys::arrived(ui, state);
    subs::arrived(ui, state);
    let factor = state.sizes.factor(Part::Page);
    let page = chat_tabs::below(state, right, factor);
    let pressed = ui.input(|i| i.pointer.interact_pos().filter(|_| i.pointer.any_pressed()));
    // A menu can lie over the other part: that one gets no keyboard by it.
    let on_a_menu = |at: &Pos2| {
        let layer = ui.ctx().layer_id_at(*at);
        layer.is_some_and(|layer| layer.order >= Order::Foreground)
    };
    if let Some(at) = pressed.filter(|at| !on_a_menu(at)) {
        if left.contains(at) {
            to_list(state);
        } else if page.contains(at) && !subs::is_at(state, at) {
            page::keys::pressed(ui, state);
        }
    }
    list_part(ui, left, lines, look, state, to_host);
    let tabs = if state.parts.one_bar {
        0.0
    } else {
        news::draw::TABS * state.sizes.factor(Part::List)
    };
    state.parts.rows = Some(left.with_min_y(left.top() + tabs));
    scale::show(ui, Part::Page.name(), right, factor, |ui| {
        chat_tabs::right_part(ui, look, state, to_host);
    });
    line(ui, rest, left.right(), look, state, to_host);
    sizes::after(ui, state, &parts, look.tokens, to_host);
}

/// The list with its tabs, at its text size.
fn list_part(
    ui: &mut Ui,
    rect: Rect,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let factor = state.sizes.factor(Part::List);
    scale::show(ui, Part::List.name(), rect, factor, |ui| {
        let whole = ui.max_rect();
        news::draw::body(ui, whole, lines, look, state, to_host);
    });
}

/// The line between the parts, and its drag.
fn line(ui: &mut Ui, rest: Rect, x: f32, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let grab = Rect::from_min_max(
        pos2(x - GRAB.0, rest.top()),
        pos2(x + GRAB.1, rest.bottom()),
    );
    // Over both parts, which are layers of their own.
    let layer = scale::layer(ui, "fleet-line");
    ui.ctx().set_sublayer(ui.layer_id(), layer);
    ui.ctx().move_to_top(layer);
    let ui = ui.new_child(UiBuilder::new().id_salt("fleet-line").layer_id(layer));
    let response = ui
        .interact(grab, ui.id().with("fleet-parts"), Sense::drag())
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    let moved = response.dragged() || response.hovered();
    let colour = if moved {
        look.tokens.accent
    } else {
        look.tokens.border
    };
    ui.painter().vline(
        x + LINE / 2.0,
        rest.y_range(),
        theme::line(ui.ctx(), colour),
    );
    if let Some(at) = response
        .interact_pointer_pos()
        .filter(|_| response.dragged())
    {
        state.parts.dragged = list_width(rest.width(), at.x - rest.left());
    }
    if response.drag_stopped() {
        if let Some(width) = state.parts.dragged {
            to_host.send(HostRequest::SetSetting {
                plugin: ID.to_string(),
                key: LIST_WIDTH_KEY.to_string(),
                value: Value::from(width.round() as u32),
            });
        }
    }
}

/// The header button and Ctrl+E: shows the right part, in a window made
/// wide enough for it, or hides it. Says what the setting is then.
pub(super) fn toggle(ctx: &egui::Context, state: &mut DeckUi) -> bool {
    let on = !state.page.shown;
    if maximize::is(state.window) || state.full.is_some() {
        return on;
    }
    if on {
        make_wide(ctx, state);
    } else if let Some((from, to)) = state.parts.made_wide.take() {
        if let Some(now) = place::read(state.window) {
            place::apply(state.window, narrow_again(now, from, to));
            keep_place(state);
        }
    }
    on
}

fn make_wide(ctx: &egui::Context, state: &mut DeckUi) {
    let missing = TWO - ctx.content_rect().width();
    if missing <= 0.0 {
        return;
    }
    let screens = monitors::screens();
    let work = monitors::screen_of(state.window as HWND, &screens).map(|at| screens[at].work);
    let (Some(now), Some(work)) = (place::read(state.window), work) else {
        return;
    };
    let wide = wider(now, (missing * ctx.pixels_per_point()).ceil() as i32, work);
    place::apply(state.window, wide);
    keep_place(state);
    state.parts.made_wide = Some((now, wide));
}

/// `now` wider by `more` pixels, moved left where the monitor ends.
fn wider(now: Place, more: i32, work: monitors::Rect) -> Place {
    let width = (now.width + more).min(work[2] - work[0]);
    Place {
        x: now.x.min(work[2] - width).max(work[0]),
        width,
        ..now
    }
}

/// `now` with the width it had before, and where it was before when nobody
/// moved it since.
fn narrow_again(now: Place, from: Place, to: Place) -> Place {
    Place {
        x: if now.x == to.x { from.x } else { now.x },
        width: place::size_now(from, now.dpi, now.dpi).0,
        ..now
    }
}

/// The left part has the keyboard, whichever list of the right part had it.
pub(super) fn to_list(state: &mut DeckUi) {
    state.page.focused = false;
    state.subs.let_go();
}

/// Ctrl+Right or Ctrl+Left: the keyboard goes to that part. The right part
/// is shown first, and gets the keyboard once it is there.
pub(super) fn to_part(ui: &Ui, state: &mut DeckUi, (right, repeat): (bool, bool)) {
    if state.page.shown {
        if state.page.focused != right || subs::has_keys(state) {
            page::keys::go(ui, state, right);
        }
    } else if right && !repeat {
        state.page.coming = Some(ui.input(|i| i.time));
        state.tab_keys.wants_right = true;
    }
}

/// The keys of one frame: the page's while it has them, else the list's.
pub(super) fn keys(
    ui: &Ui,
    lines: &[Line],
    state: &mut DeckUi,
    to_host: &HostChannel,
    menu_was_open: bool,
    (now, mini): (u64, bool),
) -> Asked {
    if state.over.is_open() || !mini && state.page.walk.typing() {
        return Asked::default();
    }
    if let Some(asked) = keys::part_asked(ui) {
        if !mini && !keys::busy(ui, state, menu_was_open) {
            to_part(ui, state, asked);
        }
        // Never also what the plain arrow does.
        return Asked::default();
    }
    next_wait::keys(ui, state, menu_was_open, mini);
    let page = keys::page_asked(ui, state, menu_was_open);
    if page.is_some() && !mini && projects::page::is_on(state) {
        // A project has no Stats page and no Tasks page.
        return Asked::default();
    }
    if let Some(page) = page.filter(|_| !mini) {
        page::keys::turn_by_number(ui, state, page);
        return Asked::default();
    }
    if state.page.shown && !mini && !keys::busy(ui, state, menu_was_open) {
        let (other, search) = ui.input(|i| {
            let search = i.modifiers.command && i.key_pressed(Key::F);
            (i.key_pressed(Key::F6), search)
        });
        if other {
            let at_right = state.page.focused || subs::has_keys(state);
            page::keys::go(ui, state, !at_right);
            return Asked::default();
        }
        if search {
            to_list(state);
        }
        if state.page.focused {
            return page::keys::keys(ui, state, to_host, now);
        }
    }
    if subs::has_keys(state) && !mini {
        return subs::keys(ui, lines, state, to_host, menu_was_open);
    }
    news::keys::keys(ui, lines, state, to_host, menu_was_open, (now, mini))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Place = Place {
        x: 1500,
        y: 40,
        width: 540,
        height: 900,
        dpi: 144,
        maximized: false,
    };
    const WORK: monitors::Rect = [0, 0, 1920, 1040];

    #[test]
    fn two_parts_need_800_points_and_each_keeps_its_least_width() {
        assert_eq!(list_width(799.0, 360.0), None);
        assert_eq!(list_width(799.8, 360.0), Some(360.0), "whole pixels");
        assert_eq!(list_width(800.0, 360.0), Some(360.0));
        assert_eq!(list_width(1400.0, 100.0), Some(260.0));
        assert_eq!(list_width(1000.0, 900.0), Some(579.0));
    }

    #[test]
    fn a_wider_window_stays_on_its_monitor() {
        let wide = wider(NOW, 660, WORK);
        assert_eq!((wide.x, wide.width), (720, 1200));
        assert_eq!((wide.y, wide.height), (NOW.y, NOW.height));
        let room = wider(Place { x: 100, ..NOW }, 660, WORK);
        assert_eq!((room.x, room.width), (100, 1200), "there is room");
        let small = wider(NOW, 660, [0, 0, 1000, 700]);
        assert_eq!((small.x, small.width), (0, 1000), "a small monitor");
    }

    #[test]
    fn hiding_gives_the_old_width_and_place_back() {
        let wide = wider(NOW, 660, WORK);
        assert_eq!(narrow_again(wide, NOW, wide), NOW);
        let moved = Place {
            x: 30,
            height: 700,
            ..wide
        };
        let back = narrow_again(moved, NOW, wide);
        assert_eq!((back.x, back.width, back.height), (30, 540, 700));
        let other = narrow_again(Place { dpi: 96, ..wide }, NOW, wide);
        assert_eq!(other.width, 360, "on a monitor with another scale");
    }

    #[test]
    fn the_kept_width_of_the_list_is_read_with_care() {
        assert_eq!(read_width(None), LIST);
        assert_eq!(read_width(Some(&Value::from("wide"))), LIST);
        assert_eq!(read_width(Some(&Value::from(420))), 420);
        assert_eq!(read_width(Some(&Value::from(u64::MAX))), 4000);
    }
}
