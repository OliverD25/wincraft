use std::sync::Arc;

use crate::core::app::app;
use crate::core::theme::Tokens;
use crate::core::traits::FieldKind;
use crate::core::ui_bridge::{HostChannel, HostRequest, HotkeyInfo, PluginInfo, UiSnapshot};
use crate::ui::settings::catalog::{self, count_in_words, Activation, Card};
use crate::ui::settings::search::NO_MATCH;
use crate::ui::settings::{self as page, plugin_search, SettingsState};
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::empty_state::empty_state;
use crate::ui::widgets::hotkey_dialog::{self, Target};
use crate::ui::widgets::row::{settings_row, RowText};
use crate::ui::widgets::{field, text, toggle};

pub fn show(
    ui: &mut egui::Ui,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
) {
    let open = match app().only_plugin() {
        Some(id) => Some(id.to_string()),
        None => state.open_plugin.clone(),
    };
    let Some(id) = open else {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| list(ui, snapshot, state, to_host));
        return;
    };
    let Some(plugin) = snapshot.plugins.iter().find(|plugin| plugin.id == id) else {
        state.open_plugin = None;
        return;
    };
    let back = app().only_plugin().is_none();
    let keyboard = state.hotkey_dialog.is_none();
    if plugin_search::bar(ui, plugin, &mut state.plugin_search, back, keyboard) {
        state.open_plugin = None;
        state.close_hotkey();
        return;
    }
    let found = plugin_search::matches(plugin, &state.plugin_search.query);
    // A scroll place of its own for the matches, so clearing the box comes
    // back to where the page was.
    egui::ScrollArea::vertical()
        .id_salt(("plugin-page", found.is_some()))
        .auto_shrink([false, false])
        .show(ui, |ui| match found {
            Some(found) => matching(ui, plugin, &found, snapshot, state, to_host),
            None => detail(ui, plugin, snapshot, state, to_host),
        });
}

/// The page while its search box has text: only the rows that match.
fn matching(
    ui: &mut egui::Ui,
    plugin: &PluginInfo,
    found: &[String],
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
) {
    let tokens = Tokens::get(ui.ctx());
    let total = plugin.fields.len() + plugin.hotkeys.len();
    if found.is_empty() {
        empty_state(ui, NO_MATCH, "Try other words, or press Esc to see all.");
        return;
    }
    let count = format!("{} of {total} settings and hotkeys", found.len());
    text::secondary(ui, &count, tokens.text_secondary);
    let shown = |anchor: &str| found.iter().any(|one| one == anchor);
    fields(ui, plugin, to_host, shown);
    hotkeys(ui, plugin, snapshot, state, to_host, shown);
}

fn meta(version: &str, author: &str) -> String {
    format!("{version} \u{00B7} {author}")
}

fn list(
    ui: &mut egui::Ui,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
) {
    let description = format!(
        "{} installed. Click a plugin for its settings, hotkeys and files.",
        count_in_words(snapshot.plugins.len())
    );
    catalog::page_title(ui, "Plugins", &description, |_| {});
    ui.add_space(20.0);

    if snapshot.plugins.is_empty() {
        empty_state(
            ui,
            "No plugins installed",
            "Open the Plugin Store to add one.",
        );
        return;
    }

    let cards: Vec<Card> = snapshot.plugins.iter().map(Card::from_plugin).collect();
    catalog::toolbar(
        ui,
        &mut state.plugins_view,
        &cards,
        "Search installed plugins",
        false,
    );
    let order = catalog::visible(&cards, &state.plugins_view);
    if order.is_empty() {
        empty_state(ui, "No plugin matches", "Try other words, or choose All.");
        return;
    }

    let picked = catalog::tiles(ui, &cards, &order, |ui, card| {
        let Some(plugin) = snapshot.plugins.iter().find(|plugin| plugin.id == card.id) else {
            return;
        };
        let mut enabled = plugin.switched_on();
        if toggle::toggle(ui, &mut enabled).changed() {
            to_host.send(HostRequest::SetPluginEnabled {
                id: plugin.id.clone(),
                enabled,
            });
        }
    });
    let Some(picked) = picked else {
        return;
    };
    let plugin = &snapshot.plugins[picked.card];
    match picked.how {
        Activation::Open => state.open_plugin = Some(plugin.id.clone()),
        Activation::Toggle => to_host.send(HostRequest::SetPluginEnabled {
            id: plugin.id.clone(),
            enabled: !plugin.switched_on(),
        }),
    }
}

fn detail(
    ui: &mut egui::Ui,
    plugin: &PluginInfo,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
) {
    let tokens = Tokens::get(ui.ctx());
    // The plugin that is the whole app has no list to go back to, no switch
    // and nothing to say about itself as a plugin.
    let alone = app().only_plugin().is_some();
    if alone {
        page::page_header(ui, &plugin.name, None, &plugin.description, |_| {});
    } else {
        let meta = meta(&plugin.version, &plugin.author);
        page::page_header(ui, &plugin.name, Some(&meta), &plugin.description, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let mut enabled = plugin.switched_on();
            if toggle::toggle(ui, &mut enabled).changed() {
                to_host.send(HostRequest::SetPluginEnabled {
                    id: plugin.id.clone(),
                    enabled,
                });
            }
            text::secondary(ui, "Enabled", tokens.text_secondary);
        });
    }
    // Stepped back, the line over the page says it.
    if let Some(status) = plugin.status.as_ref().filter(|_| !plugin.stepped_back) {
        text::secondary(ui, status, tokens.text_secondary);
        ui.add_space(8.0);
    }
    if let Some((label, command)) = &plugin.page_action {
        if button::button(ui, label, Kind::Secondary).clicked() {
            to_host.send(HostRequest::RunCommand(*command));
        }
        ui.add_space(8.0);
    }

    fields(ui, plugin, to_host, |_| true);
    hotkeys(ui, plugin, snapshot, state, to_host, |_| true);

    page::section_header(ui, "Files");
    ui.spacing_mut().item_spacing.y = 0.0;
    let file = format!("{}.json", plugin.id);
    let (label, file) = if alone {
        ("Settings of this page", file)
    } else {
        ("Plugin settings", format!("plugins\\{file}"))
    };
    settings_row(ui, "files", RowText::new(label), false, |ui| {
        text::mono(ui, &file, 12.0, tokens.text_secondary);
        if button::button(ui, "Open file", Kind::Secondary).clicked() {
            to_host.send(HostRequest::OpenPath(plugin.config_path.clone()));
        }
        if button::button(ui, "Reset to defaults", Kind::Danger).clicked() {
            to_host.send(HostRequest::ResetPlugin(plugin.id.clone()));
        }
    });

    if alone {
        return;
    }
    ui.add_space(20.0);
    text::group_header(ui, "About this plugin");
    ui.add_space(8.0);
    state.readme.boxed(ui, &plugin.readme);
}

/// The declared settings that `shown` keeps, each under its heading.
fn fields(
    ui: &mut egui::Ui,
    plugin: &PluginInfo,
    to_host: &Arc<HostChannel>,
    shown: impl Fn(&str) -> bool,
) {
    let mut group = None;
    let mut drawn = None;
    for info in &plugin.fields {
        // A field without a group stays under the heading before it.
        group = info.group.as_deref().or(group);
        if !shown(&info.key) {
            continue;
        }
        if drawn.is_none() {
            page::section_header(ui, "Settings");
        }
        if drawn != Some(group) {
            if let Some(group) = group {
                page::section_header(ui, group);
            }
            drawn = Some(group);
            ui.spacing_mut().item_spacing.y = 0.0;
        }
        if let Some(value) = field::show(ui, info) {
            to_host.send(match info.kind {
                FieldKind::Button(_) => HostRequest::PressButton {
                    plugin: plugin.id.clone(),
                    key: info.key.clone(),
                },
                _ => HostRequest::SetSetting {
                    plugin: plugin.id.clone(),
                    key: info.key.clone(),
                    value,
                },
            });
        }
    }
}

fn hotkeys(
    ui: &mut egui::Ui,
    plugin: &PluginInfo,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
    shown: impl Fn(&str) -> bool,
) {
    let mut first = true;
    for info in &plugin.hotkeys {
        if !shown(&hotkey_id(plugin, info)) {
            continue;
        }
        if std::mem::take(&mut first) {
            page::section_header(ui, "Hotkeys");
            ui.spacing_mut().item_spacing.y = 0.0;
        }
        hotkey_row(ui, plugin, info, snapshot, state, to_host);
    }
}

/// The id the host gives this action on the Hotkeys page.
fn hotkey_id(plugin: &PluginInfo, info: &HotkeyInfo) -> String {
    format!("{}.{}", plugin.id, info.action)
}

fn hotkey_row(
    ui: &mut egui::Ui,
    plugin: &PluginInfo,
    info: &HotkeyInfo,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    to_host: &Arc<HostChannel>,
) {
    let tokens = Tokens::get(ui.ctx());
    let id = hotkey_id(plugin, info);
    let (status, colour) = if info.binding.trim().is_empty() {
        ("", tokens.text_secondary)
    } else if plugin.stepped_back {
        ("not used now", tokens.text_secondary)
    } else if info.registered {
        ("registered", tokens.success)
    } else {
        ("taken by another app", tokens.warning)
    };

    let mut change = false;
    settings_row(ui, &id, RowText::new(&info.label), false, |ui| {
        change = hotkey_dialog::trigger(ui, &info.binding).clicked();
        if !status.is_empty() {
            text::secondary(ui, status, colour);
        }
        let is_default = info.binding == info.default_binding;
        let reset = ui.add_enabled_ui(!is_default, |ui| {
            button::button(ui, "Reset", Kind::Secondary)
        });
        if reset.inner.clicked() {
            to_host.send(HostRequest::SetHotkey {
                plugin: plugin.id.clone(),
                action: info.action.clone(),
                binding: info.default_binding.clone(),
            });
        }
    });
    if change {
        let target = Target::find(&snapshot.shortcuts, &id).unwrap_or(Target {
            id,
            label: info.label.clone(),
            chords: true,
            removable: true,
        });
        state.open_hotkey(target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::ThemeChoice;
    use crate::core::theme;

    fn plugin(id: &str, name: &str, category: &str, enabled: bool) -> PluginInfo {
        PluginInfo {
            id: id.to_string(),
            name: name.to_string(),
            version: "1.0.0".to_string(),
            author: "community".to_string(),
            description: "A plugin with a description long enough to need more than one line in a tile, and then some more words so that it runs past the third line and gets cut."
                .to_string(),
            readme: String::new(),
            former_name: String::new(),
            category: category.to_string(),
            icon: None,
            enabled,
            stepped_back: false,
            list_off: false,
            config_path: Default::default(),
            hotkeys: Vec::new(),
            fields: Vec::new(),
            status: None,
            page_action: None,
        }
    }

    #[test]
    fn the_plugins_page_draws_its_grid_and_search_without_sending_anything() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(
            &ctx,
            crate::core::config::ThemeName::Classic,
            ThemeChoice::Dark,
        );
        let bridge = crate::core::ui_bridge::create();
        let snapshot = UiSnapshot {
            plugins: vec![
                plugin("a", "Alpha", "Windows", true),
                plugin("b", "Beta", "Input", false),
                plugin("c", "Gamma", "", true),
            ],
            ..UiSnapshot::default()
        };
        let mut state = SettingsState::default();
        for query in ["", "beta", "zzz"] {
            state.plugins_view.query = query.to_string();
            for _ in 0..3 {
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    list(ui, &snapshot, &mut state, &bridge.to_host);
                });
                output.textures_delta.clear();
            }
        }
        assert!(bridge.host_rx.try_recv().is_err(), "drawing sends nothing");
        assert_eq!(state.open_plugin, None);
    }
}
