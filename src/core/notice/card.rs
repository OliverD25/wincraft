//! The notice card: a taller notice that stays until the user answers it.
//! First line: the WinCraft tile, "WinCraft · <plugin>" and a ×, so the
//! user knows who talks (Principle 1). Then a mark the plugin paints, a
//! title in semibold and a detail cut after two lines. At the bottom, an
//! optional link on the left and a filled button on the right. It sits
//! above the taskbar at the right of the main monitor, takes the mouse but
//! never the keyboard, and tells the plugin which part was clicked.
//! Fleet uses it for a chat that needs the user; any plugin may.

use egui::Color32;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_USERDATA};

use super::corner;
use crate::core::app;
use crate::core::canvas::{Area, Canvas, Fonts, Weight};
use crate::core::layered::{Layered, Run};
use crate::core::panel_look as look;
use crate::core::theme::{self, Tokens};
use crate::ui::taskbar_badges;

/// Paints the card's mark into its square.
pub type MarkPainter = fn(&mut Canvas, Area, &Tokens);

/// What a card says.
#[derive(Clone)]
pub struct Card {
    /// The plugin's name; the card says "WinCraft · <app>" (`App::title`).
    pub app: &'static str,
    pub mark: Option<MarkPainter>,
    pub title: String,
    /// Cut after two lines.
    pub detail: Option<String>,
    pub button: &'static str,
    /// Words at the bottom left that do something of their own.
    pub link: Option<String>,
    /// The keys that do what the button does, left of it.
    pub keys: Option<String>,
}

/// The part of the card a click was on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Close,
    Button,
    Link,
    /// Anywhere else on the card.
    Body,
}

/// Where the card's parts are, in its own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    pub close: Area,
    pub button: Area,
    pub link: Option<Area>,
}

impl Parts {
    pub fn hit(&self, x: i32, y: i32) -> Part {
        let inside = |area: Area| {
            let (x, y) = (x as f32, y as f32);
            x >= area.x && x < area.right() && y >= area.y && y < area.bottom()
        };
        if inside(self.close) {
            Part::Close
        } else if inside(self.button) {
            Part::Button
        } else if self.link.is_some_and(inside) {
            Part::Link
        } else {
            Part::Body
        }
    }
}

// Sizes in logical pixels, from the design (Fleet section 20).
pub const WIDTH: f32 = 360.0;
pub const PAD_TOP: f32 = 10.0;
pub const PAD_X: f32 = 12.0;
pub const PAD_BOTTOM: f32 = 12.0;
const TILE: f32 = 14.0;
const CLOSE: f32 = 12.0;
/// The ×'s click area, larger than its drawing.
const CLOSE_HIT: f32 = 24.0;
pub const MARK: f32 = 14.0;
pub const BUTTON_H: f32 = 26.0;
pub const BUTTON_PAD: f32 = 14.0;
/// From the main monitor's work area edges.
const EDGE: f32 = 12.0;
/// The text on the amber button and tile, as in the design.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1c, 0x1a, 0x19);

const SMALL: usize = 0;
const BODY_SEMI: usize = 1;

/// `text` in at most `lines` lines of `max` pixels, broken between words;
/// the last line is cut with an ellipsis.
pub fn wrap(fonts: &Fonts, text: &str, index: usize, max: i32, lines: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() && out.len() < lines {
        if out.len() + 1 == lines {
            out.push(fonts.fit(&words[at..].join(" "), index, max));
            break;
        }
        let mut line = String::new();
        while at < words.len() {
            let next = if line.is_empty() {
                words[at].to_string()
            } else {
                format!("{line} {}", words[at])
            };
            if !line.is_empty() && fonts.measure(&next, index).0 > max {
                break;
            }
            line = next;
            at += 1;
        }
        out.push(fonts.fit(&line, index, max));
    }
    out
}

/// The header's height: the small line or the tile, whichever is taller.
/// `fonts` has the small font first.
pub fn header_height(fonts: &Fonts, scale: f32) -> f32 {
    (fonts.measure("Ag", SMALL).1 as f32).max(TILE * scale)
}

/// Draws the first line of a card in `panel`: the WinCraft tile,
/// "WinCraft · <app>" and the ×, so the user knows who talks (Principle
/// 1). `fonts` has the small font first. Returns the ×'s click area.
pub fn header(
    canvas: &mut Canvas,
    fonts: &Fonts,
    runs: &mut Vec<Run>,
    panel: Area,
    tokens: &Tokens,
    scale: f32,
    app: &str,
) -> Area {
    let px = |logical: f32| logical * scale;
    let small_h = fonts.measure("Ag", SMALL).1 as f32;
    let header_h = header_height(fonts, scale);
    let left = panel.x + px(PAD_X);
    let right = panel.right() - px(PAD_X);
    let header_mid = panel.y + px(PAD_TOP) + header_h / 2.0;
    let tile = Area::new(left, header_mid - px(TILE) / 2.0, px(TILE), px(TILE));
    canvas.fill(tile.inset(px(0.5)), px(3.0), tokens.accent);
    let (cx, cy) = (tile.x + tile.w / 2.0, tile.y + tile.h / 2.0);
    canvas.polyline(
        &[(cx - px(3.0), cy), (cx + px(3.0), cy)],
        px(1.6),
        ON_ACCENT,
    );
    canvas.polyline(
        &[(cx, cy - px(3.0)), (cx, cy + px(3.0))],
        px(1.6),
        ON_ACCENT,
    );
    let name = app::app().title(app);
    runs.push(fonts.run(
        &name,
        SMALL,
        tokens.text_secondary,
        (tile.right() + px(6.0)).round() as i32,
        (header_mid - small_h / 2.0).round() as i32,
    ));
    let cross = Area::new(
        right - px(CLOSE),
        header_mid - px(CLOSE) / 2.0,
        px(CLOSE),
        px(CLOSE),
    );
    let (a, b) = (px(3.0), px(9.0));
    canvas.polyline(
        &[(cross.x + a, cross.y + a), (cross.x + b, cross.y + b)],
        px(1.5),
        tokens.text_secondary,
    );
    canvas.polyline(
        &[(cross.x + b, cross.y + a), (cross.x + a, cross.y + b)],
        px(1.5),
        tokens.text_secondary,
    );
    let grow = (px(CLOSE_HIT) - px(CLOSE)) / 2.0;
    Area::new(cross.x - grow, cross.y - grow, px(CLOSE_HIT), px(CLOSE_HIT))
}

/// The picture and where its parts are. `hover` draws the accent rim the
/// card has while the mouse rests on it.
pub fn render(card: &Card, scale: f32, tokens: &Tokens, hover: bool) -> (Canvas, Parts) {
    let px = |logical: f32| logical * scale;
    let fonts = Fonts::new(&[
        (Weight::Regular, px(12.0).round() as i32),
        (Weight::Semibold, px(13.0).round() as i32),
    ]);
    let line = |index: usize| fonts.measure("Ag", index).1 as f32;
    let margin = (look::SHADOW * scale).round();
    let panel_w = px(WIDTH);
    let text_left = px(PAD_X)
        + if card.mark.is_some() {
            px(MARK + 8.0)
        } else {
            0.0
        };
    let room = (panel_w - text_left - px(PAD_X)).round() as i32;
    let detail = card
        .detail
        .as_deref()
        .map(|text| wrap(&fonts, text, SMALL, room, 2))
        .unwrap_or_default();
    let header_h = header_height(&fonts, scale);
    let body_h = line(BODY_SEMI)
        + if detail.is_empty() {
            0.0
        } else {
            px(2.0) + detail.len() as f32 * line(SMALL)
        };
    let panel_h =
        px(PAD_TOP) + header_h + px(8.0) + body_h + px(10.0) + px(BUTTON_H) + px(PAD_BOTTOM);
    let mut canvas = Canvas::new(
        (panel_w + 2.0 * margin).round() as i32,
        (panel_h + 2.0 * margin).round() as i32,
    );
    let panel = look::panel(&mut canvas, tokens, scale);
    let radius = f32::from(tokens.radius_window) * scale;
    if hover {
        canvas.outline(panel, radius, look::border(tokens, scale), tokens.accent);
    }
    let left = panel.x + px(PAD_X);
    let right = panel.right() - px(PAD_X);
    let mut runs = Vec::new();
    let close = header(
        &mut canvas,
        &fonts,
        &mut runs,
        panel,
        tokens,
        scale,
        card.app,
    );

    // The mark, the title and the detail.
    let mut y = panel.y + px(PAD_TOP) + header_h + px(8.0);
    if let Some(paint) = card.mark {
        let square = Area::new(left, y + px(2.0), px(MARK), px(MARK));
        paint(&mut canvas, square, tokens);
    }
    let text_x = (panel.x + text_left).round() as i32;
    runs.push(fonts.run(
        &fonts.fit(&card.title, BODY_SEMI, room),
        BODY_SEMI,
        tokens.text_primary,
        text_x,
        y.round() as i32,
    ));
    y += line(BODY_SEMI) + px(2.0);
    for text in &detail {
        runs.push(fonts.run(text, SMALL, tokens.text_secondary, text_x, y.round() as i32));
        y += line(SMALL);
    }

    // The bottom: the link and the button.
    let bottom = panel.bottom() - px(PAD_BOTTOM) - px(BUTTON_H);
    let (label_w, label_h) = fonts.measure(card.button, BODY_SEMI);
    let button_w = label_w as f32 + 2.0 * px(BUTTON_PAD);
    let button = Area::new(right - button_w, bottom, button_w, px(BUTTON_H));
    canvas.fill(button, px(4.0), tokens.accent);
    runs.push(fonts.run(
        card.button,
        BODY_SEMI,
        ON_ACCENT,
        (button.x + px(BUTTON_PAD)).round() as i32,
        (button.y + (button.h - label_h as f32) / 2.0).round() as i32,
    ));
    let mut free = button.x - px(8.0);
    if let Some(keys) = card.keys.as_deref() {
        let (w, h) = fonts.measure(keys, SMALL);
        free -= w as f32;
        runs.push(fonts.run(
            keys,
            SMALL,
            tokens.text_secondary,
            free.round() as i32,
            (button.y + (button.h - h as f32) / 2.0).round() as i32,
        ));
        free -= px(12.0);
    }
    let link = card.link.as_deref().map(|words| {
        let room = (free - left).max(px(40.0)).round() as i32;
        let words = fonts.fit(words, SMALL, room);
        let (w, h) = fonts.measure(&words, SMALL);
        let at_y = button.y + (button.h - h as f32) / 2.0;
        runs.push(fonts.run(
            &words,
            SMALL,
            tokens.text_secondary,
            left.round() as i32,
            at_y.round() as i32,
        ));
        // The click area spans the button's height, for an easy aim.
        Area::new(left - px(4.0), button.y, w as f32 + px(8.0), button.h)
    });
    canvas.text(&runs, &fonts.list, 1.0);
    (
        canvas,
        Parts {
            close,
            button,
            link,
        },
    )
}

/// How far a picture stands from the edges of the work area, and how wide
/// its shadow room is: the card itself is `EDGE` logical pixels away.
pub fn edges(scale: f32) -> (i32, i32) {
    let whole = |points: f32| (points * scale).round() as i32;
    (whole(EDGE - look::SHADOW), whole(look::SHADOW))
}

/// Where a card `size` big goes: at the bottom right of `work`.
pub fn place(work: [i32; 4], size: (i32, i32), scale: f32) -> POINT {
    corner::place(work, size, edges(scale), &[], None)
}

/// The card on screen; dropping it takes it away.
pub struct CardNotice {
    window: Layered,
    card: Card,
    parts: Parts,
    at: POINT,
    scale: f32,
    hover: bool,
}

impl CardNotice {
    /// Shows `card` above the taskbar of the main monitor; the mouse on it
    /// is reported to `target` as `WM_APP_NOTICE_HOVER` and
    /// `WM_APP_NOTICE_CLICK`, as for the short notice. `class_name` is the
    /// plugin's own.
    pub fn show(card: Card, class_name: &str, target: HWND) -> Option<Self> {
        let monitor = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        let (work, scale) = taskbar_badges::work_area(monitor)?;
        let tokens = theme::current_tokens();
        let (canvas, parts) = render(&card, scale, &tokens, false);
        let size = (canvas.width, canvas.height);
        let at = corner::place(work, size, edges(scale), &corner::others(), None);
        let window = Layered::create_with(class_name, super::notice_proc)
            .map_err(|reason| log::warn!("the {} card could not be made: {reason}", card.app))
            .ok()?;
        unsafe { SetWindowLongPtrW(window.hwnd(), GWLP_USERDATA, target as isize) };
        if !window.present(&canvas.into_image(), at) {
            return None;
        }
        corner::mark(window.hwnd());
        window.show();
        Some(Self {
            window,
            card,
            parts,
            at,
            scale,
            hover: false,
        })
    }

    /// The part a click at this point of the card was on.
    pub fn hit(&self, x: i32, y: i32) -> Part {
        self.parts.hit(x, y)
    }

    /// Draws the rim the card has while the mouse rests on it.
    pub fn set_hover(&mut self, on: bool) {
        if on == self.hover {
            return;
        }
        self.hover = on;
        let (canvas, parts) = render(&self.card, self.scale, &theme::current_tokens(), on);
        self.parts = parts;
        self.window.present(&canvas.into_image(), self.at);
    }
}

impl Drop for CardNotice {
    fn drop(&mut self) {
        corner::unmark(self.window.hwnd());
        self.window.destroy();
    }
}

#[cfg(test)]
mod tests;
