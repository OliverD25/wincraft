//! The running WinCraft's side of the agent door (`core::agent_door`).
//! `dispatch` reads and changes WinCraft through a `Target`, which the host
//! implements with the same calls its Settings window makes (`target.rs`),
//! so the rules here run in tests against a fake.

use serde_json::{json, Value};

use crate::core::agent_door::{self, Change, Request, Verdict, Verify, HIGH_RISK, SWITCHED_OFF};
use crate::core::app::{app, App};
use crate::core::hotkeys;
use crate::core::quick_pins::{Ask, Held};
use crate::core::registry::{CommandEntry, SettingEntry, CHAT_LIST_KEY};
use crate::core::saved_layout::{LayoutEdit, LayoutKept};
use crate::core::traits::{FieldKind, Risk};
use crate::core::ui_bridge::{CommandId, HostCommand, LayoutSnapshot, ShortcutChange};
pub(super) use crate::plugins::fleet::fold_cli::Plan as FoldPlan;
pub(super) use crate::plugins::fleet::group_order::cli::{Ask as MoveAsk, Plan as MovePlan};
pub(super) use crate::plugins::fleet::group_order::Home as ChatHome;
pub(super) use crate::plugins::fleet::icons::cli::{Kind as IconKind, Plan as IconPlan};
pub(super) use crate::plugins::fleet::reads::Read as FleetRead;
pub(super) use crate::plugins::fleet::subs_cli::Plan as SubPlan;
pub(super) use crate::plugins::fleet::tabs_door::{Plan as TabPlan, Stand as TabStand};
pub(super) use deck_engine::list::folded::Folds;
pub(super) use deck_engine::list::subs::{Choice as SubChoice, Marks as SubMarks};

mod bookmarks;
mod find;
mod folds;
mod hotkey;
mod hotkey_reset;
mod icons;
mod layout;
mod moves;
pub(crate) mod notice;
mod page_reset;
#[cfg(test)]
mod parity;
mod pins;
mod reads;
mod record;
mod settings;
mod subs;
mod tabs;
pub(super) mod target;
#[cfg(test)]
mod tests;
mod told;

#[cfg(test)]
use hotkey::hotkey_refusal;
use hotkey::{hotkey_get, hotkey_set};
use hotkey_reset::{hotkey_remove, hotkey_reset};
pub(super) use page_reset::{PageParts, ResetPlan};
#[cfg(test)]
use settings::{coerce, value_words};
use settings::{setting_get, setting_list, setting_press, setting_set};

/// The Bitwarden commands the door may run. None of them copies, shows or
/// unlocks a secret; a new Bitwarden command stays shut until it is added
/// here on purpose.
const BITWARDEN_ALLOWED: [&str; 3] = ["lock", "sync-vault", "turn-on-off"];
const BITWARDEN: &str = "bitwarden";

pub(super) struct PluginRow {
    pub id: String,
    pub name: String,
    pub on: bool,
    /// The other app of ours that runs it now instead of this one.
    pub run_by: Option<&'static str>,
    /// The chat list is off in this app: the app that has it instead.
    pub list_off: Option<&'static App>,
}

impl PluginRow {
    fn works(&self) -> bool {
        self.on && self.run_by.is_none() && self.list_off.is_none()
    }

    /// Why nothing of the plugin can be run, if so: the message and the
    /// hint, which ends with `then`.
    fn stopped(&self, then: &str) -> Option<(String, String)> {
        if let Some(other) = self.list_off.filter(|_| self.on) {
            return Some((
                format!(
                    "the chat list is off in {}; it is in the app {} now",
                    app().name,
                    other.name
                ),
                format!(
                    "{id} has the same command: type {id} in place of {own}; or turn the list on with {own} setting set {key} on, then {then}",
                    id = other.id,
                    own = app().id,
                    key = app().key(CHAT_LIST_KEY),
                ),
            ));
        }
        match self.run_by {
            _ if !self.on => Some((
                format!("{} is off", self.name),
                format!("wincraft plugin on {}, then {then}", self.id),
            )),
            Some(other) => Some((
                format!("{other} runs {} now", self.name),
                format!("quit {other}, then {then}; or ask {other} itself"),
            )),
            None => None,
        }
    }
}

pub(super) struct HotkeyRow {
    /// The action's stable name, after the plugin id.
    pub action: String,
    pub label: String,
    /// "Win+Alt+Q"; empty for none.
    pub keys: String,
    pub default: String,
    /// False when Windows refused the keys.
    pub registered: bool,
}

/// What the door reads and changes. Every change goes through the code
/// the Settings window and the palette use.
pub(super) trait Target {
    fn door_on(&self) -> bool;
    fn commands(&self) -> Vec<CommandEntry>;
    fn plugins(&self) -> Vec<PluginRow>;
    /// The plugins' settings and WinCraft's own as "wincraft.<key>".
    fn settings(&self) -> Vec<SettingEntry>;
    /// Every row Settings shows, for `setting find`: the same index the
    /// Settings search box and the palette search.
    fn settings_index(&self) -> Vec<crate::core::settings_index::Entry>;
    fn setting(&self, name: &str) -> Option<Value>;
    fn set_setting(&mut self, name: &str, value: Value) -> Result<(), String>;
    /// Presses a `Button` field, as a click on the settings page does.
    fn press_button(&mut self, plugin: &str, key: &str);
    /// A plugin's hotkeys and the shortcuts of its palette commands; for
    /// "wincraft", the palette's hotkey and the host commands' shortcuts.
    /// None for a plugin WinCraft does not have.
    fn hotkeys(&self, plugin: &str) -> Option<Vec<HotkeyRow>>;
    /// The public name of a hotkey that may be typed by its key in
    /// config.json: "bitwarden.command-2" is "bitwarden.sync-vault".
    fn hotkey_name(&self, typed: &str) -> String {
        typed.to_string()
    }
    /// `keys` empty removes the hotkey.
    fn set_hotkey(&mut self, plugin: &str, action: &str, keys: &str);
    /// Every row of the Hotkeys page; `action` is its whole public name.
    fn hotkeys_page(&self) -> Vec<HotkeyRow>;
    /// Changes these at once, as the Hotkeys page does.
    fn set_hotkeys(&mut self, changes: Vec<ShortcutChange>);
    /// What Reset to defaults on a plugin's page does; None for a name that
    /// is no plugin.
    fn reset_plan(&self, _plugin: &str) -> Option<ResetPlan> {
        None
    }
    fn reset_page(&mut self, _plugin: &str) {}
    /// Puts these settings and hotkeys of a plugin back.
    fn put_page_back(&mut self, _plugin: &str, _was: &PageParts) {}
    /// The public name of what holds these keys in WinCraft now:
    /// "<plugin>.<action>", "wincraft.palette" or a shortcut's command.
    fn hotkey_holder(&self, keys: &str) -> Option<String>;
    fn set_plugin_on(&mut self, id: &str, on: bool);
    fn run(&mut self, id: CommandId);
    /// What a command would change by what is known now, when more can be
    /// said than that it runs. Err is why it cannot run.
    fn plan(&self, _id: CommandId) -> Result<Vec<Change>, String> {
        Ok(Vec::new())
    }
    /// What each Quick access place holds; None while QuickJump is off.
    fn pins(&self) -> Option<Vec<Held>> {
        None
    }
    /// Hands QuickJump an ask and lets it run it before this returns.
    fn ask_pins(&mut self, _ask: Ask) {}
    /// The saved windows as the Layout page gets them; None while no plugin
    /// keeps a layout.
    fn layout(&mut self) -> Option<LayoutSnapshot> {
        None
    }
    fn edit_layout(&mut self, _plugin: &str, _edit: &LayoutEdit) -> Result<LayoutKept, String> {
        Err("no saved layout here".to_string())
    }
    /// The bookmarks the palette and the settings page share; None in an
    /// app without a palette.
    fn bookmarks(&self) -> Option<crate::search::bookmarks::Shared> {
        None
    }
    /// The windows that show bookmarks draw again.
    fn bookmarks_changed(&mut self) {}
    /// A Claude chat's title by its id; None for a chat WinCraft does not
    /// know now.
    fn chat_title(&self, _id: &str) -> Option<String> {
        None
    }
    /// What `wincraft chats|groups icon` would change in Fleet's
    /// list; Err is what is wrong and a hint.
    fn deck_icon_plan(
        &self,
        _kind: IconKind,
        _who: &str,
        _emoji: &str,
    ) -> Result<IconPlan, (String, String)> {
        Err(no_list())
    }
    /// What Fleet's window read last.
    fn fleet_read(&self, _read: &FleetRead) -> Result<Value, (String, String)> {
        Err(no_list())
    }
    /// The open tabs of Fleet's right part.
    fn chat_tabs(&self) -> Result<Value, (String, String)> {
        Err(no_list())
    }
    /// The chat `wincraft tabs open|close|pin|unpin` names, and how its tab
    /// stands.
    fn chat_tab_plan(&self, _who: &str) -> Result<TabPlan, (String, String)> {
        Err(no_list())
    }
    /// Opens, pins or closes the tab of a chat; false when that is out of
    /// reach.
    fn set_chat_tab(&mut self, _id: &str, _to: TabStand) -> bool {
        false
    }
    fn chat_tab(&self, _id: &str) -> Option<TabStand> {
        None
    }
    /// Gives a chat or group its emoji (None removes it); false when the
    /// list could not be written.
    fn set_deck_icon(&mut self, _kind: IconKind, _id: &str, _emoji: Option<&str>) -> bool {
        false
    }
    /// The emoji a chat or group has now.
    fn deck_icon(&self, _kind: IconKind, _id: &str) -> Option<String> {
        None
    }
    /// What `wincraft chats sub` would change in Fleet's list.
    fn sub_plan(&self, _who: &str, _wanted: &str) -> Result<SubPlan, (String, String)> {
        Err(no_list())
    }
    /// Saves the marks that say whether a sub-session has a line; false when
    /// the list could not be written.
    fn set_sub(&mut self, _id: &str, _marks: SubMarks) -> bool {
        false
    }
    fn sub_marks(&self, _id: &str) -> Option<SubMarks> {
        None
    }
    /// What `wincraft chats fold` (true) or `unfold` would change in Fleet.
    fn fold_plan(&self, _who: &str, _side: &str, _on: bool) -> Result<FoldPlan, (String, String)> {
        Err(no_list())
    }
    /// Saves where the sub-sessions of a chat are folded; false when the list
    /// could not be written.
    fn set_folds(&mut self, _id: &str, _folds: Folds) -> bool {
        false
    }
    fn folds(&self, _id: &str) -> Option<Folds> {
        None
    }
    /// What `wincraft chats move` would change in Fleet.
    fn move_plan(&self, _who: &str, _ask: &MoveAsk) -> Result<MovePlan, (String, String)> {
        Err(no_list())
    }
    /// Puts a chat at this place; false when the list could not be written
    /// or the group is gone.
    fn set_chat_home(&mut self, _id: &str, _home: &ChatHome) -> bool {
        false
    }
    fn chat_home(&self, _id: &str) -> Option<ChatHome> {
        None
    }
}

fn no_list() -> (String, String) {
    (
        app().list_words("Fleet's list is not reachable here"),
        "run it against the running WinCraft".to_string(),
    )
}

/// How to put a change back, for the notice's Undo.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Undo {
    Setting {
        name: String,
        from: Value,
    },
    Hotkey {
        plugin: String,
        action: String,
        from: String,
    },
    /// Names of the Hotkeys page and the keys each had.
    Hotkeys(Vec<hotkey_reset::Keys>),
    /// What a reset of a plugin's page changed, as it was.
    Page {
        id: String,
        was: PageParts,
    },
    Plugin {
        id: String,
        on: bool,
    },
    Icon {
        kind: IconKind,
        id: String,
        from: Option<String>,
    },
    /// The marks a sub-session had.
    Sub {
        id: String,
        from: SubMarks,
    },
    /// Where the sub-sessions of a chat were folded.
    Folds {
        id: String,
        from: Folds,
    },
    /// The group a chat was in, and its place there.
    ChatHome {
        id: String,
        from: ChatHome,
    },
    Tab {
        id: String,
        to: TabStand,
    },
    /// What a change of the saved layout took away.
    Layout {
        plugin: String,
        kept: LayoutKept,
    },
    /// `now` is the phrase the bookmark has after the change.
    Bookmark {
        now: Option<String>,
        was: Option<crate::search::bookmarks::Bookmark>,
    },
}

/// A change that really happened, for the audit line and the notice.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Done {
    /// The notice's words, after "An agent ".
    pub what: String,
    /// The name of the thing that changed, where the changes hold an id
    /// only.
    pub thing: Option<String>,
    pub changes: Vec<Change>,
    pub verify: Verify,
    pub undo: Option<Undo>,
}

pub(super) struct Outcome {
    pub reply: Value,
    pub done: Option<Done>,
}

impl Outcome {
    fn reply(reply: Value) -> Self {
        Self { reply, done: None }
    }

    /// The same, with the name of the thing that changed.
    fn of(mut self, thing: String) -> Self {
        if let Some(done) = self.done.as_mut() {
            done.thing = Some(thing);
        }
        self
    }
}

/// Every action the door runs, as `wincraft describe` names them. The
/// parity test checks this list against `agent_describe::VERBS` and the CLI,
/// so add a new action here, there and in `dispatch`.
#[cfg(test)]
pub(super) const ACTIONS: [&str; 44] = [
    "cmd.list",
    "cmd.run",
    "setting.list",
    "setting.find",
    "setting.get",
    "setting.set",
    "setting.press",
    "setting.reset",
    "hotkey.get",
    "hotkey.set",
    "hotkey.remove",
    "hotkey.reset",
    "plugin.list",
    "plugin.on",
    "plugin.off",
    "pins.list",
    "pins.put",
    "pins.remove",
    "bookmarks.list",
    "bookmarks.add",
    "bookmarks.edit",
    "bookmarks.remove",
    "layout.list",
    "layout.save",
    "layout.forget",
    "layout.desktop",
    "chats.list",
    "chats.show",
    "inbox.list",
    "waits.list",
    "usage.show",
    "servers.list",
    "news.list",
    "chats.icon",
    "chats.sub",
    "chats.fold",
    "chats.unfold",
    "chats.move",
    "groups.icon",
    "tabs.list",
    "tabs.open",
    "tabs.close",
    "tabs.pin",
    "tabs.unpin",
];

pub(super) fn dispatch(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = request.action.as_str();
    if !target.door_on() {
        return Outcome::reply(agent_door::refused(
            action,
            SWITCHED_OFF,
            "the user switched the agent door off; only they can turn it on again",
        ));
    }
    let named;
    let request = if action.starts_with("hotkey.") {
        named = Request {
            target: target.hotkey_name(&request.target),
            ..request.clone()
        };
        &named
    } else {
        request
    };
    match action {
        "cmd.list" => Outcome::reply(agent_door::ok(action, cmd_list(target))),
        "cmd.run" => cmd_run(target, request),
        "setting.list" => setting_list(target, &request.target),
        "setting.find" => find::setting_find(target, &request.target),
        "setting.get" => setting_get(target, &request.target),
        "setting.set" => setting_set(target, request),
        "setting.press" => setting_press(target, request),
        "setting.reset" => page_reset::setting_reset(target, request),
        "hotkey.get" => hotkey_get(target, &request.target),
        "hotkey.set" => hotkey_set(target, request),
        "hotkey.remove" => hotkey_remove(target, request),
        "hotkey.reset" => hotkey_reset(target, request),
        "plugin.list" => Outcome::reply(agent_door::ok(action, plugin_list(target))),
        "plugin.on" | "plugin.off" => {
            plugin_switch(target, request, &request.target, action == "plugin.on")
        }
        "pins.list" => pins::pins_list(target),
        "pins.put" => pins::pins_put(target, request),
        "pins.remove" => pins::pins_remove(target, request),
        "bookmarks.list" => bookmarks::bookmarks_list(target),
        "bookmarks.add" => bookmarks::bookmarks_add(target, request),
        "bookmarks.edit" => bookmarks::bookmarks_edit(target, request),
        "bookmarks.remove" => bookmarks::bookmarks_remove(target, request),
        "layout.list" => layout::layout_list(target),
        "layout.save" => layout::layout_save(target, request),
        "layout.forget" => layout::layout_forget(target, request),
        "layout.desktop" => layout::layout_desktop(target, request),
        "chats.list" | "chats.show" | "inbox.list" | "waits.list" | "usage.show"
        | "servers.list" | "news.list" => reads::read(target, request),
        "chats.icon" => icons::icon(target, request, IconKind::Chat),
        "chats.sub" => subs::sub(target, request),
        "chats.fold" | "chats.unfold" => folds::fold(target, request),
        "chats.move" => moves::chat_move(target, request),
        "groups.icon" => icons::icon(target, request, IconKind::Group),
        "tabs.list" => tabs::tabs_list(target),
        "tabs.open" | "tabs.close" | "tabs.pin" | "tabs.unpin" => tabs::tabs_set(target, request),
        _ => Outcome::reply(agent_door::failed(
            action,
            &format!("unknown action \"{action}\""),
            "run wincraft help to see the commands",
        )),
    }
}

fn owner_of(name: &str) -> &str {
    name.split_once('.').map_or(name, |(owner, _)| owner)
}

fn cmd_list(target: &dyn Target) -> Value {
    let plugins = target.plugins();
    let commands: Vec<Value> = target
        .commands()
        .iter()
        .map(|entry| {
            let owner = owner_of(&entry.full_name);
            let on = plugins
                .iter()
                .find(|plugin| plugin.id == owner)
                .is_none_or(|plugin| plugin.works() || is_host(entry.id));
            json!({
                "name": entry.full_name,
                "label": entry.label,
                "risk": entry.risk.word(),
                "available": on,
            })
        })
        .collect();
    json!({ "commands": commands })
}

/// The app's own commands, a plugin's switch too, run while a plugin is off.
fn is_host(id: CommandId) -> bool {
    matches!(id, CommandId::Host(_))
}

/// Why the door does not run a command, if it does not.
pub(crate) fn command_refusal(entry: &CommandEntry) -> Option<(&'static str, String)> {
    if entry.risk == Risk::High {
        return Some((
            HIGH_RISK,
            "run it yourself from the palette, or ask the user to".to_string(),
        ));
    }
    let (owner, name) = entry
        .full_name
        .split_once('.')
        .unwrap_or((&entry.full_name, ""));
    if owner == BITWARDEN && !BITWARDEN_ALLOWED.contains(&name) {
        return Some((
            "refused: no Bitwarden secret goes through the agent door",
            "its settings, hotkey and on/off are reachable; secrets stay in the palette"
                .to_string(),
        ));
    }
    if entry.list {
        return Some((
            "refused: this command needs a pick from a list, which the door cannot make yet",
            "run it from the palette".to_string(),
        ));
    }
    None
}

fn cmd_run(target: &mut dyn Target, request: &Request) -> Outcome {
    let action = "cmd.run";
    let name = request.target.as_str();
    let Some(entry) = target
        .commands()
        .into_iter()
        .find(|entry| entry.full_name == name)
    else {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("no command named \"{name}\""),
            "wincraft cmd list shows every command",
        ));
    };
    if let Some((message, hint)) = command_refusal(&entry) {
        return Outcome::reply(agent_door::refused(action, message, &hint));
    }
    if let CommandId::Host(HostCommand::TogglePlugin(_)) = entry.id {
        let owner = owner_of(name).to_string();
        let on = target
            .plugins()
            .iter()
            .any(|plugin| plugin.id == owner && plugin.on);
        return plugin_switch(target, request, &owner, !on);
    }
    let owner = owner_of(name);
    let mut plugins = target.plugins().into_iter();
    if let Some(plugin) = plugins.find(|p| p.id == owner && !is_host(entry.id)) {
        if let Some((message, hint)) = plugin.stopped("run it again") {
            return Outcome::reply(agent_door::failed(action, &message, &hint));
        }
    }
    let plan = match target.plan(entry.id) {
        Ok(plan) => plan,
        Err(reason) => {
            let hint = "the message says what to do first";
            return Outcome::reply(agent_door::failed(action, &reason, hint));
        }
    };
    let mut changes = vec![Change::new(
        "command",
        name,
        "run",
        Value::Null,
        json!("run"),
    )];
    changes.extend(plan);
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    target.run(entry.id);
    // A command has no value to read back; it ran, and that is all.
    let verify = Verify {
        passed: true,
        checks: 0,
    };
    Outcome {
        reply: agent_door::changed(action, false, &changes, Some(verify)),
        done: Some(Done {
            what: format!("ran {}", entry.label),
            thing: None,
            changes,
            verify,
            undo: None,
        }),
    }
}

/// The reply and the record of a change that was made. A value that did
/// not read back as set fails, with the changes still listed.
fn finish(
    action: &str,
    changes: Vec<Change>,
    verify: Verify,
    what: String,
    undo: Option<Undo>,
) -> Outcome {
    let mut reply = agent_door::changed(action, false, &changes, Some(verify));
    if !verify.passed {
        reply["ok"] = json!(false);
        reply["error"] = json!({
            "code": "failed",
            "message": "the change did not read back as set",
            "hint": app().words("read the value again; the WinCraft log may say why"),
        });
    }
    Outcome {
        reply,
        done: Some(Done {
            what,
            thing: None,
            changes,
            verify,
            undo,
        }),
    }
}

fn plugin_list(target: &dyn Target) -> Value {
    let rows: Vec<Value> = target
        .plugins()
        .iter()
        .map(|plugin| {
            let mut row = json!({"id": plugin.id, "name": plugin.name, "on": plugin.on});
            if let Some(other) = plugin.run_by.filter(|_| plugin.on) {
                row["run_by"] = json!(other);
            }
            if let Some(other) = plugin.list_off.filter(|_| plugin.on) {
                row["list_off"] = json!(true);
                row["list_in"] = json!(other.name);
            }
            row
        })
        .collect();
    json!({ "plugins": rows })
}

fn plugin_switch(target: &mut dyn Target, request: &Request, id: &str, on: bool) -> Outcome {
    let action = request.action.as_str();
    if app().only_plugin().is_some() {
        return Outcome::reply(agent_door::refused(
            action,
            &format!("{} has no plugins to turn on or off", app().name),
            "wincraft help lists the commands",
        ));
    }
    let Some(plugin) = target.plugins().into_iter().find(|plugin| plugin.id == id) else {
        return Outcome::reply(agent_door::failed(
            action,
            &format!("no plugin \"{id}\""),
            "wincraft plugin list shows the plugin ids",
        ));
    };
    if plugin.on == on {
        return Outcome::reply(agent_door::changed(action, request.dry_run, &[], None));
    }
    let changes = vec![Change::new("plugin", id, "on", json!(plugin.on), json!(on))];
    if request.dry_run {
        return Outcome::reply(agent_door::changed(action, true, &changes, None));
    }
    target.set_plugin_on(id, on);
    let now = target
        .plugins()
        .into_iter()
        .find(|plugin| plugin.id == id)
        .is_some_and(|plugin| plugin.on == on);
    finish(
        action,
        changes,
        Verify {
            passed: now,
            checks: 1,
        },
        format!("turned {} {}", plugin.name, if on { "on" } else { "off" }),
        Some(Undo::Plugin {
            id: id.to_string(),
            on: plugin.on,
        }),
    )
}

/// Puts a change back, from the notice's Undo.
pub(super) fn undo(target: &mut dyn Target, undo: &Undo) {
    match undo {
        Undo::Setting { name, from } => {
            if let Err(reason) = target.set_setting(name, from.clone()) {
                log::warn!("agent undo of {name}: {reason}");
            }
        }
        Undo::Hotkey {
            plugin,
            action,
            from,
        } => target.set_hotkey(plugin, action, from),
        Undo::Hotkeys(was) => hotkey_reset::put(target, was),
        Undo::Page { id, was } => target.put_page_back(id, was),
        Undo::Plugin { id, on } => target.set_plugin_on(id, *on),
        Undo::Icon { kind, id, from } => {
            if !target.set_deck_icon(*kind, id, from.as_deref()) {
                log::warn!("agent undo of the icon of {id}: the list could not be written");
            }
        }
        Undo::Sub { id, from } => {
            if !target.set_sub(id, *from) {
                log::warn!("agent undo of the line of {id}: the list could not be written");
            }
        }
        Undo::Folds { id, from } => {
            if !target.set_folds(id, *from) {
                log::warn!("agent undo of the fold of {id}: the list could not be written");
            }
        }
        Undo::ChatHome { id, from } => {
            if !target.set_chat_home(id, from) {
                log::warn!("agent undo of the place of {id}: the group is gone, or the list could not be written");
            }
        }
        Undo::Bookmark { now, was } => bookmarks::put_back(target, now.as_deref(), was.as_ref()),
        Undo::Layout { plugin, kept } => {
            let edit = LayoutEdit::PutBack(kept.clone());
            if let Err(reason) = target.edit_layout(plugin, &edit) {
                log::warn!("agent undo of the saved layout: {reason}");
            }
        }
        Undo::Tab { id, to } => {
            if !target.set_chat_tab(id, *to) {
                log::warn!("agent undo of the tab of {id}: the tabs are out of reach");
            }
        }
    }
}
