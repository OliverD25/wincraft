//! A change an agent made, in the words of its notice: the name Settings
//! shows, and the old and the new value. Never a raw key or JSON, and never
//! a value the audit log hides.

use super::settings::{same_value, value_words};
use super::*;
use crate::core::agent_audit::is_secret_name;
use crate::core::notice::Line;
use crate::core::shortcuts::same_text;

/// A value longer than this is cut.
const MOST_CHARS: usize = 40;
/// The same for the name of the chat that asked.
const MOST_NAME_CHARS: usize = 24;

/// One thing an agent changed, or something it did.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::core::host) struct Told {
    pub change: Change,
    /// "Bitwarden: ", or empty for the app's own.
    pub lead: String,
    /// The thing's name after `lead`; for something done, what was done: "ran Lock".
    pub name: String,
    /// It ran, pressed, saved or removed something, and has no old value.
    pub act: bool,
    /// Settings does not show the thing: the notice says no value of it.
    pub vague: bool,
}

/// What one request of an agent did, for the notice.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::core::host) struct Item {
    /// "set Bitwarden: Lock the vault to After a week".
    pub what: String,
    pub told: Vec<Told>,
    pub changes: Vec<Change>,
    pub undo: Option<Undo>,
    /// The name of the chat that asked, when the app knows it.
    pub chat: Option<String>,
}

pub(in crate::core::host) fn item(target: &dyn Target, done: Done, chat: Option<String>) -> Item {
    let act = done.changes.first().is_none_or(is_act);
    let told = if act {
        // A command's plan says more than the notice has room for.
        let change = done.changes.first().cloned();
        vec![Told {
            change: change.unwrap_or_else(|| Change::new("command", "", "", json!(0), json!(1))),
            lead: String::new(),
            name: done.what.clone(),
            act,
            vague: false,
        }]
    } else {
        let named = |change: &Change| {
            let known = match done.thing.clone() {
                Some(thing) => Some((String::new(), thing)),
                None => name(target, change),
            };
            let vague = known.is_none();
            let (lead, name) = known.unwrap_or_else(|| {
                let name = format!("Other {}s", change.entity);
                (lead(target, &change.id), name)
            });
            Told {
                change: public(target, change),
                lead,
                name,
                vague,
                act,
            }
        };
        done.changes.iter().map(named).collect()
    };
    Item {
        what: done.what,
        told,
        changes: done.changes,
        undo: done.undo,
        chat: chat.filter(|name| !name.trim().is_empty()),
    }
}

fn is_act(change: &Change) -> bool {
    match change.entity.as_str() {
        "command" | "button" | "layout" => true,
        "saved window" => change.field == "title",
        _ => false,
    }
}

/// The change by the hotkey's public name: a page reset names it by its
/// key in config.json, and it is one hotkey with both.
fn public(target: &dyn Target, change: &Change) -> Change {
    let mut change = change.clone();
    if change.entity == "hotkey" {
        change.id = target.hotkey_name(&change.id);
    }
    change
}

/// "Bitwarden: " for a thing of that plugin; empty for the app's own, and
/// in an app that is one tool.
fn lead(target: &dyn Target, id: &str) -> String {
    let owner = settings::owner_name(target, id);
    if owner == app().name || app().only_plugin().is_some() {
        String::new()
    } else {
        format!("{owner}: ")
    }
}

/// The plugin before the name, and the name. None for a setting or hotkey
/// that no page shows.
fn name(target: &dyn Target, change: &Change) -> Option<(String, String)> {
    let id = change.id.as_str();
    let name = match change.entity.as_str() {
        "setting" => return Some((lead(target, id), setting_label(target, id)?)),
        "hotkey" => return hotkey_name(target, id),
        "plugin" => {
            let mut plugins = target.plugins().into_iter();
            plugins.find(|plugin| plugin.id == id)?.name
        }
        "bookmark" if change.field == "phrase" => "Bookmark phrase".to_string(),
        "bookmark" => format!("Bookmark {}", cut(id, MOST_CHARS)),
        _ => cut(id, MOST_CHARS),
    };
    Some((String::new(), name))
}

fn setting_label(target: &dyn Target, id: &str) -> Option<String> {
    let mut all = target.settings().into_iter();
    let entry = all.find(|entry| entry.full_name == id)?;
    Some(app().list_words(&entry.label))
}

/// "Bitwarden: Lock the vault", and only the label for the app's own.
pub(super) fn setting_name(target: &dyn Target, entry: &SettingEntry) -> String {
    let label = app().list_words(&entry.label);
    format!("{}{label}", lead(target, &entry.full_name))
}

fn hotkey_name(target: &dyn Target, id: &str) -> Option<(String, String)> {
    let public = target.hotkey_name(id);
    let (plugin, action) = public.split_once('.')?;
    let row = target
        .hotkeys_page()
        .into_iter()
        .find(|row| row.action == public)
        .or_else(|| {
            let mut rows = target.hotkeys(plugin)?.into_iter();
            rows.find(|row| row.action == action)
        })?;
    // A palette command's label begins with its plugin already.
    let lead = lead(target, id);
    let (lead, label) = match row.label.strip_prefix(&lead) {
        Some(label) => (lead, label),
        None => (String::new(), row.label.as_str()),
    };
    Some((lead, format!("{label} hotkey")))
}

/// A chat's name as the notice says it.
pub(super) fn chat_words(name: &str) -> String {
    format!("The chat \"{}\"", cut(name.trim(), MOST_NAME_CHARS))
}

fn cut(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_string();
    }
    let kept: String = text.chars().take(most - 1).collect();
    format!("{}\u{2026}", kept.trim_end())
}

/// The value in the words of the Settings window, cut when it is long. None
/// for one that is not shown: a secret, or a list only the program reads.
pub(super) fn shown(change: &Change, value: &Value) -> Option<String> {
    if is_secret_name(&change.id) {
        return None;
    }
    let empty = value.is_null() || value.as_str() == Some("");
    match (change.entity.as_str(), value) {
        ("pin", Value::Null) => Some("not pinned".to_string()),
        ("pin", Value::String(place)) => Some(format!("Quick access {place}")),
        ("setting", Value::Null) => Some("not set".to_string()),
        ("setting", _) if empty => Some("empty".to_string()),
        (_, _) if empty => Some("none".to_string()),
        (_, Value::Array(_) | Value::Object(_)) => None,
        ("setting", Value::String(text)) if is_raw(text) => None,
        _ => Some(cut(&value_words(value), MOST_CHARS)),
    }
}

/// Whether a text is a list of ids or paths as the program keeps it, such
/// as Fleet's favorites, and not words of the user.
fn is_raw(text: &str) -> bool {
    text.contains(['|', '\n']) || text.starts_with(['{', '[']) || text.starts_with("local_")
}

/// Whether two values of the changed thing are the same to the user.
pub(super) fn same(entity: &str, a: &Value, b: &Value) -> bool {
    if entity == "hotkey" {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        return same_text(&text(a), &text(b));
    }
    same_value(a, b)
}

impl Told {
    pub(super) fn full_name(&self) -> String {
        format!("{}{}", self.lead, self.name)
    }

    /// "Start with Windows: on → off"; only the new value when the old
    /// one is long or not shown.
    pub(super) fn line(&self) -> Line {
        Line {
            lead: self.lead.clone(),
            name: self.name.clone(),
            rest: format!(": {}", self.values()),
        }
    }

    fn values(&self) -> String {
        let change = &self.change;
        if self.vague {
            return "changed".to_string();
        }
        let (from, to) = (shown(change, &change.from), shown(change, &change.to));
        match (from.filter(|from| is_whole(from)), to) {
            (Some(from), Some(to)) => format!("{from} \u{2192} {to}"),
            (None, Some(to)) => format!("now {to}"),
            (_, None) => "changed".to_string(),
        }
    }

    /// Whether `line` says more than "An agent set X to Y" does.
    pub(super) fn says_old(&self) -> bool {
        let from = shown(&self.change, &self.change.from);
        !self.act && !self.vague && from.is_some_and(|from| is_whole(&from))
    }
}

/// Not cut: a cut old value says too little for its room.
fn is_whole(shown: &str) -> bool {
    !shown.ends_with('\u{2026}')
}

#[cfg(test)]
#[path = "told_tests.rs"]
mod tests;
