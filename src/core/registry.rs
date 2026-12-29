//! The list of everything an agent or a script may call: WinCraft's own
//! commands, each plugin's palette commands and each plugin's settings, with
//! stable public names and a risk. It only reads what the plugins declare, so
//! it is pure and runs in tests without a window.
//!
//! Public names: "wincraft.<name>" for the host, "<plugin id>.<name>" for a
//! plugin command and "<plugin id>.<key>" for a setting.

use crate::core::app::{app, App};
use crate::core::traits::{FieldKind, PaletteCommand, Risk, WinCraftPlugin};
use crate::core::ui_bridge::{ActionKind, CommandId, HostCommand};
use crate::search::ask_ai::SITE_NAMES;
use crate::search::providers::shell::SHELL_NAMES;

/// The palette title of the detailed-log switch; its state shows beside it.
pub const DETAILED_LOG_TITLE: &str = "Detailed log";

/// The host's own commands in palette order, with their palette labels.
/// "Turn <plugin> on or off" is per plugin and is added by `commands`.
pub const HOST_COMMANDS: [(HostCommand, &str); 17] = [
    (HostCommand::OpenSettings, "Open settings"),
    (HostCommand::OpenStore, "Plugin store"),
    (HostCommand::OpenLayout, "Saved window layout"),
    (HostCommand::OpenAbout, "About WinCraft"),
    (HostCommand::OpenConfig, "Open the config file"),
    (HostCommand::OpenLog, "Open the log file"),
    (HostCommand::UpdateAll, "Update all"),
    (HostCommand::UpdateWinCraft, "Update WinCraft"),
    (HostCommand::UpdateFleet, "Update Fleet"),
    (HostCommand::OpenFleet, "Open the Fleet app"),
    (HostCommand::DetailedLog, DETAILED_LOG_TITLE),
    (
        HostCommand::DetailedLogMark,
        "Detailed log: Mark this moment",
    ),
    (
        HostCommand::DetailedLogReport,
        "Detailed log: Save a report",
    ),
    (
        HostCommand::DetailedLogDelete,
        "Detailed log: Delete the files",
    ),
    (
        HostCommand::PaletteCentre,
        "Palette: Move back to the centre",
    ),
    (HostCommand::MarkAllSeen, "Mark all windows as seen"),
    (HostCommand::Exit, "Quit WinCraft"),
];

/// The host commands that `app` has something for.
pub fn host_commands(app: &'static App) -> impl Iterator<Item = (HostCommand, &'static str)> {
    HOST_COMMANDS
        .into_iter()
        .filter(move |(command, _)| match command {
            HostCommand::OpenStore => app.has_store,
            HostCommand::OpenLayout => app.has_plugin("layout_keeper"),
            HostCommand::PaletteCentre => app.has_palette,
            HostCommand::MarkAllSeen => app.has_plugin("window_deck"),
            HostCommand::UpdateAll | HostCommand::UpdateFleet | HostCommand::OpenFleet => {
                app.only_plugin().is_none()
            }
            _ => true,
        })
}

/// The palette commands of a plugin that `app` can run: one that shows rows
/// to pick from needs the palette to show them in.
pub fn plugin_commands(app: &App, plugin: &dyn WinCraftPlugin) -> Vec<PaletteCommand> {
    let mut commands = plugin.palette_commands();
    commands.retain(|command| app.has_palette || !command.list);
    commands
}

const THEMES: [&str; 5] = ["classic", "fluent", "terminal", "paper", "high-contrast"];
const MODES: [&str; 3] = ["system", "light", "dark"];

/// WinCraft's own settings an agent reaches, as "wincraft.<key>". The
/// door reads and sets them in `host::agent::target`.
const HOST_SETTINGS: [(&str, &str, &str, FieldKind); 20] = [
    (
        "start_with_windows",
        "Start with Windows",
        "WinCraft starts when you sign in.",
        FieldKind::Toggle,
    ),
    (
        "theme",
        "Theme",
        "How WinCraft looks.",
        FieldKind::Choice(&THEMES),
    ),
    (
        "mode",
        "Light or dark",
        "System follows Windows.",
        FieldKind::Choice(&MODES),
    ),
    (
        "check_updates",
        "Check for updates automatically",
        "Asks GitHub every hour; nothing installs on its own.",
        FieldKind::Toggle,
    ),
    (
        "download_updates_ahead",
        "Download updates ahead",
        "A newer release is downloaded and checked, so Update now takes seconds.",
        FieldKind::Toggle,
    ),
    (
        "detailed_log",
        "Detailed log",
        "Records more for a bug hunt.",
        FieldKind::Toggle,
    ),
    (
        "agent_door",
        "Let agents change WinCraft",
        "Only the user changes this switch.",
        FieldKind::Toggle,
    ),
    (
        MAIN_MONITOR_KEY,
        "Open on the main monitor",
        "The palette, Settings, Quick access and WinCraft's other windows open on the main monitor of Windows, wherever the mouse is.",
        FieldKind::Toggle,
    ),
    (
        CHAT_LIST_KEY,
        CHAT_LIST_LABEL,
        CHAT_LIST_HELP,
        FieldKind::Toggle,
    ),
    (
        "show_tips",
        "Show tips",
        "Short hints in the palette and on empty pages. Each one goes away after a few shows.",
        FieldKind::Toggle,
    ),
    (
        "show_tips_again",
        "Tips seen",
        "Brings back tips that were dismissed or seen. Its value is what each tip has done.",
        FieldKind::Button("Show all tips again"),
    ),
    (
        "terminal_shell",
        "Terminal shell",
        "What commands typed after > run in. Custom takes the command line of terminal_custom.",
        FieldKind::Choice(&SHELL_NAMES),
    ),
    (
        "terminal_custom",
        "Custom command",
        "Used while terminal_shell is Custom. The command goes where {cmd} is, and the folder where {cwd} is.",
        FieldKind::Text,
    ),
    (
        "web_url",
        "Web search address",
        "What Search the web opens. {query} is where the words go.",
        FieldKind::Text,
    ),
    (
        "ask_ai_site",
        "Ask AI site",
        "The website Ask AI and the ? prefix open with the question. Custom URL takes ask_ai_custom.",
        FieldKind::Choice(&SITE_NAMES),
    ),
    (
        "ask_ai_custom",
        "Custom AI address",
        "Used while ask_ai_site is Custom URL. {query} is where the question goes.",
        FieldKind::Text,
    ),
    (
        "file_search",
        "File search: Everything, then Windows index",
        "Finds files and folders on every disk while you type, and after the . prefix.",
        FieldKind::Toggle,
    ),
    (
        "file_search_fallback",
        "Use the Windows index when Everything is not running",
        "Off means no file search without Everything.",
        FieldKind::Toggle,
    ),
    (
        "terminal_history",
        "Remember terminal history",
        "Keeps the last 100 commands run from the palette, on this PC only.",
        FieldKind::Toggle,
    ),
    (
        "rank_by_use",
        "Learn from my picks",
        "Results you pick often move up. On this PC only.",
        FieldKind::Toggle,
    ),
];

/// The settings of the palette and its tips.
const PALETTE_KEYS: [&str; 11] = [
    "show_tips",
    "show_tips_again",
    "terminal_shell",
    "terminal_custom",
    "web_url",
    "ask_ai_site",
    "ask_ai_custom",
    "file_search",
    "file_search_fallback",
    "terminal_history",
    "rank_by_use",
];

/// Only in WinCraft: Fleet has one window, and it opens where it was.
const MAIN_MONITOR_KEY: &str = "open_on_main_monitor";

/// Only in an app where the chat list is one tool of many. Its row is on
/// that tool's page.
pub const CHAT_LIST_KEY: &str = "chat_list_in_wincraft";
pub const CHAT_LIST_LABEL: &str = "Show the chat list in WinCraft";
pub const CHAT_LIST_HELP: &str = "Fleet is the app for your chats now. Turn this on to have the list in WinCraft too, for example while Fleet is not installed. While Fleet runs, only Fleet shows the list.";

fn has_host_setting(key: &str) -> bool {
    let of_many_tools = [CHAT_LIST_KEY, MAIN_MONITOR_KEY].contains(&key);
    (app().has_palette || !PALETTE_KEYS.contains(&key))
        && (app().only_plugin().is_none() || !of_many_tools)
}

/// Why only the user may change this setting, if so. Agents can read it.
pub fn only_the_user_sets(name: &str) -> Option<&'static str> {
    match host_setting(name)? {
        "agent_door" => Some("only the user switches the agent door"),
        "terminal_custom" => {
            Some("only the user chooses the program that commands typed after > run in")
        }
        _ => None,
    }
}

/// The key of a setting the app itself owns, out of its full name. In Fleet
/// the app and its one tool share the id `fleet`, so the id does not tell.
pub fn host_setting(name: &str) -> Option<&str> {
    let key = name.strip_prefix(app().id)?.strip_prefix('.')?;
    HOST_SETTINGS
        .iter()
        .any(|(own, ..)| *own == key && has_host_setting(key))
        .then_some(key)
}

/// `HOST_SETTINGS` as registry entries.
pub fn host_settings() -> Vec<SettingEntry> {
    HOST_SETTINGS
        .iter()
        .filter(|(key, ..)| has_host_setting(key))
        .map(|(key, label, help, kind)| SettingEntry {
            full_name: app().key(key),
            label: app().words(label).into_owned(),
            help: app().words(help).into_owned(),
            kind: *kind,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Host,
    Plugin,
}

#[derive(Clone, Debug)]
pub struct CommandEntry {
    pub full_name: String,
    pub label: String,
    pub hint: String,
    pub risk: Risk,
    pub kind: Kind,
    pub id: CommandId,
    /// Enter shows rows to pick from instead of running it.
    pub list: bool,
    /// It asks before it runs. It asks in the palette, so in an app without
    /// one it can have no shortcut.
    pub asks: bool,
}

#[derive(Clone, Debug)]
pub struct SettingEntry {
    pub full_name: String,
    pub label: String,
    pub help: String,
    pub kind: FieldKind,
}

/// Every command, for the plugins in the order the host holds them: the
/// host's own first, then for each plugin its on/off switch and its palette
/// commands. A `CommandId::Plugin` index is the plugin's place in `plugins`.
pub fn commands(plugins: &[Box<dyn WinCraftPlugin>]) -> Vec<CommandEntry> {
    commands_of(plugins.iter().map(|plugin| plugin.as_ref()))
}

/// `commands` for plugins held some other way, such as the host's slots.
pub fn commands_of<'a>(
    plugins: impl IntoIterator<Item = &'a dyn WinCraftPlugin>,
) -> Vec<CommandEntry> {
    let mut entries: Vec<CommandEntry> = host_commands(app())
        .map(|(command, label)| CommandEntry {
            full_name: app().key(command.name()),
            label: app().words(label).into_owned(),
            hint: String::new(),
            risk: command.risk(),
            kind: Kind::Host,
            id: CommandId::Host(command),
            list: false,
            asks: command == HostCommand::DetailedLogDelete,
        })
        .collect();
    for (index, plugin) in plugins.into_iter().enumerate() {
        let meta = plugin.metadata();
        let toggle = HostCommand::TogglePlugin(index);
        if app().only_plugin().is_none() {
            entries.push(CommandEntry {
                full_name: format!("{}.{}", meta.id, toggle.name()),
                label: format!("Turn {} on or off", meta.name),
                hint: String::new(),
                risk: toggle.risk(),
                kind: Kind::Host,
                id: CommandId::Host(toggle),
                list: false,
                asks: false,
            });
        }
        for command in plugin_commands(app(), plugin) {
            entries.push(CommandEntry {
                full_name: format!("{}.{}", meta.id, command.name),
                label: command.label.to_string(),
                hint: command.hint.to_string(),
                risk: command.risk,
                kind: Kind::Plugin,
                id: CommandId::Plugin {
                    index,
                    kind: ActionKind::Palette,
                    action: command.id,
                },
                list: command.list,
                asks: !command.confirm.is_empty(),
            });
        }
    }
    entries
}

/// Every setting field the plugins declare, and the dynamic ones they show
/// now, as "<plugin id>.<key>".
pub fn settings(plugins: &[Box<dyn WinCraftPlugin>]) -> Vec<SettingEntry> {
    settings_of(plugins.iter().map(|plugin| plugin.as_ref()))
}

/// `settings` for plugins held some other way.
pub fn settings_of<'a>(
    plugins: impl IntoIterator<Item = &'a dyn WinCraftPlugin>,
) -> Vec<SettingEntry> {
    plugins
        .into_iter()
        .flat_map(|plugin| {
            let id = plugin.metadata().id;
            // Dynamic fields (one per monitor, a hook link) exist only
            // while the plugin runs; their keys are JSON pointers.
            let dynamic = plugin
                .dynamic_fields()
                .into_iter()
                .map(move |field| SettingEntry {
                    full_name: format!("{id}.{}", field.key),
                    label: field.label,
                    help: field.help,
                    kind: field.kind,
                });
            plugin
                .settings_fields()
                .into_iter()
                .map(move |field| SettingEntry {
                    full_name: format!("{id}.{}", field.key),
                    label: field.label.to_string(),
                    help: app().words(field.help).into_owned(),
                    kind: field.kind,
                })
                .chain(dynamic)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests;
