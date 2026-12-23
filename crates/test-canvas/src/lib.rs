//! Pictures of the headless screen: it paints the triangles egui would give
//! to the graphics card, and writes a PNG. So a scene can be looked at
//! while someone uses the PC, with no window and no idle wait.
//!
//! It is a crate of its own so that `Cargo.toml` can optimise it in a debug
//! build: unoptimised, one large picture takes several seconds.

use std::collections::HashMap;
use std::path::Path;

use egui::epaint::{ClippedPrimitive, ImageData, Primitive, Vertex};
use egui::{Color32, ColorImage, TextureId, TexturesDelta};

pub struct Canvas {
    textures: HashMap<TextureId, ColorImage>,
    pixels: Vec<[f32; 4]>,
    width: usize,
    /// Pixels for each point, as the frame was laid out.
    pub scale: f32,
    /// Paint the next frames; the ones before only upload their letters.
    pub on: bool,
}

impl Canvas {
    pub fn new(scale: f32) -> Self {
        Self {
            textures: HashMap::new(),
            pixels: Vec::new(),
            width: 0,
            scale,
            on: false,
        }
    }

    /// Takes the pictures and letters egui uploads in a frame.
    pub fn take(&mut self, delta: &TexturesDelta) {
        let parts = delta.set.iter();
        for (id, part) in parts.flat_map(|(id, parts)| parts.iter().map(move |part| (id, part))) {
            let ImageData::Color(image) = &part.image;
            let Some([left, top]) = part.pos else {
                self.textures.insert(*id, ColorImage::clone(image));
                continue;
            };
            let Some(whole) = self.textures.get_mut(id) else {
                continue;
            };
            let (from, to) = (image.size[0], whole.size[0]);
            for (row, line) in image.pixels.chunks(from).enumerate() {
                let start = (top + row) * to + left;
                whole.pixels[start..start + from].copy_from_slice(line);
            }
        }
    }

    pub fn draw(&mut self, primitives: &[ClippedPrimitive], size: egui::Vec2) {
        if !self.on {
            return;
        }
        let scale = self.scale;
        let size = (size * scale).round();
        self.width = size.x as usize;
        self.pixels = vec![[0.0; 4]; self.width * size.y as usize];
        for ClippedPrimitive {
            clip_rect,
            primitive,
        } in primitives
        {
            let Primitive::Mesh(mesh) = primitive else {
                continue;
            };
            let Some(texture) = self.textures.get(&mesh.texture_id) else {
                continue;
            };
            let clip =
                (*clip_rect * scale).intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
            for corners in mesh.indices.as_chunks::<3>().0 {
                let corner = |at: usize| {
                    let mut vertex = mesh.vertices[corners[at] as usize];
                    vertex.pos = (vertex.pos.to_vec2() * scale).to_pos2();
                    vertex
                };
                let corners = [corner(0), corner(1), corner(2)];
                triangle(&mut self.pixels, self.width, clip, texture, corners);
            }
        }
    }

    pub fn save(&self, path: &Path) {
        let height = self.pixels.len() / self.width;
        let mut raw = Vec::with_capacity(self.pixels.len() * 3 + height);
        for line in self.pixels.chunks(self.width) {
            raw.push(0);
            for pixel in line {
                raw.extend(pixel[..3].iter().map(|v| v.round().clamp(0.0, 255.0) as u8));
            }
        }
        write(path, self.width, height, &raw);
    }
}

/// Saves a card's picture, 0xAARRGGBB with the colours multiplied by alpha,
/// on a plain background.
pub fn save_card(path: &Path, width: usize, pixels: &[u32], behind: Color32) {
    let height = pixels.len() / width;
    let mut raw = Vec::with_capacity((width * 3 + 1) * height);
    for line in pixels.chunks(width) {
        raw.push(0);
        for pixel in line {
            let [blue, green, red, alpha] = pixel.to_le_bytes();
            let through = 1.0 - f32::from(alpha) / 255.0;
            let under = [behind.r(), behind.g(), behind.b()];
            raw.extend([red, green, blue].iter().zip(under).map(|(over, under)| {
                (f32::from(*over) + f32::from(under) * through)
                    .round()
                    .min(255.0) as u8
            }));
        }
    }
    write(path, width, height, &raw);
}

fn write(path: &Path, width: usize, height: usize, raw: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
    std::fs::write(path, png(width as u32, height as u32, raw)).expect("the picture");
}

fn triangle(
    pixels: &mut [[f32; 4]],
    width: usize,
    clip: egui::Rect,
    texture: &ColorImage,
    [a, b, c]: [Vertex; 3],
) {
    let cross = |p: egui::Pos2, q: egui::Pos2, r: egui::Pos2| {
        (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x)
    };
    let area = cross(a.pos, b.pos, c.pos);
    if area == 0.0 {
        return;
    }
    let mut bounds = egui::Rect::NOTHING;
    for corner in [a, b, c] {
        bounds.extend_with(corner.pos);
    }
    let bounds = bounds.intersect(clip);
    if !bounds.is_positive() {
        return;
    }
    // An edge two triangles share belongs to one of them only.
    let owns = |p: egui::Pos2, q: egui::Pos2| {
        let way = (q - p) * area.signum();
        way.y < 0.0 || (way.y == 0.0 && way.x > 0.0)
    };
    let edges = [owns(b.pos, c.pos), owns(c.pos, a.pos), owns(a.pos, b.pos)];
    for y in bounds.top().floor() as usize..bounds.bottom().ceil() as usize {
        for x in bounds.left().floor() as usize..bounds.right().ceil() as usize {
            let at = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
            if !clip.contains(at) {
                continue;
            }
            let part = [
                cross(b.pos, c.pos, at) / area,
                cross(c.pos, a.pos, at) / area,
                cross(a.pos, b.pos, at) / area,
            ];
            let inside = part
                .iter()
                .zip(edges)
                .all(|(part, owned)| *part > 0.0 || (*part == 0.0 && owned));
            if !inside {
                continue;
            }
            let mix = |of: &dyn Fn(&Vertex) -> f32| {
                of(&a) * part[0] + of(&b) * part[1] + of(&c) * part[2]
            };
            let texel = sample(texture, mix(&|v| v.uv.x), mix(&|v| v.uv.y));
            let colour = |at: usize| mix(&|v| f32::from(v.color.to_array()[at]));
            let source: [f32; 4] = std::array::from_fn(|at| colour(at) * texel[at] / 255.0);
            let pixel = &mut pixels[y * width + x];
            let through = 1.0 - source[3] / 255.0;
            for (under, over) in pixel.iter_mut().zip(source) {
                *under = over + *under * through;
            }
        }
    }
}

fn sample(texture: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [width, height] = texture.size;
    let (x, y) = (u * width as f32 - 0.5, v * height as f32 - 0.5);
    let pixel = |x: f32, y: f32| -> Color32 {
        let x = (x.max(0.0) as usize).min(width - 1);
        let y = (y.max(0.0) as usize).min(height - 1);
        texture.pixels[y * width + x]
    };
    let (left, top) = (x.floor(), y.floor());
    let (right, down) = (x - left, y - top);
    let mut out = [0.0; 4];
    for (dx, dy, part) in [
        (0.0, 0.0, (1.0 - right) * (1.0 - down)),
        (1.0, 0.0, right * (1.0 - down)),
        (0.0, 1.0, (1.0 - right) * down),
        (1.0, 1.0, right * down),
    ] {
        let colour = pixel(left + dx, top + dy).to_array();
        for (sum, value) in out.iter_mut().zip(colour) {
            *sum += f32::from(value) * part;
        }
    }
    out
}

/// A PNG with nothing packed: no crate is needed for it.
fn png(width: u32, height: u32, raw: &[u8]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = [width.to_be_bytes(), height.to_be_bytes()].concat();
    head.extend([8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    let mut data = vec![0x78, 0x01];
    let blocks = raw.chunks(65_535);
    let last = blocks.len() - 1;
    for (at, block) in blocks.enumerate() {
        data.push(u8::from(at == last));
        data.extend((block.len() as u16).to_le_bytes());
        data.extend((!(block.len() as u16)).to_le_bytes());
        data.extend(block);
    }
    let (mut low, mut high) = (1u32, 0u32);
    for byte in raw {
        low = (low + u32::from(*byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    data.extend((high << 16 | low).to_be_bytes());
    chunk(&mut out, b"IDAT", &data);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend(kind);
    out.extend(data);
    let mut crc = u32::MAX;
    for byte in &out[start..] {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let low = crc & 1;
            crc = (crc >> 1) ^ (0xEDB8_8320 * low);
        }
    }
    out.extend((!crc).to_be_bytes());
}

#[cfg(test)]
mod tests;
