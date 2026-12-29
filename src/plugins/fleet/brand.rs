//! The mark that says which app the list belongs to (design section 27h):
//! the app's icon and the list's name at the start of the header, and the
//! icon alone in a narrow window and in mini mode. The Fleet app and the
//! list inside WinCraft are the same code, and the user took one for the
//! other.

use std::sync::Arc;

use egui::{
    pos2, vec2, Color32, ColorImage, Galley, IconData, Id, Painter, Pos2, Rect, Sense,
    TextureHandle, TextureOptions, Ui,
};

use super::scale::Tips;
use crate::core::app::app;
use crate::core::theme::{self, Tokens};
use crate::core::{ico, plugin_tray};
use crate::search::icons::icon_pixels;
use crate::ui::widgets::text;

/// The icon's side, in points.
pub const ICON: f32 = 16.0;
const GAP: f32 = 6.0;
const NAME: f32 = 12.0;

/// An app icon at `pixels`: the picture of exactly that size from its .ico
/// `file`, which is sharp, else its 64 px picture averaged down.
pub fn picture(file: &'static [u8], whole: &'static [u8], pixels: u32) -> IconData {
    let has_it = ico::widths(file).contains(&(pixels as i32));
    let exact = has_it
        .then(|| icon_pixels(ico::icon(file, pixels as i32) as _))
        .flatten()
        .filter(|found| found.side == pixels as usize);
    let rgba = exact.map(|found| found.rgba).unwrap_or_else(|| {
        let whole = IconData {
            rgba: whole.to_vec(),
            width: 64,
            height: 64,
        };
        plugin_tray::scaled(&whole, pixels)
    });
    IconData {
        rgba,
        width: pixels,
        height: pixels,
    }
}

/// The app's icon as a texture for this screen's scale, made once for each.
fn texture(painter: &Painter) -> TextureHandle {
    let ctx = painter.ctx();
    let pixels = (ICON * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = Id::new(("fleet-brand", app().id, pixels));
    if let Some(made) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return made;
    }
    let icon = picture(app().icon_file, app().window_icon, pixels);
    let side = pixels as usize;
    let image = ColorImage::from_rgba_unmultiplied([side, side], &icon.rgba);
    let made = ctx.load_texture("fleet-brand", image, TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, made.clone()));
    made
}

/// The mark, before it has its place.
pub struct Brand {
    name: Option<Arc<Galley>>,
}

impl Brand {
    /// The icon and the name, or the icon alone when both are wider than
    /// `room`.
    pub fn new(painter: &Painter, room: f32, tokens: &Tokens) -> Self {
        let name = painter.layout_job(text::job(
            app().list_name,
            theme::semibold(NAME),
            tokens.text_primary,
            None,
        ));
        Self {
            name: Some(name).filter(|name| ICON + GAP + name.size().x <= room),
        }
    }

    /// For mini mode.
    pub fn icon_only() -> Self {
        Self { name: None }
    }

    pub fn has_name(&self) -> bool {
        self.name.is_some()
    }

    pub fn width(&self) -> f32 {
        ICON + self.name.as_ref().map_or(0.0, |name| GAP + name.size().x)
    }

    /// Paints it with its left end at `left`. The tooltip is the name
    /// and the version.
    pub fn show(self, ui: &Ui, painter: &Painter, left: Pos2) {
        let whole = Rect::from_min_size(left - vec2(0.0, ICON / 2.0), vec2(self.width(), ICON));
        let scale = ui.ctx().pixels_per_point();
        // Whole pixels, so the icon is not blurred.
        let corner = (whole.min.to_vec2() * scale).round() / scale;
        let texture = texture(painter);
        painter.image(
            texture.id(),
            Rect::from_min_size(corner.to_pos2(), vec2(ICON, ICON)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        if let Some(name) = self.name {
            let at = pos2(left.x + ICON + GAP, left.y - name.size().y / 2.0);
            painter.galley(at, name, Color32::PLACEHOLDER);
        }
        ui.interact(whole, ui.id().with("fleet-brand"), Sense::hover())
            .tip(tip());
    }
}

fn tip() -> String {
    format!("{} {}", app().list_name, app().version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FLEET, WINCRAFT};

    #[test]
    fn a_size_of_the_file_is_taken_as_it_is_and_another_is_averaged() {
        for app in [&WINCRAFT, &FLEET] {
            for pixels in [16, 20, 24, 28, 32, 40] {
                let icon = picture(app.icon_file, app.window_icon, pixels);
                assert_eq!(icon.rgba.len(), (pixels * pixels * 4) as usize);
                let middle = (pixels * pixels / 2 + pixels / 2) as usize * 4;
                assert_eq!(icon.rgba[middle + 3], 255, "{} {pixels}", app.name);
            }
        }
        let exact = picture(FLEET.icon_file, FLEET.window_icon, 24);
        let averaged = picture(&[], FLEET.window_icon, 24);
        assert_ne!(exact.rgba, averaged.rgba, "the sharp one is used");
    }
}
