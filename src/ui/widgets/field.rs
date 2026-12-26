use serde_json::Value;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

use crate::core::theme;
use crate::core::theme::Tokens;
use crate::core::traits::FieldKind;
use crate::core::ui_bridge::FieldInfo;
use crate::core::wide;
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::icons::Icon;
use crate::ui::widgets::row::{self, RowText};
use crate::ui::widgets::{choice, input, sketch, slider, toggle};

const TEXT_WIDTH: f32 = 240.0;
const PATH_WIDTH: f32 = 280.0;
/// The space under a choice's pictures, before the row's rule.
const PICTURES_BOTTOM: f32 = 12.0;

/// Draws one declared setting as a settings row and returns its new value
/// when the user changed it (for a button: `true` when it was clicked). This is the only code that knows what each field
/// kind looks like; a plugin author only declares the field.
pub fn show(ui: &mut egui::Ui, field: &FieldInfo) -> Option<Value> {
    let tokens = Tokens::get(ui.ctx());
    let mut changed = None;
    let text = RowText::new(&field.label).desc(&field.help, tokens.text_secondary);
    let pictured = match field.kind {
        FieldKind::Choice(options)
            if !options.is_empty() && field.sketches.len() == options.len() =>
        {
            Some(options)
        }
        _ => None,
    };

    let left = ui.cursor().left();
    let width = ui.available_width();
    row::settings_row_ruled(ui, &field.key, text, false, pictured.is_none(), |ui| {
        if field.greyed {
            ui.disable();
        }
        match field.kind {
            FieldKind::Toggle => {
                let mut on = field.value.as_bool().unwrap_or(false);
                if toggle::toggle(ui, &mut on).changed() {
                    changed = Some(Value::Bool(on));
                }
            }
            FieldKind::Slider { min, max, step } => {
                let mut value = field.value.as_f64().unwrap_or(min);
                if slider::slider(ui, &mut value, min, max, step).changed() {
                    changed = number(value);
                }
            }
            FieldKind::Number { min, max } => {
                let mut value = field.value.as_f64().unwrap_or(min);
                if input::number(ui, &field.key, &mut value, min, max) {
                    changed = number(value);
                }
            }
            FieldKind::Text => {
                let mut value = field.value.as_str().unwrap_or_default().to_string();
                if input::text(ui, &field.key, &mut value, input::Face::Text, TEXT_WIDTH).changed()
                {
                    changed = Some(Value::String(value));
                }
            }
            FieldKind::Choice(options) => {
                let current = field.value.as_str().unwrap_or_default();
                let selected = options.iter().position(|option| *option == current);
                if let Some(index) = choice::choice(ui, &field.key, options, selected) {
                    changed = Some(Value::String(options[index].to_string()));
                }
            }
            FieldKind::Path => {
                let mut value = field.value.as_str().unwrap_or_default().to_string();
                if input::text(ui, &field.key, &mut value, input::Face::Mono, PATH_WIDTH).changed()
                {
                    changed = Some(Value::String(value.clone()));
                }
                if button::with_icon(
                    ui,
                    "Browse\u{2026}",
                    Kind::Secondary,
                    Some(Icon::FolderOpen),
                )
                .clicked()
                {
                    if let Some(path) = browse_for_file(0, "All files\0*.*\0") {
                        changed = Some(Value::String(path));
                    }
                }
            }
            FieldKind::Button(label) => {
                if button::button(ui, label, Kind::Secondary).clicked() {
                    changed = Some(Value::Bool(true));
                }
            }
        }
    });
    if let Some(options) = pictured {
        let current = field.value.as_str().unwrap_or_default();
        let selected = options.iter().position(|option| *option == current);
        let block = ui.scope(|ui| {
            let picked = sketch::options(ui, field.sketches, options, selected);
            ui.add_space(PICTURES_BOTTOM);
            picked
        });
        if let Some(index) = block.inner {
            changed = Some(Value::String(options[index].to_string()));
        }
        let line = theme::line(ui.ctx(), tokens.border);
        ui.painter().hline(
            left..=left + width,
            block.response.rect.bottom() - line.width / 2.0,
            line,
        );
    }
    changed
}

fn number(value: f64) -> Option<Value> {
    serde_json::Number::from_f64(value).map(Value::Number)
}

/// The standard Windows open dialog. It is modal and runs its own message
/// loop, which pauses this window until the user picks a file or cancels.
/// `owner`: the window it belongs to, 0 for none; `filter`: names and
/// patterns, each with a NUL behind it.
pub fn browse_for_file(owner: isize, filter: &str) -> Option<String> {
    let mut buffer = vec![0u16; 1024];
    let filter = wide(filter);
    let mut dialog: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    dialog.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    dialog.hwndOwner = owner as _;
    dialog.lpstrFilter = filter.as_ptr();
    dialog.lpstrFile = buffer.as_mut_ptr();
    dialog.nMaxFile = buffer.len() as u32;
    dialog.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        return None;
    }
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..end]))
}
