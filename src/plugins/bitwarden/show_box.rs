//! "Show": a small WinCraft window with one item's card fields or notes,
//! each one selectable and with its own Copy button. It closes by itself
//! after 60 seconds, with Esc, and when the vault locks; the fields it
//! showed are wiped then. The keyboard reaches every button: Up, Down and
//! Tab move between them, Enter or Space presses the chosen one.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{pos2, vec2, Align2, Key, Rect, RichText, Ui, UiBuilder};

use crate::core::theme::{self, Tokens};
use crate::core::traits::{PluginWindow, WindowFrame};
use crate::core::ui_bridge::HostRequest;
use crate::ui::settings;
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::focus;

use super::jobs;
use super::secret::Secret;
use super::vault::{Clip, Handle};
use super::work::{lock, Fetch};

pub const WINDOW_ID: &str = "show";
pub const COPY: &str = "Copy";
pub const CLOSE: &str = "Close";
pub const OPEN_SECONDS: u64 = 60;
const WIDTH: f32 = 460.0;
const PAD: f32 = 24.0;
/// The header: "WinCraft · Bitwarden" and the item's name.
const TOP: f32 = 76.0;
const BOTTOM: f32 = 64.0;
const LINE_HEIGHT: f32 = 60.0;
const NOTES_HEIGHT: f32 = 150.0;
const BUTTON_WIDTH: f32 = 72.0;

/// The window's title: "WinCraft · Travel card".
pub fn title(name: &str) -> String {
    format!("WinCraft \u{b7} {name}")
}

/// The countdown under the fields.
pub fn closes_line(left: u64) -> String {
    if left == 1 {
        "Closes in 1 second".to_string()
    } else {
        format!("Closes in {left} seconds")
    }
}

/// Whole seconds until the window closes by itself.
pub fn seconds_left(opened: Instant, now: Instant) -> u64 {
    OPEN_SECONDS.saturating_sub(now.saturating_duration_since(opened).as_secs())
}

fn field_height(what: Fetch) -> f32 {
    if what == Fetch::Notes {
        NOTES_HEIGHT
    } else {
        LINE_HEIGHT
    }
}

/// The window's height for these fields.
pub fn height(fields: &[(Fetch, Secret)]) -> f32 {
    TOP + fields
        .iter()
        .map(|(what, _)| field_height(*what))
        .sum::<f32>()
        + BOTTOM
}

/// Where each field is drawn in `area`.
fn field_rects(area: Rect, fields: &[(Fetch, Secret)]) -> Vec<Rect> {
    let mut y = area.top() + TOP;
    fields
        .iter()
        .map(|(what, _)| {
            let rect = Rect::from_min_size(
                pos2(area.left() + PAD, y),
                vec2(area.width() - 2.0 * PAD, field_height(*what)),
            );
            y = rect.bottom();
            rect
        })
        .collect()
}

/// The Copy button of a field drawn in `field`.
fn copy_rect(field: Rect) -> Rect {
    Rect::from_min_size(
        pos2(field.right() - BUTTON_WIDTH, field.top() + 18.0),
        vec2(BUTTON_WIDTH, 32.0),
    )
}

pub fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("wincraft-bitwarden-show")
}

/// What a frame of the window asks for.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    /// Copy the field at this place.
    Copy(usize),
    Close,
}

#[derive(Default)]
struct BoxUi {
    window: isize,
    focused: bool,
    title: String,
    /// The button the keyboard is on: a field's Copy, or Close after them.
    chosen: usize,
}

pub struct ShowBox {
    handle: Handle,
    state: Arc<Mutex<BoxUi>>,
}

impl ShowBox {
    pub fn new(handle: Handle) -> Self {
        Self {
            handle,
            state: Arc::new(Mutex::new(BoxUi::default())),
        }
    }
}

impl PluginWindow for ShowBox {
    fn id(&self) -> &'static str {
        WINDOW_ID
    }

    /// Opened by a Show job, which reads the item first.
    fn open(&mut self) {}

    fn close(&mut self) {
        lock(&self.handle).shown = None;
        if let Ok(mut state) = self.state.lock() {
            *state = BoxUi::default();
        }
    }

    fn is_open(&self) -> bool {
        lock(&self.handle).shown.is_some()
    }

    fn show(&mut self, ctx: &egui::Context, frame: &WindowFrame) {
        let (name, size) = {
            let mut vault = lock(&self.handle);
            vault.repaint.get_or_insert_with(|| ctx.clone());
            match &vault.shown {
                Some(shown) => (shown.name.clone(), height(&shown.fields)),
                None => return,
            }
        };
        let mut builder = egui::ViewportBuilder::default()
            .with_title(title(&name))
            .with_inner_size([WIDTH, size])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_always_on_top();
        if let Some(icon) = &frame.icon {
            builder = builder.with_icon(Arc::clone(icon));
        }
        let handle = self.handle.clone();
        let state = Arc::clone(&self.state);
        let palette = frame.palette_hwnd;
        let to_host = Arc::clone(&frame.to_host);
        ctx.show_viewport_deferred(viewport_id(), builder, move |ui, _class| {
            focus::track(ui.ctx());
            let Ok(mut state) = state.lock() else {
                return;
            };
            let tokens = Tokens::get(ui.ctx());
            let mut outcome = None;
            let mut copy = None;
            {
                let vault = lock(&handle);
                let Some(shown) = vault.shown.as_ref() else {
                    return;
                };
                let title = title(&shown.name);
                if state.title != title {
                    *state = BoxUi {
                        title,
                        ..BoxUi::default()
                    };
                }
                if state.window == 0 {
                    state.window = settings::find_window(&state.title, palette);
                }
                if state.window != 0 {
                    settings::sync_title_bar(state.window, tokens.dark);
                    if !std::mem::replace(&mut state.focused, true) {
                        to_host.send(HostRequest::FocusWindow(state.window));
                    }
                }
                let left = seconds_left(shown.opened, Instant::now());
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(tokens.elevated_bg))
                    .show(ui, |ui| {
                        outcome = contents(ui, &shown.name, &shown.fields, left, &mut state.chosen)
                    });
                let closing = ui.ctx().input(|i| i.viewport().close_requested());
                if left == 0 || closing {
                    outcome = Some(Outcome::Close);
                }
                if let Some(Outcome::Copy(place)) = outcome {
                    copy = shown
                        .fields
                        .get(place)
                        .map(|(what, text)| (*what, text.clone()));
                }
            }
            if let Some((what, text)) = copy {
                lock(&handle).copies.push(Clip::Secret(what, text));
                jobs::wake(&handle);
            }
            if outcome == Some(Outcome::Close) {
                lock(&handle).shown = None;
            }
            if lock(&handle).shown.is_none() {
                *state = BoxUi::default();
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            }
        });
    }
}

/// Moves `chosen` for Up, Down and Tab, and answers Enter, Space and Esc.
/// The keys are taken from egui, so a selectable field never grabs them.
fn keys(ctx: &egui::Context, buttons: usize, chosen: &mut usize) -> Option<Outcome> {
    use egui::Modifiers;
    let (next, back, press, close) = ctx.input_mut(|i| {
        // Shift+Tab first: a plain Tab pattern also matches it.
        let back_tab = i.consume_key(Modifiers::SHIFT, Key::Tab);
        let down = i.consume_key(Modifiers::NONE, Key::ArrowDown);
        let tab = i.consume_key(Modifiers::NONE, Key::Tab);
        let up = i.consume_key(Modifiers::NONE, Key::ArrowUp);
        let enter = i.consume_key(Modifiers::NONE, Key::Enter);
        let space = i.consume_key(Modifiers::NONE, Key::Space);
        let esc = i.consume_key(Modifiers::NONE, Key::Escape);
        (down || tab, up || back_tab, enter || space, esc)
    });
    *chosen = (*chosen).min(buttons - 1);
    if next {
        *chosen = (*chosen + 1) % buttons;
    }
    if back {
        *chosen = (*chosen + buttons - 1) % buttons;
    }
    if close {
        return Some(Outcome::Close);
    }
    if press {
        return Some(if *chosen + 1 == buttons {
            Outcome::Close
        } else {
            Outcome::Copy(*chosen)
        });
    }
    None
}

fn contents(
    ui: &mut Ui,
    name: &str,
    fields: &[(Fetch, Secret)],
    left: u64,
    chosen: &mut usize,
) -> Option<Outcome> {
    let pressed = keys(ui.ctx(), fields.len() + 1, chosen);
    let tokens = Tokens::get(ui.ctx());
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    let left_x = area.left() + PAD;
    let right_x = area.right() - PAD;
    painter.text(
        pos2(left_x, area.top() + 18.0),
        Align2::LEFT_TOP,
        "WinCraft \u{b7} Bitwarden",
        theme::semibold(12.0),
        tokens.text_disabled,
    );
    painter.text(
        pos2(left_x, area.top() + 36.0),
        Align2::LEFT_TOP,
        name,
        theme::semibold(18.0),
        tokens.text_primary,
    );

    let mut outcome = None;
    for (place, ((what, text), rect)) in fields.iter().zip(field_rects(area, fields)).enumerate() {
        painter.text(
            rect.left_top(),
            Align2::LEFT_TOP,
            what.noun(),
            theme::regular(12.0),
            tokens.text_secondary,
        );
        let button = copy_rect(rect);
        let value = Rect::from_min_max(
            pos2(rect.left(), rect.top() + 18.0),
            pos2(button.left() - 12.0, rect.bottom() - 10.0),
        );
        let font = match what {
            Fetch::CardNumber | Fetch::CardExpiry | Fetch::CardCode => theme::mono(14.0),
            _ => theme::regular(14.0),
        };
        let label = egui::Label::new(
            RichText::new(text.expose())
                .font(font)
                .color(tokens.text_primary),
        )
        .selectable(true);
        if *what == Fetch::Notes {
            ui.scope_builder(UiBuilder::new().max_rect(value), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("bitwarden-show-notes", place))
                    .max_height(value.height())
                    .show(ui, |ui| ui.add(label.wrap()));
            });
        } else {
            ui.put(value, label.truncate());
        }
        ui.scope_builder(UiBuilder::new().max_rect(button), |ui| {
            let response = button::button(ui, COPY, Kind::Secondary);
            if *chosen == place && focus::keyboard_active(ui.ctx()) {
                focus::paint(ui, response.rect, 6.0);
            }
            if response.clicked() {
                outcome = Some(Outcome::Copy(place));
            }
        });
    }

    let bottom = Rect::from_min_max(
        pos2(left_x, area.bottom() - BOTTOM + 16.0),
        pos2(right_x, area.bottom() - 16.0),
    );
    painter.text(
        pos2(bottom.left(), bottom.center().y),
        Align2::LEFT_CENTER,
        closes_line(left),
        theme::regular(12.0),
        tokens.text_secondary,
    );
    ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let response = button::button(ui, CLOSE, Kind::Primary);
            if *chosen == fields.len() && focus::keyboard_active(ui.ctx()) {
                focus::paint(ui, response.rect, 6.0);
            }
            if response.clicked() {
                outcome = Some(Outcome::Close);
            }
        });
    });
    pressed.or(outcome)
}

#[cfg(test)]
mod tests;
