use super::*;
use crate::core::app::app;
use crate::core::other_app;

/// The host's entries in the menu of a plugin's icon that is the app's only
/// one start here, above any id a plugin uses.
const MENU_HOST_BASE: u32 = 0x4000;

/// The menu of the app's only tray icon: the plugin's own entries, then
/// what the host's icon has in an app with two. `update` is the tag of a
/// newer version.
pub(super) fn only_icon_menu(own: Vec<MenuItem>, update: Option<&str>) -> Vec<MenuItem> {
    let entry = |id: u32, label: &str| MenuItem::Entry {
        id: MENU_HOST_BASE + id,
        label: label.to_string(),
        checked: false,
    };
    let mut items = own;
    items.push(MenuItem::Separator);
    items.push(entry(MENU_SETTINGS, "Settings\u{2026}"));
    items.push(match update {
        Some(tag) => entry(MENU_UPDATE, &format!("Update to {tag}")),
        None => entry(MENU_CHECK, "Check for updates"),
    });
    items.push(MenuItem::Separator);
    items.push(entry(MENU_QUIT, &app().words("Quit WinCraft")));
    items
}

/// The host's own menu id of a pick in that menu; None for the plugin's.
pub(super) fn host_choice(choice: u32) -> Option<u32> {
    choice.checked_sub(MENU_HOST_BASE)
}

impl Host {
    /// Shows the host's tray icon, unless the app is one plugin whose icon
    /// is the app's. When that plugin did not start, the host's icon is
    /// there after all, or nothing on screen would lead to the app.
    pub(super) fn add_tray(&mut self) {
        if app().only_plugin().is_none_or(|id| !self.plugins.is_on(id)) {
            self.tray.add();
        }
    }

    /// A balloon on the host's tray icon, or on the app's only one.
    pub(super) fn balloon(&mut self, title: &str, text: &str) {
        if self.tray.is_shown() {
            self.tray.balloon(title, text);
        } else {
            own_tray::balloon(title, text);
        }
    }

    /// Shows the balloons the plugin bookkeeping asked for. Clicking one
    /// opens ShortcutManager.
    pub(super) fn show_warnings(&mut self) {
        for text in std::mem::take(&mut self.plugins.warnings) {
            self.balloon_click = BalloonClick::Detector;
            self.balloon(app().name, &text);
        }
    }

    pub(super) fn enable_slot(&mut self, index: usize) {
        self.plugins.enable(index);
        self.show_warnings();
    }

    /// Open palette, Settings, then one primary action per enabled plugin,
    /// then Quit. Everything else lives in the settings window now.
    pub(super) fn menu_items(&self) -> Vec<MenuItem> {
        let entry = |id: u32, label: &str| MenuItem::Entry {
            id,
            label: label.to_string(),
            checked: false,
        };
        let mut items = Vec::new();
        if app().has_palette {
            items.push(entry(MENU_PALETTE, "Open palette"));
        }
        items.push(entry(MENU_SETTINGS, "Settings\u{2026}"));
        if let Some(release) = &self.updates.newer {
            items.push(entry(MENU_UPDATE, &format!("Update to {}", release.tag)));
        }
        items.push(MenuItem::Separator);
        let primary: Vec<MenuItem> = self
            .plugins
            .slots
            .iter()
            .enumerate()
            .filter(|(index, slot)| slot.enabled || self.plugins.has_link(*index))
            .flat_map(|(index, slot)| {
                let base = MENU_PLUGIN_ACTION_BASE + index as u32 * 100;
                if self.plugins.has_link(index) {
                    let link = self
                        .plugins
                        .link_entry(index, None)
                        .zip(self.plugins.open_action(index));
                    return link
                        .map(|(link, open)| entry(base + open, &link.label))
                        .into_iter()
                        .collect::<Vec<_>>();
                }
                let first = slot
                    .plugin
                    .tray_actions()
                    .into_iter()
                    .next()
                    .map(|action| entry(base + action.id, action.label));
                let toggles =
                    slot.plugin
                        .tray_toggles()
                        .into_iter()
                        .map(move |toggle| MenuItem::Entry {
                            id: base + toggle.id,
                            label: toggle.label.to_string(),
                            checked: toggle.on,
                        });
                first.into_iter().chain(toggles).collect()
            })
            .collect();
        if !primary.is_empty() {
            items.extend(primary);
            items.push(MenuItem::Separator);
        }
        items.push(MenuItem::Entry {
            id: MENU_DETAILED_LOG,
            label: "Detailed log".to_string(),
            checked: crate::core::detailed::on(),
        });
        items.push(entry(MENU_QUIT, &app().words("Quit WinCraft")));
        items
    }

    pub(super) fn snapshot(&self) -> UiSnapshot {
        let plugins: Vec<PluginInfo> = (0..self.plugins.slots.len())
            .map(|index| {
                let slot = &self.plugins.slots[index];
                let meta = slot.plugin.metadata();
                let settings = self.plugins.settings_of(meta.id);
                let switched_on = self.plugins.is_switched_on(index);
                let stepped_back = slot.stepped_back.other_runs() && switched_on;
                let link = self.link_line(index);
                let list_off = link.is_some();
                let instead = other_app::alone(meta.id).filter(|_| stepped_back);
                let mut hotkeys = self.plugins.hotkey_infos(index);
                let mut fields = field_infos(slot.plugin.as_ref(), &settings);
                let mut page_action =
                    page_button(slot.plugin.as_ref(), index).filter(|_| !stepped_back);
                if list_off {
                    self.keep_the_link(index, &mut fields, &mut hotkeys);
                    page_action = other_install::offer().map(|offer| {
                        (
                            offer.label().to_string(),
                            CommandId::Host(HostCommand::OpenFleet),
                        )
                    });
                }
                fields.splice(0..0, self.list_switch(index));
                PluginInfo {
                    id: meta.id.to_string(),
                    name: match app().only_plugin() {
                        Some(_) => slot.plugin.page_name().to_string(),
                        None => meta.name.to_string(),
                    },
                    version: meta.version.to_string(),
                    author: meta.author.to_string(),
                    description: link.unwrap_or_else(|| meta.description.to_string()),
                    readme: meta.readme.to_string(),
                    former_name: slot.plugin.former_name().to_string(),
                    category: meta.category.to_string(),
                    icon: meta.icon.map(str::to_string),
                    enabled: slot.enabled,
                    stepped_back,
                    list_off,
                    config_path: config::plugin_path(meta.id),
                    hotkeys,
                    fields,
                    status: if list_off {
                        None
                    } else {
                        instead
                            .map(step_back::line)
                            .or_else(|| slot.plugin.status())
                    },
                    page_action,
                }
            })
            .collect();

        let update = self.update_view();
        let mut commands = self.commands_with(&plugins);
        let shortcuts = self.shortcut_infos(&commands);
        if self.plugins.any_link() {
            // The link has a row of its own, with the list's open key.
            commands.retain(|entry| entry.id != CommandId::Host(HostCommand::OpenFleet));
        }
        UiSnapshot {
            version: app().version.to_string(),
            start_with_windows: self.config.start_with_windows,
            agent_door: self.config.agent_door,
            open_on_main_monitor: self.config.open_on_main_monitor,
            autostart_note: self.autostart_note.clone(),
            theme: self.config.theme,
            mode: self.config.mode,
            palette_hotkey: self.config.palette_hotkey.clone(),
            palette_hotkey_registered: self
                .plugins
                .palette_hotkey
                .map(|(_, ok)| ok)
                .unwrap_or(false),
            config_path: config::config_path(),
            log_path: config::log_path(),
            shortcuts,
            commands,
            plugins,
            search: self.config.search.clone(),
            tips: self.config.tips.clone(),
            palette_spots: self.config.palette_spots.clone(),
            update,
            other_update_hidden: self
                .other_update
                .as_ref()
                .and_then(|other| other.newer.as_ref())
                .is_some_and(|new| update_hidden(&new.tag, &self.config.updates.hidden_other)),
            other_update: self.other_update.clone(),
        }
    }

    /// The plugin that is all of this app, while it is on.
    pub(super) fn only_slot(&mut self) -> Option<&mut PluginSlot> {
        let at = self.plugins.index_of(app().only_plugin()?)?;
        self.plugins.slots.get_mut(at).filter(|slot| slot.enabled)
    }

    /// The palette's search, empty where there is no palette: making its
    /// sources starts to list every app of this PC.
    pub(super) fn search_router(&self) -> Router {
        if !app().has_palette {
            return Router::new(Vec::new(), &BTreeMap::new());
        }
        let mut providers: Vec<(Option<String>, Box<dyn SearchProvider>)> =
            search::providers::built_in()
                .into_iter()
                .map(|provider| (None, provider))
                .collect();
        for slot in &self.plugins.slots {
            let id = slot.plugin.metadata().id;
            for provider in slot.plugin.search_providers() {
                providers.push((Some(id.to_string()), provider));
            }
        }
        let mut router = Router::new(providers, &self.config.search.prefixes);
        router.load_usage(config::data_dir().join("palette_usage.json"));
        router
    }

    /// Every plugin's own windows, for the UI thread, each with its plugin.
    pub(super) fn plugin_windows(&self) -> Vec<(String, Box<dyn PluginWindow>)> {
        self.plugins
            .slots
            .iter()
            .flat_map(|slot| {
                let id = slot.plugin.metadata().id;
                slot.plugin
                    .windows()
                    .into_iter()
                    .map(move |window| (id.to_string(), window))
            })
            .collect()
    }

    /// Every change that can switch a plugin on or off, or change a
    /// shortcut, ends here, so the shortcuts are registered again first.
    pub(super) fn publish(&mut self) {
        self.register_shortcuts();
        self.to_ui
            .send(UiCommand::Snapshot(Box::new(self.snapshot())));
    }

    /// The palette's commands, with the shortcuts the host keeps filled in.
    pub(super) fn commands(&self) -> Vec<PaletteEntry> {
        let plugins: Vec<PluginInfo> = (0..self.plugins.slots.len())
            .map(|index| PluginInfo {
                hotkeys: self.plugins.hotkey_infos(index),
                ..PluginInfo::default()
            })
            .collect();
        self.commands_with(&plugins)
    }

    pub(super) fn commands_with(&self, plugins: &[PluginInfo]) -> Vec<PaletteEntry> {
        let mut entries = self.plugins.palette_entries(plugins);
        announce_update(&mut entries, &self.update_view());
        let list_here = !self.plugins.any_link();
        announce_other(&mut entries, self.other_update.as_ref(), list_here);
        announce_all(
            &mut entries,
            &self.update_view(),
            self.other_update.as_ref(),
        );
        for entry in &mut entries {
            let hotkey = matches!(
                entry.id,
                CommandId::Plugin {
                    kind: ActionKind::Hotkey,
                    ..
                }
            );
            if !hotkey {
                entry.shortcut = self
                    .config
                    .shortcuts
                    .get(&entry.shortcut_id)
                    .and_then(|text| shortcuts::parse(text))
                    .map(|keys| hotkeys::format_shortcut(&keys))
                    .unwrap_or_default();
            }
        }
        entries
    }

    /// The rows of the Hotkeys page: the palette hotkey, then
    /// every command the palette lists.
    pub(super) fn shortcut_infos(&self, commands: &[PaletteEntry]) -> Vec<ShortcutInfo> {
        let palette = ShortcutInfo {
            id: app().key("palette"),
            command: None,
            group: shortcuts::HOST_GROUP.to_string(),
            plugin: None,
            category: String::new(),
            icon: None,
            label: "Open the palette".to_string(),
            description: "Search apps, windows, files and commands".to_string(),
            binding: self.config.palette_hotkey.clone(),
            default_binding: DEFAULT_PALETTE_HOTKEY.to_string(),
            registered: self.plugins.palette_hotkey.is_none_or(|(_, ok)| ok),
            one_press: true,
        };
        let mut infos: Vec<ShortcutInfo> =
            app().has_palette.then_some(palette).into_iter().collect();
        // A command that asks first asks in the palette, so without one it
        // cannot have a shortcut.
        let can_ask = |entry: &&PaletteEntry| app().has_palette || entry.confirm.is_empty();
        for entry in commands.iter().filter(can_ask) {
            let index = match entry.id {
                CommandId::Plugin { index, .. } => Some(index),
                CommandId::Host(HostCommand::TogglePlugin(index)) => Some(index),
                CommandId::Host(_) => None,
            };
            let meta = index
                .and_then(|index| self.plugins.slots.get(index))
                .map(|slot| slot.plugin.metadata());
            let category = meta
                .as_ref()
                .map(|meta| meta.category.to_string())
                .unwrap_or_default();
            let icon = meta.and_then(|meta| meta.icon).map(str::to_string);
            let (default_binding, registered) = match entry.id {
                CommandId::Plugin {
                    index,
                    kind: ActionKind::Hotkey,
                    action,
                } => {
                    let name = self.plugins.action_name(index, action);
                    self.plugins
                        .hotkey_infos(index)
                        .into_iter()
                        .find(|info| info.action == name)
                        .map_or((String::new(), true), |info| {
                            (info.default_binding, info.registered)
                        })
                }
                _ => {
                    let first = shortcuts::parse(&entry.shortcut).map(|keys| keys.first);
                    let ok = first.is_none_or(|first| {
                        self.shortcut_keys
                            .iter()
                            .find(|(_, press, _)| hotkeys::same(press.hotkey, first))
                            .is_none_or(|(_, _, ok)| *ok)
                    });
                    (String::new(), ok)
                }
            };
            infos.push(ShortcutInfo {
                id: entry.shortcut_id.clone(),
                command: Some(entry.id),
                group: entry.group.clone(),
                plugin: entry.plugin.clone(),
                category,
                icon,
                label: entry.label.clone(),
                description: entry.subtitle.clone().unwrap_or_default(),
                binding: entry.shortcut.clone(),
                default_binding,
                registered,
                one_press: false,
            });
        }
        infos
    }
}

/// A known newer release puts a badge on "Update WinCraft", for when it is
/// typed. Under an empty box the palette pins its own "Update ready" row
/// instead, so the command stays found by typing only. A copy that cannot
/// update itself keeps the plain entry.
pub(super) fn announce_update(entries: &mut [PaletteEntry], update: &UpdateView) {
    let (Some(release), None) = (&update.available, &update.blocked) else {
        return;
    };
    let version = release.tag.trim_start_matches('v');
    for entry in entries {
        if entry.id == CommandId::Host(HostCommand::UpdateWinCraft) {
            entry.badge = Some(format!("{version} available"));
            entry.subtitle = Some(format!("Installs {app} {version} now", app = app().name));
        }
    }
}

/// "Update Fleet": only while Fleet is installed, with a badge when Fleet's
/// own check found a newer version. "Open the Fleet app" is "Install the
/// Fleet app" until then.
pub(super) fn announce_other(
    entries: &mut Vec<PaletteEntry>,
    other: Option<&OtherUpdate>,
    list_here: bool,
) {
    let offer = if other.is_some() {
        Offer::Open
    } else {
        Offer::Install
    };
    let open = CommandId::Host(HostCommand::OpenFleet);
    for entry in entries.iter_mut().filter(|entry| entry.id == open) {
        entry.label = offer.label().to_string();
        entry.subtitle = Some(offer.hint(list_here).to_string());
    }
    let command = CommandId::Host(HostCommand::UpdateFleet);
    let Some(other) = other else {
        entries.retain(|entry| entry.id != command);
        return;
    };
    let Some(new) = &other.newer else {
        return;
    };
    let version = new.tag.trim_start_matches('v');
    for entry in entries.iter_mut().filter(|entry| entry.id == command) {
        entry.badge = Some(format!("{version} available"));
        entry.subtitle = Some(format!("Installs {} {version} now", other.name));
    }
}

/// "Update all": only while Fleet is installed and this WinCraft can update
/// itself, with what is known to be new.
pub(super) fn announce_all(
    entries: &mut Vec<PaletteEntry>,
    update: &UpdateView,
    other: Option<&OtherUpdate>,
) {
    let command = CommandId::Host(HostCommand::UpdateAll);
    let Some(other) = other.filter(|_| update.blocked.is_none()) else {
        entries.retain(|entry| entry.id != command);
        return;
    };
    let new = [
        (app().name, update.available.as_ref().map(|new| &new.tag)),
        (other.name, other.newer.as_ref().map(|new| &new.tag)),
    ];
    let new: Vec<String> = new
        .iter()
        .filter_map(|(name, tag)| {
            Some(format!(
                "{name} {}",
                update_notice::plain_version(tag.as_ref()?)
            ))
        })
        .collect();
    if new.is_empty() {
        return;
    }
    for entry in entries.iter_mut().filter(|entry| entry.id == command) {
        entry.badge = Some(format!("{} available", new.len()));
        entry.subtitle = Some(format!("Installs {} now", new.join(" and ")));
    }
}

/// Whether Ctrl+Del hid the release `tag` from the palette: `hidden` is the
/// tag hidden then, and only a newer tag shows again.
pub(super) fn update_hidden(tag: &str, hidden: &str) -> bool {
    !hidden.is_empty() && !github::is_newer(tag, hidden)
}

pub(super) fn field_infos(plugin: &dyn WinCraftPlugin, settings: &Value) -> Vec<FieldInfo> {
    let fixed = plugin.settings_fields().into_iter().map(|field| FieldInfo {
        key: field.key.to_string(),
        label: field.label.to_string(),
        help: app().words(field.help).into_owned(),
        kind: field.kind,
        value: settings.get(field.key).cloned().unwrap_or(Value::Null),
        group: plugin.settings_group(field.key).map(str::to_string),
        sketches: plugin.choice_sketches(field.key),
        greyed: plugin.field_greyed(field.key, settings),
    });
    let dynamic = plugin.dynamic_fields().into_iter().map(|field| FieldInfo {
        group: plugin.settings_group(&field.key).map(str::to_string),
        key: field.key,
        label: field.label,
        help: field.help,
        kind: field.kind,
        value: field.value,
        sketches: &[],
        greyed: false,
    });
    fixed.chain(dynamic).collect()
}

/// The button under a plugin's status line: one of its hotkey actions, or
/// failing that one of its palette commands.
pub(super) fn page_button(
    plugin: &dyn WinCraftPlugin,
    index: usize,
) -> Option<(String, CommandId)> {
    let action = plugin.page_action()?;
    let hotkey = plugin
        .hotkey_actions()
        .into_iter()
        .find(|hotkey| hotkey.id == action)
        .map(|hotkey| (hotkey.label, ActionKind::Hotkey));
    let found = hotkey.or_else(|| {
        plugin
            .palette_commands()
            .into_iter()
            .find(|command| command.id == action)
            .map(|command| (command.label, ActionKind::Palette))
    });
    found.map(|(label, kind)| {
        (
            label.to_string(),
            CommandId::Plugin {
                index,
                kind,
                action,
            },
        )
    })
}
