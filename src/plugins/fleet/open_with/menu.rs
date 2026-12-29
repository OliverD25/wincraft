//! The rows of the menu and how they are drawn.

use egui::{pos2, vec2, Atom, Button, Color32, Id, Rect, Response, TextureHandle, Ui};

use super::super::menu_keys;
use super::{App, Kind, MOST};
use crate::core::theme::Tokens;
use crate::ui::widgets::text;

pub const OPEN: &str = "Open";
pub const HEAD: &str = "Open with";
pub const LOOKING: &str = "Looking for the apps\u{2026}";
pub const OTHER: &str = "Choose another app\u{2026}";
pub const ADD: &str = "Add an app to this list\u{2026}";
pub const CONTAINING: &str = "Open the containing folder";
pub const COPY_PATH: &str = "Copy the path";

const ICON: f32 = 16.0;
/// A longer name of an app is cut: the menu must fit a narrow window.
const LONGEST: usize = 40;

/// The height of one row, and of everything else in the menu together.
const ROW: f32 = 46.0;
const REST: f32 = 360.0;
/// Even the lowest window shows this many apps.
const FEWEST: usize = 2;

/// How many apps the menu shows in a window this high. The ones the user
/// picked stand first, and "Choose another app" has the rest.
pub fn fit(height: f32) -> usize {
    (((height - REST) / ROW) as usize).clamp(FEWEST, MOST)
}

/// What the user picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// What a click on the file does.
    Open,
    With(App),
    /// Windows' own window "Open with".
    Other,
    /// A program file, which stays in the list.
    Add,
    /// File Explorer, with the file selected.
    Containing,
    CopyPath,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Pick(Pick),
    Line,
    Head,
    /// The apps are not known yet.
    Looking,
}

impl Pick {
    pub fn label(&self) -> &str {
        match self {
            Pick::Open => OPEN,
            Pick::With(app) => &app.name,
            Pick::Other => OTHER,
            Pick::Add => ADD,
            Pick::Containing => CONTAINING,
            Pick::CopyPath => COPY_PATH,
        }
    }

    /// The rows under "Open with", which stand in one line with its icons.
    fn in_section(&self) -> bool {
        matches!(self, Pick::With(_) | Pick::Other | Pick::Add)
    }
}

/// The rows for a file; `apps` is None while Windows is asked.
pub fn rows(kind: &Kind, apps: Option<&[App]>) -> Vec<Row> {
    let mut rows = vec![
        Row::Pick(Pick::Open),
        Row::Pick(Pick::Containing),
        Row::Line,
    ];
    if let Kind::File(_) = kind {
        rows.push(Row::Head);
        match apps {
            Some(apps) => rows.extend(apps.iter().cloned().map(|app| Row::Pick(Pick::With(app)))),
            None => rows.push(Row::Looking),
        }
        rows.extend([Row::Pick(Pick::Other), Row::Pick(Pick::Add), Row::Line]);
    }
    rows.push(Row::Pick(Pick::CopyPath));
    rows
}

/// Draws the rows; what was picked.
pub fn draw(
    ui: &mut Ui,
    rows: &[Row],
    icon: &dyn Fn(&App) -> Option<TextureHandle>,
    tokens: &Tokens,
) -> Option<Pick> {
    let mut chosen = None;
    let mut drawn: Vec<Response> = Vec::new();
    for row in rows {
        match row {
            Row::Line => {
                ui.separator();
            }
            Row::Head => {
                text::caption(ui, HEAD, tokens.text_secondary);
            }
            Row::Looking => {
                text::caption(ui, LOOKING, tokens.text_secondary);
            }
            Row::Pick(pick) => {
                let response = line(ui, pick, icon);
                if response.clicked() {
                    chosen = Some(pick.clone());
                }
                drawn.push(response);
            }
        }
    }
    menu_keys::walk(ui, &drawn);
    chosen
}

fn line(ui: &mut Ui, pick: &Pick, icon: &dyn Fn(&App) -> Option<TextureHandle>) -> Response {
    let label = short(pick.label());
    if !pick.in_section() {
        return ui.add(Button::new(label));
    }
    let place = Id::new("fleet-open-with-icon");
    let room = Atom::custom(place, vec2(ICON, ICON));
    let drawn = Button::new((room, label)).atom_ui(ui);
    let texture = match pick {
        Pick::With(app) => icon(app),
        _ => None,
    };
    if let (Some(texture), Some(at)) = (texture, drawn.rect(place)) {
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(texture.id(), at, whole, Color32::WHITE);
    }
    drawn.response
}

fn short(name: &str) -> String {
    if name.chars().count() <= LONGEST {
        return name.to_string();
    }
    let cut: String = name.chars().take(LONGEST - 1).collect();
    format!("{}\u{2026}", cut.trim_end())
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_pick: Pick {
        Pick::Add => to::row("tasks.add-app"),
        Pick::Containing => to::no(to::LOOKS),
        Pick::CopyPath => to::no(to::COPIES),
        Pick::Open | Pick::With(_) => to::row("tasks.open-with"),
        Pick::Other => to::no("opens Windows' own window, where the person picks"),
    }
}
