//! The host as the agent door's `Target`, and the door's two messages.
//!
//! A request's `WM_COPYDATA` carries a pointer that is gone once the
//! WndProc returns, and it may come while the host is busy, so `take` only
//! copies the bytes into `PENDING`, posts `WM_APP_AGENT` to the host and
//! answers `TAKEN` at once. The request then runs from the message loop
//! like any other host message, through `with_host_or_later`: it waits for
//! a busy host instead of being dropped, and it never runs inside another
//! process's `SendMessage`, where COM calls a plugin makes would fail. The
//! reply goes back with `SMTO_BLOCK`, so nothing else reaches the host
//! while it waits for the caller's window.

use std::cell::RefCell;
use std::collections::BTreeMap;

use serde_json::{json, Value};
use windows_sys::Win32::Foundation::{HWND, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    PostMessageW, SendMessageTimeoutW, SMTO_ABORTIFHUNG, SMTO_BLOCK, WM_COPYDATA,
};

use super::{
    dispatch, ChatHome, FoldPlan, Folds, HotkeyRow, IconKind, IconPlan, MoveAsk, MovePlan,
    PageParts, PluginRow, ResetPlan, SubMarks, SubPlan, TabPlan, TabStand, Target,
};
use crate::core::agent_door::{self, Change, MAX_BYTES, REPLY_CODE, TAKEN};
use crate::core::agents::engine;
use crate::core::app::app;
use crate::core::claude_sessions::now_ms;
use crate::core::config::{SearchConfig, ThemeChoice, ThemeName};
use crate::core::host::{Host, WM_APP_AGENT};
use crate::core::hotkeys;
use crate::core::other_app;
use crate::core::quick_pins::{self, Ask, Held};
use crate::core::registry::{self, CommandEntry, SettingEntry};
use crate::core::saved_layout::{LayoutEdit, LayoutKept};
use crate::core::tips::{TipState, TipsConfig};
use crate::core::ui_bridge::{
    ActionKind, CommandId, HostCommand, HostRequest, HostSetting, LayoutSnapshot, ShortcutChange,
};
use crate::plugins::fleet::group_order::cli as move_cli;
use crate::plugins::fleet::icons::cli as deck_icons;
use crate::plugins::fleet::reads;
use crate::plugins::fleet::tabs_door;
use crate::plugins::fleet::{fold_cli, subs_cli};
use crate::search::bookmarks;
use crate::search::providers::shell;

const REPLY_TIMEOUT_MS: u32 = 2_000;

thread_local! {
    /// Requests taken and not run yet: the caller's window and the bytes.
    static PENDING: RefCell<Vec<(isize, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
}

/// Takes a request's `WM_COPYDATA` without the Host borrow; see the top.
pub(in crate::core::host) fn take(hwnd: HWND, sender: WPARAM, data: &COPYDATASTRUCT) -> LRESULT {
    let length = data.cbData as usize;
    let bytes = if data.lpData.is_null() || length > MAX_BYTES {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(data.lpData as *const u8, length) }.to_vec()
    };
    PENDING.with(|pending| pending.borrow_mut().push((sender as isize, bytes)));
    unsafe { PostMessageW(hwnd, WM_APP_AGENT, 0, 0) };
    TAKEN
}

impl Host {
    /// Runs every request taken so far and sends each its reply.
    pub(in crate::core::host) fn run_agent_requests(&mut self) {
        let pending = PENDING.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
        for (sender, bytes) in pending {
            let (reply_to, reply) = match agent_door::decode(&bytes) {
                Ok(envelope) => (envelope.reply_to, self.agent_request(&envelope.request)),
                Err(reason) => (
                    sender,
                    agent_door::failed("unknown", &reason, "send the request with wincraft.exe"),
                ),
            };
            send_reply(self.hwnd, reply_to, &reply);
        }
    }

    fn agent_request(&mut self, request: &agent_door::Request) -> Value {
        log::info!(
            "agent door: {} {}{}",
            request.action,
            request.target,
            if request.dry_run { " (dry run)" } else { "" }
        );
        let outcome = dispatch(self, request);
        let mut reply = outcome.reply;
        if let Some(done) = outcome.done {
            log::info!("agent door: an agent {}", done.what);
            self.after_agent_change(request, done, &mut reply);
        }
        reply
    }

    /// The title of the chat with this session id, when the chat list read
    /// it already; never a read of the files on the UI thread.
    pub(super) fn session_title(&self, session: &str) -> Option<String> {
        let chat = engine().chat_of(session)?;
        Target::chat_title(self, chat.key())
    }

    /// The key config.json keeps a command's shortcut under, by the name
    /// agents use. It is looked up at the moment of a change, so an Undo
    /// finds its command by name.
    fn shortcut_key(&self, name: &str) -> String {
        let command = Target::commands(self)
            .into_iter()
            .find(|entry| is_palette_command(entry.id) && entry.full_name == name);
        command.map_or_else(
            || name.to_string(),
            |entry| self.plugins.shortcut_id(entry.id),
        )
    }

    fn host_setting_value(&self, key: &str) -> Option<Value> {
        Some(match key {
            "start_with_windows" => json!(self.config.start_with_windows),
            "theme" => json!(self.config.theme.key()),
            "mode" => json!(self.config.mode.label().to_lowercase()),
            "check_updates" => json!(self.config.updates.check_daily),
            "download_updates_ahead" => json!(self.config.updates.download_ahead),
            "detailed_log" => json!(crate::core::detailed::on()),
            "agent_door" => json!(self.config.agent_door),
            "open_on_main_monitor" => json!(self.config.open_on_main_monitor),
            "chat_list_in_wincraft" => json!(self.config.chat_list_in_wincraft),
            "show_tips" => json!(self.config.tips.show),
            "show_tips_again" => json!(self.config.tips.state),
            "terminal_shell" => json!(self.config.search.terminal_shell),
            "terminal_custom" => json!(self.config.search.terminal_custom),
            "web_url" => json!(self.config.search.web_url),
            "ask_ai_site" => json!(self.config.search.ask_ai_site),
            "ask_ai_custom" => json!(self.config.search.ask_ai_custom),
            "file_search" => json!(self.config.search.everything),
            "file_search_fallback" => json!(self.config.search.file_search_fallback),
            "terminal_history" => json!(self.config.search.terminal_history),
            "rank_by_use" => json!(self.config.search.rank_by_use),
            _ => return None,
        })
    }

    fn set_host_value(&mut self, key: &str, value: &Value) -> Result<(), String> {
        let on = value.as_bool();
        let text = value.as_str().unwrap_or_default();
        // The page sends the search settings whole, with one changed.
        let search = |change: &dyn Fn(&mut SearchConfig)| {
            let mut next = self.config.search.clone();
            change(&mut next);
            HostSetting::Search(next)
        };
        let tips = |change: &dyn Fn(&mut TipsConfig)| {
            let mut next = self.config.tips.clone();
            change(&mut next);
            HostSetting::Tips(next)
        };
        let setting = match (key, on) {
            ("start_with_windows", Some(on)) => HostSetting::StartWithWindows(on),
            ("check_updates", Some(on)) => HostSetting::CheckUpdatesDaily(on),
            ("download_updates_ahead", Some(on)) => HostSetting::DownloadUpdatesAhead(on),
            ("detailed_log", Some(on)) => HostSetting::DetailedLog(on),
            ("open_on_main_monitor", Some(on)) => HostSetting::OpenOnMainMonitor(on),
            ("chat_list_in_wincraft", Some(true)) if !self.plugins.list_is_on() => {
                return Err(format!(
                    "{} is off: run wincraft plugin on fleet, then set it again",
                    app().list_name
                ))
            }
            ("chat_list_in_wincraft", Some(on)) => HostSetting::ChatList(on),
            ("show_tips", Some(on)) => tips(&|next| next.show = on),
            ("show_tips_again", _) => {
                let state: BTreeMap<String, TipState> =
                    serde_json::from_value(value.clone()).map_err(|err| err.to_string())?;
                tips(&|next| next.state = state.clone())
            }
            ("terminal_shell", _) if text == "PowerShell 7" && !shell::pwsh_installed() => {
                return Err("PowerShell 7 is not installed on this PC".to_string())
            }
            ("terminal_shell", _) => search(&|next| next.terminal_shell = text.to_string()),
            ("web_url", _) => search(&|next| next.web_url = text.to_string()),
            ("ask_ai_site", _) => search(&|next| next.ask_ai_site = text.to_string()),
            ("ask_ai_custom", _) => search(&|next| next.ask_ai_custom = text.to_string()),
            ("file_search", Some(on)) => search(&|next| next.everything = on),
            ("file_search_fallback", Some(on)) => search(&|next| next.file_search_fallback = on),
            ("terminal_history", Some(on)) => search(&|next| next.terminal_history = on),
            ("rank_by_use", Some(on)) => search(&|next| next.rank_by_use = on),
            ("theme", _) => HostSetting::Theme(
                ThemeName::from_key(text).ok_or_else(|| format!("no theme \"{text}\""))?,
            ),
            ("mode", _) => HostSetting::Mode(
                ThemeChoice::ALL
                    .into_iter()
                    .find(|mode| mode.label().eq_ignore_ascii_case(text))
                    .ok_or_else(|| format!("no mode \"{text}\""))?,
            ),
            _ => return Err(format!("{} cannot be set here", app().key(key))),
        };
        self.set_host_setting(setting);
        Ok(())
    }
}

/// Only these have a number, not a name, in their config.json key.
fn is_palette_command(id: CommandId) -> bool {
    let kind = ActionKind::Palette;
    matches!(id, CommandId::Plugin { kind: own, .. } if own == kind)
}

fn send_reply(host: HWND, to: isize, reply: &Value) {
    let bytes = serde_json::to_vec(reply).unwrap_or_default();
    let data = COPYDATASTRUCT {
        dwData: REPLY_CODE,
        cbData: bytes.len() as u32,
        lpData: bytes.as_ptr() as *mut std::ffi::c_void,
    };
    let mut result = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            to as HWND,
            WM_COPYDATA,
            host as WPARAM,
            &data as *const COPYDATASTRUCT as isize,
            SMTO_BLOCK | SMTO_ABORTIFHUNG,
            REPLY_TIMEOUT_MS,
            &mut result,
        )
    };
    if sent == 0 || result == 0 {
        log::warn!("agent door: the caller did not take the reply (it may have given up)");
    }
}

impl Target for Host {
    fn door_on(&self) -> bool {
        self.config.agent_door
    }

    fn commands(&self) -> Vec<CommandEntry> {
        registry::commands_of(self.plugins.slots.iter().map(|slot| slot.plugin.as_ref()))
    }

    fn plugins(&self) -> Vec<PluginRow> {
        self.plugins
            .slots
            .iter()
            .enumerate()
            .map(|(index, slot)| {
                let meta = slot.plugin.metadata();
                PluginRow {
                    id: meta.id.to_string(),
                    name: meta.name.to_string(),
                    on: self.plugins.is_switched_on(index),
                    run_by: other_app::alone(meta.id)
                        .filter(|_| slot.stepped_back.other_runs())
                        .map(|other| other.name),
                    list_off: other_app::alone(meta.id).filter(|_| slot.stepped_back.is_list_off()),
                }
            })
            .collect()
    }

    fn settings(&self) -> Vec<SettingEntry> {
        let mut all = registry::host_settings();
        all.extend(registry::settings_of(
            self.plugins.slots.iter().map(|slot| slot.plugin.as_ref()),
        ));
        all
    }

    fn settings_index(&self) -> Vec<crate::core::settings_index::Entry> {
        let snapshot = self.snapshot();
        crate::core::settings_index::build(&snapshot.plugins, &snapshot.shortcuts)
    }

    fn setting(&self, name: &str) -> Option<Value> {
        if let Some(key) = registry::host_setting(name) {
            return self.host_setting_value(key);
        }
        let (owner, key) = name.split_once('.')?;
        if key.starts_with('/') {
            // A dynamic field: its plugin says the value, as the page does.
            return self.plugins.index_of(owner).and_then(|index| {
                self.plugins.slots[index]
                    .plugin
                    .dynamic_fields()
                    .into_iter()
                    .find(|field| field.key == key)
                    .map(|field| field.value)
            });
        }
        self.plugins.settings_of(owner).get(key).cloned()
    }

    fn press_button(&mut self, plugin: &str, key: &str) {
        if registry::host_setting(&format!("{plugin}.{key}")) == Some("show_tips_again") {
            let mut next = self.config.tips.clone();
            next.reset();
            self.set_host_setting(HostSetting::Tips(next));
            return;
        }
        self.handle_request(HostRequest::PressButton {
            plugin: plugin.to_string(),
            key: key.to_string(),
        });
    }

    fn set_setting(&mut self, name: &str, value: Value) -> Result<(), String> {
        if let Some(key) = registry::host_setting(name) {
            return self.set_host_value(key, &value);
        }
        let (owner, key) = name
            .split_once('.')
            .ok_or_else(|| format!("\"{name}\" is not <plugin>.<key>"))?;
        self.handle_request(HostRequest::SetSetting {
            plugin: owner.to_string(),
            key: key.to_string(),
            value,
        });
        Ok(())
    }

    fn hotkeys(&self, owner: &str) -> Option<Vec<HotkeyRow>> {
        let index = self.plugins.index_of(owner);
        if index.is_none() && owner != app().id {
            return None;
        }
        let mut rows: Vec<HotkeyRow> = index
            .map(|index| {
                self.plugins
                    .hotkey_infos(index)
                    .into_iter()
                    .map(|info| HotkeyRow {
                        action: info.action,
                        label: info.label,
                        keys: info.binding,
                        default: info.default_binding,
                        registered: info.registered,
                    })
                    .collect()
            })
            .unwrap_or_default();
        // The palette's own hotkey and the shortcuts of palette commands,
        // which the Hotkeys page lists too.
        for info in self.shortcut_infos(&self.commands()) {
            let name = self.hotkey_name(&info.id);
            let (info_owner, action) = name.split_once('.').unwrap_or((&name, ""));
            if info_owner != owner || rows.iter().any(|row| row.action == action) {
                continue;
            }
            rows.push(HotkeyRow {
                action: action.to_string(),
                label: info.label,
                keys: info.binding,
                default: info.default_binding,
                registered: info.registered,
            });
        }
        Some(rows)
    }

    fn hotkey_name(&self, typed: &str) -> String {
        let command = Target::commands(self).into_iter().find(|entry| {
            is_palette_command(entry.id) && self.plugins.shortcut_id(entry.id) == typed
        });
        command.map_or_else(|| typed.to_string(), |entry| entry.full_name)
    }

    fn set_hotkey(&mut self, plugin: &str, action: &str, keys: &str) {
        let is_hotkey_action = self.plugins.index_of(plugin).is_some_and(|index| {
            self.plugins
                .hotkey_infos(index)
                .iter()
                .any(|info| info.action == action)
        });
        if !is_hotkey_action {
            self.handle_request(HostRequest::SetShortcuts(vec![ShortcutChange {
                id: self.shortcut_key(&format!("{plugin}.{action}")),
                binding: Some(keys.to_string()),
            }]));
        } else if hotkeys::parse(keys).is_ok() {
            self.handle_request(HostRequest::SetHotkey {
                plugin: plugin.to_string(),
                action: action.to_string(),
                binding: keys.to_string(),
            });
        } else {
            // An undo back to no keys, or to a chord, which `SetHotkey`
            // does not take.
            self.plugins.set_shortcut_text(plugin, action, keys);
            self.show_warnings();
            self.publish();
        }
    }

    fn hotkeys_page(&self) -> Vec<HotkeyRow> {
        self.shortcut_infos(&self.commands())
            .into_iter()
            .map(|info| HotkeyRow {
                action: self.hotkey_name(&info.id),
                label: info.label,
                keys: info.binding,
                default: info.default_binding,
                registered: info.registered,
            })
            .collect()
    }

    fn set_hotkeys(&mut self, mut changes: Vec<ShortcutChange>) {
        for change in &mut changes {
            change.id = self.shortcut_key(&change.id);
        }
        self.handle_request(HostRequest::SetShortcuts(changes));
    }

    fn reset_plan(&self, plugin: &str) -> Option<ResetPlan> {
        let index = self.plugins.index_of(plugin)?;
        Some(ResetPlan {
            now: self.plugins.config(plugin)?.clone(),
            defaults: self.plugins.defaults_of(index),
            loses: self.plugins.slots[index].plugin.reset_loses(),
        })
    }

    fn reset_page(&mut self, plugin: &str) {
        self.handle_request(HostRequest::ResetPlugin(plugin.to_string()));
    }

    fn put_page_back(&mut self, plugin: &str, was: &PageParts) {
        self.plugins.put_config_back(plugin, was);
        self.show_warnings();
        self.publish();
    }

    fn hotkey_holder(&self, keys: &str) -> Option<String> {
        let wanted = hotkeys::parse(keys).ok()?;
        if self
            .plugins
            .palette_hotkey
            .is_some_and(|(held, ok)| ok && hotkeys::same(held, wanted))
        {
            return Some(app().key("palette"));
        }
        for (index, slot) in self.plugins.slots.iter().enumerate() {
            let held = slot
                .registered
                .iter()
                .find(|entry| entry.active && entry.ok && hotkeys::same(entry.hotkey, wanted));
            if let Some(entry) = held {
                return Some(format!(
                    "{}.{}",
                    slot.plugin.metadata().id,
                    self.plugins.action_name(index, entry.action_id)
                ));
            }
        }
        self.shortcut_keys
            .iter()
            .find(|(_, press, ok)| *ok && hotkeys::same(press.hotkey, wanted))
            .map(|(_, press, _)| match press.plain {
                Some(id) => self.hotkey_name(&self.plugins.shortcut_id(id)),
                None => app().words("a WinCraft chord").into_owned(),
            })
    }

    fn set_plugin_on(&mut self, id: &str, on: bool) {
        self.handle_request(HostRequest::SetPluginEnabled {
            id: id.to_string(),
            enabled: on,
        });
    }

    fn run(&mut self, id: CommandId) {
        self.handle_request(HostRequest::RunCommand(id));
    }

    fn plan(&self, id: CommandId) -> Result<Vec<Change>, String> {
        if id != CommandId::Host(HostCommand::UpdateAll) {
            return Ok(Vec::new());
        }
        if let Some(reason) = self.update_all_blocked() {
            return Err(reason);
        }
        let new = self.update_all_plan().into_iter();
        Ok(new
            .map(|(app, from, to)| Change::new("app", app, "version", json!(from), json!(to)))
            .collect())
    }

    fn pins(&self) -> Option<Vec<Held>> {
        // Fleet only shows what WinCraft's QuickJump holds; `fleet pins`
        // asks WinCraft itself.
        quick_pins::held().filter(|_| app().has_plugin("quick_jump"))
    }

    fn ask_pins(&mut self, ask: Ask) {
        quick_pins::ask_now(ask);
    }

    fn layout(&mut self) -> Option<LayoutSnapshot> {
        let slots = self.plugins.slots.iter_mut().filter(|slot| slot.enabled);
        slots
            .map(|slot| slot.plugin.layout_snapshot())
            .find_map(|layout| layout)
    }

    fn edit_layout(&mut self, plugin: &str, edit: &LayoutEdit) -> Result<LayoutKept, String> {
        let index = self.plugins.index_of(plugin);
        let Some(index) = index.filter(|index| self.plugins.slots[*index].enabled) else {
            return Err(format!("{plugin} is off"));
        };
        let kept = self.plugins.slots[index].plugin.edit_layout(edit);
        self.send_layout();
        kept
    }

    fn bookmarks(&self) -> Option<bookmarks::Shared> {
        app().has_palette.then(bookmarks::shared)
    }

    fn bookmarks_changed(&mut self) {
        self.publish();
    }

    fn chat_title(&self, id: &str) -> Option<String> {
        // What Fleet read last; never a read of the files on the UI
        // thread.
        engine()
            .find(|known| known == id, now_ms())
            .pop()
            .map(|known| known.record.title)
    }

    fn deck_icon_plan(
        &self,
        kind: IconKind,
        who: &str,
        emoji: &str,
    ) -> Result<IconPlan, (String, String)> {
        deck_icons::door_plan(kind, who, emoji)
    }

    fn set_deck_icon(&mut self, kind: IconKind, id: &str, emoji: Option<&str>) -> bool {
        deck_icons::door_set(kind, id, emoji)
    }

    fn deck_icon(&self, kind: IconKind, id: &str) -> Option<String> {
        deck_icons::door_read(kind, id)
    }

    fn sub_plan(&self, who: &str, wanted: &str) -> Result<SubPlan, (String, String)> {
        subs_cli::door_plan(who, wanted)
    }

    fn set_sub(&mut self, id: &str, marks: SubMarks) -> bool {
        subs_cli::door_set(id, marks)
    }

    fn sub_marks(&self, id: &str) -> Option<SubMarks> {
        subs_cli::door_read(id)
    }

    fn fold_plan(&self, who: &str, side: &str, on: bool) -> Result<FoldPlan, (String, String)> {
        fold_cli::door_plan(who, side, on)
    }

    fn set_folds(&mut self, id: &str, folds: Folds) -> bool {
        fold_cli::door_set(id, folds)
    }

    fn folds(&self, id: &str) -> Option<Folds> {
        fold_cli::door_read(id)
    }

    fn move_plan(&self, who: &str, ask: &MoveAsk) -> Result<MovePlan, (String, String)> {
        move_cli::door_plan(who, ask)
    }

    fn set_chat_home(&mut self, id: &str, home: &ChatHome) -> bool {
        move_cli::door_set(id, home)
    }

    fn chat_home(&self, id: &str) -> Option<ChatHome> {
        move_cli::door_read(id)
    }

    fn fleet_read(&self, read: &reads::Read) -> Result<Value, (String, String)> {
        reads::door(read)
    }

    fn chat_tabs(&self) -> Result<Value, (String, String)> {
        tabs_door::door_list()
    }

    fn chat_tab_plan(&self, who: &str) -> Result<TabPlan, (String, String)> {
        tabs_door::door_plan(who)
    }

    fn set_chat_tab(&mut self, id: &str, to: TabStand) -> bool {
        tabs_door::door_set(id, to)
    }

    fn chat_tab(&self, id: &str) -> Option<TabStand> {
        tabs_door::door_read(id)
    }
}
