//! How big Quick access is (design "Quick Access Compact"): six cards in
//! a row, always, as wide as the screen allows, and never taller than 90 %
//! of the work area of the monitor it opens on, so it needs no scroll bar.
//! The previews shrink first; when even small previews do not fit, they go
//! and each card becomes one line: key, app icon, title.
//!
//! Everything here is worked out without Windows, except `room_at`, which
//! reads the monitor.

use egui::{pos2, vec2, Pos2, Rect, Vec2};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use super::sections::Sections;

/// Cards in a row, on every screen.
pub const COLUMNS: usize = 6;
pub const PAD_X: f32 = 16.0;
pub const PAD_TOP: f32 = 12.0;
/// The title line: "Quick access", the count and the key hints.
pub const HEADER: f32 = 24.0;
pub const HEADER_GAP: f32 = 6.0;
const PAD_BOTTOM: f32 = 14.0;
pub const COLUMN_GAP: f32 = 8.0;
/// Inside a card, around its picture and lines.
pub const CARD_PAD: f32 = 5.0;
/// Between the picture and the title.
pub const TEXT_GAP: f32 = 4.0;
/// One line of 12 px text.
pub const LINE: f32 = 17.0;
/// The app icon on the title line.
pub const ICON: f32 = 16.0;
/// The keycap under a card with a preview.
pub const CAP: f32 = 20.0;
pub const CAP_GAP: f32 = 4.0;
/// A card of one line: the key box, the icon and the title.
pub const ONE_LINE: f32 = 28.0;
/// About a third of the old 175 px picture.
pub const PICTURE_MAX: f32 = 60.0;
/// Smaller previews show too little to be worth their room.
pub const PICTURE_MIN: f32 = 32.0;
const PICTURE_STEP: f32 = 2.0;
/// Room for the window's title bar and frame, which `window_size` does not
/// count.
pub const TITLE_BAR: f32 = 34.0;
/// The most of the work area's height the window takes.
pub const HEIGHT_SHARE: f32 = 0.9;
/// The share of the work area's width the cards' row aims at.
pub const WIDTH_SHARE: f32 = 0.8;
pub const CARD_MIN: f32 = 150.0;
/// Past this a card only gets emptier.
pub const CARD_MAX: f32 = 320.0;
/// A card too narrow for anything useful, on a tiny screen.
const CARD_FLOOR: f32 = 100.0;
/// The work area of a 1920 × 1080 screen at 100 %, for when Windows gives
/// none.
const ROOM: Room = Room {
    width: 1920.0,
    height: 1032.0,
};

/// The work area (the screen without the taskbar) of a monitor, in egui
/// points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub width: f32,
    pub height: f32,
}

impl Default for Room {
    fn default() -> Self {
        ROOM
    }
}

/// How the cards look: their width, and their picture's height, 0 for
/// cards of one line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub card_w: f32,
    pub picture_h: f32,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            card_w: card_width(ROOM.width),
            picture_h: PICTURE_MAX,
        }
    }
}

impl Shape {
    pub fn one_line(&self) -> bool {
        self.picture_h <= 0.0
    }

    pub fn card_h(&self) -> f32 {
        if self.one_line() {
            ONE_LINE
        } else {
            2.0 * CARD_PAD + self.picture_h + TEXT_GAP + 2.0 * LINE
        }
    }

    pub fn card_size(&self) -> Vec2 {
        vec2(self.card_w, self.card_h())
    }

    /// A card and its keycap; a card of one line has its key inside.
    pub fn row_height(&self) -> f32 {
        if self.one_line() {
            self.card_h()
        } else {
            self.card_h() + CAP_GAP + CAP
        }
    }

    pub fn row_gap(&self) -> f32 {
        if self.one_line() {
            6.0
        } else {
            10.0
        }
    }

    /// A section heading with the space under it, down to the first card.
    pub fn heading(&self) -> f32 {
        26.0
    }

    /// The width of a full row of cards.
    pub fn row_width(&self) -> f32 {
        COLUMNS as f32 * self.card_w + (COLUMNS - 1) as f32 * COLUMN_GAP
    }

    /// Where card `index` sits, from the top left of the first card.
    pub fn card_rect(&self, origin: Pos2, index: usize) -> Rect {
        let column = (index % COLUMNS) as f32;
        let row = (index / COLUMNS) as f32;
        Rect::from_min_size(
            pos2(
                origin.x + column * (self.card_w + COLUMN_GAP),
                origin.y + row * (self.row_height() + self.row_gap()),
            ),
            self.card_size(),
        )
    }
}

/// The card width for a work area `width` wide: a wider screen gives wider
/// cards, never more columns, and the row always fits the screen.
pub fn card_width(width: f32) -> f32 {
    let gaps = 2.0 * PAD_X + (COLUMNS - 1) as f32 * COLUMN_GAP;
    let wanted = ((width * WIDTH_SHARE - gaps) / COLUMNS as f32).clamp(CARD_MIN, CARD_MAX);
    let room = (width - gaps) / COLUMNS as f32;
    wanted.min(room).max(CARD_FLOOR).floor()
}

/// The tallest the window's inside may be on `room`.
pub fn height_limit(room: Room) -> f32 {
    room.height * HEIGHT_SHARE - TITLE_BAR
}

/// The window's inside for the cards of `sections` drawn as their shape
/// says: their rows and headings under the header.
pub fn cards_size(sections: Sections) -> Vec2 {
    vec2(
        2.0 * PAD_X + sections.shape.row_width(),
        PAD_TOP + HEADER + HEADER_GAP + sections.height() + PAD_BOTTOM,
    )
}

/// The shape that fits `numbers` and `letters` cards on `room`: the
/// biggest preview whose window is not taller than the limit, else cards
/// of one line.
pub fn fit(room: Room, numbers: usize, letters: usize) -> Shape {
    let card_w = card_width(room.width);
    let limit = height_limit(room);
    let mut picture_h = PICTURE_MAX;
    while picture_h >= PICTURE_MIN {
        let shape = Shape { card_w, picture_h };
        let sections = Sections {
            numbers,
            letters,
            shape,
        };
        if cards_size(sections).y <= limit {
            return shape;
        }
        picture_h -= PICTURE_STEP;
    }
    Shape {
        card_w,
        picture_h: 0.0,
    }
}

/// `text` cut to what `fits`, ending with "…"; whole when it fits.
pub fn cut(text: &str, fits: impl Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    for keep in (1..chars.len()).rev() {
        let candidate = format!(
            "{}\u{2026}",
            chars[..keep].iter().collect::<String>().trim_end()
        );
        if fits(&candidate) {
            return candidate;
        }
    }
    "\u{2026}".to_string()
}

/// The work area of the monitor nearest to `point` (physical pixels), in
/// points at that monitor's scale.
pub fn room_at(point: (i32, i32)) -> Room {
    let point = POINT {
        x: point.0,
        y: point.1,
    };
    let monitor = unsafe { MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST) };
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return ROOM;
    }
    let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
    let read = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    let scale = if read == 0 && dpi_y > 0 {
        dpi_y as f32 / 96.0
    } else {
        1.0
    };
    let work = info.rcWork;
    Room {
        width: (work.right - work.left) as f32 / scale,
        height: (work.bottom - work.top) as f32 / scale,
    }
}

#[cfg(test)]
mod tests;
