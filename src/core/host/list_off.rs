//! "Show the chat list in WinCraft" (`chat_list_in_wincraft`) is off by
//! default: Fleet is the app with the chat list, and WinCraft only links to
//! it. While it is off, the plugin stays stepped back (`step_back`) whether
//! Fleet runs or not. Its switch, files and settings stay as they are, so
//! switching the list on brings all of it back at once.
//!
//! The link is the list's open key while Fleet does not run, one row in the
//! palette and in the tray menu, and the plugin's page. Fleet registers the
//! same key, so WinCraft frees it as long as Fleet runs. A key press never
//! downloads anything: with no Fleet on the PC it only shows a notice, and a
//! click on that installs it.

use super::*;
use crate::core::app::App;
use crate::core::other_app;

/// Why a plugin does not run here though its switch is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SteppedBack {
    #[default]
    No,
    /// The app that is only this plugin runs it now.
    OtherRuns,
    /// The list is off in this app, whether the other one runs or not.
    ListOff { other_runs: bool },
}

impl SteppedBack {
    fn now(list_here: bool, other_runs: bool) -> Self {
        match (list_here, other_runs) {
            (false, other_runs) => Self::ListOff { other_runs },
            (true, true) => Self::OtherRuns,
            (true, false) => Self::No,
        }
    }

    pub(super) fn is_list_off(self) -> bool {
        matches!(self, Self::ListOff { .. })
    }

    /// The other app runs, so nothing of the plugin is used here.
    pub(super) fn other_runs(self) -> bool {
        matches!(self, Self::OtherRuns | Self::ListOff { other_runs: true })
    }
}

/// What the plugin's page and its card say while the list is off.
fn page_line(other: &App, runs: bool, offer: Offer, keys: Option<&str>) -> String {
    let name = other.name;
    let line = format!("The chat list is in the app {name} now");
    match (runs, offer, keys) {
        (true, ..) => format!("{line}, and {name} is running."),
        (false, Offer::Install, _) => format!("{line}. {name} is not installed."),
        (false, Offer::Open, Some(keys)) => format!("{line}. {keys} opens it."),
        (false, Offer::Open, None) => format!("{line}."),
    }
}

/// The one notice after the update that switched the list off.
fn moved_line(other: &App, offer: Offer, keys: Option<&str>) -> String {
    let next = match (offer, keys) {
        (Offer::Open, Some(keys)) => format!(" {keys} opens it."),
        (Offer::Open, None) => String::new(),
        (Offer::Install, Some(keys)) => {
            format!(" It is not installed yet: press {keys} to get it.")
        }
        (Offer::Install, None) => " It is not installed yet.".to_string(),
    };
    format!(
        "The chat list is now an app of its own, {}.{next} To have the list in {} too, use the switch in Settings, Plugins, {}.",
        other.name,
        app().name,
        app().list_name
    )
}

fn offer_now() -> Offer {
    other_install::offer().unwrap_or(Offer::Open)
}

impl PluginSet {
    /// Steps the plugin back or lets it run again, with its switch left as
    /// it is. False when it stood there already.
    pub(super) fn set_stepped_back(&mut self, index: usize, to: SteppedBack) -> bool {
        let before = std::mem::replace(&mut self.slots[index].stepped_back, to);
        if before == to {
            return false;
        }
        let id = self.slots[index].plugin.metadata().id;
        if to == SteppedBack::No {
            log::info!("{id} came back");
            self.free_hotkeys(index);
            if self.is_saved_on(id) {
                self.enable(index);
            }
            return true;
        }
        if before == SteppedBack::No {
            self.stop(index);
            log::info!("{id} stepped back");
        }
        if to.is_list_off() {
            let runs = if to.other_runs() {
                "runs"
            } else {
                "does not run"
            };
            log::info!("{id}: the list is off here, the other app {runs}");
        }
        self.hold_open_key(index);
        true
    }

    /// Registers the open key of a list that is off here, for as long as
    /// the other app does not need it; frees it otherwise. Only for a plugin
    /// that does not run.
    pub(super) fn hold_open_key(&mut self, index: usize) {
        self.free_hotkeys(index);
        if self.has_link(index) && !self.slots[index].stepped_back.other_runs() {
            if let Some(open) = self.open_action(index) {
                self.register_hotkeys(index, Some(open));
            }
        }
    }

    /// The hotkey action that opens the plugin's window.
    pub(super) fn open_action(&self, index: usize) -> Option<u32> {
        let plugin = &self.slots[index].plugin;
        let open = plugin.page_action()?;
        let mut actions = plugin.hotkey_actions().into_iter();
        actions.find(|action| action.id == open).map(|_| open)
    }

    /// Only the link to the other app stands here in place of the plugin. A
    /// plugin the user switched off has none.
    pub(super) fn has_link(&self, index: usize) -> bool {
        self.slots
            .get(index)
            .is_some_and(|slot| slot.stepped_back.is_list_off())
            && self.is_switched_on(index)
    }

    /// Whether the chat list's own switch is on.
    pub(super) fn list_is_on(&self) -> bool {
        (0..self.slots.len()).any(|index| {
            other_app::alone(self.slots[index].plugin.metadata().id).is_some()
                && self.is_switched_on(index)
        })
    }

    pub(super) fn any_link(&self) -> bool {
        (0..self.slots.len()).any(|index| self.has_link(index))
    }

    /// Whether this command is that link. A palette command counts its ids
    /// for itself, so one of them can have the open action's number.
    pub(super) fn is_link_command(&self, id: CommandId) -> bool {
        matches!(id, CommandId::Plugin { index, kind, action }
            if kind != ActionKind::Palette && self.is_link(index, action))
    }

    /// Whether this action is that link.
    pub(super) fn is_link(&self, index: usize, action: u32) -> bool {
        self.has_link(index) && self.open_action(index) == Some(action)
    }

    /// The open key, while it works here.
    fn link_keys(&self, index: usize) -> Option<String> {
        let held = self.slots[index].registered.iter();
        held.filter(|entry| entry.ok && !entry.keys.is_empty())
            .map(|entry| entry.keys.clone())
            .next()
    }

    /// The palette's row that stands in for the list's own commands.
    pub(super) fn link_entry(
        &self,
        index: usize,
        bindings: Option<&Vec<HotkeyInfo>>,
    ) -> Option<PaletteEntry> {
        let action = self.open_action(index)?;
        let name = self.action_name(index, action);
        let meta = self.slots[index].plugin.metadata();
        let offer = offer_now();
        Some(PaletteEntry {
            id: CommandId::Plugin {
                index,
                kind: ActionKind::Hotkey,
                action,
            },
            group: meta.name.to_string(),
            label: offer.label().to_string(),
            hint: bindings
                .and_then(|list| list.iter().find(|info| info.action == name))
                .map(|info| info.binding.clone())
                .unwrap_or_default(),
            words: "deck chats list claude codex".to_string(),
            confirm: String::new(),
            list: false,
            disabled: false,
            plugin: Some(meta.id.to_string()),
            subtitle: Some(offer.hint(false).to_string()),
            shortcut_id: String::new(),
            shortcut: String::new(),
            quiet: false,
            badge: None,
            toggle: None,
        })
    }
}

impl Host {
    /// Puts the plugin where the switch and the other app say. True when
    /// that changed something.
    pub(super) fn stand(&mut self, index: usize, other: &App, other_runs: bool) -> bool {
        let to = SteppedBack::now(self.config.chat_list_in_wincraft, other_runs);
        let ran = self.plugins.slots[index].enabled;
        let changed = self.plugins.set_stepped_back(index, to);
        // "Update all" starts Fleet itself, and says what came of it.
        if changed && ran && to == SteppedBack::OtherRuns && !self.all.on() {
            step_back::tell_today(&self.plugins.data, other);
        }
        changed
    }

    /// What the plugin's page and card say in place of its description.
    pub(super) fn link_line(&self, index: usize) -> Option<String> {
        let slot = &self.plugins.slots[index];
        let other = other_app::alone(slot.plugin.metadata().id)?;
        self.plugins.has_link(index).then(|| {
            page_line(
                other,
                slot.stepped_back.other_runs(),
                offer_now(),
                self.plugins.link_keys(index).as_deref(),
            )
        })
    }

    /// The switch "Show the chat list in WinCraft" as the first row of the
    /// plugin's page; None for other plugins, and while the plugin is off.
    pub(super) fn list_switch(&self, index: usize) -> Option<FieldInfo> {
        other_app::alone(self.plugins.slots[index].plugin.metadata().id)?;
        self.plugins.is_switched_on(index).then(|| FieldInfo {
            key: registry::CHAT_LIST_KEY.to_string(),
            label: registry::CHAT_LIST_LABEL.to_string(),
            help: registry::CHAT_LIST_HELP.to_string(),
            kind: crate::core::traits::FieldKind::Toggle,
            value: Value::Bool(self.config.chat_list_in_wincraft),
            group: None,
            sketches: &[],
            greyed: false,
        })
    }

    /// Leaves on the plugin's page what works with the list off: the open
    /// key, and the connections to Claude Code and Codex, which WindowDeck's
    /// cards and Fleet use too.
    pub(super) fn keep_the_link(
        &self,
        index: usize,
        fields: &mut Vec<FieldInfo>,
        hotkeys: &mut Vec<HotkeyInfo>,
    ) {
        let open = self.plugins.open_action(index);
        let name = open.map(|open| self.plugins.action_name(index, open));
        hotkeys.retain(|info| Some(info.action.as_str()) == name);
        fields.retain(|field| field.key.starts_with('/'));
        let list = format!("{} shows", app().list_name);
        for field in fields {
            field.help = field
                .help
                .replace(&list, "WindowDeck's cards and Fleet show");
        }
    }

    /// The list's open key while the list is off here. It downloads
    /// nothing: only a click on its notice does.
    pub(super) fn open_fleet_by_key(&mut self) {
        let missing = other_install::missing().filter(|_| !other_install::is_installing());
        match missing {
            Some(text) => self.update_notice(&text, BalloonClick::InstallFleet),
            None => self.open_or_install_fleet(),
        }
    }

    /// Whether this PC used the list before: its plugin has a settings file
    /// and is on in it. Asked before `load_configs`, which makes the file.
    pub(super) fn had_the_list(&self) -> bool {
        let data = &self.plugins.data;
        self.plugins.slots.iter().any(|slot| {
            let id = slot.plugin.metadata().id;
            other_app::alone(id).is_some()
                && PluginConfig::exists_in(data, id)
                && PluginConfig::load_in(data, id).enabled
        })
    }

    /// The notice of the first start with the list off, once ever: a file
    /// notes that this start was, also when there was nothing to tell.
    pub(super) fn moved_notice(&self, had_the_list: bool) -> Option<String> {
        let mut slots = self.plugins.slots.iter();
        let (index, other) = slots
            .position(|slot| other_app::alone(slot.plugin.metadata().id).is_some())
            .and_then(|index| {
                let id = self.plugins.slots[index].plugin.metadata().id;
                Some((index, other_app::alone(id)?))
            })?;
        let name = format!("{}.json", instance::name("list_moved"));
        let path = self.plugins.data.join(name);
        if path.exists() {
            return None;
        }
        if let Err(err) = config::write_atomic(&path, "{}") {
            log::warn!("could not note that the list moved: {err}");
            return None;
        }
        let tell = had_the_list
            && self.plugins.has_link(index)
            && !self.plugins.slots[index].stepped_back.other_runs();
        tell.then(|| moved_line(other, offer_now(), self.plugins.link_keys(index).as_deref()))
    }

    pub(super) fn tell_of_the_move(&mut self, had_the_list: bool) {
        if let Some(text) = self.moved_notice(had_the_list) {
            self.update_notice(&text, BalloonClick::Nothing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FLEET;

    #[test]
    fn the_page_says_what_is_true_now() {
        let line = |runs, offer, keys| page_line(&FLEET, runs, offer, keys);
        assert_eq!(
            line(false, Offer::Open, Some("Win+Alt+X")),
            "The chat list is in the app Fleet now. Win+Alt+X opens it."
        );
        assert_eq!(
            line(false, Offer::Open, None),
            "The chat list is in the app Fleet now."
        );
        assert_eq!(
            line(false, Offer::Install, Some("Win+Alt+X")),
            "The chat list is in the app Fleet now. Fleet is not installed."
        );
        assert_eq!(
            line(true, Offer::Open, None),
            "The chat list is in the app Fleet now, and Fleet is running."
        );
    }

    /// A tray notice takes 255 letters.
    #[test]
    fn the_notice_of_the_move_fits_and_says_where_the_switch_is() {
        let keys = Some("Ctrl+Win+Alt+Shift+Backspace, Ctrl+Backspace");
        for offer in [Offer::Open, Offer::Install] {
            for keys in [keys, None] {
                let text = moved_line(&FLEET, offer, keys);
                assert!(text.chars().count() < 255, "{}: {text}", text.len());
                assert!(text.ends_with("use the switch in Settings, Plugins, WinCraft Chats."));
            }
        }
        assert_eq!(
            moved_line(&FLEET, Offer::Open, Some("Win+Alt+X")),
            "The chat list is now an app of its own, Fleet. Win+Alt+X opens it. To have the list in WinCraft too, use the switch in Settings, Plugins, WinCraft Chats."
        );
        assert!(moved_line(&FLEET, Offer::Install, Some("Win+Alt+X"))
            .contains(" It is not installed yet: press Win+Alt+X to get it. "));
    }
}
