//! The short notice a plugin shows after a change: which plugin is
//! talking, what was done, and one button, such as Undo when the change
//! can be undone or Restore old order when LayoutKeeper offers a restore. One
//! notice per plugin at a time; a new one takes the old one's place. It
//! sits above the taskbar, takes the mouse but never the keyboard, and its
//! clock stops while the mouse rests on it. QuickJump, QuickActions and
//! LayoutKeeper use it; the plugin keeps the clock and a hidden window that hears the mouse.
//! `card` is the taller card that stays until answered; `corner` says where
//! all of them stand; `listen` is a
//! hidden window any plugin can use to hear a notice's mouse; `quiet`
//! says whether Windows asks apps to keep quiet now.

pub mod card;
pub mod corner;
pub mod listen;
pub mod quiet;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW, GWLP_USERDATA,
    MA_NOACTIVATE, WM_APP, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
};

use crate::core::canvas::{Area, Canvas, Fonts, Weight};
use crate::core::layered::Layered;
use crate::core::panel_look::{self as look, Cap};
use crate::core::theme::{self, Tokens};
use crate::ui::taskbar_badges;
use crate::ui::widgets::icons::Icon;

/// Posted to the plugin's window: the mouse came onto the notice (1) or
/// left it (0).
pub const WM_APP_NOTICE_HOVER: u32 = WM_APP + 41;
/// Posted to the plugin's window on a click, with the point in the
/// notice's own pixels in `lParam`.
pub const WM_APP_NOTICE_CLICK: u32 = WM_APP + 42;
/// Posted by a card that takes the keyboard: the mouse moved to the point
/// in `lParam`; a key went down (`wParam` the key, `lParam` 1 with Shift);
/// a character was typed (`wParam`); the card got (1) or lost (0) the
/// keyboard.
pub const WM_APP_NOTICE_MOVE: u32 = WM_APP + 61;
pub const WM_APP_NOTICE_KEY: u32 = WM_APP + 62;
pub const WM_APP_NOTICE_CHAR: u32 = WM_APP + 63;
pub const WM_APP_NOTICE_FOCUS: u32 = WM_APP + 64;
/// Posted by a card that scrolls: the mouse wheel turned (`wParam` the
/// signed `WHEEL_DELTA` steps, as in `WM_MOUSEWHEEL`).
pub const WM_APP_NOTICE_WHEEL: u32 = WM_APP + 65;

/// Shown this long, or with Undo this long.
pub const PLAIN_MS: u64 = 4000;
pub const UNDO_MS: u64 = 8000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Pin,
    Info,
    Trash,
    Loader,
    Monitor,
    Settings,
    Check,
    Warning,
}

/// A small line of a notice. When it is too long, its name is cut and the
/// rest stays whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// Whose it is, such as "Bitwarden: ".
    pub lead: String,
    pub name: String,
    /// ": on → off".
    pub rest: String,
}

impl From<String> for Line {
    fn from(name: String) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}{}", self.lead, self.name, self.rest)
    }
}

impl PartialEq<&str> for Line {
    fn eq(&self, text: &&str) -> bool {
        self.to_string() == **text
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// The plugin's name, on the first line, so the user knows who talks.
    pub app: &'static str,
    pub glyph: Glyph,
    pub text: String,
    /// A few sentences under the text, over as many lines as they need (up
    /// to `BODY_LINES`). The text may take two lines then.
    pub body: Option<String>,
    pub detail: Option<String>,
    /// Small lines under the text, each over at most `LINE_ROWS` rows. The
    /// text may take two lines then.
    pub lines: Vec<Line>,
    /// The button's label, such as "Undo"; None for a notice without one.
    pub button: Option<&'static str>,
    /// The key that does the same, drawn on the button, when the plugin
    /// listens for one.
    pub button_key: Option<&'static str>,
}

impl Message {
    pub fn new(app: &'static str, glyph: Glyph, text: String) -> Self {
        Self {
            app,
            glyph,
            text,
            body: None,
            detail: None,
            lines: Vec::new(),
            button: None,
            button_key: None,
        }
    }

    pub fn with_undo(self) -> Self {
        self.with_button("Undo")
    }

    /// With Undo, and `key` on its button.
    pub fn with_undo_key(mut self, key: &'static str) -> Self {
        self.button_key = Some(key);
        self.with_button("Undo")
    }

    /// With a button that says `label`.
    pub fn with_button(mut self, label: &'static str) -> Self {
        self.button = Some(label);
        self
    }

    pub fn has_button(&self) -> bool {
        self.button.is_some()
    }

    pub fn body(mut self, text: &str) -> Self {
        self.body = Some(text.to_string());
        self
    }

    pub fn detail(mut self, line: String) -> Self {
        self.detail = Some(line);
        self
    }

    pub fn lines(mut self, lines: Vec<Line>) -> Self {
        self.lines = lines;
        self
    }
}

/// When a notice is due to go: it shows `length` milliseconds, not
/// counting the time the mouse rests on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    started: u64,
    length: u64,
    paused: u64,
    hover_since: Option<u64>,
}

impl Clock {
    pub fn new(now: u64, undo: bool) -> Self {
        Self::lasting(now, if undo { UNDO_MS } else { PLAIN_MS })
    }

    /// A clock for a notice that stays until the user closes it.
    pub fn until_closed(now: u64) -> Self {
        Self::lasting(now, u64::MAX)
    }

    /// A clock for a notice shown `length` milliseconds.
    pub fn lasting(now: u64, length: u64) -> Self {
        Self {
            started: now,
            length,
            paused: 0,
            hover_since: None,
        }
    }

    pub fn hover(&mut self, now: u64, on: bool) {
        match (on, self.hover_since) {
            (true, None) => self.hover_since = Some(now),
            (false, Some(since)) => {
                self.paused += now.saturating_sub(since);
                self.hover_since = None;
            }
            _ => {}
        }
    }

    pub fn expired(&self, now: u64) -> bool {
        self.hover_since.is_none() && self.shown(now) >= self.length
    }

    fn shown(&self, now: u64) -> u64 {
        let until = self.hover_since.unwrap_or(now);
        until
            .saturating_sub(self.started)
            .saturating_sub(self.paused)
    }
}

// Sizes in logical pixels, from the design.
const WIDTH: f32 = 500.0;
const MIN_HEIGHT: f32 = 56.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 10.0;
const ICON_TILE: f32 = 28.0;
const GLYPH: f32 = 16.0;
const GAP: f32 = 12.0;
const BUTTON_H: f32 = 30.0;
/// The most lines of a notice's body.
const BODY_LINES: usize = 5;
/// The most rows of one of a notice's lines.
const LINE_ROWS: usize = 2;
/// Between two of these lines, so a long one still reads as one.
const LINE_GAP: f32 = 3.0;

const SMALL: usize = 0;
const SMALL_SEMI: usize = 1;
const BODY: usize = 2;

/// The picture, and where its button is in its own pixels.
pub fn render(message: &Message, scale: f32, tokens: &Tokens) -> (Canvas, Option<Area>) {
    let px = |logical: f32| logical * scale;
    let fonts = Fonts::new(&[
        (Weight::Regular, px(12.0).round() as i32),
        (Weight::Semibold, px(12.0).round() as i32),
        (Weight::Regular, px(14.0).round() as i32),
    ]);
    let line = |index: usize| fonts.measure("Ag", index).1 as f32;
    let button_w = message
        .button
        .map(|caption| button_width(&fonts, caption, message.button_key, scale));
    let room = (px(WIDTH - 2.0 * PAD_X - ICON_TILE - GAP)
        - button_w.map_or(0.0, |width| width + px(GAP)))
    .max(px(40.0))
    .round() as i32;
    let text = if message.body.is_some() || !message.lines.is_empty() {
        card::wrap(&fonts, &message.text, BODY, room, 2)
    } else {
        vec![fonts.fit(&message.text, BODY, room)]
    };
    let body = message.body.as_ref().map_or_else(Vec::new, |body| {
        card::wrap(&fonts, body, SMALL, room, BODY_LINES)
    });
    let detail = message
        .detail
        .iter()
        .map(|detail| fonts.fit(detail, SMALL, room));
    // Each small row, and the room above it.
    let mut rows: Vec<(String, f32)> = body.into_iter().chain(detail).map(|r| (r, 0.0)).collect();
    for entry in &message.lines {
        for (at, row) in line_rows(&fonts, entry, room).into_iter().enumerate() {
            let above = if at == 0 { px(LINE_GAP) } else { 0.0 };
            rows.push((row, above));
        }
    }
    let small = rows.len();
    let text_h = line(SMALL_SEMI)
        + text.len() as f32 * line(BODY)
        + small as f32 * line(SMALL)
        + rows.iter().map(|(_, above)| above).sum::<f32>()
        + if small > 0 { px(2.0) } else { 0.0 };
    let inner_h = text_h.max(px(ICON_TILE)).max(px(BUTTON_H));
    let panel_h = (inner_h + 2.0 * px(PAD_Y)).max(px(MIN_HEIGHT));
    let margin = (look::SHADOW * scale).round();
    let mut canvas = Canvas::new(
        (px(WIDTH) + 2.0 * margin).round() as i32,
        (panel_h + 2.0 * margin).round() as i32,
    );
    let panel = look::panel(&mut canvas, tokens, scale);
    let middle = panel.y + panel.h / 2.0;

    let tile = Area::new(
        panel.x + px(PAD_X),
        middle - px(ICON_TILE) / 2.0,
        px(ICON_TILE),
        px(ICON_TILE),
    );
    canvas.outline(tile, px(6.0), look::border(tokens, scale), tokens.border);
    let (icon, colour) = match message.glyph {
        Glyph::Pin => (Icon::Pin, tokens.accent),
        Glyph::Info => (Icon::Info, tokens.text_secondary),
        Glyph::Trash => (Icon::Trash, tokens.text_secondary),
        Glyph::Loader => (Icon::Loader, tokens.accent),
        Glyph::Monitor => (Icon::Monitor, tokens.accent),
        Glyph::Settings => (Icon::Settings, tokens.accent),
        Glyph::Check => (Icon::Check, tokens.accent),
        Glyph::Warning => (Icon::TriangleAlert, tokens.text_secondary),
    };
    canvas.glyph(
        icon,
        tile.x + (tile.w - px(GLYPH)) / 2.0,
        tile.y + (tile.h - px(GLYPH)) / 2.0,
        px(GLYPH),
        colour,
    );

    let right = panel.right() - px(PAD_X);
    let mut button = None;
    if let (Some(caption), Some(width)) = (message.button, button_w) {
        let cap = Cap::new(tokens, SMALL, px(20.0), scale);
        let (label_w, label_h) = fonts.measure(caption, BODY);
        let area = Area::new(
            right - width,
            middle - px(BUTTON_H) / 2.0,
            width,
            px(BUTTON_H),
        );
        canvas.outline(
            area,
            f32::from(tokens.radius_row) * scale,
            look::border(tokens, scale),
            tokens.accent,
        );
        let label = fonts.run(
            caption,
            BODY,
            tokens.accent,
            (area.x + px(12.0)).round() as i32,
            (middle - label_h as f32 / 2.0).round() as i32,
        );
        canvas.text(&[label], &fonts.list, 1.0);
        if let Some(key) = message.button_key {
            look::keycap(
                &mut canvas,
                &fonts,
                key,
                (
                    area.x + px(12.0) + label_w as f32 + px(8.0),
                    middle - px(10.0),
                ),
                &cap,
            );
        }
        button = Some(area);
    }

    let left = tile.right() + px(GAP);
    let mut y = middle - text_h / 2.0;
    let mut runs = vec![fonts.run(
        message.app,
        SMALL_SEMI,
        tokens.text_disabled,
        left as i32,
        y.round() as i32,
    )];
    y += line(SMALL_SEMI);
    for part in &text {
        runs.push(fonts.run(
            part,
            BODY,
            tokens.text_primary,
            left as i32,
            y.round() as i32,
        ));
        y += line(BODY);
    }
    y += px(2.0);
    for (row, above) in &rows {
        y += above;
        runs.push(fonts.run(
            row,
            SMALL,
            tokens.text_secondary,
            left as i32,
            y.round() as i32,
        ));
        y += line(SMALL);
    }
    canvas.text(&runs, &fonts.list, 1.0);
    (canvas, button)
}

/// The rows of a line. One that needs more than `LINE_ROWS` loses the end
/// of its name.
fn line_rows(fonts: &Fonts, line: &Line, room: i32) -> Vec<String> {
    let rows = |text: &str| card::wrap(fonts, text, SMALL, room, LINE_ROWS);
    let whole = |rows: &[String], text: &str| {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        rows.join(" ") == words
    };
    let text = line.to_string();
    let full = rows(&text);
    if whole(&full, &text) || line.rest.is_empty() {
        return full;
    }
    let letters: Vec<char> = line.name.chars().collect();
    let cut = |kept: usize| {
        let name: String = letters[..kept].iter().collect();
        let text = format!("{}{}\u{2026}{}", line.lead, name.trim_end(), line.rest);
        let rows = rows(&text);
        whole(&rows, &text).then_some(rows)
    };
    (1..letters.len()).rev().find_map(cut).unwrap_or(full)
}

/// The width of a button that says `caption`, with `key` drawn on it.
fn button_width(fonts: &Fonts, caption: &str, key: Option<&str>, scale: f32) -> f32 {
    let px = |logical: f32| logical * scale;
    let label = px(12.0) + fonts.measure(caption, BODY).0 as f32;
    match key {
        Some(key) => {
            let cap = fonts.measure(key, SMALL).0 as f32 + px(12.0);
            label + cap.max(px(20.0)).round() + px(8.0) + px(6.0)
        }
        None => label + px(12.0),
    }
}

/// The notice on screen; dropping it takes it away.
pub struct Notice {
    window: Layered,
    button: Option<Area>,
}

impl Notice {
    /// Shows `message` at the bottom right of the monitor in front; the
    /// mouse on it is reported to `target`. `class_name` is the plugin's
    /// own, so two plugins' notices never share a window class.
    pub fn show(message: &Message, class_name: &str, target: HWND) -> Option<Self> {
        let (work, scale) = taskbar_badges::work_area(taskbar_badges::front_monitor())?;
        let tokens = theme::current_tokens();
        let (canvas, button) = render(message, scale, &tokens);
        let at = corner::place(
            work,
            (canvas.width, canvas.height),
            card::edges(scale),
            &corner::others(),
            corner::caret(),
        );
        let window = Layered::create_with(class_name, notice_proc)
            .map_err(|reason| log::warn!("the {} notice could not be made: {reason}", message.app))
            .ok()?;
        unsafe { SetWindowLongPtrW(window.hwnd(), GWLP_USERDATA, target as isize) };
        if !window.present(&canvas.into_image(), at) {
            return None;
        }
        corner::mark(window.hwnd());
        window.show();
        Some(Self { window, button })
    }

    /// Whether a click at this point of the notice was on its button.
    pub fn on_button(&self, x: i32, y: i32) -> bool {
        hits(self.button, x, y)
    }
}

impl Drop for Notice {
    fn drop(&mut self) {
        corner::unmark(self.window.hwnd());
        self.window.destroy();
    }
}

fn hits(button: Option<Area>, x: i32, y: i32) -> bool {
    button.is_some_and(|area| {
        let (x, y) = (x as f32, y as f32);
        x >= area.x && x < area.right() && y >= area.y && y < area.bottom()
    })
}

unsafe extern "system" fn notice_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let target = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as HWND;
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            unsafe {
                TrackMouseEvent(&mut track);
                PostMessageW(target, WM_APP_NOTICE_HOVER, 1, 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            unsafe { PostMessageW(target, WM_APP_NOTICE_HOVER, 0, 0) };
            0
        }
        WM_LBUTTONUP => {
            unsafe { PostMessageW(target, WM_APP_NOTICE_CLICK, 0, lparam) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// The point in a click's `lParam`.
pub fn click_point(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam & 0xFFFF) as i16 as i32,
        y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::ThemeName;

    #[test]
    fn a_notice_until_closed_never_goes_by_itself() {
        let mut clock = Clock::until_closed(1000);
        assert!(!clock.expired(1000 + 24 * 60 * 60 * 1000));
        clock.hover(5000, true);
        clock.hover(9000, false);
        assert!(!clock.expired(u64::MAX));
    }

    #[test]
    fn a_notice_goes_after_4_s_or_8_s_with_undo_and_waits_under_the_mouse() {
        let plain = Clock::new(1000, false);
        assert!(!plain.expired(4999));
        assert!(plain.expired(5000));
        let mut undo = Clock::new(0, true);
        assert!(!undo.expired(7999));
        undo.hover(2000, true);
        assert!(!undo.expired(60_000), "never while the mouse is on it");
        undo.hover(12_000, false);
        assert!(!undo.expired(17_999));
        assert!(undo.expired(18_000));
        undo.hover(18_000, false);
        assert!(undo.expired(18_000));
    }

    #[test]
    fn every_notice_draws_in_every_theme_with_its_button_inside() {
        let glyphs = [
            Glyph::Pin,
            Glyph::Info,
            Glyph::Trash,
            Glyph::Loader,
            Glyph::Monitor,
            Glyph::Settings,
            Glyph::Check,
            Glyph::Warning,
        ];
        for (name, dark) in ThemeName::ALL
            .into_iter()
            .zip([false, true, true, false, true])
        {
            let tokens = Tokens::of(name, dark);
            for glyph in glyphs {
                for message in [
                    Message::new("QuickJump", glyph, "Pinned Claude to 3".to_string())
                        .with_undo_key("Ctrl+Z"),
                    Message::new("QuickActions", glyph, "Dark mode on".to_string()).with_undo(),
                    Message::new("QuickJump", glyph, "Slot 5 is empty".to_string())
                        .detail("Open the pin list to pin a window.".to_string()),
                ] {
                    let (canvas, button) = render(&message, 1.5, &tokens);
                    assert_eq!(message.has_button(), button.is_some());
                    if let Some(area) = button {
                        assert!(area.right() <= canvas.width as f32);
                    }
                    assert!(canvas.height as f32 >= MIN_HEIGHT * 1.5);
                }
            }
        }
        let point = click_point((40 << 16) | 25);
        assert_eq!((point.x, point.y), (25, 40));
    }

    /// Five long lines at every scale: the window grows with them, and the
    /// text and the button stay inside it.
    #[test]
    fn a_notice_with_lines_grows_and_keeps_every_row_inside() {
        let line = "A setting with quite a long name of its own that goes on: When Windows locks \u{2192} After a week";
        let lines = vec![Line::from(line.to_string()); 5];
        for (theme, dark) in [(ThemeName::Classic, true), (ThemeName::Fluent, false)] {
            let tokens = Tokens::of(theme, dark);
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                let text = "An agent changed 5 settings".to_string();
                let plain = Message::new("WinCraft", Glyph::Settings, text).with_undo();
                let long = plain.clone().lines(lines.clone());
                let (small, _) = render(&plain, scale, &tokens);
                let (tall, button) = render(&long, scale, &tokens);
                assert_eq!(small.width, tall.width);
                let rows = (tall.height - small.height) as f32 / scale;
                assert!(
                    rows > 5.0 * 2.0 * 12.0,
                    "ten rows of 12 px: {rows} at {scale}"
                );
                let area = button.expect("a button");
                assert!(area.y > 0.0 && area.bottom() < tall.height as f32);
                assert!(area.right() <= tall.width as f32);
            }
        }
    }

    #[test]
    fn a_line_that_is_too_long_loses_the_end_of_its_name_only() {
        let fonts = Fonts::new(&[(Weight::Regular, 12)]);
        let mut line = Line {
            lead: "Bitwarden: ".to_string(),
            name: "Lock the vault".to_string(),
            rest: ": When Windows locks \u{2192} After a week".to_string(),
        };
        let room = 360;
        assert_eq!(line_rows(&fonts, &line, room).join(" "), line.to_string());
        line.name = "A name that goes on and on ".repeat(8);
        let rows = line_rows(&fonts, &line, room);
        assert_eq!(rows.len(), LINE_ROWS);
        let text = rows.join(" ");
        assert!(text.starts_with("Bitwarden: A name that"), "{text}");
        assert!(text.ends_with(&format!("\u{2026}{}", line.rest)), "{text}");
        assert!(rows.iter().all(|row| fonts.measure(row, SMALL).0 <= room));
    }

    #[test]
    fn the_button_is_narrower_without_a_key() {
        let tokens = Tokens::of(ThemeName::ALL[0], false);
        let text = "Dark mode on".to_string();
        let with_key =
            Message::new("QuickActions", Glyph::Settings, text.clone()).with_undo_key("Ctrl+Z");
        let plain = Message::new("QuickActions", Glyph::Settings, text).with_undo();
        let (_, keyed) = render(&with_key, 1.0, &tokens);
        let (_, bare) = render(&plain, 1.0, &tokens);
        assert!(bare.expect("a button").w < keyed.expect("a button").w);
    }

    #[test]
    fn any_label_draws_on_the_button_and_a_click_on_it_hits() {
        let tokens = Tokens::of(ThemeName::ALL[0], false);
        let text = "Chrome restarted".to_string();
        let offer = Message::new("LayoutKeeper", Glyph::Monitor, text.clone())
            .detail("Or press Win+Alt+L".to_string())
            .with_button("Restore old order");
        let undo = Message::new("LayoutKeeper", Glyph::Monitor, text).with_undo();
        assert_eq!(offer.button, Some("Restore old order"));
        assert_eq!(undo.button, Some("Undo"));
        let (canvas, area) = render(&offer, 1.0, &tokens);
        let area = area.expect("a button");
        let (_, undo_area) = render(&undo, 1.0, &tokens);
        assert!(
            area.w > undo_area.expect("a button").w,
            "the longer label is wider"
        );
        assert!(area.right() <= canvas.width as f32);
        let (x, y) = (
            (area.x + area.w / 2.0) as i32,
            (area.y + area.h / 2.0) as i32,
        );
        assert!(hits(Some(area), x, y));
        assert!(!hits(Some(area), (area.x - 4.0) as i32, y));
        assert!(!hits(None, x, y));
        let clock = Clock::lasting(0, 15_000);
        assert!(!clock.expired(14_999));
        assert!(clock.expired(15_000));
    }
}
