//! A plugin's own tray icon, beside WinCraft's: its picture with a small
//! count badge, drawn here from the plugin's RGBA picture, and turned into
//! an icon Windows can show. The host adds, changes and removes the icon
//! (`host::set_own_tray`); this file only makes the pictures.

use std::sync::Arc;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, HICON, LR_DEFAULTCOLOR, SM_CXSMICON,
};

pub mod badge;

pub use badge::{Badge, Place};

/// What a plugin's own tray icon shows.
#[derive(Clone, Debug)]
pub struct OwnTray {
    /// The picture, square, in RGBA; it is scaled to the tray's size.
    pub icon: Arc<egui::IconData>,
    /// The tooltip. It should name the plugin, so the user knows who it is.
    pub tip: String,
    pub badge: Option<Badge>,
}

impl PartialEq for OwnTray {
    fn eq(&self, other: &Self) -> bool {
        (Arc::ptr_eq(&self.icon, &other.icon) || self.icon == other.icon)
            && self.tip == other.tip
            && self.badge.map(Badge::looks) == other.badge.map(Badge::looks)
    }
}

/// `icon` scaled to `size` x `size` by averaging the pixels each new pixel
/// covers, in premultiplied colour so see-through edges do not go dark.
pub fn scaled(icon: &egui::IconData, size: u32) -> Vec<u8> {
    let (width, height) = (icon.width.max(1), icon.height.max(1));
    let mut out = vec![0u8; (size * size * 4) as usize];
    if icon.rgba.len() < (width * height * 4) as usize || size == 0 {
        return out;
    }
    let (step_x, step_y) = (width as f32 / size as f32, height as f32 / size as f32);
    for y in 0..size {
        for x in 0..size {
            let (x0, x1) = (x as f32 * step_x, (x + 1) as f32 * step_x);
            let (y0, y1) = (y as f32 * step_y, (y + 1) as f32 * step_y);
            let mut sum = [0f32; 4];
            let mut area = 0f32;
            for sy in y0.floor() as u32..(y1.ceil() as u32).min(height) {
                let cover_y = (y1.min(sy as f32 + 1.0) - y0.max(sy as f32)).max(0.0);
                for sx in x0.floor() as u32..(x1.ceil() as u32).min(width) {
                    let cover = cover_y * (x1.min(sx as f32 + 1.0) - x0.max(sx as f32)).max(0.0);
                    let at = ((sy * width + sx) * 4) as usize;
                    let alpha = f32::from(icon.rgba[at + 3]) / 255.0;
                    for (part, channel) in sum.iter_mut().zip(0..3) {
                        *part += f32::from(icon.rgba[at + channel]) * alpha * cover;
                    }
                    sum[3] += alpha * cover;
                    area += cover;
                }
            }
            let at = ((y * size + x) * 4) as usize;
            if area > 0.0 && sum[3] > 0.0 {
                for channel in 0..3 {
                    out[at + channel] = (sum[channel] / sum[3]).round().clamp(0.0, 255.0) as u8;
                }
                out[at + 3] = (sum[3] / area * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// The picture of the icon at `size`, with the badge when there is one.
pub fn picture(icon: &egui::IconData, size: u32, badge: Option<Badge>) -> Vec<u8> {
    let mut pixels = scaled(icon, size);
    if let Some(badge) = badge {
        badge::draw(&mut pixels, size, badge, Place::Corner);
    }
    pixels
}

/// The bytes Windows makes an icon from: a 32-bit bitmap header, the
/// pixels bottom row first in BGRA, then an empty mask (the alpha decides).
pub fn icon_resource(rgba: &[u8], size: u32) -> Vec<u8> {
    let mask_row = size.div_ceil(32) * 4;
    let pixels = size * size * 4;
    let mut out = Vec::with_capacity((40 + pixels + mask_row * size) as usize);
    for value in [40u32, size, size * 2] {
        out.extend(value.to_le_bytes());
    }
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend(0u32.to_le_bytes());
    out.extend((pixels + mask_row * size).to_le_bytes());
    out.extend([0u8; 16]);
    for y in (0..size).rev() {
        for x in 0..size {
            let at = ((y * size + x) * 4) as usize;
            let pixel = rgba.get(at..at + 4).unwrap_or(&[0, 0, 0, 0]);
            out.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    out.resize(out.len() + (mask_row * size) as usize, 0);
    out
}

/// The size of a tray icon now, in pixels.
pub fn tray_size() -> u32 {
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    u32::try_from(size).ok().filter(|s| *s > 0).unwrap_or(16)
}

/// A Windows icon of what `tray` shows, at the tray's size. Free it with
/// `free` once the tray no longer shows it.
pub fn make_icon(tray: &OwnTray) -> HICON {
    let size = tray_size();
    icon_of(&picture(&tray.icon, size, tray.badge), size)
}

/// A Windows icon of a square RGBA picture; `free` it.
pub fn icon_of(rgba: &[u8], size: u32) -> HICON {
    let bytes = icon_resource(rgba, size);
    unsafe {
        CreateIconFromResourceEx(
            bytes.as_ptr(),
            bytes.len() as u32,
            1,
            0x0003_0000,
            size as i32,
            size as i32,
            LR_DEFAULTCOLOR,
        )
    }
}

pub fn free(icon: HICON) {
    if !icon.is_null() {
        unsafe { DestroyIcon(icon) };
    }
}

#[cfg(test)]
mod tests;
