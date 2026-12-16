//! The answer card's middle part when the card would be taller than the
//! room it may take: only a window of it shows, the mouse wheel moves it,
//! and a key that moves past the window's edge scrolls it along. A thin
//! bar at the right says where the window is.

use super::layout::{focus_of, Pen};
use super::{middle, Fit, Hit, Measure, Parts, View, ROW_H};
use crate::core::canvas::{Area, Canvas};
use crate::core::notice::card::PAD_X;

/// The second pass's layout: the whole card when it fits in `most`
/// pixels, else a window on the middle part, scrolled as the user asked
/// and, after a key, so the part the keys are on shows. `drawn` is the
/// scale the layout is drawn at; `scale` is the display's, which the
/// scroll the user set is counted in.
pub(super) fn fit(
    measure: &Measure,
    parts: &Parts,
    view: &View,
    (drawn, scale): (f32, f32),
    most: Option<f32>,
) -> Fit {
    let total = measure.top + measure.middle + measure.bottom;
    let most = most.unwrap_or(f32::INFINITY);
    if total <= most {
        return Fit {
            height: total,
            window: measure.middle,
            scroll: 0.0,
            max: 0.0,
        };
    }
    let least = (2.0 * ROW_H * drawn).min(measure.middle);
    let window = (most - measure.top - measure.bottom).max(least).floor();
    let max = (measure.middle - window).max(0.0);
    let mut scroll = (view.scroll * scale).clamp(0.0, max);
    if view.follow {
        if let Some((y, h)) = focused(measure, parts, view) {
            if y < scroll {
                scroll = y;
            } else if y + h > scroll + window {
                scroll = y + h - window;
            }
            scroll = scroll.clamp(0.0, max);
        }
    }
    Fit {
        height: measure.top + window + measure.bottom,
        window,
        scroll: scroll.round(),
        max,
    }
}

/// Where the part the keys are on is in the middle part, when it is
/// there.
fn focused(measure: &Measure, parts: &Parts, view: &View) -> Option<(f32, f32)> {
    if !view.keyboard {
        return None;
    }
    let focus = view.held.focus();
    parts.areas.iter().find_map(|(area, hit)| {
        let Hit::Press(press) = hit else {
            return None;
        };
        let y = area.y - measure.start;
        (focus_of(*press) == focus && y >= 0.0 && y < measure.middle).then_some((y, area.h))
    })
}

/// Draws the middle part on a canvas of its own and shows `window`
/// pixels of it from `scroll` down; its click areas are cut to what
/// shows.
pub(super) fn window(pen: &mut Pen, view: &View, window: f32, scroll: f32) {
    let top = pen.y.round();
    let mut part = Pen {
        canvas: Canvas::new(pen.canvas.width, (scroll + window).ceil() as i32 + 1),
        fonts: pen.fonts,
        runs: Vec::new(),
        areas: Vec::new(),
        tokens: pen.tokens,
        scale: pen.scale,
        left: pen.left,
        right: pen.right,
        y: 0.0,
    };
    middle(&mut part, view);
    let full = part.y;
    let Pen {
        mut canvas,
        runs,
        areas,
        ..
    } = part;
    canvas.text(&runs, &pen.fonts.list, 1.0);
    pen.canvas
        .paste_rows(&canvas, scroll as i32, window as i32, top as i32);
    let shift = top - scroll;
    for (area, hit) in areas {
        let from = (area.y + shift).max(top);
        let to = (area.bottom() + shift).min(top + window);
        if to > from {
            pen.areas
                .push((Area::new(area.x, from, area.w, to - from), hit));
        }
    }
    bar(pen, top, window, scroll, full);
    pen.y = top + window;
}

/// The thin bar in the right margin: its thumb shows which part of the
/// middle part is in view.
fn bar(pen: &mut Pen, top: f32, window: f32, scroll: f32, full: f32) {
    let max = (full - window).max(1.0);
    let width = pen.px(3.0);
    let thumb = (window * window / full.max(1.0))
        .max(pen.px(16.0))
        .min(window);
    let x = pen.right + (pen.px(PAD_X) - width) / 2.0;
    let y = top + (window - thumb) * (scroll / max).clamp(0.0, 1.0);
    pen.canvas.fill(
        Area::new(x, y, width, thumb),
        width / 2.0,
        pen.tokens.text_disabled,
    );
}
