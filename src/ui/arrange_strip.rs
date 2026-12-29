//! What the UI thread needs of the Arrange strip. The strip itself is in
//! `ui::arrange`, which only an app with that part has (`parts::Parts`).

use std::sync::Arc;

use crate::core::ui_bridge::UiCommand;

pub trait ArrangeStrip {
    /// Does one of the strip's own commands; others change nothing.
    fn hear(&mut self, command: UiCommand, ctx: &egui::Context);
    /// Closes the strip, if it is open.
    fn hide(&mut self);
    /// Draws it, once a frame, also while it is closed.
    fn frame(&mut self, ctx: &egui::Context, icon: &Arc<egui::IconData>);
    /// The app ends: its pictures and windows go.
    fn end(&mut self);
}
