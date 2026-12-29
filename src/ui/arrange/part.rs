//! The strip as the UI thread holds it: the window and its life from one
//! opening to the next.

use super::{viewport_id, Arrange, Life};
use crate::core::open_timing::{self, OpenStep};
use crate::core::ui_bridge::{HostChannel, UiCommand};
use crate::ui::arrange_strip::ArrangeStrip;
use std::sync::Arc;

struct Strip {
    life: Life,
    arrange: Arrange,
}

pub fn strip_part(to_host: Arc<HostChannel>, palette_hwnd: isize) -> Box<dyn ArrangeStrip> {
    Box::new(Strip {
        life: Life::None,
        arrange: Arrange::new(to_host, palette_hwnd),
    })
}

impl ArrangeStrip for Strip {
    fn hear(&mut self, command: UiCommand, ctx: &egui::Context) {
        match command {
            UiCommand::ShowArrange(snapshot) => {
                open_timing::mark(OpenStep::UiGot);
                self.arrange.open(snapshot);
                self.life.open();
                ctx.request_repaint();
                log::info!("arrange windows shown");
                return;
            }
            UiCommand::HideArrange => {
                if self.life.close() {
                    self.arrange.hidden();
                    log::info!("arrange windows hidden");
                }
                return;
            }
            UiCommand::FreeArrange => {
                let kept = self.life.keeps_window();
                if self.life.free() {
                    self.arrange.hidden();
                }
                if kept {
                    log::info!("WindowDeck is off: its hidden window is freed");
                }
                return;
            }
            UiCommand::ArrangeUpdate(snapshot) => self.arrange.update(snapshot),
            UiCommand::ArrangeSelect(place) => self.arrange.select_place(place),
            UiCommand::ArrangeSelectWindow(hwnd) => self.arrange.select_window(hwnd),
            UiCommand::ArrangeSelectNext => self.arrange.select_next(),
            UiCommand::ArrangeKey(key) => self.arrange.route_key(key),
            UiCommand::ArrangeKeysRouted(on) => self.arrange.keys_routed(on),
            UiCommand::ArrangeNote(text) => self.arrange.note(text),
            UiCommand::ArrangeMarked {
                windows,
                stopped,
                undone,
            } => self.arrange.marked_seen(windows, stopped, undone),
            UiCommand::PeekCard(card) => self.arrange.peek_card(card),
            _ => return,
        }
        ctx.request_repaint_of(viewport_id());
    }

    fn hide(&mut self) {
        if self.life.close() {
            self.arrange.hidden();
        }
    }

    fn frame(&mut self, ctx: &egui::Context, icon: &Arc<egui::IconData>) {
        if self.life.is_open() && self.arrange.was_closed() {
            self.life.close();
            self.arrange.hidden();
        }
        // Shown also while closed, so egui keeps the hidden window.
        if self.life.keeps_window() {
            self.arrange.show(ctx, Some(Arc::clone(icon)));
        }
    }

    fn end(&mut self) {
        self.arrange.hidden();
    }
}
