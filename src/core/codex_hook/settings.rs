//! The deck's "Connect to Codex" button: adds WinCraft's hook
//! (`wincraft.exe --codex-hook`) to the end of the user's Codex
//! `config.toml`, or takes it out again. Only on the user's click
//! (Principle 1). The file is changed as text, so every other byte stays,
//! comments and line ends too, and taking the hook out gives back the file
//! as it was.
//!
//! The two apps built from this code share one hook: an entry of either
//! counts, so no question is held twice.

use std::path::{Path, PathBuf};

use super::FLAG;
use crate::core::app::app;
use crate::core::claude_hook::settings::backup_path;
use crate::core::config;

/// The events the hook needs and how long Codex waits for each, in seconds.
/// Codex gives the last two of a session at most 3 s. The time of a
/// permission request is longer than the longest hold the settings allow
/// (600 s) and does not follow that setting: Codex asks the user to trust a
/// hook again after every change of its entry.
pub const EVENTS: [(&str, u64); 7] = [
    ("SessionStart", 5),
    ("UserPromptSubmit", 5),
    ("PermissionRequest", HELD_S),
    ("PostToolUse", 5),
    ("Stop", 5),
    ("Interrupt", 3),
    ("SessionEnd", 3),
];
/// How long Codex waits for the answer to a permission request.
pub const HELD_S: u64 = 630;
/// The longest a question is held: Codex must still get the answer.
pub const LONGEST_HOLD_S: u64 = HELD_S - 30;

/// The end of the command. PowerShell does not wait for a program without a
/// console window, so Codex would go on before the answer; it waits when the
/// program's output goes on to another command (measured 2026-12-22, the
/// input still arrives byte for byte).
const TAIL: &str = "--codex-hook | Write-Output";

/// The line over the entries, around the app's name.
const NOTE: [&str; 2] = [
    "# Added by ",
    ": it shows when Codex needs you. \"Disconnect from Codex\" takes these lines out.",
];

/// The user's Codex settings; None when Codex was never used on this PC.
pub fn settings_path() -> Option<PathBuf> {
    let home = crate::core::agents::codex_home()?;
    home.is_dir().then(|| home.join("config.toml"))
}

/// The command Codex runs. PowerShell takes it, and there a command that
/// starts with a quote is only a text: Codex runs nothing and says nothing
/// (measured 2026-12-22). So a path that needs quotes gets the call operator
/// before it.
pub fn command_for(exe: &Path) -> String {
    let path = exe.to_string_lossy();
    let plain = |c: char| c.is_alphanumeric() || r":\/._-".contains(c);
    if path.chars().all(plain) {
        return format!("{path} {TAIL}");
    }
    let escaped: String = path
        .chars()
        .flat_map(|c| {
            let special = matches!(c, '`' | '$' | '"' | '\u{201c}' | '\u{201d}' | '\u{201e}');
            special.then_some('`').into_iter().chain([c])
        })
        .collect();
    format!("& \"{escaped}\" {TAIL}")
}

/// The program in a command of `command_for`.
fn exe_of(command: &str) -> PathBuf {
    let path = command.trim().trim_end_matches(TAIL).trim();
    let Some(quoted) = path.strip_prefix("& \"").and_then(|p| p.strip_suffix('"')) else {
        return PathBuf::from(path);
    };
    let mut exe = String::new();
    let mut chars = quoted.chars();
    while let Some(c) = chars.next() {
        exe.extend(if c == '`' { chars.next() } else { Some(c) });
    }
    PathBuf::from(exe)
}

/// A TOML string: as it is between single quotes when that is possible.
fn quoted(text: &str) -> String {
    if !text.contains('\'') {
        return format!("'{text}'");
    }
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

fn unquoted(text: &str) -> Option<String> {
    let inner = |quote: char| text.strip_prefix(quote)?.strip_suffix(quote);
    match inner('\'') {
        Some(literal) => Some(literal.to_string()),
        None => serde_json::from_str(&format!("\"{}\"", inner('"')?)).ok(),
    }
}

const ENTRY: [&str; 3] = [
    "hooks = [{ type = \"command\", command = ",
    ", timeout = ",
    " }]",
];

fn entry(event: &str, timeout: u64, command: &str) -> [String; 2] {
    let [start, middle, end] = ENTRY;
    [
        format!("[[hooks.{event}]]"),
        format!("{start}{}{middle}{timeout}{end}", quoted(command)),
    ]
}

/// One of our entries: its two lines, from where to where in the text.
#[derive(Debug)]
struct Found {
    event: String,
    command: String,
    timeout: u64,
    from: usize,
    to: usize,
}

/// Each line without its end, with where it starts and where the next does.
fn lines(text: &str) -> Vec<(usize, usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let from = at;
            at += line.len();
            (from, at, line.trim_end_matches(['\r', '\n']))
        })
        .collect()
}

/// Our entries, as `entry` writes them.
fn ours(text: &str) -> Vec<Found> {
    let [start, middle, end] = ENTRY;
    let read = |header: &str, body: &str| {
        let event = header.trim().strip_prefix("[[hooks.")?.strip_suffix("]]")?;
        let values = body.trim().strip_prefix(start)?.strip_suffix(end)?;
        let (command, timeout) = values.rsplit_once(middle)?;
        let command = unquoted(command)?;
        let timeout = timeout.parse().ok()?;
        command
            .ends_with(TAIL)
            .then(|| (event.to_string(), command, timeout))
    };
    lines(text)
        .windows(2)
        .filter_map(|pair| {
            let (event, command, timeout) = read(pair[0].2, pair[1].2)?;
            Some(Found {
                event,
                command,
                timeout,
                from: pair[0].0,
                to: pair[1].1,
            })
        })
        .collect()
}

fn is_note(line: &str) -> bool {
    line.starts_with(NOTE[0]) && line.ends_with(NOTE[1])
}

/// The text without our entries and their note, and without the line end
/// `with_ours` put before the note.
fn without_ours(text: &str) -> String {
    let notes = lines(text)
        .into_iter()
        .filter(|(_, _, line)| is_note(line))
        .map(|(from, to, _)| {
            let before = &text[..from];
            let line_end = if before.ends_with("\r\n") {
                2
            } else {
                usize::from(before.ends_with('\n'))
            };
            (from - line_end, to)
        });
    let mut cuts: Vec<(usize, usize)> = ours(text)
        .iter()
        .map(|found| (found.from, found.to))
        .chain(notes)
        .collect();
    cuts.sort_unstable();
    let mut rest = String::with_capacity(text.len());
    let mut at = 0;
    for (from, to) in cuts {
        rest.push_str(&text[at..from]);
        at = to;
    }
    // Something was written after our lines: it keeps a line of its own.
    if at < text.len() && !rest.is_empty() && !rest.ends_with('\n') {
        rest.push_str(if text.contains("\r\n") { "\r\n" } else { "\n" });
    }
    rest.push_str(&text[at..]);
    rest
}

/// The text with our entries at its end. One line end goes before them: an
/// empty line, or the end of a last line that has none.
fn with_ours(text: &str, command: &str) -> String {
    let line_end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut new = text.to_string();
    if !text.is_empty() {
        new.push_str(line_end);
    }
    let note = format!("{}{}{}", NOTE[0], app().name, NOTE[1]);
    let entries = EVENTS
        .iter()
        .flat_map(|(event, timeout)| entry(event, *timeout, command));
    for line in std::iter::once(note).chain(entries) {
        new.push_str(&line);
        new.push_str(line_end);
    }
    new
}

/// The parts of a dotted key, without their quotes.
fn key_parts(key: &str) -> Vec<String> {
    key.split('.')
        .map(|part| part.trim().trim_matches(['"', '\'']).to_string())
        .collect()
}

/// Whether the file has its hooks in a form that TOML does not let anyone
/// add to from the end of the file (`hooks = { ... }`, or an event as a
/// plain list). Our lines after it would make the whole file unreadable for
/// Codex. When in doubt it says yes.
fn closed(text: &str) -> bool {
    let is_event = |name: &str| EVENTS.iter().any(|(event, _)| *event == name);
    let mut table: Vec<String> = Vec::new();
    let mut inside: Option<&str> = None;
    for (_, _, line) in lines(text) {
        let line = line.trim_start_matches('\u{feff}').trim();
        if let Some(mark) = inside {
            if line.contains(mark) {
                inside = None;
            }
            continue;
        }
        inside = ["\"\"\"", "'''"]
            .into_iter()
            .find(|mark| line.matches(mark).count() % 2 == 1);
        if line.starts_with('#') {
            inside = None;
            continue;
        }
        let bare = line.split(" #").next().unwrap_or(line).trim_end();
        if let Some(name) = bare.strip_prefix('[').and_then(|b| b.strip_suffix(']')) {
            let list = name.strip_prefix('[').and_then(|n| n.strip_suffix(']'));
            table = key_parts(list.unwrap_or(name));
            let of_event = table.len() == 2 && table[0] == "hooks" && is_event(&table[1]);
            if (list.is_some() && table == ["hooks"]) || (list.is_none() && of_event) {
                return true;
            }
            continue;
        }
        let Some((key, _)) = line.split_once('=') else {
            continue;
        };
        let key = key_parts(key);
        if (table.is_empty() && key[0] == "hooks") || (table == ["hooks"] && is_event(&key[0])) {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Connected,
    NotConnected,
    /// An entry is missing or gives too little time (another version wrote
    /// it). Connect updates it.
    Outdated,
    /// The program the hook starts is gone.
    Broken,
    /// Our hook is there, in lines this code did not write.
    ByHand,
    Unreadable,
}

impl Status {
    pub fn line(self) -> &'static str {
        match self {
            Status::Connected => "Connected to Codex",
            Status::NotConnected => "Not connected",
            Status::Outdated => {
                "Connected, but the hook needs an update. Click Connect to Codex again"
            }
            Status::Broken => {
                "Not connected: the program the hook starts is gone. Click Connect to Codex again"
            }
            Status::ByHand => {
                "The hook in Codex's config.toml was changed by hand. Take it out there to connect again"
            }
            Status::Unreadable => "Not connected: Codex's config.toml cannot be read",
        }
    }

    pub fn connected(self) -> bool {
        self == Status::Connected
    }
}

/// Our flag stands somewhere else than in the entries `ours` finds.
fn by_hand(text: &str) -> bool {
    lines(&without_ours(text))
        .iter()
        .any(|(_, _, line)| line.contains(FLAG) && !line.trim_start().starts_with('#'))
}

/// The status of config.toml's text; None for a file that is not there.
/// `exists` says whether a program is there.
pub fn status(text: Option<&str>, exists: impl Fn(&Path) -> bool) -> Status {
    let text = text.unwrap_or_default();
    let found = ours(text);
    let has = |event: &str, least: u64| {
        found
            .iter()
            .any(|entry| entry.event == event && entry.timeout >= least)
    };
    if by_hand(text) {
        Status::ByHand
    } else if found.is_empty() {
        Status::NotConnected
    } else if !found.iter().all(|entry| exists(&exe_of(&entry.command))) {
        Status::Broken
    } else if EVENTS.iter().all(|(event, least)| has(event, *least)) {
        Status::Connected
    } else {
        Status::Outdated
    }
}

const CHANGED_BY_HAND: &str = "the hook in it was changed by hand, so take it out by hand";

/// config.toml's text with our hook at its end; None when it is so already.
pub fn connect(text: &str, command: &str) -> Result<Option<String>, String> {
    if by_hand(text) {
        return Err(CHANGED_BY_HAND.to_string());
    }
    let rest = without_ours(text);
    if closed(&rest) {
        return Err("it has hooks in a form that nothing can be added to. Write them as [[hooks.<event>]] tables first".to_string());
    }
    let new = with_ours(&rest, command);
    Ok((new != text).then_some(new))
}

/// config.toml's text without our hook; None when it was not in.
pub fn disconnect(text: &str) -> Result<Option<String>, String> {
    if by_hand(text) {
        return Err(CHANGED_BY_HAND.to_string());
    }
    let rest = without_ours(text);
    Ok((rest != text).then_some(rest))
}

fn read(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("it cannot be read ({err})")),
    }
}

pub fn status_of(path: &Path) -> Status {
    match read(path) {
        Ok(text) => status(text.as_deref(), Path::exists),
        Err(_) => Status::Unreadable,
    }
}

/// Connects the settings file at `path` to the exe at `exe`. The backup next
/// to it is the file as it was without the hook. Returns whether the file
/// changed.
pub fn connect_file(path: &Path, exe: &Path) -> Result<bool, String> {
    let text = read(path)?;
    let old = text.as_deref().unwrap_or_default();
    let Some(new) = connect(old, &command_for(exe))? else {
        return Ok(false);
    };
    if text.is_some() && ours(old).is_empty() {
        std::fs::copy(path, backup_path(path))
            .map_err(|err| format!("its backup cannot be made ({err})"))?;
    }
    config::write_atomic(path, &new).map(|()| true)
}

/// Takes our hook out of the settings file at `path`. A file that Connect
/// made goes again. Returns whether the file changed.
pub fn disconnect_file(path: &Path) -> Result<bool, String> {
    let Some(new) = disconnect(&read(path)?.unwrap_or_default())? else {
        return Ok(false);
    };
    if new.is_empty() && !backup_path(path).exists() {
        std::fs::remove_file(path).map_err(|err| format!("it cannot be removed ({err})"))?;
        return Ok(true);
    }
    config::write_atomic(path, &new).map(|()| true)
}

/// Whether Codex waits long enough for a question to be held.
pub fn fits() -> bool {
    settings_path().is_some_and(|path| status_of(&path).connected())
}

/// The balloon after a click.
pub fn balloon(connected: bool, result: &Result<bool, String>, path: &Path) -> String {
    match (result, connected) {
        (Ok(_), true) => app()
            .words("WinCraft connected to Codex. Now type /hooks in Codex and trust the hook. Codex asks this once.")
            .into_owned(),
        (Ok(_), false) => app().words("WinCraft disconnected from Codex.").into_owned(),
        (Err(err), _) => format!("{} did not change {}: {err}.", app().name, path.display()),
    }
}

#[cfg(test)]
mod tests;
