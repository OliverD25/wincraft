use std::collections::BTreeMap;

use serde_json::json;

use super::*;
use crate::core::agent_door::{exit_of, Exit};
use crate::core::config::PluginConfig;
use crate::core::registry::Kind;
use crate::core::ui_bridge::{ActionKind, LayoutEntry};
use crate::plugins::fleet::group_order::cli as move_cli;
use crate::plugins::fleet::icons::cli::Known;
use deck_engine::list::store::{Group, Saved};

pub(super) struct Fake {
    door: bool,
    pub(super) plugins: Vec<(String, String, bool)>,
    fields: Vec<SettingEntry>,
    values: BTreeMap<String, Value>,
    /// (plugin, action) -> (label, keys)
    pub(super) keys: BTreeMap<(String, String), (String, String)>,
    commands: Vec<CommandEntry>,
    ran: Vec<CommandId>,
    pressed: Vec<String>,
    /// Hotkeys that Windows did not give, because another one had them.
    ungiven: std::collections::BTreeSet<String>,
    /// The keys another app holds: Windows gives them to nobody here.
    pub(super) taken: Vec<String>,
    /// Settings files by plugin id: now, and the defaults.
    pub(super) pages: BTreeMap<String, (PluginConfig, PluginConfig)>,
    pub(super) loses: Option<&'static str>,
    pub(super) layout: Option<LayoutSnapshot>,
    forgotten: Option<LayoutEntry>,
    /// The earlier layout must not be written over now.
    pub(super) held: bool,
    /// A set that does not stick, to see verify fail.
    pub(super) deaf: bool,
    /// The other app that runs every plugin now.
    run_by: Option<&'static str>,
    pub(super) list_off: Option<&'static App>,
    /// Fleet's emoji, by "chat:<id>" and "group:<id>".
    pub(super) icons: BTreeMap<String, String>,
    pub(super) subs: BTreeMap<String, SubMarks>,
    folds: BTreeMap<String, Folds>,
    /// Fleet's list: the chats a, b and c in Work, none in Home.
    pub(super) list: Saved,
    /// The main chats of the sub-sessions have no row in the list.
    pub(super) unlisted: bool,
    /// The "Always keep" mark of the sub-session.
    pub(super) tabs: Vec<String>,
    pub(super) pinned_tabs: Vec<String>,
    bookmarks: crate::search::bookmarks::Shared,
    /// How often the windows were told that a bookmark changed.
    pub(super) told: usize,
}

fn command(name: &str, risk: Risk, id: CommandId, list: bool) -> CommandEntry {
    CommandEntry {
        full_name: name.to_string(),
        label: format!("Label of {name}"),
        hint: String::new(),
        risk,
        kind: Kind::Plugin,
        id,
        list,
        asks: false,
    }
}

fn plugin_command(index: usize, action: u32) -> CommandId {
    CommandId::Plugin {
        index,
        kind: ActionKind::Palette,
        action,
    }
}

pub(super) fn fake() -> Fake {
    let field = |name: &str, label: &str, kind| SettingEntry {
        full_name: name.to_string(),
        label: label.to_string(),
        help: String::new(),
        kind,
    };
    Fake {
        door: true,
        plugins: vec![
            ("bitwarden".into(), "Bitwarden".into(), true),
            ("quick_actions".into(), "QuickActions".into(), false),
        ],
        fields: vec![
            field(
                "bitwarden.clear_seconds",
                "Clear the clipboard after (seconds)",
                FieldKind::Number {
                    min: 5.0,
                    max: 600.0,
                },
            ),
            field(
                "bitwarden.lock_after",
                "Lock the vault",
                FieldKind::Choice(&["When Windows locks", "After a day", "After a week"]),
            ),
            field("bitwarden.sync_now", "Sync now", FieldKind::Button("Sync")),
            field(
                "bitwarden.reset_vault",
                "Reset the vault",
                FieldKind::Button("Reset"),
            ),
            field(
                "wincraft.agent_door",
                "Let agents change WinCraft",
                FieldKind::Toggle,
            ),
        ],
        values: BTreeMap::from([
            ("bitwarden.clear_seconds".to_string(), json!(30.0)),
            ("bitwarden.lock_after".to_string(), json!("After a day")),
            ("wincraft.agent_door".to_string(), json!(true)),
        ]),
        keys: BTreeMap::from([
            (
                ("bitwarden".to_string(), "search".to_string()),
                ("Bitwarden: Search".to_string(), "Win+Alt+Q".to_string()),
            ),
            (
                ("wincraft".to_string(), "palette".to_string()),
                ("Open the palette".to_string(), "Win+Alt+P".to_string()),
            ),
        ]),
        commands: vec![
            command(
                "bitwarden.sync-vault",
                Risk::Low,
                plugin_command(0, 2),
                false,
            ),
            command(
                "bitwarden.copy-password",
                Risk::Low,
                plugin_command(0, 9),
                false,
            ),
            command(
                "bitwarden.turn-on-off",
                Risk::Medium,
                CommandId::Host(HostCommand::TogglePlugin(0)),
                false,
            ),
            command(
                "quick_actions.center-window",
                Risk::High,
                plugin_command(1, 2),
                false,
            ),
            command(
                "quick_actions.copy-local-ip",
                Risk::Low,
                plugin_command(1, 3),
                false,
            ),
            command(
                "quick_actions.switch-audio-output",
                Risk::Medium,
                plugin_command(1, 4),
                true,
            ),
            command(
                "wincraft.quit",
                Risk::High,
                CommandId::Host(HostCommand::Exit),
                false,
            ),
        ],
        ran: Vec::new(),
        pressed: Vec::new(),
        ungiven: Default::default(),
        taken: Vec::new(),
        pages: BTreeMap::new(),
        loses: None,
        layout: None,
        forgotten: None,
        held: false,
        deaf: false,
        run_by: None,
        list_off: None,
        icons: BTreeMap::new(),
        subs: BTreeMap::new(),
        folds: BTreeMap::new(),
        list: list(),
        unlisted: false,
        tabs: Vec::new(),
        pinned_tabs: Vec::new(),
        bookmarks: Default::default(),
        told: 0,
    }
}

fn list() -> Saved {
    let group = |id: &str, name: &str, chats: &[&str]| Group {
        id: id.to_string(),
        name: name.to_string(),
        chats: chats.iter().map(|id| id.to_string()).collect(),
        ..Group::default()
    };
    Saved {
        own_order: true,
        groups: vec![
            group("g1", "Work", &["a", "b", "c"]),
            group("g2", "Home", &[]),
        ],
        ..Saved::default()
    }
}

impl Fake {
    pub(super) fn add_text(&mut self, name: &str, label: &str, value: &str) {
        self.fields.push(SettingEntry {
            full_name: name.to_string(),
            label: label.to_string(),
            help: String::new(),
            kind: FieldKind::Text,
        });
        self.values.insert(name.to_string(), json!(value));
    }
}

impl Target for Fake {
    fn door_on(&self) -> bool {
        self.door
    }
    fn commands(&self) -> Vec<CommandEntry> {
        self.commands.clone()
    }
    fn plugins(&self) -> Vec<PluginRow> {
        self.plugins
            .iter()
            .map(|(id, name, on)| PluginRow {
                id: id.clone(),
                name: name.clone(),
                on: *on,
                run_by: self.run_by,
                list_off: self.list_off,
            })
            .collect()
    }
    fn settings(&self) -> Vec<SettingEntry> {
        self.fields.clone()
    }
    fn settings_index(&self) -> Vec<crate::core::settings_index::Entry> {
        crate::core::settings_index::build(&[], &[])
    }
    fn setting(&self, name: &str) -> Option<Value> {
        self.values.get(name).cloned()
    }
    fn set_setting(&mut self, name: &str, value: Value) -> Result<(), String> {
        if !self.deaf {
            self.values.insert(name.to_string(), value);
        }
        Ok(())
    }
    fn press_button(&mut self, plugin: &str, key: &str) {
        self.pressed.push(format!("{plugin}.{key}"));
    }
    fn hotkeys(&self, plugin: &str) -> Option<Vec<HotkeyRow>> {
        if plugin != "wincraft" {
            self.plugins.iter().find(|(id, _, _)| id == plugin)?;
        }
        Some(
            self.keys
                .iter()
                .filter(|((owner, _), _)| owner == plugin)
                .map(|((_, action), (label, keys))| HotkeyRow {
                    action: action.clone(),
                    label: label.clone(),
                    keys: keys.clone(),
                    default: "Win+Alt+Q".to_string(),
                    registered: true,
                })
                .collect(),
        )
    }
    fn set_hotkey(&mut self, plugin: &str, action: &str, keys: &str) {
        if let Some(entry) = self.keys.get_mut(&(plugin.to_string(), action.to_string())) {
            entry.1 = keys.to_string();
        }
    }
    fn hotkeys_page(&self) -> Vec<HotkeyRow> {
        self.keys
            .iter()
            .map(|((plugin, action), (label, keys))| {
                let name = format!("{plugin}.{action}");
                let default = match name.as_str() {
                    "bitwarden.search" => "Win+Alt+Q",
                    "wincraft.palette" => "Win+Alt+P",
                    "quick_actions.jump" => "Win+Alt+J",
                    _ => "",
                };
                HotkeyRow {
                    label: label.clone(),
                    keys: keys.clone(),
                    default: default.to_string(),
                    registered: !self.ungiven.contains(&name),
                    action: name,
                }
            })
            .collect()
    }
    /// As Windows does it: keys go to the first that asks.
    fn set_hotkeys(&mut self, changes: Vec<ShortcutChange>) {
        for change in changes {
            let name = change.id.clone();
            let (plugin, action) = name.split_once('.').unwrap();
            let keys = change.binding.unwrap();
            let held = self.taken.contains(&keys)
                || self
                    .hotkeys_page()
                    .iter()
                    .any(|row| row.action != name && !keys.is_empty() && row.keys == keys);
            if held {
                self.ungiven.insert(name.clone());
            } else {
                self.ungiven.remove(&name);
            }
            self.set_hotkey(plugin, action, &keys);
        }
    }
    fn reset_plan(&self, plugin: &str) -> Option<ResetPlan> {
        let (now, defaults) = self.pages.get(plugin)?.clone();
        Some(ResetPlan {
            now,
            defaults,
            loses: self.loses,
        })
    }
    fn reset_page(&mut self, plugin: &str) {
        if let Some((now, defaults)) = self.pages.get_mut(plugin).filter(|_| !self.deaf) {
            *now = defaults.clone();
        }
    }
    fn put_page_back(&mut self, plugin: &str, was: &PageParts) {
        let (now, _) = self.pages.get_mut(plugin).unwrap();
        for (key, value) in &was.settings {
            match value {
                Some(value) => now.settings[key] = value.clone(),
                None => {
                    now.settings.as_object_mut().unwrap().remove(key);
                }
            }
        }
        for (action, keys) in &was.hotkeys {
            now.hotkeys
                .insert(action.clone(), keys.clone().unwrap_or_default());
        }
    }
    fn hotkey_holder(&self, keys: &str) -> Option<String> {
        if keys == "Win+Alt+P" {
            return Some("wincraft.palette".to_string());
        }
        self.keys
            .iter()
            .find(|(_, (_, held))| held == keys)
            .map(|((plugin, action), _)| format!("{plugin}.{action}"))
    }
    fn set_plugin_on(&mut self, id: &str, on: bool) {
        for plugin in &mut self.plugins {
            if plugin.0 == id {
                plugin.2 = on;
            }
        }
    }
    fn run(&mut self, id: CommandId) {
        self.ran.push(id);
    }
    fn deck_icon_plan(
        &self,
        kind: IconKind,
        who: &str,
        emoji: &str,
    ) -> Result<IconPlan, (String, String)> {
        if who == "nobody" {
            return Err(("no chat".into(), "use the id".into()));
        }
        Ok(IconPlan {
            id: who.to_string(),
            name: format!("Chat {who}"),
            from: self.deck_icon(kind, who),
            to: crate::plugins::fleet::icons::clean(emoji),
        })
    }
    fn set_deck_icon(&mut self, kind: IconKind, id: &str, emoji: Option<&str>) -> bool {
        let key = format!("{}:{id}", kind.entity());
        match emoji {
            Some(emoji) if !self.deaf => self.icons.insert(key, emoji.to_string()),
            Some(_) => None,
            None => self.icons.remove(&key),
        };
        true
    }
    fn fleet_read(&self, read: &FleetRead) -> Result<Value, (String, String)> {
        match read {
            FleetRead::Chat(who) if who == "nobody" => Err(("no chat".into(), "an id".into())),
            read => Ok(json!({ "asked": format!("{read:?}") })),
        }
    }
    fn chat_tabs(&self) -> Result<Value, (String, String)> {
        Ok(json!({ "tabs": self.tabs }))
    }
    fn chat_tab_plan(&self, who: &str) -> Result<TabPlan, (String, String)> {
        if who == "nobody" {
            return Err(("no chat".into(), "use the id".into()));
        }
        Ok(TabPlan {
            id: who.to_string(),
            name: format!("Chat {who}"),
            from: self.chat_tab(who).unwrap(),
            can_pin: who != "one_too_many",
        })
    }
    fn set_chat_tab(&mut self, id: &str, to: TabStand) -> bool {
        self.tabs.retain(|tab| tab != id);
        self.pinned_tabs.retain(|tab| tab != id);
        if self.deaf {
            return true;
        }
        if to != TabStand::Closed {
            self.tabs.push(id.to_string());
        }
        if to == TabStand::Pinned {
            self.pinned_tabs.push(id.to_string());
        }
        true
    }
    fn layout(&mut self) -> Option<LayoutSnapshot> {
        self.layout.clone()
    }
    /// Keeps the title of a forgotten window, or a window and its desktop.
    fn edit_layout(&mut self, _plugin: &str, edit: &LayoutEdit) -> Result<LayoutKept, String> {
        let windows = &mut self.layout.as_mut().unwrap().apps[0].windows;
        match edit {
            LayoutEdit::Save { .. } if self.held => Err("held".to_string()),
            LayoutEdit::Save { .. } => Ok(LayoutKept::default()),
            LayoutEdit::Forget(entry) => {
                let at = windows.iter().position(|window| window.entry == *entry);
                let gone = windows.remove(at.unwrap());
                let kept = json!([at, gone.title, gone.desktop]);
                self.forgotten = Some(gone);
                Ok(LayoutKept(kept))
            }
            LayoutEdit::SetDesktop { entry, desktop } => {
                let mut all = windows.iter_mut();
                let window = all.find(|window| window.entry == *entry).unwrap();
                let was = std::mem::replace(&mut window.desktop, desktop.clone());
                Ok(LayoutKept(json!([entry.index, null, was])))
            }
            LayoutEdit::PutBack(kept) => {
                let at = kept.0[0].as_u64().unwrap() as usize;
                match self.forgotten.take() {
                    Some(gone) => windows.insert(at, gone),
                    None => windows[at].desktop = kept.0[2].as_str().unwrap().to_string(),
                }
                Ok(LayoutKept::default())
            }
        }
    }
    fn bookmarks(&self) -> Option<crate::search::bookmarks::Shared> {
        Some(self.bookmarks.clone())
    }
    fn bookmarks_changed(&mut self) {
        self.told += 1;
    }
    fn sub_plan(&self, who: &str, wanted: &str) -> Result<SubPlan, (String, String)> {
        if who == "nobody" {
            return Err(("no chat".into(), "use the id".into()));
        }
        let from = self.sub_marks(who).unwrap_or_default();
        let wanted = SubChoice::of_word(wanted).unwrap_or_default();
        Ok(SubPlan {
            id: who.to_string(),
            name: format!("Chat {who}"),
            from,
            to: from.chosen(wanted, !self.unlisted),
            under_a_row: !self.unlisted,
        })
    }
    fn set_sub(&mut self, id: &str, marks: SubMarks) -> bool {
        if !self.deaf {
            self.subs.insert(id.to_string(), marks);
        }
        true
    }
    fn sub_marks(&self, id: &str) -> Option<SubMarks> {
        Some(self.subs.get(id).copied().unwrap_or_default())
    }
    fn fold_plan(&self, who: &str, side: &str, on: bool) -> Result<FoldPlan, (String, String)> {
        if who == "nobody" {
            return Err(("no chat".into(), "use the id".into()));
        }
        let from = self.folds(who).unwrap_or_default();
        Ok(FoldPlan {
            id: who.to_string(),
            name: format!("Chat {who}"),
            from,
            to: Folds {
                list: if side != "right" { on } else { from.list },
                right: if side != "list" { on } else { from.right },
            },
        })
    }
    fn set_folds(&mut self, id: &str, folds: Folds) -> bool {
        if !self.deaf {
            self.folds.insert(id.to_string(), folds);
        }
        true
    }
    fn folds(&self, id: &str) -> Option<Folds> {
        Some(self.folds.get(id).copied().unwrap_or_default())
    }
    fn move_plan(&self, who: &str, ask: &MoveAsk) -> Result<MovePlan, (String, String)> {
        let known = ["a", "b", "c", "d", "sub"].map(|id| Known {
            id: id.to_string(),
            title: format!("Chat {id}"),
            is_sub: id == "sub",
            under_a_row: false,
        });
        move_cli::plan(&self.list, &known, who, ask)
    }
    fn set_chat_home(&mut self, id: &str, home: &ChatHome) -> bool {
        self.deaf || home.restore(&mut self.list, id)
    }
    fn chat_home(&self, id: &str) -> Option<ChatHome> {
        Some(ChatHome::of(&self.list, id))
    }
    fn chat_tab(&self, id: &str) -> Option<TabStand> {
        let open = self.tabs.iter().any(|tab| tab == id);
        let pinned = self.pinned_tabs.iter().any(|tab| tab == id);
        Some(if pinned {
            TabStand::Pinned
        } else if open {
            TabStand::Open
        } else {
            TabStand::Closed
        })
    }
    fn deck_icon(&self, kind: IconKind, id: &str) -> Option<String> {
        self.icons.get(&format!("{}:{id}", kind.entity())).cloned()
    }
}

pub(super) fn ask(
    target: &mut Fake,
    action: &str,
    name: &str,
    value: Option<Value>,
    dry_run: bool,
) -> Outcome {
    dispatch(
        target,
        &Request {
            action: action.to_string(),
            target: name.to_string(),
            value,
            dry_run,
            actor: "agent".to_string(),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: None,
        },
    )
}

#[test]
fn reads_list_plugins_commands_settings_and_hotkeys() {
    let mut target = fake();
    let plugins = ask(&mut target, "plugin.list", "", None, false).reply;
    assert_eq!(plugins["data"]["plugins"][0]["id"], "bitwarden");
    assert_eq!(plugins["data"]["plugins"][1]["on"], false);
    let commands = ask(&mut target, "cmd.list", "", None, false).reply;
    let center = &commands["data"]["commands"][3];
    assert_eq!(center["name"], "quick_actions.center-window");
    assert_eq!(center["risk"], "high");
    assert_eq!(center["available"], false, "its plugin is off");
    let setting = ask(
        &mut target,
        "setting.get",
        "bitwarden.lock_after",
        None,
        false,
    )
    .reply;
    assert_eq!(setting["data"]["value"], "After a day");
    assert_eq!(setting["data"]["kind"]["type"], "choice");
    let listed = ask(&mut target, "setting.list", "bitwarden", None, false).reply;
    assert_eq!(listed["data"]["settings"].as_array().unwrap().len(), 4);
    let hotkey = ask(&mut target, "hotkey.get", "bitwarden.search", None, false).reply;
    assert_eq!(hotkey["data"]["keys"], "Win+Alt+Q");
    let all = ask(&mut target, "hotkey.get", "bitwarden", None, false).reply;
    assert_eq!(all["data"]["hotkeys"][0]["name"], "bitwarden.search");
}

#[test]
fn a_plugin_fleet_runs_now_says_so_and_runs_nothing_here() {
    let mut target = fake();
    target.run_by = Some("Fleet");
    let plugins = ask(&mut target, "plugin.list", "", None, false).reply;
    assert_eq!(plugins["data"]["plugins"][0]["on"], true);
    assert_eq!(plugins["data"]["plugins"][0]["run_by"], "Fleet");
    assert!(plugins["data"]["plugins"][1].get("run_by").is_none());
    let commands = ask(&mut target, "cmd.list", "", None, false).reply;
    assert_eq!(commands["data"]["commands"][0]["available"], false);
    for (action, name) in [
        ("cmd.run", "bitwarden.sync-vault"),
        ("setting.press", "bitwarden.sync_now"),
    ] {
        let reply = ask(&mut target, action, name, None, false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{action}");
        let said = reply["error"]["message"].as_str().unwrap();
        assert!(said.starts_with("Fleet runs "), "{said}");
    }
    assert!(target.ran.is_empty() && target.pressed.is_empty());
}

#[test]
fn unknown_names_fail_with_a_hint() {
    let mut target = fake();
    for (action, name) in [
        ("setting.get", "bitwarden.nope"),
        ("hotkey.get", "nope.search"),
        ("cmd.run", "nope.run"),
        ("plugin.on", "nope"),
        ("teleport", ""),
    ] {
        let reply = ask(&mut target, action, name, Some(json!("x")), false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{action} {name}");
        assert!(!reply["error"]["hint"].as_str().unwrap().is_empty());
    }
}

#[test]
fn a_door_switched_off_refuses_everything() {
    let mut target = fake();
    target.door = false;
    for action in ["plugin.list", "setting.set", "cmd.run"] {
        let reply = ask(
            &mut target,
            action,
            "bitwarden.clear_seconds",
            Some(json!("45")),
            false,
        )
        .reply;
        assert_eq!(exit_of(&reply), Exit::Refused);
        assert_eq!(reply["error"]["message"], SWITCHED_OFF);
    }
    assert_eq!(target.values["bitwarden.clear_seconds"], json!(30.0));
}

#[test]
fn high_risk_list_and_bitwarden_secret_commands_are_refused() {
    let mut target = fake();
    target.plugins[1].2 = true;
    for name in ["quick_actions.center-window", "wincraft.quit"] {
        let reply = ask(&mut target, "cmd.run", name, None, false).reply;
        assert_eq!(exit_of(&reply), Exit::Refused, "{name}");
        assert_eq!(reply["error"]["message"], HIGH_RISK);
    }
    let secret = ask(
        &mut target,
        "cmd.run",
        "bitwarden.copy-password",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&secret), Exit::Refused);
    assert!(secret["error"]["message"]
        .as_str()
        .unwrap()
        .contains("Bitwarden"));
    let list = ask(
        &mut target,
        "cmd.run",
        "quick_actions.switch-audio-output",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&list), Exit::Refused);
    assert!(target.ran.is_empty(), "nothing ran");
}

#[test]
fn a_command_runs_unless_its_plugin_is_off_and_a_dry_run_runs_nothing() {
    let mut target = fake();
    let off = ask(
        &mut target,
        "cmd.run",
        "quick_actions.copy-local-ip",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&off), Exit::Failed);
    assert!(off["error"]["hint"]
        .as_str()
        .unwrap()
        .contains("plugin on quick_actions"));
    let dry = ask(&mut target, "cmd.run", "bitwarden.sync-vault", None, true);
    assert_eq!(dry.reply["dry_run"], true);
    assert_eq!(dry.reply["changes"][0]["entity"], "command");
    assert!(dry.done.is_none() && target.ran.is_empty());
    let ran = ask(&mut target, "cmd.run", "bitwarden.sync-vault", None, false);
    assert_eq!(exit_of(&ran.reply), Exit::Done);
    assert_eq!(target.ran, vec![plugin_command(0, 2)]);
    assert_eq!(ran.done.unwrap().what, "ran Label of bitwarden.sync-vault");
}

#[test]
fn the_on_off_command_switches_the_plugin_with_an_undo() {
    let mut target = fake();
    let outcome = ask(&mut target, "cmd.run", "bitwarden.turn-on-off", None, false);
    assert!(!target.plugins[0].2);
    let done = outcome.done.unwrap();
    assert_eq!(done.what, "turned Bitwarden off");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert!(target.plugins[0].2, "Undo turned it back on");
}

#[test]
fn a_setting_dry_run_shows_the_change_and_changes_nothing() {
    let mut target = fake();
    let outcome = ask(
        &mut target,
        "setting.set",
        "bitwarden.clear_seconds",
        Some(json!("45")),
        true,
    );
    assert!(outcome.done.is_none());
    let reply = outcome.reply;
    assert_eq!(exit_of(&reply), Exit::Done);
    assert_eq!(reply["dry_run"], true);
    assert_eq!(
        reply["changes"],
        json!([{"entity": "setting", "id": "bitwarden.clear_seconds", "field": "value", "from": 30.0, "to": 45.0}])
    );
    assert!(reply["verify"].is_null());
    assert_eq!(target.values["bitwarden.clear_seconds"], json!(30.0));
}

#[test]
fn a_setting_is_set_read_back_and_can_be_undone() {
    let mut target = fake();
    let outcome = ask(
        &mut target,
        "setting.set",
        "bitwarden.lock_after",
        Some(json!("week")),
        false,
    );
    assert_eq!(
        outcome.reply["verify"],
        json!({"passed": true, "checks": 1})
    );
    assert_eq!(target.values["bitwarden.lock_after"], "After a week");
    let done = outcome.done.unwrap();
    assert_eq!(done.what, "set Bitwarden: Lock the vault to After a week");
    undo(&mut target, done.undo.as_ref().unwrap());
    assert_eq!(target.values["bitwarden.lock_after"], "After a day");
}

#[test]
fn a_set_that_does_not_stick_fails_its_verify() {
    let mut target = fake();
    target.deaf = true;
    let outcome = ask(
        &mut target,
        "setting.set",
        "bitwarden.clear_seconds",
        Some(json!("45")),
        false,
    );
    assert_eq!(exit_of(&outcome.reply), Exit::Failed);
    assert_eq!(outcome.reply["verify"]["passed"], false);
    assert!(outcome.done.is_some(), "still audited");
}

#[test]
fn bad_values_and_the_door_switch_are_not_set() {
    let mut target = fake();
    for (name, value) in [
        ("bitwarden.clear_seconds", "lots"),
        ("bitwarden.clear_seconds", "9999"),
        ("bitwarden.lock_after", "sometimes"),
    ] {
        let reply = ask(&mut target, "setting.set", name, Some(json!(value)), false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{name} {value}");
    }
    let door = ask(
        &mut target,
        "setting.set",
        "wincraft.agent_door",
        Some(json!("off")),
        false,
    )
    .reply;
    assert_eq!(exit_of(&door), Exit::Refused);
    assert_eq!(target.values["wincraft.agent_door"], json!(true));
}

#[test]
fn values_are_read_the_way_the_settings_window_saves_them() {
    assert_eq!(coerce(&FieldKind::Toggle, &json!("On")), Ok(json!(true)));
    assert_eq!(coerce(&FieldKind::Toggle, &json!(false)), Ok(json!(false)));
    let number = FieldKind::Number {
        min: 0.0,
        max: 10.0,
    };
    assert_eq!(coerce(&number, &json!("4")), Ok(json!(4.0)));
    assert!(coerce(&number, &json!("11")).is_err());
    let choice = FieldKind::Choice(&["After a day", "After a week"]);
    assert_eq!(
        coerce(&choice, &json!("after a WEEK")),
        Ok(json!("After a week"))
    );
    assert_eq!(coerce(&choice, &json!("day")), Ok(json!("After a day")));
    assert!(
        coerce(&choice, &json!("after")).is_err(),
        "two options match"
    );
    assert!(coerce(&FieldKind::Button("Go"), &json!("x")).is_err());
    assert_eq!(value_words(&json!(45.0)), "45");
    assert_eq!(value_words(&json!(true)), "on");
    assert_eq!(value_words(&json!("")), "empty");
}

#[test]
fn a_hotkey_is_set_unless_someone_else_holds_the_keys() {
    let mut target = fake();
    let free = Verdict {
        status: "free".into(),
        owner: String::new(),
        text: String::new(),
    };
    let mut request = Request {
        action: "hotkey.set".into(),
        target: "bitwarden.search".into(),
        value: Some(json!("win+alt+b")),
        dry_run: true,
        actor: "agent".into(),
        verdict: Some(free),
        verdicts: Default::default(),
        chat_name: None,
        session: None,
    };
    let dry = dispatch(&mut target, &request).reply;
    assert_eq!(dry["changes"][0]["to"], "Win+Alt+B");
    assert_eq!(target.keys.values().next().unwrap().1, "Win+Alt+Q");
    request.dry_run = false;
    let done = dispatch(&mut target, &request).done.unwrap();
    assert_eq!(done.what, "set the Bitwarden: Search hotkey to Win+Alt+B");
    assert_eq!(done.verify.checks, 2);
    undo(&mut target, done.undo.as_ref().unwrap());
    assert_eq!(target.keys.values().next().unwrap().1, "Win+Alt+Q");

    request.value = Some(json!("Win+Alt+P"));
    let palette = dispatch(&mut target, &request).reply;
    assert_eq!(exit_of(&palette), Exit::Refused);
    assert!(palette["error"]["message"]
        .as_str()
        .unwrap()
        .contains("wincraft.palette"));
}

#[test]
fn the_verdict_refuses_windows_and_other_apps_but_not_the_same_binding() {
    let app = Verdict {
        status: "app".into(),
        owner: "PowerToys".into(),
        text: "App · PowerToys".into(),
    };
    let windows = Verdict {
        status: "windows".into(),
        owner: "Windows".into(),
        text: "Windows — reserved".into(),
    };
    let (message, hint) =
        hotkey_refusal("bitwarden.search", "Win+Alt+K", Some(&app), None).unwrap();
    assert_eq!(message, "refused: Win+Alt+K is used by PowerToys");
    assert!(hint.contains("--hotkey-verdict=Win+Alt+K"));
    let (message, _) = hotkey_refusal("bitwarden.search", "Win+L", Some(&windows), None).unwrap();
    assert_eq!(message, "refused: Windows uses Win+L");
    assert_eq!(
        hotkey_refusal(
            "bitwarden.search",
            "Win+Alt+Q",
            Some(&app),
            Some("bitwarden.search")
        ),
        None,
        "the running WinCraft holds the keys for this same hotkey"
    );
    assert!(hotkey_refusal("bitwarden.search", "Win+Alt+Z", None, None).is_none());
}

#[test]
fn a_hotkey_that_does_not_parse_fails() {
    let mut target = fake();
    let reply = ask(
        &mut target,
        "hotkey.set",
        "bitwarden.search",
        Some(json!("Win+Banana")),
        false,
    )
    .reply;
    assert_eq!(exit_of(&reply), Exit::Failed);
}

#[test]
fn a_button_is_pressed_and_a_risky_one_is_refused() {
    let mut target = fake();
    let dry = ask(
        &mut target,
        "setting.press",
        "bitwarden.sync_now",
        None,
        true,
    )
    .reply;
    assert_eq!(dry["ok"], true);
    assert!(target.pressed.is_empty(), "a dry run presses nothing");
    let done = ask(
        &mut target,
        "setting.press",
        "bitwarden.sync_now",
        None,
        false,
    );
    assert_eq!(done.reply["ok"], true);
    assert_eq!(target.pressed, ["bitwarden.sync_now"]);
    assert!(
        done.done.is_some(),
        "a press is logged and shown like a change"
    );
    let reset = ask(
        &mut target,
        "setting.press",
        "bitwarden.reset_vault",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&reset), Exit::Refused);
    assert_eq!(target.pressed.len(), 1);
}

#[test]
fn only_a_button_can_be_pressed_and_only_when_its_plugin_is_on() {
    let mut target = fake();
    let number = ask(
        &mut target,
        "setting.press",
        "bitwarden.clear_seconds",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&number), Exit::Failed);
    target.plugins[0].2 = false;
    let off = ask(
        &mut target,
        "setting.press",
        "bitwarden.sync_now",
        None,
        false,
    )
    .reply;
    assert_eq!(exit_of(&off), Exit::Failed);
    assert!(target.pressed.is_empty());
}

#[test]
fn the_palette_hotkey_is_read_and_set_like_any_hotkey() {
    let mut target = fake();
    let got = ask(&mut target, "hotkey.get", "wincraft.palette", None, false).reply;
    assert_eq!(got["data"]["keys"], "Win+Alt+P");
    let set = ask(
        &mut target,
        "hotkey.set",
        "wincraft.palette",
        Some(json!("Win+Alt+Z")),
        false,
    );
    assert_eq!(set.reply["ok"], true, "{}", set.reply);
    assert!(matches!(set.done.unwrap().undo, Some(Undo::Hotkey { .. })));
    let now = ask(&mut target, "hotkey.get", "wincraft.palette", None, false).reply;
    assert_eq!(now["data"]["keys"], "Win+Alt+Z");
}
