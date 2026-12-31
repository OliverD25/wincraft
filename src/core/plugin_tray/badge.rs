//! The number on an icon: white digits on a coloured pill, drawn pixel by
//! pixel, for a tray icon is 16 px and letters of a font blur there.

/// A number and the colour behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    /// 0 shows no badge.
    pub number: usize,
    /// White digits must be easy to read on it.
    pub colour: [u8; 3],
}

impl Badge {
    /// What a person can tell apart.
    pub fn looks(self) -> (Option<String>, [u8; 3]) {
        (text(self.number), self.colour)
    }
}

/// Where the badge stands on the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// At the bottom right, over the icon.
    Corner,
    /// The badge is the whole picture.
    Whole,
}

/// The words on the badge: the number, "99+" above 99, None for 0.
pub fn text(number: usize) -> Option<String> {
    match number {
        0 => None,
        1..=99 => Some(number.to_string()),
        _ => Some("99+".to_string()),
    }
}

const DIGITS: [u8; 3] = [255, 255, 255];

/// One row per entry, the top bit left.
struct Font {
    width: u32,
    height: u32,
    glyph: fn(char) -> Option<[u8; 7]>,
}

const SMALL: Font = Font {
    width: 3,
    height: 5,
    glyph: small,
};
const LARGE: Font = Font {
    width: 5,
    height: 7,
    glyph: large,
};

fn small(ch: char) -> Option<[u8; 7]> {
    let [a, b, c, d, e] = match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        _ => return None,
    };
    Some([a, b, c, d, e, 0, 0])
}

#[rustfmt::skip]
fn large(ch: char) -> Option<[u8; 7]> {
    Some(match ch {
        '0' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b00100, 0b00100, 0b00100],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        _ => return None,
    })
}

/// A text laid out in one font, each of its pixels `scale` wide and high.
struct Words {
    glyphs: Vec<[u8; 7]>,
    font: &'static Font,
    scale: u32,
}

impl Words {
    fn width(&self) -> u32 {
        (self.glyphs.len() as u32 * (self.font.width + 1)).saturating_sub(1) * self.scale
    }

    fn height(&self) -> u32 {
        self.font.height * self.scale
    }

    /// The largest digits that `fits` lets through, else the smallest.
    fn largest(text: &str, fits: impl Fn(&Words) -> bool) -> Words {
        let made = |font: &'static Font, scale| Words {
            glyphs: text.chars().filter_map(font.glyph).collect(),
            font,
            scale,
        };
        let all = (1..=6).flat_map(|scale| [made(&SMALL, scale), made(&LARGE, scale)]);
        all.filter(fits)
            .max_by_key(Words::height)
            .unwrap_or_else(|| made(&SMALL, 1))
    }

    fn draw(&self, pixels: &mut [u8], size: u32, (left, top): (u32, u32)) {
        let (width, height) = (self.width(), self.height());
        for y in 0..height {
            for x in 0..width {
                let (column, row) = (x / self.scale, (y / self.scale) as usize);
                let (at, bit) = (
                    column / (self.font.width + 1),
                    column % (self.font.width + 1),
                );
                if bit == self.font.width
                    || self.glyphs[at as usize][row] >> (self.font.width - 1 - bit) & 1 == 0
                {
                    continue;
                }
                if left + x < size && top + y < size {
                    let at = (((top + y) * size + left + x) * 4) as usize;
                    blend(pixels, at, DIGITS, 1.0);
                }
            }
        }
    }
}

/// Puts `colour` over the pixel at `at` with coverage `cover` (0 to 1).
fn blend(pixels: &mut [u8], at: usize, colour: [u8; 3], cover: f32) {
    if cover <= 0.0 {
        return;
    }
    let under = f32::from(pixels[at + 3]) / 255.0;
    let alpha = cover + under * (1.0 - cover);
    for (channel, value) in colour.iter().enumerate() {
        let mixed =
            f32::from(*value) * cover + f32::from(pixels[at + channel]) * under * (1.0 - cover);
        pixels[at + channel] = (mixed / alpha).round().clamp(0.0, 255.0) as u8;
    }
    pixels[at + 3] = (alpha * 255.0).round() as u8;
}

/// The digits and the pill's width and height.
fn laid_out(text: &str, size: u32, place: Place) -> (Words, u32, u32) {
    match place {
        Place::Whole => {
            // The corners of the text stay inside the circle.
            let words = Words::largest(text, |words| {
                let (x, y) = (words.width() as f32 / 2.0, words.height() as f32 / 2.0);
                words.height() * 5 <= size * 3 && x.hypot(y) <= size as f32 / 2.0 - 0.5
            });
            (words, size, size)
        }
        Place::Corner => {
            // Less than half of the icon is under the badge.
            let words = Words::largest(text, |words| {
                words.height() * 20 <= size * 9 && words.width() + 4 <= size
            });
            let pad = ((size + 6) / 12).max(1);
            let height = (words.height() + 2 * pad).min(size);
            let width = (words.width() + 2 * pad + 2).max(height).min(size);
            (words, width, height)
        }
    }
}

/// Draws the badge on a `size` x `size` RGBA picture.
pub fn draw(pixels: &mut [u8], size: u32, badge: Badge, place: Place) {
    let Some(text) = text(badge.number).filter(|_| pixels.len() >= (size * size * 4) as usize)
    else {
        return;
    };
    let (words, width, height) = laid_out(&text, size, place);
    let (left, top) = (size - width, size - height);
    let radius = height as f32 / 2.0;
    let middle = top as f32 + radius;
    for y in top..size {
        for x in left..size {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let near = px.clamp(left as f32 + radius, size as f32 - radius);
            let cover = (radius - (px - near).hypot(py - middle) + 0.5).clamp(0.0, 1.0);
            blend(pixels, ((y * size + x) * 4) as usize, badge.colour, cover);
        }
    }
    let inside = |room: u32, words: u32| room.saturating_sub(words) / 2;
    let at = (
        left + inside(width, words.width()),
        top + inside(height, words.height()),
    );
    words.draw(pixels, size, at);
}

#[cfg(test)]
mod tests;
