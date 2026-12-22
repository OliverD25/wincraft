//! The line over a plugin's page that stays while the page scrolls: the way
//! back, the page's own search box, and who runs the plugin when our other
//! app does. The box leaves only the settings and hotkeys that match, still
//! under their headings and still working. Ctrl+F goes to it, Enter goes on
//! to the first match, Esc shows the whole page again.

use std::collections::HashSet;

use egui::{vec2, Id, Key, Modifiers, Ui};

use crate::core::settings_index;
use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::PluginInfo;
use crate::ui::widgets::{row_flash, search_box, text};

/// The box beside the way back; on a page without one it is as wide.
const WIDTH: f32 = 320.0;

#[derive(Default)]
pub struct PluginSearch {
    /// The plugin the words are for: another page starts with an empty box.
    plugin: String,
    pub query: String,
}

impl PluginSearch {
    /// Opens a page with words in the box already: the picture scenes.
    pub fn preset(&mut self, plugin: &str, query: &str) {
        self.plugin = plugin.to_string();
        self.query = query.to_string();
    }
}

fn box_id() -> Id {
    Id::new("wincraft-plugin-search")
}

/// The rows of this plugin's page that match, best first, by the anchor the
/// page draws them with; None while the box is empty. Rows that match only
/// by scattered letters count when nothing else does, so a typing mistake
/// still finds something.
pub fn matches(plugin: &PluginInfo, query: &str) -> Option<Vec<String>> {
    if query.trim().is_empty() {
        return None;
    }
    let mut entries = settings_index::of_plugin(plugin);
    for entry in &mut entries {
        // Every row here is this plugin's, so its name says nothing.
        entry.owner.clear();
        entry.also.clear();
    }
    let hits = settings_index::find(&entries, query);
    let any_strong = hits.iter().any(|hit| hit.strong);
    let mut seen = HashSet::new();
    Some(
        hits.iter()
            .filter(|hit| hit.strong || !any_strong)
            .map(|hit| hit.entry.anchor.clone())
            .filter(|anchor| seen.insert(anchor.clone()))
            .collect(),
    )
}

/// Draws the line and gives back whether the way back was clicked.
/// `keyboard` is off while a dialog over the page has the keys.
pub fn bar(
    ui: &mut Ui,
    plugin: &PluginInfo,
    search: &mut PluginSearch,
    back: bool,
    keyboard: bool,
) -> bool {
    if search.plugin != plugin.id {
        search.preset(&plugin.id, "");
    }
    if keyboard {
        keys(ui, plugin, search);
    }

    let mut left = false;
    ui.horizontal(|ui| {
        if back {
            left = text::link(ui, "\u{2039} All plugins").clicked();
        }
        let width = ui.available_width().min(WIDTH);
        let layout = if back {
            egui::Layout::right_to_left(egui::Align::Center)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        };
        ui.with_layout(layout, |ui| {
            let placeholder = format!("Search {} settings", plugin.name);
            search_box::search_box(ui, box_id(), &mut search.query, &placeholder, width);
        });
    });
    if plugin.stepped_back {
        if let Some(status) = &plugin.status {
            ui.add_space(12.0);
            callout(ui, status);
        }
    }
    ui.add_space(12.0);
    left
}

fn keys(ui: &Ui, plugin: &PluginInfo, search: &mut PluginSearch) {
    let ctx = ui.ctx();
    let take = |modifiers, key| ctx.input_mut(|input| input.consume_key(modifiers, key));
    if take(Modifiers::COMMAND, Key::F) {
        ctx.memory_mut(|memory| memory.request_focus(box_id()));
    }
    if search.query.is_empty() {
        return;
    }
    // egui takes the focus away on Esc before this runs, so the box is not
    // asked for it. An open list closes on Esc and leaves the words.
    if !egui::Popup::is_any_open(ctx) && take(Modifiers::NONE, Key::Escape) {
        search.query.clear();
    }
    let focused = ctx.memory(|memory| memory.has_focus(box_id()));
    if focused && take(Modifiers::NONE, Key::Enter) {
        if let Some(first) = matches(plugin, &search.query).and_then(|found| found.first().cloned())
        {
            row_flash::point_at(ctx, &first);
        }
    }
}

/// A sentence that must not be missed: accent tint, accent line at the left.
fn callout(ui: &mut Ui, words: &str) {
    let tokens = Tokens::get(ui.ctx());
    let shown = egui::Frame::NONE
        .fill(tokens.accent_tint)
        .corner_radius(tokens.radius_row)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let job = text::job(words, theme::regular(14.0), tokens.text_primary, Some(20.0));
            text::wrapped(ui, job);
        });
    let rect = shown.response.rect;
    ui.painter().rect_filled(
        egui::Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
        tokens.radius_row,
        tokens.accent,
    );
}

#[cfg(test)]
mod tests;
