//! "Unlock Bitwarden": a small WinCraft window with a masked box for the
//! master password, Unlock and Cancel. Enter unlocks, Esc cancels. The
//! password goes to `bw unlock` through the child's environment and is
//! wiped from this window's memory as it leaves.

use std::sync::{Arc, Mutex};

use egui::{pos2, vec2, Align2, Key, Rect, StrokeKind, TextEdit, Ui, UiBuilder};

use crate::core::theme::{self, Tokens};
use crate::core::traits::{PluginWindow, WindowFrame};
use crate::core::ui_bridge::HostRequest;
use crate::ui::settings;
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::focus;

use super::jobs::{self, Job};
use super::secret::{wipe, Secret};
use super::vault::{Handle, PasswordBox};
use super::work::lock;

pub const WINDOW_ID: &str = "unlock";
pub const TITLE: &str = "WinCraft \u{b7} Unlock Bitwarden";
pub const HEADING: &str = "Unlock Bitwarden";
pub const LABEL: &str = "Master password";
pub const UNLOCK: &str = "Unlock";
pub const CANCEL: &str = "Cancel";
pub const UNLOCKING: &str = "Unlocking\u{2026}";
const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 232.0;

#[derive(Default)]
struct BoxUi {
    password: String,
    window: isize,
    focused: bool,
}

pub struct UnlockBox {
    handle: Handle,
    state: Arc<Mutex<BoxUi>>,
}

impl UnlockBox {
    pub fn new(handle: Handle) -> Self {
        Self {
            handle,
            state: Arc::new(Mutex::new(BoxUi::default())),
        }
    }
}

pub fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("wincraft-bitwarden-unlock")
}

fn edit_id() -> egui::Id {
    egui::Id::new("wincraft-bitwarden-master-password")
}

/// What a frame of the box asks for.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Unlock,
    Close,
}

impl PluginWindow for UnlockBox {
    fn id(&self) -> &'static str {
        WINDOW_ID
    }

    fn open(&mut self) {
        let mut vault = lock(&self.handle);
        if vault.password_box.is_none() {
            vault.password_box = Some(PasswordBox::default());
        }
    }

    fn close(&mut self) {
        lock(&self.handle).password_box = None;
        if let Ok(mut state) = self.state.lock() {
            wipe(&mut state.password);
            state.window = 0;
            state.focused = false;
        }
    }

    fn is_open(&self) -> bool {
        lock(&self.handle).password_box.is_some()
    }

    fn show(&mut self, ctx: &egui::Context, frame: &WindowFrame) {
        lock(&self.handle)
            .repaint
            .get_or_insert_with(|| ctx.clone());
        let mut builder = egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size([WIDTH, HEIGHT])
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
            let Some(open) = lock(&handle).password_box.clone() else {
                return;
            };
            let tokens = Tokens::get(ui.ctx());
            if state.window == 0 {
                state.window = settings::find_window(TITLE, palette);
            }
            if state.window != 0 {
                settings::sync_title_bar(state.window, tokens.dark);
                if !std::mem::replace(&mut state.focused, true) {
                    to_host.send(HostRequest::FocusWindow(state.window));
                }
            }
            let mut outcome = None;
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(tokens.elevated_bg))
                .show(ui, |ui| outcome = contents(ui, &open, &mut state.password));
            if ui.ctx().input(|i| i.viewport().close_requested()) && !open.busy {
                outcome = Some(Outcome::Close);
            }
            match outcome {
                Some(Outcome::Unlock) => {
                    let password = Secret::new(std::mem::take(&mut state.password));
                    // egui keeps the box's text for undo; that copy goes too.
                    egui::text_edit::TextEditState::default().store(ui.ctx(), edit_id());
                    if let Some(open) = lock(&handle).password_box.as_mut() {
                        open.busy = true;
                        open.error = None;
                    }
                    jobs::start(handle.clone(), Job::Unlock(password));
                }
                Some(Outcome::Close) => {
                    wipe(&mut state.password);
                    egui::text_edit::TextEditState::default().store(ui.ctx(), edit_id());
                    lock(&handle).password_box = None;
                }
                None => {}
            }
            if lock(&handle).password_box.is_none() {
                state.window = 0;
                state.focused = false;
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
        });
    }
}

fn contents(ui: &mut Ui, open: &PasswordBox, password: &mut String) -> Option<Outcome> {
    let tokens = Tokens::get(ui.ctx());
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    let left = area.left() + 24.0;
    let right = area.right() - 24.0;
    let mut y = area.top() + 18.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        "WinCraft \u{b7} Bitwarden",
        theme::semibold(12.0),
        tokens.text_disabled,
    );
    y += 18.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        HEADING,
        theme::semibold(18.0),
        tokens.text_primary,
    );
    y += 36.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        LABEL,
        theme::regular(12.0),
        tokens.text_secondary,
    );
    y += 18.0;

    let field = Rect::from_min_size(pos2(left, y), vec2(right - left, 34.0));
    let edit = TextEdit::singleline(password)
        .id(edit_id())
        .password(true)
        .interactive(!open.busy)
        .font(theme::regular(14.0))
        .text_color(tokens.text_primary)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(10, 0))
        .vertical_align(egui::Align::Center)
        .desired_width(field.width() - 20.0);
    let response = ui.put(field, edit);
    if !open.busy && !response.has_focus() {
        response.request_focus();
    }
    painter.rect_stroke(
        field,
        tokens.radius_row,
        theme::line(ui.ctx(), tokens.accent),
        StrokeKind::Inside,
    );
    y = field.bottom() + 8.0;
    let (note, colour) = match (&open.error, open.busy) {
        (_, true) => (UNLOCKING, tokens.text_secondary),
        (Some(error), false) => (error.as_str(), tokens.danger),
        (None, false) => ("", tokens.text_secondary),
    };
    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        note,
        theme::regular(12.0),
        colour,
    );

    let (enter, escape) = ui
        .ctx()
        .input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    let mut outcome = None;
    let buttons = Rect::from_min_max(pos2(left, area.bottom() - 52.0), pos2(right, area.bottom()));
    ui.scope_builder(UiBuilder::new().max_rect(buttons), |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.add_enabled_ui(!open.busy, |ui| {
                if button::button(ui, CANCEL, Kind::Secondary).clicked() {
                    outcome = Some(Outcome::Close);
                }
                ui.add_space(8.0);
                if button::button(ui, UNLOCK, Kind::Primary).clicked() {
                    outcome = Some(Outcome::Unlock);
                }
            });
        });
    });
    if open.busy {
        return None;
    }
    if escape {
        return Some(Outcome::Close);
    }
    if enter || outcome == Some(Outcome::Unlock) {
        return (!password.is_empty()).then_some(Outcome::Unlock);
    }
    outcome
}
