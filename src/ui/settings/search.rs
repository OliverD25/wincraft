//! The search box at the top of the Settings side menu and the results
//! list it shows in place of the page while it has text. Every setting of
//! every page and plugin is found from one index (`core::settings_index`).
//! Up and Down pick a result, Enter opens it, Esc clears the box and shows
//! the page again.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Galley, Id, Key, Modifiers, Sense, Ui};

use crate::core::settings_index::{self, Entry, Place};
use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::{Page, UiSnapshot};
use crate::ui::settings::{self as page, SettingsState};
use crate::ui::widgets::empty_state::empty_state;
use crate::ui::widgets::{row, row_flash, search_box, text};

pub const PLACEHOLDER: &str = "Search settings";
/// The narrow side menu has room for one word.
const PLACEHOLDER_NARROW: &str = "Search";
pub const NO_MATCH: &str = "No setting matches";
const MOST: usize = 100;
const ROW_SIDE: f32 = 12.0;

#[derive(Default)]
pub struct Search {
    pub query: String,
    selected: usize,
    /// The picked result moved by a key: the list scrolls to it once.
    scroll: bool,
    /// An entry id to open on the next frame: the palette's settings rows.
    pending: Option<String>,
}

impl Search {
    pub fn active(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// Opens Settings at this entry (`settings_index::Entry::id`) on the
    /// next frame, when the snapshot and the window are at hand.
    pub fn open_later(&mut self, id: &str) {
        self.pending = Some(id.to_string());
    }
}

fn box_id() -> Id {
    Id::new("wincraft-settings-search")
}

fn entries(snapshot: &UiSnapshot) -> Vec<Entry> {
    settings_index::build(&snapshot.plugins, &snapshot.shortcuts)
}

/// Pages with a search box of their own keep Ctrl+F for it, as the box
/// there says; everywhere else Ctrl+F goes to the Settings search.
fn page_has_own_search(state: &SettingsState) -> bool {
    match state.page {
        Page::Plugins => true,
        Page::Store => state.store.browsing(),
        Page::Shortcuts => true,
        _ => false,
    }
}

/// The box in the side menu, with its keys. Runs before the page is drawn,
/// so it takes Ctrl+F, the arrows, Enter and Esc first while it has text.
pub fn nav(ui: &mut Ui, snapshot: &UiSnapshot, state: &mut SettingsState, narrow: bool) {
    let ctx = ui.ctx().clone();
    open_pending(&ctx, snapshot, state);
    let dialog = state.hotkey_dialog.is_some();
    let focused = ctx.memory(|memory| memory.has_focus(box_id()));

    let ctrl_f = !dialog
        && (state.search.active() || !page_has_own_search(state))
        && ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F));
    if ctrl_f {
        ctx.memory_mut(|memory| memory.request_focus(box_id()));
    }

    let search = &mut state.search;
    let mut open = None;
    if search.active() && !dialog {
        let found = settings_index::find(&entries(snapshot), &search.query).len();
        let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        if take(Key::ArrowDown) && found > 0 {
            search.selected = (search.selected + 1).min(found - 1);
            search.scroll = true;
        }
        if take(Key::ArrowUp) {
            search.selected = search.selected.saturating_sub(1);
            search.scroll = true;
        }
        if take(Key::Enter) {
            open = Some(search.selected);
        }
        if take(Key::Escape) {
            search.query.clear();
            search.selected = 0;
            if focused {
                ctx.memory_mut(|memory| memory.surrender_focus(box_id()));
            }
        }
    }

    let placeholder = if narrow {
        PLACEHOLDER_NARROW
    } else {
        PLACEHOLDER
    };
    let before = search.query.clone();
    let width = ui.available_width();
    search_box::search_box_plain(ui, box_id(), &mut search.query, placeholder, width);
    if search.query != before {
        search.selected = 0;
        row_flash::clear(&ctx);
    }

    if let Some(at) = open {
        let all = entries(snapshot);
        let entry = settings_index::find(&all, &state.search.query)
            .get(at)
            .map(|hit| hit.entry.clone());
        if let Some(entry) = entry {
            go_to(&ctx, state, &entry);
        }
    }
}

/// Drawn in place of the page while the box has text.
pub fn results(ui: &mut Ui, snapshot: &UiSnapshot, state: &mut SettingsState) {
    let all = entries(snapshot);
    let hits = settings_index::find(&all, &state.search.query);
    let description = match hits.len() {
        0 => String::new(),
        1 => "1 setting matches. Up and Down pick one, Enter opens it, Esc goes back.".to_string(),
        n => format!("{n} settings match. Up and Down pick one, Enter opens it, Esc goes back."),
    };
    page::page_header(ui, "Search results", None, &description, |_| {});
    ui.add_space(16.0);
    if hits.is_empty() {
        empty_state(ui, NO_MATCH, "Try other words, or press Esc to go back.");
        return;
    }
    let selected = state.search.selected.min(hits.len() - 1);
    let scroll = std::mem::take(&mut state.search.scroll);
    let mut clicked = None;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (index, hit) in hits.iter().take(MOST).enumerate() {
                let response = result_row(ui, hit.entry, index == selected);
                if index == selected && scroll {
                    response.scroll_to_me(None);
                }
                if response.clicked() {
                    clicked = Some(hit.entry.clone());
                }
            }
        });
    if let Some(entry) = clicked {
        go_to(ui.ctx(), state, &entry);
    }
}

/// One result: the name, where it is at the right, and the help text in
/// grey below, each on one line cut with "…".
fn result_row(ui: &mut Ui, entry: &Entry, selected: bool) -> egui::Response {
    let tokens = Tokens::get(ui.ctx());
    let height = if entry.help.is_empty() { 40.0 } else { 58.0 };
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    if selected {
        row::paint_selection(ui, rect);
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, tokens.radius_row, tokens.hover_bg);
    }
    let inner = rect.shrink2(vec2(ROW_SIDE, 0.0));
    let painter = ui.painter();
    let at = one_line(
        ui,
        &entry.at,
        theme::regular(12.0),
        tokens.text_secondary,
        inner.width() * 0.4,
    );
    let label_width = inner.width() - at.size().x - 16.0;
    let label = one_line(
        ui,
        &entry.label,
        theme::regular(14.0),
        tokens.text_primary,
        label_width,
    );
    let top = if entry.help.is_empty() {
        inner.center().y - label.size().y / 2.0
    } else {
        inner.top() + 9.0
    };
    let label_size = label.size();
    painter.galley(pos2(inner.left(), top), label, tokens.text_primary);
    let at_size = at.size();
    painter.galley(
        pos2(
            inner.right() - at_size.x,
            top + (label_size.y - at_size.y) / 2.0,
        ),
        at,
        tokens.text_secondary,
    );
    if !entry.help.is_empty() {
        let help = one_line(
            ui,
            &entry.help,
            theme::regular(12.0),
            tokens.text_secondary,
            inner.width(),
        );
        painter.galley(
            pos2(inner.left(), top + label_size.y + 4.0),
            help,
            tokens.text_secondary,
        );
    }
    response
}

fn one_line(
    ui: &Ui,
    words: &str,
    font: egui::FontId,
    colour: egui::Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job: LayoutJob = text::job(words, font, colour, None);
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    ui.painter().layout_job(job)
}

/// Shows the entry's page, then marks and focuses its row there. The box
/// empties, so the page is what shows.
pub fn go_to(ctx: &egui::Context, state: &mut SettingsState, entry: &Entry) {
    state.search.query.clear();
    state.search.selected = 0;
    // The row must be on its page, whatever that page was searched for.
    state.plugin_search = Default::default();
    state.close_hotkey();
    ctx.memory_mut(|memory| memory.surrender_focus(box_id()));
    match &entry.place {
        Place::Page(page) => {
            state.page = *page;
            state.open_plugin = None;
            row_flash::point_at(ctx, &entry.anchor);
        }
        Place::Plugin(id) => {
            state.page = Page::Plugins;
            state.open_plugin = Some(id.clone());
            row_flash::point_at(ctx, &entry.anchor);
        }
        Place::Hotkeys => {
            // The Hotkeys page has its own way to show one command: its list
            // filtered to the name, with the row picked and the keyboard on it.
            state.page = Page::Shortcuts;
            state.open_plugin = None;
            state.shortcuts.open_at(&entry.anchor, &entry.label);
            row_flash::clear(ctx);
        }
    }
}

fn open_pending(ctx: &egui::Context, snapshot: &UiSnapshot, state: &mut SettingsState) {
    let Some(id) = state.search.pending.take() else {
        return;
    };
    if let Some(entry) = entries(snapshot).into_iter().find(|entry| entry.id() == id) {
        go_to(ctx, state, &entry);
    }
}

#[cfg(test)]
mod tests;
