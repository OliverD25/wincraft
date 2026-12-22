//! One list of everything a user can look for in Settings: every plugin's
//! declared fields and hotkeys, the rows of the host's own pages, and the
//! Hotkeys page. The Settings search box, the palette and
//! `wincraft setting find` all search this one list, so they always agree.
//!
//! Nothing here is kept by hand for plugins: their rows come from the
//! fields and hotkeys they declare. The host pages have no declarations, so
//! `host_rows` lists their rows, and a test checks it against the pages.

use crate::core::app::app;
use crate::core::registry;
use crate::core::ui_bridge::{Page, PluginInfo, ShortcutInfo};
use crate::ui::fuzzy;

mod host_rows;
#[cfg(test)]
mod tests;

pub use host_rows::{has_page, HostRow, HOST_ROWS};

/// Where a row lives in the Settings window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// One of the host's own pages.
    Page(Page),
    /// Settings → Plugins → this plugin's page, by plugin id.
    Plugin(String),
    /// A command on the Hotkeys page, by its shortcut id.
    Hotkeys,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `wincraft setting get <key>` reads it.
    Setting,
    /// `wincraft hotkey get <key>` reads it.
    Hotkey,
    /// A row of a host page that the agent door does not read.
    Row,
    /// A whole page with no settings rows of its own.
    Page,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Setting => "setting",
            Kind::Hotkey => "hotkey",
            Kind::Row => "row",
            Kind::Page => "page",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// "fleet.view_mode", "wincraft.theme", "wincraft.palette".
    pub key: String,
    pub kind: Kind,
    pub label: String,
    pub help: String,
    /// The plugin's name; empty for WinCraft's own rows.
    pub owner: String,
    /// The heading the row sits under; empty for none.
    pub section: String,
    pub place: Place,
    /// The row's id on its page (the `id_salt` of its settings row), which
    /// the highlight looks for; empty for a whole page.
    pub anchor: String,
    /// Where the row is, as the results list shows it: "Fleet › View".
    pub at: String,
    /// The owner's old name and the label, which find the row without
    /// showing it; empty when the owner never had another name.
    pub also: String,
}

impl Entry {
    /// Unique across the list, and a plain string, so a palette row can
    /// carry it: "page:General/autostart", "plugin:fleet/view_mode",
    /// "hotkeys/wincraft.palette".
    pub fn id(&self) -> String {
        match &self.place {
            Place::Page(page) => format!("page:{page:?}/{}", self.anchor),
            Place::Plugin(id) => format!("plugin:{id}/{}", self.anchor),
            Place::Hotkeys => format!("hotkeys/{}", self.anchor),
        }
    }
}

/// What a query matched, best first: a match in the name ranks above one in
/// the plugin or section name, which ranks above one in the help text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Help = 0,
    Place = 1,
    Name = 2,
}

#[derive(Clone, Debug)]
pub struct Hit<'a> {
    pub entry: &'a Entry,
    pub tier: Tier,
    /// The fuzzy score inside the tier.
    pub inner: i32,
    /// The tier and the score as one number, higher is better.
    pub score: i32,
    /// Every typed word matched as a run of letters, not scattered ones;
    /// the palette shows only these, so a few letters do not flood it.
    pub strong: bool,
}

const TIER_STEP: i32 = 100_000;

/// Every row, in the order Settings shows them: the host pages, then each
/// plugin's fields and hotkeys, then the Hotkeys page. The palette passes
/// no shortcuts: its commands provider lists those commands already.
pub fn build(plugins: &[PluginInfo], shortcuts: &[ShortcutInfo]) -> Vec<Entry> {
    let mut all: Vec<Entry> = HOST_ROWS
        .iter()
        .filter(|row| row.is_in(app()))
        .map(HostRow::entry)
        .collect();
    for plugin in plugins {
        all.extend(of_plugin(plugin));
    }
    for shortcut in shortcuts {
        all.push(Entry {
            key: shortcut.id.clone(),
            kind: Kind::Hotkey,
            label: shortcut.label.clone(),
            help: shortcut.description.clone(),
            owner: shortcut.group.clone(),
            section: HOTKEYS.to_string(),
            place: Place::Hotkeys,
            anchor: shortcut.id.clone(),
            at: HOTKEYS.to_string(),
            also: String::new(),
        });
    }
    all
}

/// The rows of one plugin's page, in the order the page shows them.
pub fn of_plugin(plugin: &PluginInfo) -> Vec<Entry> {
    let mut all = Vec::new();
    let also = |label: &str| {
        if plugin.former_name.is_empty() {
            String::new()
        } else {
            format!("{} {label}", plugin.former_name)
        }
    };
    for field in &plugin.fields {
        let section = field.group.clone().unwrap_or_default();
        all.push(Entry {
            // The one row here that is a setting of the app itself.
            key: if field.key == registry::CHAT_LIST_KEY {
                app().key(&field.key)
            } else {
                format!("{}.{}", plugin.id, field.key)
            },
            kind: Kind::Setting,
            label: field.label.clone(),
            help: field.help.clone(),
            at: joined(&plugin.name, &section),
            owner: plugin.name.clone(),
            section,
            place: Place::Plugin(plugin.id.clone()),
            anchor: field.key.clone(),
            also: also(&field.label),
        });
    }
    for hotkey in &plugin.hotkeys {
        // The row's id on the plugin page, as `plugins::hotkey_row` draws it.
        let anchor = format!("{}.{}", plugin.id, hotkey.action);
        all.push(Entry {
            key: anchor.clone(),
            kind: Kind::Hotkey,
            label: hotkey.label.clone(),
            help: String::new(),
            at: joined(&plugin.name, HOTKEYS),
            owner: plugin.name.clone(),
            section: HOTKEYS.to_string(),
            place: Place::Plugin(plugin.id.clone()),
            anchor,
            also: also(&hotkey.label),
        });
    }
    all
}

const HOTKEYS: &str = "Hotkeys";

fn joined(owner: &str, section: &str) -> String {
    if section.is_empty() {
        owner.to_string()
    } else {
        format!("{owner} \u{203a} {section}")
    }
}

/// The rows that match `text`, best first; rows that score the same keep
/// the order Settings shows them in. Empty text matches nothing.
pub fn find<'a>(entries: &'a [Entry], text: &str) -> Vec<Hit<'a>> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = entries
        .iter()
        .filter_map(|entry| hit(entry, text))
        .collect();
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.score));
    hits
}

fn hit<'a>(entry: &'a Entry, text: &str) -> Option<Hit<'a>> {
    let place = format!("{} {} {}", entry.owner, entry.section, entry.label);
    let (tier, inner, field) = if let Some(score) = fuzzy::words_score(text, &entry.label) {
        (Tier::Name, score, entry.label.as_str())
    } else if let Some(score) = fuzzy::words_score(text, &place) {
        (Tier::Place, score, place.as_str())
    } else if let Some(score) = fuzzy::score_words(text, &entry.also) {
        (Tier::Place, score, entry.also.as_str())
    } else {
        // Help text is long: a few letters in order would match almost any
        // of it, so here every typed word must start a word.
        let score = fuzzy::score_words(text, &entry.help)?;
        (Tier::Help, score, entry.help.as_str())
    };
    let strong = tier == Tier::Help
        || text
            .split_whitespace()
            .all(|word| fuzzy::main_run(word, field).is_some());
    Some(Hit {
        entry,
        tier,
        inner,
        score: tier as i32 * TIER_STEP + inner.clamp(0, TIER_STEP - 1),
        strong,
    })
}
