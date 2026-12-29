use super::agent::PageParts;
use super::*;
use crate::core::app::app;

/// An action's default keys as config text; empty for an action that
/// starts without keys.
pub(super) fn default_text(default: Hotkey) -> String {
    if default.is_none() {
        String::new()
    } else {
        hotkeys::format(default)
    }
}

/// Global hotkeys, behind a trait so the bookkeeping runs in tests with a
/// fake that never registers anything with Windows.
pub(super) trait Registrar {
    /// False when the keys are taken, by another app or by WinCraft itself.
    fn register(&mut self, id: i32, hotkey: Hotkey) -> bool;
    fn unregister(&mut self, id: i32);
}

/// The hotkeys of the host window.
pub(super) struct WindowHotkeys(pub(super) HWND);

impl Registrar for WindowHotkeys {
    fn register(&mut self, id: i32, hotkey: Hotkey) -> bool {
        unsafe { RegisterHotKey(self.0, id, hotkey.modifiers, hotkey.vk) != 0 }
    }

    fn unregister(&mut self, id: i32) {
        unsafe { UnregisterHotKey(self.0, id) };
    }
}

/// The plugins and their hotkeys: which plugins run, what each one's
/// settings file says, and which global hotkeys are registered. Kept apart
/// from the tray and the UI, so it runs in tests with fake plugins and a
/// fake registrar.
pub(super) struct PluginSet {
    /// The host window, which plugins get in their `HostContext`.
    pub(super) hwnd: HWND,
    pub(super) slots: Vec<PluginSlot>,
    pub(super) configs: BTreeMap<String, PluginConfig>,
    pub(super) keys: Box<dyn Registrar>,
    pub(super) next_hotkey_id: i32,
    pub(super) palette_hotkey: Option<(Hotkey, bool)>,
    /// The folder of config.json and the plugin files.
    pub(super) data: PathBuf,
    /// Balloons for the host to show; a click on one opens ShortcutManager.
    pub(super) warnings: Vec<String>,
    /// The other app of ours may still hold keys at the start: no balloon
    /// for a taken one until `try_keys_again` gave up.
    pub(super) taken_quietly: bool,
}

impl PluginSet {
    pub(super) fn new(
        hwnd: HWND,
        plugins: Vec<Box<dyn WinCraftPlugin>>,
        keys: Box<dyn Registrar>,
        data: PathBuf,
    ) -> Self {
        Self {
            hwnd,
            slots: plugins
                .into_iter()
                .map(|plugin| PluginSlot {
                    plugin,
                    enabled: false,
                    stepped_back: SteppedBack::No,
                    registered: Vec::new(),
                })
                .collect(),
            configs: BTreeMap::new(),
            keys,
            next_hotkey_id: 1,
            palette_hotkey: None,
            data,
            warnings: Vec::new(),
            taken_quietly: false,
        }
    }

    pub(super) fn load_configs(&mut self) {
        for index in 0..self.slots.len() {
            self.load_config(index);
        }
    }

    pub(super) fn load_config(&mut self, index: usize) {
        let slot = &self.slots[index];
        let meta = slot.plugin.metadata();
        let mut plugin = PluginConfig::load_in(&self.data, meta.id);
        if let Some(from) = slot.plugin.split_from() {
            let first_start = !PluginConfig::exists_in(&self.data, meta.id);
            if first_start && PluginConfig::exists_in(&self.data, from) {
                let mut old = self
                    .configs
                    .get(from)
                    .cloned()
                    .unwrap_or_else(|| PluginConfig::load_in(&self.data, from));
                if slot.plugin.take_over(&mut old, &mut plugin) {
                    log::info!(
                        "{}: took over its settings from {from}; it starts {}",
                        meta.id,
                        if plugin.enabled { "on" } else { "off" }
                    );
                    if let Err(err) = old.save_in(&self.data, from) {
                        log::error!("{err}");
                    }
                    if self.configs.contains_key(from) {
                        self.configs.insert(from.to_string(), old);
                    }
                }
            }
        }
        self.fill_in(index, &mut plugin);
        self.configs.insert(meta.id.to_string(), plugin);
        self.save(meta.id);
    }

    /// Adds what the plugin's file does not say, and brings old values up
    /// to date.
    fn fill_in(&self, index: usize, config: &mut PluginConfig) {
        let plugin = &self.slots[index].plugin;
        let defaults: Vec<(&str, String)> = plugin
            .hotkey_actions()
            .iter()
            .map(|action| (action.name, default_text(action.default)))
            .collect();
        config.merge_defaults(&defaults, &plugin.default_settings());
        plugin.migrate_hotkeys(&mut config.hotkeys, &mut config.settings);
        plugin.migrate_settings(&mut config.settings);
    }

    /// What `reset` leaves in the plugin's file.
    pub(super) fn defaults_of(&self, index: usize) -> PluginConfig {
        let mut config = PluginConfig::default();
        self.fill_in(index, &mut config);
        config
    }

    /// Writes these settings and hotkeys into the plugin's file and goes on
    /// with them; None takes the key out.
    pub(super) fn put_config_back(&mut self, id: &str, was: &PageParts) {
        let config = self.config_mut(id);
        if let Some(settings) = config.settings.as_object_mut() {
            for (key, value) in &was.settings {
                match value {
                    Some(value) => settings.insert(key.clone(), value.clone()),
                    None => settings.remove(key),
                };
            }
        }
        for (action, keys) in &was.hotkeys {
            match keys {
                Some(keys) => config.hotkeys.insert(action.clone(), keys.clone()),
                None => config.hotkeys.remove(action),
            };
        }
        self.save(id);
        self.take_replaced_file(id);
        log::info!("{id}: the settings from before the reset are back");
    }

    /// The plugins to start: those their file has on, and any without one.
    /// The plugin that is the whole app is always one of them.
    pub(super) fn wanted(&self) -> Vec<usize> {
        (0..self.slots.len())
            .filter(|index| {
                let id = self.slots[*index].plugin.metadata().id;
                app().only_plugin() == Some(id)
                    || self
                        .configs
                        .get(id)
                        .map(|plugin| plugin.enabled)
                        .unwrap_or(true)
            })
            .collect()
    }

    pub(super) fn register_palette(&mut self, text: &str) {
        let hotkey = match hotkeys::parse(text) {
            Ok(hotkey) => hotkey,
            Err(err) => {
                log::warn!("palette_hotkey \"{text}\": {err}; using {DEFAULT_PALETTE_HOTKEY}");
                hotkeys::parse(DEFAULT_PALETTE_HOTKEY).expect("the built-in default parses")
            }
        };
        let ok = self.keys.register(PALETTE_HOTKEY_ID, hotkey);
        let keys = hotkeys::format(hotkey);
        if ok {
            log::info!("registered {keys} for host.palette");
        } else {
            let taken = self.taken_message(hotkey);
            log::warn!("could not register {keys} for host.palette: {taken}");
            self.warnings.push(taken);
        }
        self.palette_hotkey = Some((hotkey, ok));
    }

    /// Who holds keys that could not be registered: a WinCraft command,
    /// whose name the user can look for in Settings, or another app.
    pub(super) fn holder(&self, hotkey: Hotkey) -> Option<String> {
        if self
            .palette_hotkey
            .is_some_and(|(held, ok)| ok && hotkeys::same(held, hotkey))
        {
            return Some("Open the palette".to_string());
        }
        self.slots.iter().find_map(|slot| {
            slot.registered
                .iter()
                .find(|entry| entry.active && entry.ok && hotkeys::same(entry.hotkey, hotkey))
                .map(|entry| format!("{} ({})", entry.label, slot.plugin.metadata().name))
        })
    }

    pub(super) fn taken_message(&self, hotkey: Hotkey) -> String {
        let keys = hotkeys::format(hotkey);
        match self.holder(hotkey) {
            Some(holder) => format!("{keys} is used by {holder} in {app}", app = app().name),
            None => format!("{keys} is used by another app"),
        }
    }

    /// Frees the palette hotkey and registers `binding` instead. Returns
    /// the binding as the config file spells it.
    pub(super) fn rebind_palette(&mut self, binding: &str) -> Result<String, String> {
        let hotkey = hotkeys::parse(binding)?;
        self.free_palette();
        let text = hotkeys::format(hotkey);
        self.register_palette(&text);
        Ok(text)
    }

    pub(super) fn free_palette(&mut self) {
        if let Some((_, true)) = self.palette_hotkey {
            self.keys.unregister(PALETTE_HOTKEY_ID);
        }
    }

    pub(super) fn config(&self, id: &str) -> Option<&PluginConfig> {
        self.configs.get(id)
    }

    pub(super) fn config_mut(&mut self, id: &str) -> &mut PluginConfig {
        self.configs.entry(id.to_string()).or_default()
    }

    pub(super) fn settings_of(&self, id: &str) -> Value {
        self.config(id)
            .map(|plugin| plugin.settings.clone())
            .unwrap_or_else(|| serde_json::json!({}))
    }

    /// The action's shortcut: the file's text, one press or a chord; None
    /// when the user removed it (empty text); the default when the text
    /// does not parse.
    pub(super) fn resolve_shortcut(
        &self,
        plugin_id: &str,
        name: &str,
        default: Hotkey,
    ) -> Option<Shortcut> {
        let Some(text) = self
            .config(plugin_id)
            .and_then(|plugin| plugin.hotkeys.get(name))
        else {
            return (!default.is_none()).then(|| Shortcut::single(default));
        };
        if text.trim().is_empty() {
            return None;
        }
        match hotkeys::parse_shortcut(text) {
            Ok(keys) => Some(keys),
            Err(err) => {
                log::warn!("{plugin_id}.{name}: {err}; using the plugin default");
                (!default.is_none()).then(|| Shortcut::single(default))
            }
        }
    }

    /// Writes an action's shortcut text (empty for none) to the plugin's
    /// file and starts the plugin again with it.
    pub(super) fn set_shortcut_text(&mut self, plugin_id: &str, action: &str, text: &str) {
        self.config_mut(plugin_id)
            .hotkeys
            .insert(action.to_string(), text.to_string());
        self.save(plugin_id);
        if let Some(index) = self.index_of(plugin_id) {
            self.restart(index);
        }
        log::info!("{plugin_id}.{action} shortcut set to \"{text}\"");
    }

    /// The chords of the plugins that are on: their first press is
    /// registered with the other shortcuts.
    pub(super) fn plugin_chords(&self) -> Vec<(Shortcut, CommandId)> {
        let mut chords = Vec::new();
        for (index, slot) in self.slots.iter().enumerate() {
            for entry in slot.registered.iter().filter(|entry| !entry.active) {
                if let Ok(keys) = hotkeys::parse_shortcut(&entry.keys) {
                    chords.push((
                        keys,
                        CommandId::Plugin {
                            index,
                            kind: ActionKind::Hotkey,
                            action: entry.action_id,
                        },
                    ));
                }
            }
        }
        chords
    }

    /// Starts a plugin and registers its hotkeys. A plugin whose start fails
    /// stays off for this session but keeps its saved enabled flag, so the
    /// next start tries it again.
    pub(super) fn enable(&mut self, index: usize) {
        if self.slots[index].enabled {
            return;
        }
        let meta = self.slots[index].plugin.metadata();
        if self.slots[index].stepped_back != SteppedBack::No {
            self.save_switch(meta.id, true);
            if self.slots[index].registered.is_empty() {
                self.hold_open_key(index);
            }
            return;
        }
        let settings = self.settings_of(meta.id);

        let init_result = {
            let ctx = HostContext {
                hwnd: self.hwnd,
                settings: &settings,
            };
            detailed_log::plugin_call(
                self.slots[index].plugin.as_mut(),
                || "init".to_string(),
                0.0,
                |plugin| plugin.init(&ctx),
            )
        };
        if let Err(err) = init_result {
            log::error!("{}: init failed: {err}", meta.id);
            self.warnings
                .push(format!("{} failed to start: {err}", meta.name));
            return;
        }
        self.register_hotkeys(index, None);
        self.slots[index].enabled = true;
        self.save_switch(meta.id, true);
        log::info!("{} enabled", meta.id);
    }

    /// Registers the plugin's hotkeys; with `only`, that action's, which
    /// opens the other app in place of this plugin (`list_off`).
    pub(super) fn register_hotkeys(&mut self, index: usize, only: Option<u32>) {
        let meta = self.slots[index].plugin.metadata();
        let actions: Vec<(u32, &'static str, &'static str, Hotkey)> = self.slots[index]
            .plugin
            .hotkey_actions()
            .iter()
            .filter(|action| only.is_none_or(|only| only == action.id))
            .map(|action| {
                let label = only.map_or(action.label, |_| Offer::Open.label());
                (action.id, action.name, label, action.default)
            })
            .collect();

        for (action_id, name, label, default) in actions {
            let shortcut = self.resolve_shortcut(meta.id, name, default);
            let Some(hotkey) = shortcut
                .filter(|keys| !keys.is_chord())
                .map(|keys| keys.first)
            else {
                let keys = shortcut
                    .map(|keys| hotkeys::format_shortcut(&keys))
                    .unwrap_or_default();
                self.slots[index].registered.push(RegisteredHotkey {
                    action_id,
                    global_id: 0,
                    label,
                    hotkey: shortcut.map_or(default, |keys| keys.first),
                    keys,
                    ok: true,
                    active: false,
                });
                continue;
            };
            let global_id = self.next_hotkey_id;
            self.next_hotkey_id += 1;
            let keys = hotkeys::format(hotkey);
            let ok = self.keys.register(global_id, hotkey);
            if ok {
                log::info!("registered {keys} for {}.{name}", meta.id);
            } else {
                let taken = self.taken_message(hotkey);
                log::warn!("could not register {keys} for {}.{name}: {taken}", meta.id);
                if !self.taken_quietly {
                    self.warnings.push(taken);
                }
            }
            self.slots[index].registered.push(RegisteredHotkey {
                action_id,
                global_id,
                label,
                hotkey,
                keys,
                ok,
                active: true,
            });
        }
        if only.is_some() {
            return;
        }

        let bound: Vec<(u32, String)> = self.slots[index]
            .registered
            .iter()
            .map(|entry| (entry.action_id, entry.keys.clone()))
            .collect();
        self.slots[index].plugin.on_hotkeys_bound(&bound);
    }

    fn save_switch(&mut self, id: &str, on: bool) {
        self.config_mut(id).enabled = on;
        self.save(id);
    }

    pub(super) fn disable(&mut self, index: usize) {
        if !self.stop(index) && self.slots[index].stepped_back == SteppedBack::No {
            return;
        }
        let id = self.slots[index].plugin.metadata().id;
        self.save_switch(id, false);
        self.hold_open_key(index);
        log::info!("{id} disabled");
    }

    /// Whether the plugin's switch is on: it runs, or it would if it had
    /// not stepped back.
    pub(super) fn is_switched_on(&self, index: usize) -> bool {
        let slot = &self.slots[index];
        slot.enabled
            || (slot.stepped_back != SteppedBack::No && self.is_saved_on(slot.plugin.metadata().id))
    }

    pub(super) fn is_saved_on(&self, id: &str) -> bool {
        self.config(id).is_none_or(|plugin| plugin.enabled)
    }

    /// Registers the hotkeys again that were taken at the start. True when
    /// none is left; `last` tells the user of those that are.
    pub(super) fn try_keys_again(&mut self, last: bool) -> bool {
        let mut left = Vec::new();
        for slot in &mut self.slots {
            for entry in slot.registered.iter_mut() {
                if !entry.active || entry.ok {
                    continue;
                }
                entry.ok = self.keys.register(entry.global_id, entry.hotkey);
                if entry.ok {
                    log::info!("registered {} after all", entry.keys);
                } else {
                    left.push(entry.hotkey);
                }
            }
        }
        if left.is_empty() || last {
            self.taken_quietly = false;
        }
        if last {
            for hotkey in &left {
                let taken = self.taken_message(*hotkey);
                self.warnings.push(taken);
            }
        }
        left.is_empty()
    }

    /// Frees the plugin's hotkeys and tears it down, leaving its saved
    /// enabled flag alone. False when it was not running.
    pub(super) fn stop(&mut self, index: usize) -> bool {
        if !self.slots[index].enabled {
            return false;
        }
        self.free_hotkeys(index);
        if self.slots[index].plugin.strip_look().is_some() {
            ARRANGE_FREE.with(|cell| cell.set(true));
        }
        detailed_log::plugin_call(
            self.slots[index].plugin.as_mut(),
            || "teardown".to_string(),
            0.0,
            |plugin| plugin.teardown(),
        );
        self.slots[index].enabled = false;
        let id = self.slots[index].plugin.metadata().id.to_string();
        super::set_own_tray(&id, None);
        WINDOWS_WANTED.with(|queue| queue.borrow_mut().push((id, None, false)));
        plugin_changed();
        true
    }

    pub(super) fn free_hotkeys(&mut self, index: usize) {
        for entry in self.slots[index].registered.drain(..) {
            if entry.active && entry.ok {
                self.keys.unregister(entry.global_id);
            }
        }
    }

    /// Quitting stops every plugin but must not save it as disabled, or
    /// the next start would come up with every plugin switched off.
    pub(super) fn stop_all(&mut self) {
        for index in 0..self.slots.len() {
            if self.stop(index) {
                log::info!("{} stopped", self.slots[index].plugin.metadata().id);
            }
            self.free_hotkeys(index);
        }
        self.free_palette();
    }

    /// Stops a running plugin and starts it again, for a change it can only
    /// take at start.
    pub(super) fn restart(&mut self, index: usize) {
        if self.slots[index].enabled {
            self.disable(index);
            self.enable(index);
        } else {
            self.hold_open_key(index);
        }
    }

    pub(super) fn set_hotkey(&mut self, plugin_id: &str, action: &str, binding: &str) {
        let hotkey = match hotkeys::parse(binding) {
            Ok(hotkey) => hotkey,
            Err(err) => {
                log::warn!("{plugin_id}.{action}: {err}");
                return;
            }
        };
        self.config_mut(plugin_id)
            .hotkeys
            .insert(action.to_string(), hotkeys::format(hotkey));
        self.save(plugin_id);

        if let Some(index) = self.index_of(plugin_id) {
            self.restart(index);
        }
        log::info!(
            "{plugin_id}.{action} rebound to {}",
            hotkeys::format(hotkey)
        );
    }

    pub(super) fn set_setting(&mut self, plugin_id: &str, key: &str, value: Value) {
        {
            let plugin = self.config_mut(plugin_id);
            if !plugin.settings.is_object() {
                plugin.settings = serde_json::json!({});
            }
            if key.starts_with('/') {
                config::set_pointer(&mut plugin.settings, key, value);
            } else if let Some(object) = plugin.settings.as_object_mut() {
                object.insert(key.to_string(), value);
            }
        }
        self.save(plugin_id);

        let settings = self.settings_of(plugin_id);
        if let Some(index) = self.index_of(plugin_id) {
            let applied = self.slots[index].enabled
                && detailed_log::plugin_call(
                    self.slots[index].plugin.as_mut(),
                    || "settings changed".to_string(),
                    0.0,
                    |plugin| plugin.on_settings_changed(&settings),
                );
            if self.slots[index].enabled && !applied {
                self.restart(index);
            }
        }
    }

    /// A `Button` field of a plugin that is on was clicked. True when it
    /// replaced its settings files.
    pub(super) fn press_button(&mut self, plugin_id: &str, key: &str) -> bool {
        let Some(index) = self.index_of(plugin_id) else {
            return false;
        };
        // The connection to Claude Code serves the other app too, so its
        // button also works in a plugin that stepped back.
        if !self.is_switched_on(index) {
            return false;
        }
        detailed_log::plugin_call(
            self.slots[index].plugin.as_mut(),
            || format!("button {key}"),
            0.0,
            |plugin| plugin.on_button(key),
        );
        self.slots[index].plugin.settings_replaced()
    }

    /// Reads the plugin's settings file again and gives a running plugin
    /// its settings and hotkeys, without a stop, which would close its
    /// window.
    pub(super) fn take_replaced_file(&mut self, plugin_id: &str) {
        let Some(index) = self.index_of(plugin_id) else {
            return;
        };
        let on = self.is_switched_on(index);
        self.configs.remove(plugin_id);
        self.load_config(index);
        self.save_switch(plugin_id, on);
        if !self.slots[index].enabled {
            self.hold_open_key(index);
            return;
        }
        let settings = self.settings_of(plugin_id);
        if !self.slots[index].plugin.on_settings_changed(&settings) {
            self.restart(index);
            return;
        }
        self.free_hotkeys(index);
        self.register_hotkeys(index, None);
        self.save(plugin_id);
    }

    /// Deletes the plugin's settings file and starts it again from its
    /// defaults. False when the file could not be deleted.
    pub(super) fn reset(&mut self, plugin_id: &str) -> bool {
        if let Err(err) = PluginConfig::reset_in(&self.data, plugin_id) {
            log::error!("{err}");
            return false;
        }
        let Some(index) = self.index_of(plugin_id) else {
            return false;
        };
        // Stop without saving: `disable` would write the old in-memory
        // settings back over the file just deleted.
        let was_enabled = self.is_switched_on(index);
        self.stop(index);
        self.configs.remove(plugin_id);
        self.load_config(index);
        // The defaults say enabled; a plugin that was off must stay off.
        self.config_mut(plugin_id).enabled = was_enabled;
        self.save(plugin_id);
        if was_enabled {
            self.enable(index);
        }
        log::info!("{plugin_id} reset to defaults");
        true
    }

    /// The plugin and action a global hotkey belongs to, while it is on.
    pub(super) fn hotkey_target(&self, global_id: i32) -> Option<(usize, u32)> {
        let target = self.slots.iter().enumerate().find_map(|(index, slot)| {
            slot.registered
                .iter()
                .find(|entry| entry.active && entry.global_id == global_id)
                .map(|entry| (index, entry.action_id))
        })?;
        log::debug!(
            "hotkey {global_id} goes to {}, action {}",
            self.slots[target.0].plugin.metadata().id,
            target.1
        );
        let slot = &self.slots[target.0];
        (slot.enabled || self.has_link(target.0)).then_some(target)
    }

    /// The registered hotkeys: (plugin name, action label, keys).
    pub(super) fn registered(&self) -> Vec<(String, String, Hotkey)> {
        let mut found = Vec::new();
        for slot in &self.slots {
            let plugin = slot.plugin.metadata().name;
            for entry in slot
                .registered
                .iter()
                .filter(|entry| entry.active && entry.ok)
            {
                found.push((plugin.to_string(), entry.label.to_string(), entry.hotkey));
            }
        }
        found
    }

    pub(super) fn hotkey_infos(&self, index: usize) -> Vec<HotkeyInfo> {
        let slot = &self.slots[index];
        let meta = slot.plugin.metadata();
        let actions = slot.plugin.hotkey_actions();
        let default_of = |action_id: u32| {
            actions
                .iter()
                .find(|action| action.id == action_id)
                .map(|action| default_text(action.default))
                .unwrap_or_default()
        };
        if slot.enabled {
            return slot
                .registered
                .iter()
                .map(|entry| HotkeyInfo {
                    action: self.action_name(index, entry.action_id).to_string(),
                    label: entry.label.to_string(),
                    binding: entry.keys.clone(),
                    default_binding: default_of(entry.action_id),
                    registered: entry.ok,
                })
                .collect();
        }
        let held = |action: u32| {
            slot.registered
                .iter()
                .find(|entry| entry.action_id == action)
        };
        actions
            .iter()
            .map(|action| HotkeyInfo {
                action: action.name.to_string(),
                label: if self.is_link(index, action.id) {
                    Offer::Open.label()
                } else {
                    action.label
                }
                .to_string(),
                binding: self
                    .resolve_shortcut(meta.id, action.name, action.default)
                    .map(|keys| hotkeys::format_shortcut(&keys))
                    .unwrap_or_default(),
                default_binding: default_text(action.default),
                registered: held(action.id).is_none_or(|entry| entry.ok),
            })
            .collect()
    }

    pub(super) fn action_name(&self, index: usize, action_id: u32) -> &'static str {
        self.slots[index]
            .plugin
            .hotkey_actions()
            .into_iter()
            .find(|action| action.id == action_id)
            .map(|action| action.name)
            .unwrap_or("")
    }

    pub(super) fn palette_entries(&self, plugins: &[PluginInfo]) -> Vec<PaletteEntry> {
        let mut entries = Vec::new();
        let host_group = app().name.to_string();
        for (command, label) in registry::host_commands(app()) {
            entries.push(PaletteEntry {
                id: CommandId::Host(command),
                group: host_group.clone(),
                label: app().words(label).into_owned(),
                hint: String::new(),
                words: match command {
                    HostCommand::DetailedLog => detailed_log::TOGGLE_WORDS.to_string(),
                    HostCommand::MarkAllSeen => "read attention orange clear flash".to_string(),
                    _ => String::new(),
                },
                confirm: if command == HostCommand::DetailedLogDelete {
                    "Press Enter again to delete every detailed log file. This cannot be undone."
                        .to_string()
                } else {
                    String::new()
                },
                list: false,
                disabled: false,
                plugin: None,
                subtitle: detailed_log::subtitle(command).or_else(|| {
                    (command == HostCommand::UpdateWinCraft)
                        .then(|| "Checks now and installs a newer version at once".to_string())
                        .or_else(|| {
                            (command == HostCommand::UpdateAll).then(|| {
                                "Checks now and updates Fleet first, then WinCraft".to_string()
                            })
                        })
                        .or_else(|| {
                            (command == HostCommand::UpdateFleet).then(|| {
                                "Fleet checks now and installs a newer version at once".to_string()
                            })
                        })
                        .or_else(|| {
                            (command == HostCommand::MarkAllSeen)
                                .then(|| {
                                    crate::core::attention::palette_subtitle(
                                        ATTENTION.with(|attention| attention.borrow().count()),
                                    )
                                })
                                .flatten()
                        })
                }),
                shortcut_id: String::new(),
                shortcut: String::new(),
                quiet: matches!(
                    command,
                    HostCommand::OpenSettings
                        | HostCommand::OpenStore
                        | HostCommand::UpdateAll
                        | HostCommand::UpdateWinCraft
                        | HostCommand::UpdateFleet
                        | HostCommand::OpenFleet
                ),
                badge: None,
                toggle: detailed_log::host_toggle_look(command),
            });
        }
        for (index, slot) in self.slots.iter().enumerate() {
            let meta = slot.plugin.metadata();
            let group = meta.name.to_string();
            if app().only_plugin().is_none() {
                entries.push(PaletteEntry {
                    id: CommandId::Host(HostCommand::TogglePlugin(index)),
                    group: group.clone(),
                    label: if self.is_switched_on(index) {
                        format!("Turn {} off", meta.name)
                    } else {
                        format!("Turn {} on", meta.name)
                    },
                    hint: String::new(),
                    words: String::new(),
                    confirm: String::new(),
                    list: false,
                    disabled: false,
                    plugin: Some(meta.id.to_string()),
                    subtitle: None,
                    shortcut_id: String::new(),
                    shortcut: String::new(),
                    quiet: false,
                    badge: None,
                    toggle: None,
                });
            }
            if self.has_link(index) {
                let bindings = plugins.get(index).map(|info| &info.hotkeys);
                entries.extend(self.link_entry(index, bindings));
                continue;
            }
            // A plugin that is off keeps its commands in the list, dimmed, so
            // its hotkey does not seem to vanish; running one opens its page.
            let disabled = !slot.enabled;
            let plugin = Some(meta.id.to_string());
            let bindings = plugins.get(index).map(|info| &info.hotkeys);
            for action in slot.plugin.hotkey_actions() {
                let hint = bindings
                    .and_then(|list| list.iter().find(|info| info.label == action.label))
                    .map(|info| info.binding.clone())
                    .unwrap_or_default();
                entries.push(PaletteEntry {
                    id: CommandId::Plugin {
                        index,
                        kind: ActionKind::Hotkey,
                        action: action.id,
                    },
                    group: group.clone(),
                    label: action.label.to_string(),
                    hint,
                    words: slot
                        .plugin
                        .search_words(ActionKind::Hotkey, action.id)
                        .to_string(),
                    confirm: String::new(),
                    list: false,
                    disabled,
                    plugin: plugin.clone(),
                    subtitle: slot.plugin.palette_subtitle(ActionKind::Hotkey, action.id),
                    shortcut_id: String::new(),
                    shortcut: String::new(),
                    quiet: false,
                    badge: None,
                    toggle: None,
                });
            }
            for action in slot.plugin.tray_actions() {
                if entries
                    .iter()
                    .any(|entry| entry.group == group && entry.label == action.label)
                {
                    continue;
                }
                entries.push(PaletteEntry {
                    id: CommandId::Plugin {
                        index,
                        kind: ActionKind::Tray,
                        action: action.id,
                    },
                    group: group.clone(),
                    label: action.label.to_string(),
                    hint: String::new(),
                    words: slot
                        .plugin
                        .search_words(ActionKind::Tray, action.id)
                        .to_string(),
                    confirm: String::new(),
                    list: false,
                    disabled,
                    plugin: plugin.clone(),
                    subtitle: slot.plugin.palette_subtitle(ActionKind::Tray, action.id),
                    shortcut_id: String::new(),
                    shortcut: slot
                        .plugin
                        .palette_keys(ActionKind::Tray, action.id)
                        .unwrap_or_default(),
                    quiet: false,
                    badge: None,
                    toggle: None,
                });
            }
            for command in registry::plugin_commands(app(), slot.plugin.as_ref()) {
                entries.push(PaletteEntry {
                    id: CommandId::Plugin {
                        index,
                        kind: ActionKind::Palette,
                        action: command.id,
                    },
                    group: group.clone(),
                    label: command.label.to_string(),
                    hint: command.hint.to_string(),
                    words: command.words.to_string(),
                    confirm: command.confirm.to_string(),
                    list: command.list,
                    disabled,
                    plugin: plugin.clone(),
                    subtitle: slot
                        .plugin
                        .palette_subtitle(ActionKind::Palette, command.id),
                    shortcut_id: String::new(),
                    shortcut: slot
                        .plugin
                        .palette_keys(ActionKind::Palette, command.id)
                        .unwrap_or_default(),
                    quiet: false,
                    badge: None,
                    toggle: command.toggle,
                });
            }
        }
        for entry in &mut entries {
            entry.shortcut_id = self.shortcut_id(entry.id);
            if let CommandId::Plugin {
                kind: ActionKind::Hotkey,
                ..
            } = entry.id
            {
                entry.shortcut = entry.hint.clone();
            }
        }
        for slot in &self.slots {
            let id = slot.plugin.metadata().id;
            for entry in entries
                .iter_mut()
                .filter(|entry| entry.plugin.as_deref() == Some(id))
            {
                entry.also_called(slot.plugin.former_name());
            }
        }
        entries
    }

    /// The id a command has on the Hotkeys page and in
    /// config.json: the plugin's id and the action, never a place in a list.
    pub(super) fn shortcut_id(&self, id: CommandId) -> String {
        let plugin = |index: usize| {
            self.slots
                .get(index)
                .map_or("unknown", |slot| slot.plugin.metadata().id)
        };
        match id {
            CommandId::Host(HostCommand::TogglePlugin(index)) => {
                format!("{}.turn-on-off", plugin(index))
            }
            CommandId::Host(command) => app().key(command.name()),
            CommandId::Plugin {
                index,
                kind,
                action,
            } => match kind {
                ActionKind::Hotkey => {
                    format!("{}.{}", plugin(index), self.action_name(index, action))
                }
                ActionKind::Tray => format!("{}.tray-{action}", plugin(index)),
                ActionKind::Palette => format!("{}.command-{action}", plugin(index)),
            },
        }
    }

    /// The strip's windows: from an enabled plugin that keeps a window order
    /// (LayoutKeeper), else from the plugin that draws the strip
    /// (`look_plugin`, WindowDeck), which lists the open windows itself.
    pub(super) fn window_groups(
        &mut self,
        look_plugin: &str,
    ) -> Option<(&'static str, WindowGroups)> {
        let mut ask = |own: bool| {
            self.slots.iter_mut().find_map(|slot| {
                let id = slot.plugin.metadata().id;
                if !slot.enabled || (id == look_plugin) != own {
                    return None;
                }
                Some((id, slot.plugin.window_groups()?))
            })
        };
        ask(false).or_else(|| ask(true))
    }

    pub(super) fn index_of(&self, id: &str) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| slot.plugin.metadata().id == id)
    }

    /// Whether the plugin with this id is there and on.
    pub(super) fn is_on(&self, id: &str) -> bool {
        self.index_of(id)
            .is_some_and(|index| self.slots[index].enabled)
    }

    pub(super) fn save(&self, id: &str) {
        let Some(plugin) = self.configs.get(id) else {
            return;
        };
        if let Err(err) = plugin.save_in(&self.data, id) {
            log::error!("could not save the settings for {id}: {err}");
        }
    }
}
