//! The three views of sub-sessions: two lines each, one line each, or small
//! buttons. The list at the left and the block at the right each have a view
//! of their own, both saved as settings. Three small icons at the right
//! switch that side, and Ctrl+Shift+L the side that has the keyboard.

use egui::{pos2, vec2, CursorIcon, Key, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use serde_json::Value;

use crate::core::ui_bridge::HostChannel;

use super::super::keys::busy;
use super::super::model::{ChatLine, Line};
use super::super::news::Tab;
use super::super::quick_view;
use super::super::rows::Look;
use super::super::scale::Tips;
use super::super::window::DeckUi;
use super::super::Settings;
use super::has_keys;

pub const KEYS: &str = "Ctrl+Shift+L";
/// On the icon of two lines while it would look like one line.
pub const NEEDS_TEXT: &str =
    "Needs \u{201c}A line of text\u{201d}, which is off (quick settings, View)";
/// The room of the three icons.
pub const ICONS: f32 = 3.0 * ICON.x;
const ICON: egui::Vec2 = vec2(24.0, 24.0);
const RADIUS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The mark, the name and the time, and the text under them.
    Two,
    /// All of it in one line.
    One,
    /// Only the mark and the short name.
    Buttons,
}

impl View {
    pub const ALL: [View; 3] = [View::Two, View::One, View::Buttons];
    /// The choices of both settings.
    pub const LABELS: [&'static str; 3] = ["Two lines", "One line", "Buttons"];

    pub fn label(self) -> &'static str {
        View::LABELS[self as usize]
    }

    /// The view as it looks: with no line of text, two lines are one.
    fn seen(self, settings: &Settings) -> View {
        match self {
            View::Two if !settings.text => View::One,
            view => view,
        }
    }

    /// The view the key gives next; it leaves out one that looks the same.
    pub fn next(self, settings: &Settings) -> View {
        let next = |view: View| View::ALL[(view as usize + 1) % View::ALL.len()];
        let next = next(self.seen(settings));
        next.seen(settings)
    }

    fn tip(self, settings: &Settings) -> String {
        if self.seen(settings) != self {
            return NEEDS_TEXT.into();
        }
        let says = match self {
            View::Two => "Two lines for each sub-session",
            View::One => "One line for each sub-session",
            View::Buttons => "Small buttons: only the mark and the name",
        };
        format!("{says} ({KEYS}: the next view)")
    }
}

/// The part of the window a view is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    List,
    Right,
}

impl Side {
    pub const ALL: [Side; 2] = [Side::List, Side::Right];

    pub fn key(self) -> &'static str {
        match self {
            Side::List => "sub_sessions_in_list",
            Side::Right => "sub_sessions_at_right",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Side::List => "Sub-sessions in the list",
            Side::Right => "Sub-sessions at the right",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            Side::List => "How the sub-sessions under a chat look in the list: two lines each, one line each, or small buttons with only the mark and the name. Ctrl+Shift+L changes it while the list has the keyboard.",
            Side::Right => "How the sub-sessions under the chat's title look at the right. The three small icons there and Ctrl+Shift+L change it too.",
        }
    }

    /// The view at first.
    pub fn first(self) -> View {
        match self {
            Side::List => View::One,
            Side::Right => View::Buttons,
        }
    }

    /// The saved view; the first one for a missing or unknown value.
    pub fn read(self, settings: &Value) -> View {
        let saved = settings.get(self.key()).and_then(Value::as_str);
        let saved = saved.unwrap_or_default().trim();
        let is = |view: &View| view.label().eq_ignore_ascii_case(saved);
        View::ALL.into_iter().find(is).unwrap_or(self.first())
    }

    pub fn of(self, settings: &Settings) -> View {
        match self {
            Side::List => settings.subs_list,
            Side::Right => settings.subs_right,
        }
    }
}

/// The view the row of a sub-session has; None for any other chat.
pub fn of(line: &ChatLine, settings: &Settings) -> Option<View> {
    if line.subs.eye.is_some() {
        Some(settings.subs_right)
    } else {
        (line.depth > 0).then_some(settings.subs_list)
    }
}

/// Changes and saves the view of one side.
pub fn set(settings: &mut Settings, (side, view): (Side, View), to_host: &HostChannel) {
    match side {
        Side::List => settings.subs_list = view,
        Side::Right => settings.subs_right = view,
    }
    quick_view::save(vec![(side.key(), Value::from(view.label()))], to_host);
}

/// The view an icon or the key asked for this frame, and for which side. The
/// key does nothing where no sub-session shows: nobody would see the change.
pub fn asked(
    ui: &Ui,
    state: &mut DeckUi,
    settings: &Settings,
    menu_was_open: bool,
) -> Option<(Side, View)> {
    let by_icon = state.subs.asks_view.take().map(|view| (Side::Right, view));
    let asked = by_icon.or_else(|| {
        let quiet = settings.mini || busy(ui, state, menu_was_open) || state.over.is_open();
        let side = with_keys(state).filter(|_| !quiet && pressed(ui))?;
        Some((side, side.of(settings).next(settings)))
    })?;
    if asked.0 == Side::Right && has_keys(state) {
        state.scroll_to_selected = true;
    }
    Some(asked)
}

/// The side that has the keyboard, if it shows sub-sessions.
fn with_keys(state: &DeckUi) -> Option<Side> {
    if state.page.shown && (state.page.focused || has_keys(state)) {
        return super::drawn(state).map(|_| Side::Right);
    }
    let is_sub = |line: &Line| match line {
        Line::Chat(row) => row.depth > 0,
        line => matches!(line, Line::HiddenSubs(_)),
    };
    let shows = state.news.tab == Tab::Chats
        && !state.find.active()
        && state.cache.lines.iter().any(is_sub);
    shows.then_some(Side::List)
}

/// A key held down counts once.
fn pressed(ui: &Ui) -> bool {
    ui.ctx().input(|i| {
        i.events.iter().any(|event| {
            matches!(event, egui::Event::Key { key: Key::L, pressed: true, repeat: false, modifiers, .. }
                if modifiers.command && modifiers.shift && !modifiers.alt)
        })
    })
}

/// The three icons, the last one ending at `right`.
pub fn icons(ui: &Ui, (right, top): (f32, f32), look: &Look, state: &mut DeckUi) {
    let (tokens, settings) = (look.tokens, look.settings);
    let now = settings.subs_right.seen(settings);
    let left = right - ICONS;
    for (at, view) in View::ALL.into_iter().enumerate() {
        let rect = Rect::from_min_size(pos2(left + at as f32 * ICON.x, top), ICON);
        let id = ui.id().with(("fleet-subs-view", at));
        if view.seen(settings) != view {
            let stroke = Stroke::new(1.3, tokens.text_disabled);
            glyph(ui.painter(), rect.center(), view, stroke);
            ui.interact(rect, id, Sense::hover())
                .tip(view.tip(settings));
            continue;
        }
        let response = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let ground = rect.shrink2(vec2(1.0, 2.0));
        let colour = if view == now {
            ui.painter().rect_filled(ground, RADIUS, tokens.accent_tint);
            tokens.accent
        } else if response.hovered() {
            ui.painter().rect_filled(ground, RADIUS, tokens.hover_bg);
            tokens.text_primary
        } else {
            tokens.text_secondary
        };
        glyph(ui.painter(), rect.center(), view, Stroke::new(1.3, colour));
        if response.clicked() && view != now {
            state.subs.asks_view = Some(view);
        }
        response.tip(view.tip(settings));
    }
}

/// 14 px wide and 10 px high, around `middle`.
fn glyph(painter: &Painter, middle: Pos2, view: View, stroke: Stroke) {
    let line = |from: f32, to: f32, y: f32| {
        painter.hline(middle.x + from..=middle.x + to, middle.y + y, stroke);
    };
    match view {
        View::Two => {
            for top in [-5.0, 2.0] {
                line(-7.0, 7.0, top);
                line(-7.0, 2.0, top + 3.0);
            }
        }
        View::One => [-4.5, 0.0, 4.5]
            .into_iter()
            .for_each(|y| line(-7.0, 7.0, y)),
        View::Buttons => {
            for (x, y) in [(-7.0, -5.0), (1.0, -5.0), (-7.0, 1.0), (1.0, 1.0)] {
                let small = Rect::from_min_size(middle + vec2(x, y), vec2(6.0, 4.0));
                painter.rect_stroke(small, 1.0, stroke, StrokeKind::Middle);
            }
        }
    }
}
