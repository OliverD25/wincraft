//! The icon window: "Set an icon…" on a chat, or "Set a group icon…" on a
//! group, opens it. A grid of 40 common emoji (8 columns), a box where any
//! emoji can be typed or pasted, and "Remove the icon", "Cancel" and
//! "Save". The arrows move in the grid, Enter saves, Esc closes, and a
//! click on an emoji saves it at once. It is a small window of its own, as
//! the mini mode's quick settings are, so it fits beside a narrow
//! Fleet; it takes the keyboard, and closes when it loses it, except
//! to the Windows emoji panel (`Win+.`), whose emoji must reach the box.

use egui::{
    pos2, vec2, CursorIcon, Event, ImeEvent, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, SW_SHOW,
};

use crate::core::app::Name;
use crate::core::windows_list;

use crate::core::theme::{self, Tokens};
use crate::ui::reveal::Immediate;
use crate::ui::widgets::button::{self, Kind};

use super::super::rows::{cut, put};
use super::super::scale::{self, Tips};
use super::super::sizes::Part;
use super::super::window::DeckUi;
use super::{clean, draw, set_chat, set_group, COLUMNS, GRID, REMOVE};

pub static TITLE: Name = Name::new(|app| app.list_words("Fleet icon"));
pub const HINT: &str = "Type or paste any emoji";
pub const KEYS: &str = "Arrows move \u{b7} Enter saves \u{b7} Esc closes";
pub const CANCEL: &str = "Cancel";
pub const SAVE: &str = "Save";
pub const CLOSE_TIP: &str = "Close (Esc)";

/// The heading: Icon for "Svitlo design".
pub fn heading(name: &str) -> String {
    format!("Icon for \"{name}\"")
}

const WIDTH: f32 = 360.0;
const PAD: f32 = 12.0;
const GAP: f32 = 10.0;
const HEAD: f32 = 20.0;
const CELL_H: f32 = 36.0;
const CELL_GAP: f32 = 4.0;
const CELL_EM: f32 = 24.0;
const BOX_W: f32 = 70.0;
const BOX_H: f32 = 30.0;
const BOX_EM: f32 = 20.0;
const BUTTONS: f32 = 26.0;
const FOOT: f32 = 16.0;

/// The window's height, from the design's parts.
pub fn height() -> f32 {
    let rows = GRID.len().div_ceil(COLUMNS) as f32;
    let grid = rows * CELL_H + (rows - 1.0) * CELL_GAP;
    2.0 * PAD + HEAD + grid + BOX_H + BUTTONS + FOOT + 4.0 * GAP
}

/// What gets the emoji.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Chat(String),
    Group(String),
}

/// How the window ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Save(String),
    Remove,
    Cancel,
}

/// The open icon window.
pub struct Picker {
    pub target: Target,
    /// The chat's or the group's name, for the heading.
    pub name: String,
    /// The emoji it has now (its own), if any.
    pub own: Option<String>,
    /// The emoji picked in the grid.
    pub cursor: usize,
    /// The emoji typed or pasted in the box; it wins over the grid.
    pub typed: String,
    reveal: Immediate,
    focused: bool,
    /// The emoji panel is in front: logged once each time.
    panel_logged: bool,
}

/// The window in front when the icon window lost the keyboard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Foreground {
    /// The file name of its process, such as "TextInputHost.exe".
    pub exe: String,
    pub class: String,
    pub title: String,
}

/// Windows' emoji panel (`Win+.`) and touch keyboard. They take the
/// front while open and type their emoji back into the window that had the
/// keyboard, so that window must stay open.
fn is_input_host(window: &Foreground) -> bool {
    const HOSTS: [&str; 2] = [
        "TextInputHost.exe",
        // Windows 10 before 21H1.
        "WindowsInternal.ComposableShell.Experiences.TextInput.InputApp.exe",
    ];
    HOSTS
        .iter()
        .any(|host| window.exe.eq_ignore_ascii_case(host))
        || (window.class == "Windows.UI.Core.CoreWindow"
            && window.title == "Windows Input Experience")
}

/// Whether losing the keyboard closes the window: yes when another
/// window (another app, or Fleet's list) is in front; no while the
/// emoji panel is, or while no window is in front yet.
pub fn closes_on_focus_loss(foreground: Option<&Foreground>) -> bool {
    foreground.is_some_and(|window| !is_input_host(window))
}

/// The window in front now; None when there is none.
fn foreground() -> Option<Foreground> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    let path = windows_list::exe_path(pid);
    Some(Foreground {
        exe: path.rsplit('\\').next().unwrap_or("").to_string(),
        class: windows_list::class_name(hwnd),
        title: windows_list::raw_window_text(hwnd),
    })
}

impl Picker {
    /// The window on `target`; the grid starts on its emoji, and an emoji
    /// that is not in the grid starts in the box.
    pub fn new(target: Target, name: &str, own: Option<String>) -> Picker {
        let in_grid = own
            .as_deref()
            .and_then(|own| GRID.iter().position(|emoji| super::hits(emoji, own)));
        let typed = match (&own, in_grid) {
            (Some(own), None) => own.clone(),
            _ => String::new(),
        };
        Picker {
            target,
            name: name.to_string(),
            own,
            cursor: in_grid.unwrap_or(0),
            typed,
            reveal: Immediate::default(),
            focused: false,
            panel_logged: false,
        }
    }

    /// The emoji Save gives: the typed one, else the grid's.
    pub fn chosen(&self) -> String {
        if self.typed.is_empty() {
            GRID[self.cursor].to_string()
        } else {
            self.typed.clone()
        }
    }

    /// A key pressed in the window. The arrows move in the grid (and leave
    /// the box), Enter saves, Esc cancels, Backspace and Delete empty the
    /// box.
    pub fn key(&mut self, key: Key) -> Option<Outcome> {
        let last = GRID.len() - 1;
        let moved = match key {
            Key::ArrowLeft => Some(self.cursor.saturating_sub(1)),
            Key::ArrowRight => Some((self.cursor + 1).min(last)),
            Key::ArrowUp => Some(self.cursor.checked_sub(COLUMNS).unwrap_or(self.cursor)),
            Key::ArrowDown => Some(match self.cursor + COLUMNS {
                below if below <= last => below,
                _ => self.cursor,
            }),
            Key::Enter => return Some(Outcome::Save(self.chosen())),
            Key::Escape => return Some(Outcome::Cancel),
            Key::Backspace | Key::Delete => {
                self.typed.clear();
                None
            }
            _ => None,
        };
        if let Some(at) = moved {
            self.cursor = at;
            self.typed.clear();
        }
        None
    }

    /// One input event of the window: keys, typed or pasted text, and the
    /// text an input method sends (the emoji panel does, as a commit).
    pub fn event(&mut self, event: &Event) -> Option<Outcome> {
        match event {
            Event::Key {
                key, pressed: true, ..
            } => self.key(*key),
            Event::Text(text) | Event::Paste(text) => {
                self.text(text);
                None
            }
            Event::Ime(ImeEvent::Commit(text)) | Event::Ime(ImeEvent::Preedit { text, .. }) => {
                self.text(text);
                None
            }
            _ => None,
        }
    }

    /// Text typed or pasted: its first emoji goes in the box, whole.
    /// Text with no emoji changes nothing.
    pub fn text(&mut self, text: &str) {
        if let Some(emoji) = clean(text) {
            self.typed = emoji;
        }
    }

    /// A click on the grid's emoji at `at` saves it.
    pub fn click(&mut self, at: usize) -> Outcome {
        self.cursor = at.min(GRID.len() - 1);
        self.typed.clear();
        Outcome::Save(GRID[self.cursor].to_string())
    }
}

/// Opens the window for a chat.
pub fn open_chat(state: &mut DeckUi, id: &str, name: &str) {
    let own = state.saved.icons.get(id).cloned();
    state.icon_picker = Some(Picker::new(Target::Chat(id.to_string()), name, own));
}

/// Opens the window for a group.
pub fn open_group(state: &mut DeckUi, id: &str, name: &str) {
    let own = state
        .saved
        .groups
        .iter()
        .find(|group| group.id == id)
        .and_then(|group| group.icon.clone());
    state.icon_picker = Some(Picker::new(Target::Group(id.to_string()), name, own));
}

/// Does what the window ended with.
pub fn apply(state: &mut DeckUi, target: &Target, outcome: &Outcome) {
    let emoji = match outcome {
        Outcome::Save(emoji) => Some(emoji.as_str()),
        Outcome::Remove => None,
        Outcome::Cancel => return,
    };
    match target {
        Target::Chat(id) => set_chat(&mut state.saved, id, emoji),
        Target::Group(id) => set_group(&mut state.saved, id, emoji),
    }
}

/// Where the window goes: beside the mini column, or over the top of the
/// full list, kept on the monitor.
fn place(outer: Rect, size: egui::Vec2, monitor: Option<egui::Vec2>, mini: bool) -> Pos2 {
    let at = if mini {
        super::super::quick::beside_at(outer, size, monitor.map(|m| m.x), 6.0)
    } else {
        pos2(outer.center().x - size.x / 2.0, outer.top() + 40.0)
    };
    match monitor {
        Some(m) => pos2(
            at.x.clamp(0.0, (m.x - size.x).max(0.0)),
            at.y.clamp(0.0, (m.y - size.y).max(0.0)),
        ),
        None => at,
    }
}

/// Shows the window while one is open, and applies how it ended.
pub fn show(ctx: &egui::Context, state: &mut DeckUi, tokens: &Tokens, mini: bool) {
    let factor = state.sizes.factor(Part::List);
    let Some(picker) = state.icon_picker.as_mut() else {
        return;
    };
    let Some(outer) = ctx.input(|i| i.viewport().outer_rect) else {
        return;
    };
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    let size = (vec2(WIDTH, height()) * factor).ceil();
    let builder = egui::ViewportBuilder::default()
        .with_title(&*TITLE)
        .with_decorations(false)
        .with_visible(false)
        .with_taskbar(false)
        .with_resizable(false)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(place(outer, size, monitor, mini))
        .with_inner_size(size);
    let id = egui::ViewportId::from_hash_of("wincraft-fleet-icon");
    let tokens = *tokens;
    let (outcome, focused) = ctx.show_viewport_immediate(id, builder, |ui, _class| {
        let (events, focused) = ui.input(|i| (i.events.clone(), i.focused));
        let (mut outcome, field) = scale::window(ui, "fleet-icon", factor, |ui| {
            let (outcome, field) = body(ui, picker, &tokens, focused);
            (outcome, scale::in_window(ui, field))
        });
        for event in &events {
            outcome = outcome.or(picker.event(event));
        }
        // Without this the window has no input method, and the emoji
        // panel's emoji never arrive.
        ui.ctx().output_mut(|out| {
            out.ime = Some(egui::output::IMEOutput {
                purpose: egui::IMEPurpose::Normal,
                rect: field,
                cursor_rect: Rect::from_min_size(field.right_top(), vec2(1.0, field.height())),
                should_interrupt_composition: false,
            });
        });
        (outcome, focused)
    });
    picker.reveal.after_call(ctx, id, &TITLE, SW_SHOW);
    if focused {
        picker.focused = true;
        picker.panel_logged = false;
    }
    // A click back in the list or in another app closes it, as a menu.
    let lost = picker.focused && !focused && {
        let front = foreground();
        let closes = closes_on_focus_loss(front.as_ref());
        if !closes && !picker.panel_logged {
            picker.panel_logged = true;
            log::info!("Fleet: the icon window stays open: {front:?} is in front");
        }
        closes
    };
    let outcome = outcome.or(lost.then_some(Outcome::Cancel));
    let Some(outcome) = outcome else {
        ctx.request_repaint_of(id);
        return;
    };
    let target = picker.target.clone();
    state.icon_picker = None;
    apply(state, &target, &outcome);
    log::info!("Fleet: the icon window closed: {outcome:?}");
    ctx.send_viewport_cmd_to(ctx.viewport_id(), egui::ViewportCommand::Focus);
    ctx.request_repaint();
}

/// The window's parts, top to bottom; a click that ends it is returned,
/// with the emoji box's place. `keyboard`: the window has the keyboard.
fn body(
    ui: &mut Ui,
    picker: &mut Picker,
    tokens: &Tokens,
    keyboard: bool,
) -> (Option<Outcome>, Rect) {
    let full = ui.max_rect();
    let painter = ui.painter().clone();
    painter.rect(
        full,
        10.0,
        tokens.elevated_bg,
        Stroke::new(1.0, tokens.border),
        StrokeKind::Inside,
    );
    let inner = full.shrink(PAD);
    let mut outcome = None;

    let close = Rect::from_min_size(pos2(inner.right() - HEAD, inner.top()), vec2(HEAD, HEAD));
    let head = crate::ui::widgets::text::job(
        &heading(&picker.name),
        theme::semibold(14.0),
        tokens.text_primary,
        None,
    );
    let room = close.left() - inner.left() - GAP;
    put(
        &painter,
        inner.left(),
        inner.top() + HEAD / 2.0,
        cut(&painter, head, room),
    );
    let response = ui
        .interact(close, ui.id().with("cd-icon-close"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(CLOSE_TIP);
    if response.hovered() {
        painter.rect_filled(close, 4.0, tokens.hover_bg);
    }
    let cross = close.shrink(6.0);
    let stroke = Stroke::new(1.3, tokens.text_secondary);
    painter.line_segment([cross.left_top(), cross.right_bottom()], stroke);
    painter.line_segment([cross.right_top(), cross.left_bottom()], stroke);
    if response.clicked() {
        outcome = Some(Outcome::Cancel);
    }

    let mut y = inner.top() + HEAD + GAP;
    let cell_w = (inner.width() - (COLUMNS - 1) as f32 * CELL_GAP) / COLUMNS as f32;
    for (at, emoji) in GRID.iter().enumerate() {
        let (row, col) = (at / COLUMNS, at % COLUMNS);
        let cell = Rect::from_min_size(
            pos2(
                inner.left() + col as f32 * (cell_w + CELL_GAP),
                y + row as f32 * (CELL_H + CELL_GAP),
            ),
            vec2(cell_w, CELL_H),
        );
        let response = ui
            .interact(cell, ui.id().with(("cd-icon", at)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if at == picker.cursor && picker.typed.is_empty() {
            painter.rect_filled(cell, 6.0, tokens.selection_bg);
            painter.rect_stroke(
                cell,
                6.0,
                Stroke::new(1.0, tokens.accent),
                StrokeKind::Inside,
            );
        } else if response.hovered() {
            painter.rect_filled(cell, 6.0, tokens.hover_bg);
        }
        let em = Rect::from_center_size(cell.center(), vec2(CELL_EM, CELL_EM));
        draw::paint(&painter, em, emoji, false, tokens);
        if response.clicked() {
            outcome = Some(picker.click(at));
        }
    }
    let rows = GRID.len().div_ceil(COLUMNS) as f32;
    y += rows * CELL_H + (rows - 1.0) * CELL_GAP + GAP;

    let field = Rect::from_min_size(pos2(inner.left(), y), vec2(BOX_W, BOX_H));
    ui.interact(field, ui.id().with("cd-icon-box"), Sense::click())
        .on_hover_cursor(CursorIcon::Text);
    // The accent frame and the caret show that typing goes into the box.
    let frame = if keyboard {
        Stroke::new(1.5, tokens.accent)
    } else {
        Stroke::new(1.0, tokens.border)
    };
    painter.rect(field, 5.0, tokens.window_bg, frame, StrokeKind::Inside);
    let mut caret_x = field.left() + 8.0;
    if !picker.typed.is_empty() {
        let em = Rect::from_min_size(
            pos2(caret_x, field.center().y - BOX_EM / 2.0),
            vec2(BOX_EM, BOX_EM),
        );
        draw::paint(&painter, em, &picker.typed, false, tokens);
        caret_x += BOX_EM + 3.0;
    }
    if keyboard {
        painter.vline(
            caret_x,
            (field.center().y - 8.0)..=(field.center().y + 8.0),
            Stroke::new(1.0, tokens.text_primary),
        );
    }
    let hint = painter.layout_no_wrap(
        HINT.to_string(),
        theme::regular(12.0),
        tokens.text_secondary,
    );
    put(&painter, field.right() + GAP, field.center().y, hint);
    y += BOX_H + GAP;

    let line = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), BUTTONS));
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(line)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.spacing_mut().item_spacing.x = 8.0;
    let remove = row
        .add_enabled_ui(picker.own.is_some(), |ui| {
            button::small(ui, REMOVE, Kind::Secondary)
        })
        .inner;
    if remove.clicked() {
        outcome = Some(Outcome::Remove);
    }
    row.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if button::small(ui, SAVE, Kind::Primary).clicked() {
            outcome = Some(Outcome::Save(picker.chosen()));
        }
        if button::small(ui, CANCEL, Kind::Secondary).clicked() {
            outcome = Some(Outcome::Cancel);
        }
    });
    y += BUTTONS + GAP;

    let keys = painter.layout_no_wrap(KEYS.to_string(), theme::regular(12.0), tokens.text_disabled);
    put(&painter, inner.left(), y + FOOT / 2.0, keys);
    (outcome, field)
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_outcome: Outcome {
        Outcome::Save(_) | Outcome::Remove => to::row("chats.icon"),
        Outcome::Cancel => to::no(to::DIALOG),
    }
}
