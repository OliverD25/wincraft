//! The text size of the list and of the page at the right, each its own:
//! Ctrl and the mouse wheel over a part, or Ctrl+Plus, Ctrl+Minus and
//! Ctrl+0 for the part that has the keyboard. Two settings keep them, saved
//! once after the last step. How a part is drawn at its size is in `scale`.

mod stay;

use std::time::Duration;

use egui::{
    vec2, Align2, Event, Id, Key, LayerId, Modifiers, MouseWheelUnit, Order, Popup, Pos2, Rect,
    Stroke, StrokeKind, Ui,
};
use serde_json::Value;

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::{HostChannel, HostRequest};

use super::window::DeckUi;
use super::{Settings, ID};

use stay::Stay;
pub use stay::{framed, picked, scrolled};

pub const LIST_KEY: &str = "list_text_size";
pub const LIST_LABEL: &str = "Text size of the list";
pub const LIST_HELP: &str = "In percent. Icons, buttons and rows grow with the text. Ctrl and the mouse wheel over the list do the same, and so do Ctrl+Plus and Ctrl+Minus while the list has the keyboard. Ctrl+0 brings back 100.";
pub const PAGE_KEY: &str = "page_text_size";
pub const PAGE_LABEL: &str = "Text size of the page at the right";
pub const PAGE_HELP: &str = "In percent. Icons, buttons and rows grow with the text. Ctrl and the mouse wheel over the page do the same, and so do Ctrl+Plus and Ctrl+Minus while the page has the keyboard. Ctrl+0 brings back 115.";

/// The design's own sizes. Smaller ones would put text under 12 px.
pub const LEAST: u32 = 100;
pub const MOST: u32 = 200;
pub const LIST_START: u32 = 100;
pub const PAGE_START: u32 = 115;
/// Tens, and the size the page starts with.
const STOPS: [u32; 12] = [100, 110, 115, 120, 130, 140, 150, 160, 170, 180, 190, 200];
/// How long the new size shows, in seconds. Then it is saved.
const SHOWN: f64 = 1.0;
/// So many points of a touchpad's scroll are one step of a wheel.
const POINTS: f32 = 50.0;

/// A part of the window with a size of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    List,
    Page,
}

impl Part {
    /// The name its layer has (`scale::show`).
    pub fn name(self) -> &'static str {
        match self {
            Part::List => "fleet-left",
            Part::Page => "fleet-right",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Part::List => LIST_KEY,
            Part::Page => PAGE_KEY,
        }
    }

    fn start(self) -> u32 {
        match self {
            Part::List => LIST_START,
            Part::Page => PAGE_START,
        }
    }
}

/// Reads a saved size, kept between the smallest and the largest.
pub fn read(settings: &Value, part: Part) -> u32 {
    let saved = settings.get(part.key()).and_then(Value::as_f64);
    let saved = saved.filter(|value| value.is_finite());
    saved.map_or(part.start(), |value| {
        (value.round().max(0.0) as u32).clamp(LEAST, MOST)
    })
}

/// The size after one step from `now`.
fn next(now: u32, larger: bool) -> u32 {
    if larger {
        STOPS.into_iter().find(|stop| *stop > now).unwrap_or(MOST)
    } else {
        let mut stops = STOPS.into_iter().rev();
        stops.find(|stop| *stop < now).unwrap_or(LEAST)
    }
}

/// The size of one part.
struct Size {
    /// In percent, as the part is drawn.
    now: u32,
    /// The setting as read last.
    kept: u32,
    /// `now` is the user's and the setting does not hold it yet.
    ahead: bool,
    /// What was sent to be saved, until the setting says so.
    sent: Option<u32>,
    /// Part of a step, from a touchpad.
    wheel: f32,
    /// When it changed last, while the new size still shows.
    changed: Option<f64>,
}

impl Size {
    fn new(start: u32) -> Self {
        Self {
            now: start,
            kept: start,
            ahead: false,
            sent: None,
            wheel: 0.0,
            changed: None,
        }
    }

    /// Takes the setting, unless the user is ahead of it. A setting that
    /// says something new, and not what was sent, was changed elsewhere.
    fn agree(&mut self, setting: u32) {
        if self.kept != setting {
            self.kept = setting;
            if self.sent.take() != Some(setting) {
                self.ahead = false;
            }
        }
        self.ahead &= self.now != setting;
        if !self.ahead {
            self.now = setting;
        }
    }
}

pub struct Sizes {
    list: Size,
    page: Size,
    /// What must not move while a part changes its size.
    stay: Option<Stay>,
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            list: Size::new(LIST_START),
            page: Size::new(PAGE_START),
            stay: None,
        }
    }
}

impl Sizes {
    /// Takes the settings, before the window is drawn.
    pub fn agree(&mut self, settings: &Settings) {
        self.list.agree(settings.list_text);
        self.page.agree(settings.page_text);
    }

    fn of(&mut self, part: Part) -> &mut Size {
        match part {
            Part::List => &mut self.list,
            Part::Page => &mut self.page,
        }
    }

    /// How much larger than its design sizes a part is drawn.
    pub fn factor(&self, part: Part) -> f32 {
        let size = match part {
            Part::List => &self.list,
            Part::Page => &self.page,
        };
        size.now as f32 / 100.0
    }

    /// Saves the sizes that changed: each a second after its last step, or
    /// `all` at once.
    fn save(&mut self, at: f64, all: bool, to_host: &HostChannel) {
        for part in [Part::List, Part::Page] {
            let size = self.of(part);
            if !size.changed.is_some_and(|then| all || at - then >= SHOWN) {
                continue;
            }
            size.changed = None;
            if size.ahead && size.sent != Some(size.now) {
                size.sent = Some(size.now);
                to_host.send(HostRequest::SetSetting {
                    plugin: ID.to_string(),
                    key: part.key().to_string(),
                    value: Value::from(size.now),
                });
            }
        }
    }
}

/// The window closes or hides: what was not saved yet is saved now.
pub fn closing(state: &mut DeckUi, to_host: &HostChannel) {
    state.sizes.save(0.0, true, to_host);
}

/// What the wheel and the keys ask of the sizes, before the `parts` are
/// drawn. A menu that is open keeps the keys and the wheel. `top` says where
/// the parts start at the sizes of now: the title bar with the tabs in it is
/// higher with a larger text of the list.
pub fn input(ui: &Ui, state: &mut DeckUi, parts: &[(Part, Rect)], top: &dyn Fn(&DeckUi) -> f32) {
    if Popup::is_any_open(ui.ctx()) {
        return;
    }
    let (pointer, notches): (_, f32) =
        ui.input(|i| (i.pointer.hover_pos(), i.events.iter().map(notch).sum()));
    let under = pointer.and_then(|at| parts.iter().find(|(_, rect)| rect.contains(at)));
    if let Some(&(part, rect)) = under.filter(|_| notches != 0.0) {
        let size = state.sizes.of(part);
        if size.wheel * notches < 0.0 {
            size.wheel = 0.0;
        }
        size.wheel += notches;
        let steps = size.wheel.trunc();
        size.wheel -= steps;
        let mut wanted = size.now;
        for _ in 0..steps.abs() as u32 {
            wanted = next(wanted, steps > 0.0);
        }
        if steps != 0.0 {
            change(ui, state, (part, rect), (wanted, pointer), top);
        }
    }
    let on_page = state.page.focused;
    let focused = parts
        .iter()
        .find(|(part, _)| (*part == Part::Page) == on_page);
    if let Some(&(part, rect)) = focused.or(parts.first()) {
        let now = state.sizes.of(part).now;
        if let Some(wanted) = by_key(ui, now, part) {
            change(ui, state, (part, rect), (wanted, None), top);
        }
    }
}

/// The steps of a wheel turned with Ctrl.
fn notch(event: &Event) -> f32 {
    match event {
        Event::MouseWheel {
            unit,
            delta,
            modifiers,
            ..
        } if modifiers.command => match unit {
            MouseWheelUnit::Point => delta.y / POINTS,
            MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
        },
        _ => 0.0,
    }
}

fn by_key(ui: &Ui, now: u32, part: Part) -> Option<u32> {
    let pressed = |key| ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, key));
    if pressed(Key::Plus) || pressed(Key::Equals) {
        Some(next(now, true))
    } else if pressed(Key::Minus) {
        Some(next(now, false))
    } else {
        pressed(Key::Num0).then(|| part.start())
    }
}

fn change(
    ui: &Ui,
    state: &mut DeckUi,
    (part, rect): (Part, Rect),
    (wanted, pointer): (u32, Option<Pos2>),
    top: &dyn Fn(&DeckUi) -> f32,
) {
    let from = state.sizes.factor(part);
    let size = state.sizes.of(part);
    size.changed = Some(ui.input(|i| i.time));
    if size.now == wanted {
        return;
    }
    size.now = wanted;
    size.ahead = true;
    let to = wanted as f32 / 100.0;
    let after = rect.with_min_y(top(state));
    state.sizes.stay = Stay::new(ui, part.name(), (rect, after), (from, to), pointer);
}

/// After the `parts` were drawn: what was under the mouse goes back there,
/// the new size shows in the part, and a size at rest is saved.
pub fn after(
    ui: &Ui,
    state: &mut DeckUi,
    parts: &[(Part, Rect)],
    tokens: &Tokens,
    to_host: &HostChannel,
) {
    if let Some(stay) = state.sizes.stay.take() {
        stay.put_back(ui.ctx());
    }
    let at = ui.input(|i| i.time);
    state.sizes.save(at, false, to_host);
    for (part, rect) in parts {
        let size = state.sizes.of(*part);
        if let Some(then) = size.changed {
            label(ui, *part, *rect, size.now, tokens);
            let rest = (then + SHOWN - at).max(0.0);
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(rest));
        }
    }
}

/// "120%" near the top of the part, at the window's own size.
fn label(ui: &Ui, part: Part, rect: Rect, percent: u32, tokens: &Tokens) {
    let layer = LayerId::new(Order::Tooltip, Id::new(("fleet-size", part.name())));
    let painter = ui.ctx().layer_painter(layer).with_clip_rect(rect);
    // The column of mini mode has room for the number and no more.
    let narrow = rect.width() < 80.0;
    let (size, pad, down) = if narrow {
        (12.0, vec2(1.0, 3.0), 4.0)
    } else {
        (18.0, vec2(14.0, 8.0), 64.0)
    };
    let words = format!("{percent}%");
    let galley = painter.layout_no_wrap(words, theme::semibold(size), tokens.text_primary);
    let around = Align2::CENTER_TOP.anchor_size(
        rect.center_top() + vec2(0.0, down),
        galley.size() + 2.0 * pad,
    );
    painter.rect(
        around,
        6.0,
        tokens.elevated_bg,
        Stroke::new(1.0, tokens.border),
        StrokeKind::Inside,
    );
    painter.galley(around.min + pad, galley, tokens.text_primary);
}

#[cfg(test)]
mod tests;
