//! Fleet's "Connect to Claude Code" button: adds WinCraft's hook
//! (`wincraft.exe --claude-hook`) to the user's Claude Code
//! `settings.json`, or takes it out again. Only on the user's click
//! (Principle 1). Every other key and hook stays exactly as it was, in its
//! order; the file is parsed, edited and written through a temporary file,
//! and never written when it cannot be read as JSON.
//!
//! WinCraft and Fleet share one entry, or every question would be held
//! twice. Whoever connected first owns it: its command names that app's
//! exe. For the other app it counts as connected while that exe is there,
//! and Connect then only repairs it. Disconnect takes it out for both.

use std::path::{Path, PathBuf};

use deck_engine::json::Json;
use serde_json::Value;

use super::FLAG;
use crate::apps::{ALL, WINCRAFT};
use crate::core::app::{app, App};
use crate::core::config;

/// The events the hook needs, in the order they are added.
pub const EVENTS: [&str; 6] = [
    "PreToolUse",
    "PermissionRequest",
    "Notification",
    "PostToolUse",
    "UserPromptSubmit",
    "Stop",
];
/// The events that only make a session in a terminal show at once and leave
/// at once. Connect adds them too; a hook from before 0.27 has none of them
/// and works all the same.
pub const MORE_EVENTS: [&str; 2] = ["SessionStart", "SessionEnd"];
/// Claude Code stops a hook that takes longer, in seconds: the events
/// that only mark a chat.
const TIMEOUT_S: u64 = 5;
/// The events a question or an approval can wait on Fleet's card
/// for: their hook may wait the hold time, plus this much room.
const HOLD_EVENTS: [&str; 2] = ["PreToolUse", "PermissionRequest"];
const HOLD_ROOM_S: u64 = 30;
/// The creator's own hook script, which marks chats the old way.
const OTHER_HOOK: &str = "claude-attention";

/// Where Claude Code keeps the user's settings: `CLAUDE_CONFIG_DIR` when
/// set, else `%USERPROFILE%\.claude`.
pub fn settings_path() -> Option<PathBuf> {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".claude"))
        })?;
    Some(dir.join("settings.json"))
}

/// The command Claude Code runs. Forward slashes work in both shells
/// Claude Code may use on Windows (Git Bash and cmd).
pub fn command_for(exe: &Path) -> String {
    format!("\"{}\" {FLAG}", exe.to_string_lossy().replace('\\', "/"))
}

/// The timeout WinCraft's hook needs for `event` with this hold time.
/// Older WinCraft versions wrote 5 s for every event.
pub fn timeout_for(event: &str, hold_s: u64) -> u64 {
    if HOLD_EVENTS.contains(&event) {
        hold_s + HOLD_ROOM_S
    } else {
        TIMEOUT_S
    }
}

/// The exe a hook command runs: the text in its first quotes, or all before
/// the flag.
fn exe_of(command: &str) -> &str {
    let command = command.trim();
    match command
        .strip_prefix('"')
        .and_then(|rest| rest.split_once('"'))
    {
        Some((exe, _)) => exe,
        None => command.split(FLAG).next().unwrap_or_default().trim(),
    }
}

/// The app of ours whose hook this command is. The exe's name says it: a
/// folder can have the other app's name in it.
pub fn owner(command: &str) -> Option<&'static App> {
    let lower = command.to_lowercase();
    if !lower.contains(FLAG) {
        return None;
    }
    let exe = exe_of(&lower);
    let name = exe.rsplit(['/', '\\']).next().unwrap_or(exe);
    ALL.into_iter()
        .find(|app| name.starts_with(app.id))
        // Every version of WinCraft took any command with its name for its
        // own, a renamed exe in its folder too.
        .or_else(|| lower.contains(WINCRAFT.id).then_some(&WINCRAFT))
}

/// Whether a hook command is the hook of WinCraft or of Fleet.
pub fn is_ours(command: &str) -> bool {
    owner(command).is_some()
}

fn is_owned_by(command: &str, app: &App) -> bool {
    owner(command).is_some_and(|owner| owner.id == app.id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Connected,
    NotConnected,
    /// The creator's own hook script marks chats, and WinCraft's is off.
    Other,
    /// Both hooks are in.
    ConnectedAndOther,
    /// The file is there but is not JSON.
    Unreadable,
    /// WinCraft's hook is in, with a timeout too short for a question to
    /// wait on the card (an older WinCraft wrote it). Connect updates it.
    Outdated,
    /// The exe the hook runs is gone. Connect puts this app's in its place.
    Broken,
    /// An event runs the hook of both apps. Connect keeps one.
    Twice,
}

impl Status {
    pub fn line(self) -> &'static str {
        match self {
            Status::Broken => {
                "The connection is broken: the program it starts is gone. Click Connect to Claude Code to repair it"
            }
            Status::Twice => {
                "WinCraft and Fleet are both connected, so Claude Code tells each question twice. Click Connect to Claude Code to keep one connection"
            }
            Status::Connected => "Connected to Claude Code",
            Status::NotConnected => "Not connected",
            Status::Other => "Another hook already marks chats (claude-attention.py)",
            Status::ConnectedAndOther => {
                "Connected to Claude Code. Another hook also marks chats (claude-attention.py)"
            }
            Status::Unreadable => "Not connected: settings.json is not valid JSON",
            Status::Outdated => {
                "Connected, but the hook needs an update. Click Connect to Claude Code again, so a question can wait on the card"
            }
        }
    }

    pub fn connected(self) -> bool {
        matches!(self, Status::Connected | Status::ConnectedAndOther)
    }
}

fn hook_lists(root: &Json) -> impl Iterator<Item = (&str, &Json)> {
    let hooks = match root.get("hooks") {
        Some(Json::Object(entries)) => entries.as_slice(),
        _ => &[],
    };
    hooks.iter().map(|(event, groups)| (event.as_str(), groups))
}

/// Every hook of one event's list of groups.
fn hooks_of(groups: &Json) -> Vec<&Json> {
    let Json::Array(groups) = groups else {
        return Vec::new();
    };
    groups
        .iter()
        .filter_map(|group| match group.get("hooks") {
            Some(Json::Array(hooks)) => Some(hooks),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Every hook command of one event's list of groups.
fn commands(groups: &Json) -> Vec<&str> {
    hooks_of(groups)
        .into_iter()
        .filter_map(|hook| hook.get("command").and_then(Json::as_str))
        .collect()
}

/// A hook's timeout in seconds; None when it has none.
fn timeout_of(hook: &Json) -> Option<u64> {
    match hook.get("timeout") {
        Some(Json::Leaf(value)) => value.as_u64(),
        _ => None,
    }
}

/// Whether one of WinCraft's hooks in `event` has a timeout too short for
/// this hold time.
fn too_short(event: &str, groups: &Json, hold_s: u64) -> bool {
    let needed = timeout_for(event, hold_s);
    hooks_of(groups).into_iter().any(|hook| {
        hook.get("command")
            .and_then(Json::as_str)
            .is_some_and(is_ours)
            && timeout_of(hook).is_some_and(|timeout| timeout < needed)
    })
}

/// The status of settings.json's text for this hold time, in seconds;
/// None for a file that is not there. `there` says whether an exe exists.
pub fn status(text: Option<&str>, hold_s: u64, there: &dyn Fn(&Path) -> bool) -> Status {
    let Some(text) = text else {
        return Status::NotConnected;
    };
    let Ok(root) = serde_json::from_str::<Json>(config::strip_bom(text)) else {
        return Status::Unreadable;
    };
    let lists: Vec<(&str, Vec<&str>)> = hook_lists(&root)
        .map(|(event, groups)| (event, commands(groups)))
        .collect();
    let connected = EVENTS.iter().all(|wanted| {
        lists
            .iter()
            .any(|(event, commands)| event == wanted && commands.iter().any(|c| is_ours(c)))
    });
    let other = lists
        .iter()
        .flat_map(|(_, commands)| commands)
        .any(|command| command.contains(OTHER_HOOK));
    let outdated = hook_lists(&root).any(|(event, groups)| too_short(event, groups, hold_s));
    let twice = lists.iter().any(|(_, commands)| {
        let has = |app: &&App| commands.iter().any(|command| is_owned_by(command, app));
        ALL.iter().all(has)
    });
    let broken = lists
        .iter()
        .flat_map(|(_, commands)| commands)
        .any(|command| is_ours(command) && !there(Path::new(exe_of(command))));
    match (connected, other) {
        _ if broken => Status::Broken,
        (true, _) if twice => Status::Twice,
        (true, _) if outdated => Status::Outdated,
        (true, true) => Status::ConnectedAndOther,
        (true, false) => Status::Connected,
        (false, true) => Status::Other,
        (false, false) => Status::NotConnected,
    }
}

/// The app whose hook is in settings.json's text; None when none is.
fn owner_in(text: &str) -> Option<&'static App> {
    let root: Json = serde_json::from_str(config::strip_bom(text)).ok()?;
    let found = hook_lists(&root)
        .flat_map(|(_, groups)| commands(groups))
        .find_map(owner);
    found
}

/// The program of our hook in settings.json's text when it is not there.
fn gone_in(text: &str, there: &dyn Fn(&Path) -> bool) -> Option<String> {
    let root: Json = serde_json::from_str(config::strip_bom(text)).ok()?;
    let found = hook_lists(&root)
        .flat_map(|(_, groups)| commands(groups))
        .filter(|command| is_ours(command))
        .map(exe_of)
        .find(|exe| !there(Path::new(exe)))
        .map(str::to_string);
    found
}

/// The command to connect with: this app's, unless the other app's hook is
/// the one that is in and its exe is there.
fn command_to_keep(root: &Json, command: &str, there: &dyn Fn(&Path) -> bool) -> String {
    let in_file: Vec<&str> = hook_lists(root)
        .flat_map(|(_, groups)| commands(groups))
        .filter(|command| is_ours(command))
        .collect();
    let own = in_file.iter().any(|command| is_owned_by(command, app()));
    in_file
        .into_iter()
        .find(|kept| !own && there(Path::new(exe_of(kept))))
        .unwrap_or(command)
        .to_string()
}

fn group_has(group: &Json, wanted: &dyn Fn(&str) -> bool) -> bool {
    let Some(Json::Array(hooks)) = group.get("hooks") else {
        return false;
    };
    let mut commands = hooks
        .iter()
        .filter_map(|hook| hook.get("command").and_then(Json::as_str));
    commands.any(wanted)
}

/// Takes the hooks `gone` names out of one event's list, and the groups
/// that held nothing else. Whether it took any.
fn take_out(groups: &mut Vec<Json>, gone: &dyn Fn(&str) -> bool) -> bool {
    let mut changed = false;
    groups.retain_mut(|group| {
        let Some(Json::Array(list)) = group.get_mut("hooks") else {
            return true;
        };
        let count = list.len();
        list.retain(|hook| !hook.get("command").and_then(Json::as_str).is_some_and(gone));
        changed |= list.len() != count;
        list.len() == count || !list.is_empty()
    });
    changed
}

fn parse(text: &str) -> Result<Json, String> {
    let root: Json = serde_json::from_str(config::strip_bom(text))
        .map_err(|err| format!("it is not valid JSON ({err})"))?;
    match root {
        Json::Object(_) => Ok(root),
        _ => Err("it is not a JSON object".to_string()),
    }
}

fn write_out(root: &Json, newline: bool) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(root).map_err(|err| err.to_string())?;
    if newline {
        text.push('\n');
    }
    Ok(text)
}

fn our_group(event: &str, command: &str, hold_s: u64) -> Json {
    let hook = vec![
        ("type".to_string(), Json::text("command")),
        ("command".to_string(), Json::text(command)),
        (
            "timeout".to_string(),
            Json::Leaf(Value::from(timeout_for(event, hold_s))),
        ),
    ];
    let mut group = Vec::new();
    // The question card is the only PreToolUse the hook needs, so Claude
    // Code does not start WinCraft before every other tool.
    if event == "PreToolUse" {
        group.push(("matcher".to_string(), Json::text("AskUserQuestion")));
    }
    group.push(("hooks".to_string(), Json::Array(vec![Json::Object(hook)])));
    Json::Object(group)
}

/// settings.json's text with our hook in every event, once, with timeouts
/// long enough for this hold time; None when it is in already so. `text`
/// None is a file not there yet. `command` is this app's; the other app's
/// stays when it works (`command_to_keep`).
pub fn connect(
    text: Option<&str>,
    command: &str,
    hold_s: u64,
    there: &dyn Fn(&Path) -> bool,
) -> Result<Option<String>, String> {
    let root = root_of(text)?;
    let command = command_to_keep(&root, command, there);
    put(root, text, &command, hold_s)
}

/// `connect` with this app's own command, in place of the other app's
/// too, whether that one works or not.
pub fn take_over(text: Option<&str>, command: &str, hold_s: u64) -> Result<Option<String>, String> {
    put(root_of(text)?, text, command, hold_s)
}

fn root_of(text: Option<&str>) -> Result<Json, String> {
    text.map_or_else(|| Ok(Json::object()), parse)
}

/// Puts `command` in every event, once, in place of any of ours.
fn put(
    mut root: Json,
    text: Option<&str>,
    command: &str,
    hold_s: u64,
) -> Result<Option<String>, String> {
    let kept = owner(command);
    let is_kept = |hook: &str| kept.is_some_and(|app| is_owned_by(hook, app));
    let mut changed = false;
    let hooks = root.entry("hooks", Json::object).ok_or("no object")?;
    if !matches!(hooks, Json::Object(_)) {
        return Err("its \"hooks\" is not an object".to_string());
    }
    for event in EVENTS.into_iter().chain(MORE_EVENTS) {
        let Some(Json::Array(groups)) = hooks.entry(event, || Json::Array(Vec::new())) else {
            return Err(format!("its \"hooks\".\"{event}\" is not a list"));
        };
        if groups.iter().any(|group| group_has(group, &is_kept)) {
            changed |= take_out(groups, &|hook| is_ours(hook) && !is_kept(hook));
        }
        let mut found = false;
        for group in groups.iter_mut() {
            let Some(Json::Array(list)) = group.get_mut("hooks") else {
                continue;
            };
            for hook in list.iter_mut() {
                let Some(old) = hook.get("command").and_then(Json::as_str) else {
                    continue;
                };
                if !is_ours(old) {
                    continue;
                }
                found = true;
                if old != command {
                    if let Some(slot) = hook.get_mut("command") {
                        *slot = Json::text(command);
                        changed = true;
                    }
                }
                let needed = timeout_for(event, hold_s);
                if timeout_of(hook).is_some_and(|timeout| timeout < needed) {
                    if let Some(slot) = hook.get_mut("timeout") {
                        *slot = Json::Leaf(Value::from(needed));
                        changed = true;
                    }
                }
            }
        }
        if !found {
            groups.push(our_group(event, command, hold_s));
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    write_out(&root, text.is_none_or(|text| text.ends_with('\n'))).map(Some)
}

/// settings.json's text without our hook, whichever app's it is, and
/// without the groups and events that held only it; None when it was not in.
pub fn disconnect(text: &str) -> Result<Option<String>, String> {
    let mut root = parse(text)?;
    let mut changed = false;
    let Some(Json::Object(events)) = root.get_mut("hooks") else {
        return Ok(None);
    };
    let mut gone: Vec<String> = Vec::new();
    for (event, groups) in events.iter_mut() {
        let Json::Array(groups) = groups else {
            continue;
        };
        let before = groups.len();
        changed |= take_out(groups, &is_ours);
        if groups.len() != before && groups.is_empty() {
            gone.push(event.clone());
        }
    }
    if !changed {
        return Ok(None);
    }
    events.retain(|(event, _)| !gone.contains(event));
    if events.is_empty() {
        root.remove("hooks");
    }
    write_out(&root, text.ends_with('\n')).map(Some)
}

fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("it cannot be read ({err})")),
    }
}

/// The status of the settings file at `path` for this hold time.
pub fn status_of(path: &Path, hold_s: u64) -> Status {
    match read(path) {
        Ok(text) => status(text.as_deref(), hold_s, &|exe| exe.exists()),
        Err(_) => Status::Unreadable,
    }
}

/// The app whose hook is in the settings file at `path`.
pub fn owner_of(path: &Path) -> Option<&'static App> {
    owner_in(&read(path).ok()??)
}

/// The program our hook in the settings file at `path` runs, when it is
/// gone from its folder.
pub fn gone_program(path: &Path) -> Option<String> {
    gone_in(&read(path).ok()??, &|exe| exe.exists())
}

/// The backup next to the settings file, made once before the first
/// change and then kept.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}-backup", app().id));
    path.with_file_name(name)
}

fn save(path: &Path, text: &str, existed: bool) -> Result<(), String> {
    let backup = backup_path(path);
    if existed && !backup.exists() {
        std::fs::copy(path, &backup).map_err(|err| format!("its backup cannot be made ({err})"))?;
    }
    config::write_atomic(path, text)
}

/// Connects the settings file at `path` to the exe at `exe`, for this
/// hold time. Returns whether the file changed.
pub fn connect_file(path: &Path, exe: &Path, hold_s: u64) -> Result<bool, String> {
    let text = read(path)?;
    let command = command_for(exe);
    let new = connect(text.as_deref(), &command, hold_s, &|exe| exe.exists())?;
    write(path, text.as_deref(), new)
}

/// Makes the connection of the settings file at `path` the one of the exe
/// at `exe`, whichever app's it was. Returns whether the file changed.
pub fn take_over_file(path: &Path, exe: &Path, hold_s: u64) -> Result<bool, String> {
    let text = read(path)?;
    let new = take_over(text.as_deref(), &command_for(exe), hold_s)?;
    write(path, text.as_deref(), new)
}

fn write(path: &Path, old: Option<&str>, new: Option<String>) -> Result<bool, String> {
    match new {
        Some(new) => save(path, &new, old.is_some()).map(|()| true),
        None => Ok(false),
    }
}

/// Takes our hook out of the settings file at `path`, for both apps.
/// Returns whether the file changed.
pub fn disconnect_file(path: &Path) -> Result<bool, String> {
    let Some(text) = read(path)? else {
        return Ok(false);
    };
    let new = disconnect(&text)?;
    match new {
        Some(new) => save(path, &new, true).map(|()| true),
        None => Ok(false),
    }
}

/// The balloon after a click. `other` is our other app on this PC, which
/// the connection serves too.
pub fn balloon(
    connected: bool,
    result: &Result<bool, String>,
    path: &Path,
    other: Option<&App>,
) -> String {
    match (result, connected) {
        (Ok(_), false) if other.is_some() => format!(
            "{} disconnected from Claude Code, for {} too.",
            app().name,
            other.map_or("", |other| other.name)
        ),
        (Ok(_), true) => app()
            .words("WinCraft connected to Claude Code. New chats show when they ask you.")
            .into_owned(),
        (Ok(_), false) => app()
            .words("WinCraft disconnected from Claude Code.")
            .into_owned(),
        (Err(err), _) => format!("{} did not change {}: {err}.", app().name, path.display()),
    }
}

#[cfg(test)]
mod tests;
