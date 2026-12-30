//! The right part while a project or a thread is picked: its name, its
//! state and how old the copy is, and one button that opens it in the
//! Claude app. It has no Stats and no Tasks page.

use deck_engine::list::spaces::{mark, SpaceLine};
use deck_engine::spaces::Doing;
use egui::{pos2, vec2, Key, Rect, ScrollArea, Ui, UiBuilder};

use crate::core::theme;

use super::super::enter::{self, Enter};
use super::super::keys::{hide_pressed, Asked};
use super::super::labels::time_label;
use super::super::marks;
use super::super::news::Tab;
use super::super::page::buttons::{self, Button, Kind};
use super::super::page::{keys as page_keys, lines, select, walk, Control, Page};
use super::super::rows::{put, Look};
use super::super::sizes;
use super::super::window::{DeckUi, Pick};
use super::super::MarkStyle;
use super::{draw, words};

const TITLE_ROW: f32 = 44.0;
const TITLE: f32 = 18.0;
const TITLE_MIDDLE: f32 = 24.0;
const TITLE_PAD: f32 = 20.0;
const CUBE: f32 = 20.0;
const GAP: f32 = 8.0;
const PAD: f32 = 24.0;
/// The words of the state, and of a waiting thread.
const STATE: (f32, f32) = (14.0, 20.0);
const BIG: (f32, f32) = (18.0, 26.0);
const WIDEST: f32 = 640.0;

/// The project or thread the page is about: the one picked, also while a
/// group is picked after it, and none after a chat.
pub fn key(state: &DeckUi) -> Option<String> {
    match &state.selected {
        Some(Pick::Space(key)) => Some(key.clone()),
        Some(Pick::Chat(_) | Pick::Sub { .. }) => None,
        _ => state.projects.page.clone(),
    }
}

/// The page is about none any more.
pub fn leave(state: &mut DeckUi) {
    state.projects.page = None;
}

/// The page is about a project or a thread now. A task opened on the Tasks
/// tab shows there instead.
pub fn is_on(state: &DeckUi) -> bool {
    key(state).is_some() && !(walk::is_from_tab(state) && state.page.page == Page::Tasks)
}

/// Follows the pick. Whether this page takes the place of a chat's.
pub fn follow(state: &mut DeckUi) -> bool {
    state.projects.page = key(state);
    let picked = matches!(state.selected, Some(Pick::Space(_)));
    if picked && state.news.tab != Tab::Tasks {
        state.page.walk.follow_chat();
    }
    is_on(state)
}

/// Draws the page. False when what was picked is gone.
pub fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi) -> bool {
    let key = state.projects.page.clone().unwrap_or_default();
    let Some(line) = super::find(state, &key) else {
        state.page.controls.clear();
        return false;
    };
    state.page.controls = vec![Control::Open];
    state.page.control = Some(Control::Open);
    let full = ui.max_rect();
    title(ui, full, &line, look);
    let below = full.with_min_y(full.top() + TITLE_ROW);
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-project").max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let focused = state.page.focused;
    let mut open = false;
    let shown = ScrollArea::vertical()
        .id_salt(("fleet-project", &key))
        .auto_shrink(false)
        .show(&mut part, |ui| {
            let clicked = select::area(ui, ("fleet-project", &key), |ui| {
                facts(ui, &line, look, focused).then_some(())
            });
            open = clicked.is_some();
        });
    sizes::scrolled(&part, shown);
    if open {
        super::open(&line);
    }
    true
}

fn title(ui: &Ui, full: Rect, line: &SpaceLine, look: &Look) {
    let (painter, tokens) = (ui.painter(), look.tokens);
    let middle = full.top() + TITLE_MIDDLE;
    let mut x = full.left() + TITLE_PAD;
    let at = pos2(x, middle - marks::SIZE / 2.0);
    let shapes = MarkStyle::Shapes;
    x += marks::paint(painter, at, mark(doing(line)), shapes, tokens, look.clock) + GAP;
    if matches!(line, SpaceLine::Space(_)) {
        let at = pos2(x, middle - CUBE / 2.0);
        draw::cube(painter, at, CUBE, tokens.text_primary);
        x += CUBE + GAP;
    }
    let room = full.right() - TITLE_PAD - x - GAP - draw::beta_width(painter, tokens);
    let font = theme::semibold(TITLE);
    let name = lines::cut(painter, line.name(), font, tokens.text_primary, room);
    x += put(painter, x, middle, name) + GAP;
    draw::beta(painter, (x, middle), tokens);
}

fn doing(line: &SpaceLine) -> Doing {
    match line {
        SpaceLine::Space(space) => space.doing,
        SpaceLine::Thread(line) => line.thread.doing,
    }
}

/// All under the title. Whether the button was clicked.
fn facts(ui: &mut Ui, line: &SpaceLine, look: &Look, focused: bool) -> bool {
    let tokens = look.tokens;
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let width = (ui.available_width() - 2.0 * PAD).min(WIDEST);
    let margin = egui::Margin::symmetric(PAD as i8, 4);
    let content = |ui: &mut Ui| {
        ui.set_max_width(width.max(1.0));
        let doing = doing(line);
        let colour = match doing {
            Doing::Idle => tokens.text_secondary,
            _ => marks::colour(mark(doing), tokens),
        };
        let mut state = words::state(doing).to_string();
        if let SpaceLine::Thread(line) = line {
            if line.thread.since.is_some() {
                state += &format!(" \u{b7} {}", time_label(line.thread.since, look.now));
            }
        }
        ui.add_space(12.0);
        let (size, high) = STATE;
        lines::wrapped(ui, &state, theme::semibold(size), colour, (high, 1));
        ui.add_space(4.0);
        let (about, as_of, open) = match line {
            SpaceLine::Space(space) => (
                (words::THREADS, words::threads(space)),
                space.as_of,
                words::OPEN_PROJECT,
            ),
            SpaceLine::Thread(line) => (
                (words::PROJECT, line.space.clone()),
                line.as_of,
                words::OPEN_THREAD,
            ),
        };
        if matches!(line, SpaceLine::Thread(_)) && doing == Doing::Asks {
            let (size, high) = BIG;
            let font = theme::regular(size);
            lines::wrapped(ui, words::WAITS, font, tokens.text_primary, (high, 4));
            ui.add_space(12.0);
        }
        lines::pair(ui, about.0, &about.1, tokens);
        let age = words::as_of(as_of, look.now);
        lines::pair_in(ui, words::STATE, &age, tokens.text_secondary, tokens);
        ui.add_space(14.0);
        let button = Button::new(open, "Ctrl+Enter", Kind::Main).add(ui, tokens);
        if focused {
            buttons::ring(ui, button.rect, tokens);
        }
        ui.add_space(20.0);
        button.clicked()
    };
    egui::Frame::NONE
        .inner_margin(margin)
        .show(ui, content)
        .inner
}

/// The keyboard while the right part has it: Enter, Ctrl+Enter or Space
/// opens, Esc goes back to the list.
pub fn keys(ui: &Ui, state: &mut DeckUi) -> Asked {
    let pressed = |key: Key| ui.input(|i| i.key_pressed(key));
    if pressed(Key::Escape) {
        page_keys::go(ui, state, false);
        return Asked::default();
    }
    let ctrl = ui.input(|i| i.modifiers.command);
    let opens = enter::fresh(ui) || enter::pressed(ui) == Some(Enter::Open);
    if opens || !ctrl && pressed(Key::Space) {
        let picked = state.projects.page.clone();
        if let Some(line) = picked.and_then(|key| super::find(state, &key)) {
            super::open(&line);
        }
    }
    Asked {
        give_back: false,
        mini: ctrl && pressed(Key::M),
        quick: ctrl && pressed(Key::Comma),
        hide: ui.input(|i| hide_pressed(&i.events)),
    }
}
