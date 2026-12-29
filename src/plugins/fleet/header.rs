//! The header, 26 px or as high as the tabs in it (`title_bar`), as on the
//! design page: the app's icon and the list's name (`brand`), or the icon
//! and the room of the tabs, the counts of the statuses that have chats, the quick
//! settings gear (it holds "Only open windows"), the update button while a
//! newer Fleet is known, the pin for stay on top, and the mini mode, right
//! part, minimize, maximize and close buttons. The rest of it drags the
//! window, and a double-click there maximizes it.

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, Galley, Painter, Rangef, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::brand::{Brand, ICON};
use super::marks;
use super::model::Mark;
use super::quick::{self, Quick};
use super::scale::Tips;
use super::{MarkStyle, Settings};

pub const HEIGHT: f32 = 26.0;
const PAD_LEFT: f32 = 10.0;
const PAD_RIGHT: f32 = 4.0;
const GAP: f32 = 8.0;
const COUNT_GAP: f32 = 3.0;
/// The room around the app's icon and between the counts when the window is
/// too narrow for the usual one.
const TIGHT_LEFT: f32 = 6.0;
const TIGHT_GAP: f32 = 4.0;
/// Between the name and the counts.
const BRAND_GAP: f32 = 12.0;
const BUTTON: egui::Vec2 = egui::Vec2::new(22.0, 20.0);
const SMALL: f32 = 12.0;
/// The gear and the six buttons right of it.
const BUTTONS: f32 = PAD_RIGHT + 7.0 * BUTTON.x + 6.0 * COUNT_GAP;
/// Where the tabs start, after the icon, and the least room right of them:
/// the update button without words, and the buttons.
pub const TABS_LEFT: f32 = PAD_LEFT + ICON + 5.0;
pub const AFTER_TABS: f32 = GAP + BUTTON.x + GAP + BUTTONS;

pub const PIN_TIP: &str = "Stay on top";
pub const PIN_KEY: &str = "Ctrl+T";
pub const MINI_TIP: &str = "Mini mode";
const CLOSE_TIP: &str = "Close";
pub const SHOW_RIGHT_TIP: &str = "Show the right part";
pub const HIDE_RIGHT_TIP: &str = "Hide the right part";
pub const RIGHT_KEYS: &str = "Ctrl+E";
pub const UPDATE_KEY: &str = "Ctrl+U";
pub const ONE_LINE_KEYS: &str = "Ctrl+L";
const UPDATE_SHORT: &str = "Update";
pub const MINIMIZE_TIP: &str = "Minimize";
pub const MAXIMIZE_TIP: &str = "Maximize (F11: full screen)";
pub const LEAVE_FULL_TIP: &str = "Leave full screen (F11)";
pub const RESTORE_TIP: &str = "Restore";

/// The update button and its row in the quick settings.
pub fn update_text(version: &str) -> String {
    format!("Update to {version}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    OnlyOpen,
    Pin,
    Mini,
    /// Show or hide the right part (`parts`).
    RightPart,
    Minimize,
    /// Maximize, or back to the old size.
    Maximize,
    /// "One line for each chat" on or off.
    OneLine,
    /// Install the newer version now.
    Update,
    /// The button of an old copy's red strip.
    RenewOld,
    Close,
}

/// How the window is now, for the buttons that show it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Window {
    pub maximized: bool,
    /// It covers the whole monitor (F11): no drag moves it then.
    pub full_screen: bool,
    /// The right part shows.
    pub two_parts: bool,
    /// Where the tabs end that stand after the icon, drawn by the caller;
    /// None when the bar has none.
    pub tabs: Option<f32>,
}

/// Draws the header in `rect` and says what was clicked. A drag that
/// starts on it moves the window.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    counts: &[(Mark, usize)],
    settings: &Settings,
    tokens: &Tokens,
    quick: &mut Quick,
    Window {
        maximized,
        full_screen,
        two_parts,
        tabs,
    }: Window,
) -> Option<Click> {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, tokens.panel_bg);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let drag = ui.interact(rect, ui.id().with("fleet-header"), Sense::click_and_drag());
    let moves = maximized || !super::edges::pressed_on_edge(ui.ctx());
    if drag.drag_started() && !full_screen && moves {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    let middle = rect.center().y;
    let button =
        |right: f32| Rect::from_min_size(pos2(right - BUTTON.x, middle - BUTTON.y / 2.0), BUTTON);
    let close = button(rect.right() - PAD_RIGHT);
    let maximize = button(close.left() - COUNT_GAP);
    let minimize = button(maximize.left() - COUNT_GAP);
    let right_part = button(minimize.left() - COUNT_GAP);
    let mini = button(right_part.left() - COUNT_GAP);
    let pin = button(mini.left() - COUNT_GAP);
    let gear = button(pin.left() - COUNT_GAP);
    let numbers: Vec<_> = counts
        .iter()
        .map(|(_, count)| {
            painter.layout_job(text::job(
                &count.to_string(),
                theme::regular(SMALL),
                tokens.text_primary,
                None,
            ))
        })
        .collect();
    let width = marks::width(settings.mark).max(marks::SIZE);
    let counted: f32 = numbers
        .iter()
        .map(|number| width + COUNT_GAP + number.size().x)
        .sum();
    let many = numbers.len() as f32;
    let all_counts = |gap: f32| counted + gap * many;
    // The name goes before anything else gets shorter.
    let long_update = quick.update.as_deref().map_or(0.0, |version| {
        UpdateButton::full_width(&painter, version, tokens)
    });
    let left = rect.left() + PAD_LEFT;
    let for_name = gear.left() - GAP - long_update - all_counts(GAP) - BRAND_GAP - left;
    let brand = match tabs {
        Some(_) => Brand::icon_only(),
        None => Brand::new(&painter, for_name, tokens),
    };
    let (left, mut x) = if let Some(tabs) = tabs {
        (left, tabs + GAP)
    } else if brand.has_name() {
        (left, left + brand.width() + BRAND_GAP)
    } else {
        let left = rect.left() + TIGHT_LEFT;
        (left, left + brand.width() + TIGHT_GAP)
    };
    // Closer together, the counts take back what the icon takes.
    let tight = tabs.is_none()
        && !brand.has_name()
        && (quick.update.is_some() || x + all_counts(GAP) > gear.left());
    let gap = if tight { TIGHT_GAP } else { GAP };
    // Beside the tabs the counts are all there, or none is.
    let arrow = quick.update.as_ref().map_or(0.0, |_| GAP + BUTTON.x);
    let room = tabs.is_none() || x + all_counts(gap) + arrow <= gear.left();
    let numbers = if room { numbers } else { Vec::new() };
    brand.show(ui, &painter, pos2(left, middle));
    let counts_end = if room { x + all_counts(gap) } else { x };
    let update = quick.update.as_deref().map(|version| {
        let room = Rangef::new(counts_end, gear.left() - GAP);
        UpdateButton::new(&painter, version, room, middle, tokens)
    });
    let counts_right = update
        .as_ref()
        .map_or(gear.left(), |update| update.rect.left())
        - GAP;
    for ((mark, _), number) in counts.iter().zip(numbers) {
        if x + width + COUNT_GAP + number.size().x > counts_right {
            break;
        }
        let style = match settings.mark {
            MarkStyle::Off => MarkStyle::Shapes,
            style => style,
        };
        let used = marks::paint(
            &painter,
            pos2(x, middle - marks::SIZE / 2.0),
            *mark,
            style,
            tokens,
            // The header's counts stand still (design section 22).
            None,
        );
        x += used + COUNT_GAP;
        let size = number.size();
        painter.galley(pos2(x, middle - size.y / 2.0), number, Color32::PLACEHOLDER);
        x += size.x + gap;
    }

    let mut clicked = drag.double_clicked().then_some(Click::Maximize);

    if let Some(update) = update {
        if update.show(ui, &painter, tokens) {
            clicked = Some(Click::Update);
        }
    }

    quick.gear = Some(gear);
    let gear_response = ui
        .interact(gear, ui.id().with("fleet-quick"), Sense::click())
        .tip(format!("{} ({})", quick::TIP, quick::KEY));
    if quick.is_open(ui.ctx()) {
        painter.rect_filled(gear, 4.0, tokens.selection_bg);
    } else if gear_response.hovered() {
        painter.rect_filled(gear, 4.0, tokens.hover_bg);
    }
    paint_gear(&painter, gear, tokens);
    if gear_response.clicked() {
        quick.toggle = true;
    }

    let pinned = settings.stay_on_top;
    let pin_response = ui
        .interact(pin, ui.id().with("fleet-pin"), Sense::click())
        .tip(format!("{PIN_TIP} ({PIN_KEY})"));
    if pinned {
        painter.rect_filled(pin, 4.0, tokens.selection_bg);
    } else if pin_response.hovered() {
        painter.rect_filled(pin, 4.0, tokens.hover_bg);
    }
    paint_pin(&painter, pin, pinned, tokens);
    if pin_response.clicked() {
        clicked = Some(Click::Pin);
    }

    let mini_response = ui
        .interact(mini, ui.id().with("fleet-mini"), Sense::click())
        .tip(MINI_TIP);
    if mini_response.hovered() {
        painter.rect_filled(mini, 4.0, tokens.hover_bg);
    }
    let m = mini.center() - vec2(6.0, 6.0);
    let at = |x: f32, y: f32| m + vec2(x, y);
    let stroke = Stroke::new(1.2, tokens.text_secondary);
    painter.line_segment([at(7.5, 2.0), at(7.5, 10.0)], stroke);
    painter.line_segment([at(4.5, 4.0), at(2.5, 6.0)], stroke);
    painter.line_segment([at(2.5, 6.0), at(4.5, 8.0)], stroke);
    if mini_response.clicked() {
        clicked = Some(Click::Mini);
    }

    let tip = if two_parts {
        HIDE_RIGHT_TIP
    } else {
        SHOW_RIGHT_TIP
    };
    let right_response = ui
        .interact(right_part, ui.id().with("fleet-right-part"), Sense::click())
        .tip(format!("{tip} ({RIGHT_KEYS})"));
    if two_parts {
        painter.rect_filled(right_part, 4.0, tokens.selection_bg);
    } else if right_response.hovered() {
        painter.rect_filled(right_part, 4.0, tokens.hover_bg);
    }
    paint_right_part(&painter, right_part, two_parts, tokens);
    if right_response.clicked() {
        clicked = Some(Click::RightPart);
    }

    let minimize_response = ui
        .interact(minimize, ui.id().with("fleet-minimize"), Sense::click())
        .tip(MINIMIZE_TIP);
    if minimize_response.hovered() {
        painter.rect_filled(minimize, 4.0, tokens.hover_bg);
    }
    let c = minimize.center();
    painter.line_segment(
        [c + vec2(-3.5, 0.5), c + vec2(3.5, 0.5)],
        Stroke::new(1.2, tokens.text_secondary),
    );
    if minimize_response.clicked() {
        clicked = Some(Click::Minimize);
    }

    let tip = match (full_screen, maximized) {
        (true, _) => LEAVE_FULL_TIP,
        (false, true) => RESTORE_TIP,
        (false, false) => MAXIMIZE_TIP,
    };
    let maximize_response = ui
        .interact(maximize, ui.id().with("fleet-maximize"), Sense::click())
        .tip(tip);
    if maximize_response.hovered() {
        painter.rect_filled(maximize, 4.0, tokens.hover_bg);
    }
    paint_maximize(&painter, maximize, maximized, tokens);
    if maximize_response.clicked() {
        clicked = Some(Click::Maximize);
    }

    let close_response = ui
        .interact(close, ui.id().with("fleet-close"), Sense::click())
        .tip(CLOSE_TIP);
    if close_response.hovered() {
        painter.rect_filled(close, 4.0, tokens.hover_bg);
    }
    let c = close.center();
    let stroke = Stroke::new(1.2, tokens.text_secondary);
    painter.line_segment([c + vec2(-3.0, -3.0), c + vec2(3.0, 3.0)], stroke);
    painter.line_segment([c + vec2(3.0, -3.0), c + vec2(-3.0, 3.0)], stroke);
    if close_response.clicked() {
        clicked = Some(Click::Close);
    }
    clicked
}

/// "Update to 0.6.0" left of the gear, in the accent. In a narrow window
/// it is only "Update", then only an arrow, so the counts keep their room.
struct UpdateButton {
    rect: Rect,
    words: Option<Arc<Galley>>,
    tip: String,
}

impl UpdateButton {
    const PAD: f32 = 8.0;

    /// Its width with all its words.
    fn full_width(painter: &Painter, version: &str, tokens: &Tokens) -> f32 {
        let job = text::job(
            &update_text(version),
            theme::regular(SMALL),
            tokens.accent,
            None,
        );
        painter.layout_job(job).size().x + 2.0 * Self::PAD
    }

    /// `room` is from the end of the counts to the button's right side.
    fn new(painter: &Painter, version: &str, room: Rangef, middle: f32, tokens: &Tokens) -> Self {
        let long = update_text(version);
        let fits = |words: &str| {
            let words =
                painter.layout_job(text::job(words, theme::regular(SMALL), tokens.accent, None));
            (words.size().x + 2.0 * Self::PAD <= room.max - room.min).then_some(words)
        };
        let words = fits(&long).or_else(|| fits(UPDATE_SHORT));
        let width = words
            .as_ref()
            .map_or(BUTTON.x, |words| words.size().x + 2.0 * Self::PAD);
        let left_top = pos2(room.max - width, middle - BUTTON.y / 2.0);
        Self {
            rect: Rect::from_min_size(left_top, vec2(width, BUTTON.y)),
            words,
            tip: format!("{long} ({UPDATE_KEY})"),
        }
    }

    /// Draws it and says whether it was clicked.
    fn show(self, ui: &Ui, painter: &Painter, tokens: &Tokens) -> bool {
        let response = ui
            .interact(self.rect, ui.id().with("fleet-update"), Sense::click())
            .tip(self.tip);
        let fill = if response.hovered() {
            tokens.accent_tint
        } else {
            Color32::TRANSPARENT
        };
        let stroke = Stroke::new(1.0, tokens.accent);
        painter.rect(self.rect, 4.0, fill, stroke, StrokeKind::Inside);
        match self.words {
            Some(words) => {
                let at = self.rect.center() - words.size() / 2.0;
                painter.galley(at, words, Color32::PLACEHOLDER);
            }
            None => paint_arrow(painter, self.rect, tokens),
        }
        response.clicked()
    }
}

/// An arrow down onto a line, for the update button without words.
fn paint_arrow(painter: &Painter, rect: Rect, tokens: &Tokens) {
    let c = rect.center();
    let stroke = Stroke::new(1.3, tokens.accent);
    painter.line_segment([c + vec2(0.0, -5.0), c + vec2(0.0, 2.0)], stroke);
    painter.line_segment([c + vec2(-3.0, -1.0), c + vec2(0.0, 2.0)], stroke);
    painter.line_segment([c + vec2(3.0, -1.0), c + vec2(0.0, 2.0)], stroke);
    painter.line_segment([c + vec2(-4.0, 5.0), c + vec2(4.0, 5.0)], stroke);
}

/// The small switch of the design: 24 x 13, the knob on the right and the
/// accent fill when on.
pub(super) fn paint_switch(painter: &Painter, rect: Rect, on: bool, tokens: &Tokens) {
    let (fill, border, knob) = if on {
        (tokens.accent, tokens.accent, tokens.window_bg)
    } else {
        (
            Color32::TRANSPARENT,
            tokens.text_secondary,
            tokens.text_secondary,
        )
    };
    painter.rect(
        rect,
        rect.height() / 2.0,
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.circle_filled(knob_centre(rect, on), KNOB_RADIUS, knob);
}

const KNOB_RADIUS: f32 = 4.0;

/// The knob sits on the track's middle line, with the same gap above,
/// below and at its end, on either side.
fn knob_centre(rect: Rect, on: bool) -> egui::Pos2 {
    let inset = rect.height() / 2.0;
    let x = if on {
        rect.right() - inset
    } else {
        rect.left() + inset
    };
    pos2(x, rect.center().y)
}

/// A window with a line that cuts off its left part, in the accent while
/// the right part shows.
fn paint_right_part(painter: &Painter, rect: Rect, on: bool, tokens: &Tokens) {
    let origin = rect.center() - vec2(6.0, 6.0);
    let at = |x: f32, y: f32| origin + vec2(x, y);
    let colour = if on {
        tokens.accent
    } else {
        tokens.text_secondary
    };
    let stroke = Stroke::new(1.2, colour);
    let whole = Rect::from_min_max(at(1.5, 2.0), at(10.5, 10.0));
    painter.rect_stroke(whole, 0.0, stroke, StrokeKind::Middle);
    painter.line_segment([at(5.0, 2.0), at(5.0, 10.0)], stroke);
}

/// One square, or two that overlap while the window is maximized.
fn paint_maximize(painter: &Painter, rect: Rect, maximized: bool, tokens: &Tokens) {
    let c = rect.center();
    let stroke = Stroke::new(1.2, tokens.text_secondary);
    let square = |min: egui::Pos2, side: f32| Rect::from_min_size(min, vec2(side, side));
    if !maximized {
        let whole = square(c - vec2(3.5, 3.5), 7.0);
        painter.rect_stroke(whole, 1.0, stroke, StrokeKind::Middle);
        return;
    }
    let front = square(c + vec2(-4.0, -1.5), 5.5);
    painter.rect_stroke(front, 1.0, stroke, StrokeKind::Middle);
    // The one behind: only what the front one leaves to see.
    let back = [
        c + vec2(-1.5, -1.5),
        c + vec2(-1.5, -4.0),
        c + vec2(4.0, -4.0),
        c + vec2(4.0, 1.5),
        c + vec2(1.5, 1.5),
    ];
    painter.add(Shape::line(back.to_vec(), stroke));
}

/// The gear of quick settings: a ring with six teeth.
fn paint_gear(painter: &Painter, rect: Rect, tokens: &Tokens) {
    let c = rect.center();
    let stroke = Stroke::new(1.2, tokens.text_secondary);
    painter.circle_stroke(c, 3.6, stroke);
    painter.circle_filled(c, 1.2, tokens.text_secondary);
    for tooth in 0..6 {
        let angle = std::f32::consts::TAU * tooth as f32 / 6.0;
        let way = vec2(angle.cos(), angle.sin());
        painter.line_segment(
            [c + way * 3.6, c + way * 5.8],
            Stroke::new(1.8, tokens.text_secondary),
        );
    }
}

/// The pin, filled in the accent while the window stays on top.
fn paint_pin(painter: &Painter, rect: Rect, on: bool, tokens: &Tokens) {
    let origin = rect.center() - vec2(6.0, 6.0);
    let at = |x: f32, y: f32| origin + vec2(x, y);
    let colour = if on {
        tokens.accent
    } else {
        tokens.text_secondary
    };
    let head = vec![
        at(4.0, 1.0),
        at(8.0, 1.0),
        at(7.4, 4.5),
        at(9.5, 6.5),
        at(2.5, 6.5),
        at(4.6, 4.5),
    ];
    let stroke = Stroke::new(1.1, colour);
    if on {
        // Two convex halves: egui fills only convex shapes.
        let top = vec![head[0], head[1], head[2], head[5]];
        let bottom = vec![head[5], head[2], head[3], head[4]];
        painter.add(Shape::convex_polygon(top, colour, Stroke::NONE));
        painter.add(Shape::convex_polygon(bottom, colour, Stroke::NONE));
    }
    painter.add(Shape::closed_line(head, stroke));
    painter.line_segment([at(6.0, 6.5), at(6.0, 11.0)], stroke);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_knob_sits_on_the_middle_line_with_even_gaps() {
        let track = Rect::from_min_size(pos2(10.0, 20.0), vec2(24.0, 13.0));
        for on in [false, true] {
            let centre = knob_centre(track, on);
            assert_eq!(centre.y, track.center().y, "on: {on}");
            let side_gap = if on {
                track.right() - (centre.x + KNOB_RADIUS)
            } else {
                centre.x - KNOB_RADIUS - track.left()
            };
            let top_gap = centre.y - KNOB_RADIUS - track.top();
            assert_eq!(side_gap, top_gap, "on: {on}");
        }
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_click: Click {
        Click::Minimize | Click::Maximize | Click::Close => to::no(to::LOOKS),
        Click::OnlyOpen => to::At::Settings(&["fleet.only_open_windows"]),
        Click::RightPart => to::At::Settings(&["fleet.right_part"]),
        Click::OneLine => to::At::Settings(&["fleet.one_line"]),
        Click::Pin => to::At::Commands(&["fleet.stay-on-top"]),
        Click::Mini => to::row("chats.mini-mode"),
        Click::Update => to::At::Commands(&["wincraft.update"]),
        Click::RenewOld => to::row("commands.high-risk"),
    }
}
