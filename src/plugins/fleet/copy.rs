//! Fleet's first start on a PC that has WinCraft: the user can take the
//! groups, favorites, icons, notes, hidden chats, settings, hotkeys and the
//! theme over from WinCraft's deck, or start empty (`page`). Later the same
//! is a button on the settings page.
//!
//! WinCraft's files are only read. All of them are read twice and must be
//! the same both times, so files WinCraft writes meanwhile are taken whole
//! or not at all. Everything is read and checked before the first write;
//! what Fleet had goes to the folder `before-copy`, and a write that fails
//! puts it back.

pub mod page;

use std::path::{Path, PathBuf};
use std::time::Duration;

use deck_engine::files::strip_bom;
use deck_engine::list::{one_list, own_order};
use serde_json::{json, Map, Value};

use crate::core::app::{app, App};
use crate::core::traits::{DynamicField, FieldKind, PaletteCommand, Risk};
use crate::core::{config, host, other_app, renamed};

use super::store::{self, Saved, VERSION};
use super::{favorites, is_the_app, projects, Fleet, Shared, ID};

pub const KEY: &str = "copy_from_wincraft";
pub const LABEL: &str = "Copy from WinCraft";
/// The command of "Start empty".
pub const COMMAND_EMPTY: u32 = 9;
const HELP: &str = "Fleet takes WinCraft's groups, favorites, icons, notes, hidden chats, settings, hotkeys and theme in place of its own. WinCraft keeps its own. What Fleet has now goes to the folder before-copy next to its settings.";

/// The files of the deck in either app's data folder: two of its own, by
/// their part (`core::renamed`), and the app's settings. Only a part of the
/// last one is taken (`into_config`).
const LIST: &str = "list";
const DECK: &str = "";
const CONFIG: &str = "config.json";
/// Fleet's own note of what the user chose.
const CHOICE: &str = "copy";
const BEFORE: &str = "before-copy";

/// Two equal reads this far apart; WinCraft writes its files in a moment.
const READ_AGAIN: Duration = Duration::from_millis(50);
const READ_TRIES: usize = 10;

/// Where `what` is in a data folder. WinCraft may be older than Fleet and
/// have its files under the old name.
fn place(dir: &Path, what: &str) -> PathBuf {
    if what == CONFIG {
        return dir.join(CONFIG);
    }
    renamed::file_in(dir, what)
}

/// WinCraft's data folder; None in WinCraft itself, and when nothing of its
/// deck is there. A test never looks at the user's.
fn source() -> Option<(&'static App, PathBuf)> {
    if cfg!(test) || !is_the_app() {
        return None;
    }
    let other = other_app::with_tool(ID)?;
    let dir = other_app::data_dir(other);
    has_deck(&dir).then_some((other, dir))
}

fn has_deck(dir: &Path) -> bool {
    place(dir, LIST).exists() || place(dir, DECK).exists()
}

/// Whether the window asks the user now, for these two data folders. It
/// asks a Fleet that has no list yet, until the user chose.
fn asks(own: &Path, source: &Path) -> bool {
    if !has_deck(source) {
        return false;
    }
    match choice(own) {
        Some(state) => state == ASKED,
        None => !place(own, LIST).exists(),
    }
}

const ASKED: &str = "asked";

/// The state noted last.
fn choice(own: &Path) -> Option<String> {
    let text = std::fs::read_to_string(place(own, CHOICE)).ok()?;
    let choice: Value = serde_json::from_str(&text).ok()?;
    Some(choice["state"].as_str()?.to_string())
}

/// `ASKED`, "copied" or "empty".
fn note_choice(own: &Path, state: &str) {
    let text = json!({ "state": state }).to_string();
    if let Err(err) = config::write_atomic(&place(own, CHOICE), &text) {
        log::warn!("Fleet: could not note the choice: {err}");
    }
}

/// The texts of the three files, None for one that is not there.
type Texts = [Option<String>; 3];

fn read_once(dir: &Path) -> Result<Texts, String> {
    let read = |what: &str| match std::fs::read_to_string(place(dir, what)) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("{}: {err}", place(dir, what).display())),
    };
    Ok([read(LIST)?, read(DECK)?, read(CONFIG)?])
}

/// Reads until two reads in a row are the same and can be used. `pause`
/// waits between two reads.
fn read_whole(mut read: impl FnMut() -> Result<Texts, String>) -> Result<Taken, String> {
    let mut before = read();
    let mut last = Err("its files change all the time".to_string());
    for _ in 0..READ_TRIES {
        std::thread::sleep(READ_AGAIN);
        let now = read();
        if let (Ok(first), Ok(second)) = (&before, &now) {
            if first == second {
                last = Taken::from(second);
                if last.is_ok() {
                    break;
                }
            }
        } else if let Err(err) = &now {
            last = Err(err.clone());
        }
        before = now;
    }
    last
}

/// What WinCraft's files hold for Fleet.
#[derive(Debug, PartialEq)]
struct Taken {
    list: Saved,
    settings: Map<String, Value>,
    hotkeys: Map<String, Value>,
    config: Map<String, Value>,
}

impl Taken {
    fn from([list, deck, config]: &Texts) -> Result<Self, String> {
        let list: Saved = match list {
            Some(text) => serde_json::from_str(strip_bom(text))
                .map_err(|err| format!("its list cannot be read ({err})"))?,
            None => Saved::default(),
        };
        if list.version > VERSION {
            return Err("its list is from a newer version; update Fleet first".to_string());
        }
        let deck = object(deck.as_deref(), "its Fleet settings")?;
        let part = |key: &str| match deck.get(key) {
            Some(Value::Object(part)) => part.clone(),
            _ => Map::new(),
        };
        Ok(Self {
            list,
            settings: part("settings"),
            hotkeys: part("hotkeys"),
            config: object(config.as_deref(), "its settings")?,
        })
    }

    /// "5 groups, 3 favorites, 1 note, the settings, the hotkeys and the
    /// theme"; what there is none of is left out.
    fn words(&self) -> String {
        // Fleet lets go of the groups the user did not make (`one_list`).
        let mut list = self.list.clone();
        one_list::apply(&mut list);
        let count = |count: usize, one: &str, many: &str| match count {
            0 => None,
            1 => Some(format!("1 {one}")),
            count => Some(format!("{count} {many}")),
        };
        let settings = Value::Object(self.settings.clone());
        let icons = list.icons.len() + list.groups.iter().filter(|g| g.icon.is_some()).count();
        let groups = list.groups.iter().filter(|g| g.id != projects::GROUP_ID);
        let mut parts: Vec<String> = [
            count(groups.count(), "group", "groups"),
            count(favorites::read(&settings).len(), "favorite", "favorites"),
            count(icons, "icon", "icons"),
            count(list.notes.len(), "note", "notes"),
            count(list.hidden.len(), "hidden chat", "hidden chats"),
        ]
        .into_iter()
        .flatten()
        .collect();
        parts.extend(["the settings", "the hotkeys"].map(str::to_string));
        format!("{} and the theme", parts.join(", "))
    }
}

fn object(text: Option<&str>, what: &str) -> Result<Map<String, Value>, String> {
    let Some(text) = text else {
        return Ok(Map::new());
    };
    match serde_json::from_str(strip_bom(text)) {
        Ok(Value::Object(object)) => Ok(object),
        _ => Err(format!("{what} cannot be read")),
    }
}

/// Fleet's config.json with the theme, light or dark, and the shortcuts of
/// the deck's commands from WinCraft's.
fn into_config(own: &mut Map<String, Value>, taken: &Map<String, Value>) {
    for key in ["theme", "mode"] {
        if let Some(value) = taken.get(key) {
            own.insert(key.to_string(), value.clone());
        }
    }
    let deck = format!("{ID}.");
    let shortcuts = taken.get("shortcuts").and_then(Value::as_object);
    // WinCraft may be older than Fleet.
    let shortcuts = shortcuts
        .into_iter()
        .flatten()
        .map(|(id, keys)| (renamed::id(id).into_owned(), keys));
    for (id, keys) in shortcuts.filter(|(id, _)| id.starts_with(&deck)) {
        let all = own.entry("shortcuts").or_insert_with(|| json!({}));
        if let Some(all) = all.as_object_mut() {
            all.insert(id, keys.clone());
        }
    }
}

/// Fleet's three files as they will be.
fn new_texts(own: &Texts, taken: &Taken) -> Result<[(&'static str, String); 3], String> {
    let mut deck = object(own[1].as_deref(), "Fleet's own settings")?;
    let settings = deck.entry("settings").or_insert_with(|| json!({}));
    match settings.as_object_mut() {
        Some(settings) => settings.extend(taken.settings.clone()),
        None => *settings = Value::Object(taken.settings.clone()),
    }
    deck.insert("hotkeys".into(), Value::Object(taken.hotkeys.clone()));
    let mut config = object(own[2].as_deref(), "Fleet's own settings")?;
    into_config(&mut config, &taken.config);
    let list = store::text(&taken.list).ok_or("the list cannot be written")?;
    let text = |object| serde_json::to_string_pretty(&Value::Object(object));
    let failed = |err: serde_json::Error| err.to_string();
    Ok([
        (LIST, list),
        (DECK, text(deck).map_err(failed)?),
        (CONFIG, text(config).map_err(failed)?),
    ])
}

/// Copies what `own` has into its folder `before-copy`, in place of an
/// earlier copy there. Whether there was anything.
fn keep_before(own: &Path, texts: &Texts) -> Result<bool, String> {
    let folder = own.join(BEFORE);
    for (name, text) in [LIST, DECK, CONFIG].into_iter().zip(texts) {
        let kept = place(&folder, name);
        match text {
            Some(text) => config::write_atomic(&kept, text)?,
            None if kept.exists() => std::fs::remove_file(&kept)
                .map_err(|err| format!("cannot write {}: {err}", kept.display()))?,
            None => {}
        }
    }
    Ok(texts[0].is_some())
}

/// Writes the three files, or none: the ones written before a failure get
/// their old text back.
fn write_all(
    own: &Path,
    old: &Texts,
    new: &[(&'static str, String); 3],
    write: impl Fn(&Path, &str) -> Result<(), String>,
) -> Result<(), String> {
    for (at, (name, text)) in new.iter().enumerate() {
        let Err(err) = write(&place(own, name), text) else {
            continue;
        };
        for (at, (name, _)) in new.iter().enumerate().take(at + 1) {
            let path = place(own, name);
            let back = match &old[at] {
                Some(text) => config::write_atomic(&path, text),
                None if path.exists() => std::fs::remove_file(&path).map_err(|err| err.to_string()),
                None => Ok(()),
            };
            if let Err(err) = back {
                log::error!("Fleet: could not put {} back: {err}", path.display());
            }
        }
        return Err(err);
    }
    Ok(())
}

/// The whole copy between two data folders. What was taken, and what to
/// tell the user.
fn copy(own: &Path, source: &Path) -> Result<(Taken, String), String> {
    let taken = read_whole(|| read_once(source))?;
    let old = read_once(own)?;
    let new = new_texts(&old, &taken)?;
    // While the page asks, the list has only what Fleet itself put in it.
    let had_list = keep_before(own, &old)? && choice(own).as_deref() != Some(ASKED);
    write_all(own, &old, &new, config::write_atomic)?;
    note_choice(own, "copied");
    let mut words = taken.words();
    if had_list {
        words += &format!(
            ". What was here before is in {}",
            own.join(BEFORE).display()
        );
    }
    Ok((taken, words))
}

/// The settings row, in Fleet and while WinCraft's deck has files here.
pub(super) fn field() -> Option<DynamicField> {
    source()?;
    Some(DynamicField {
        key: KEY.to_string(),
        label: LABEL.to_string(),
        help: HELP.to_string(),
        kind: FieldKind::Button(LABEL),
        value: Value::Null,
    })
}

/// "Start empty": the page goes and does not come back.
pub(super) fn start_empty(shared: &mut Shared) {
    if std::mem::take(&mut shared.copy_asks) {
        note_choice(&config::data_dir(), "empty");
        log::info!("Fleet: starts empty");
    }
}

/// "Start empty" for an agent; copying is the button of the settings row.
pub(super) fn empty_command() -> PaletteCommand {
    PaletteCommand {
        id: COMMAND_EMPTY,
        name: "start-empty",
        risk: Risk::Low,
        label: "Fleet: Start empty",
        hint: "Closes the first page without copying from another app",
        words: "first start welcome",
        confirm: "",
        list: false,
        toggle: None,
    }
}

impl Fleet {
    /// At the start: whether the window asks.
    pub(super) fn copy_look(&mut self) {
        let own = config::data_dir();
        let asks = source().is_some_and(|(_, dir)| asks(&own, &dir));
        if asks {
            note_choice(&own, ASKED);
        }
        if let Ok(mut shared) = self.shared.lock() {
            shared.copy_asks = asks;
        }
    }

    /// "Copy from WinCraft", on the page or in Settings. On the host thread,
    /// so no setting is written meanwhile. The host then reads the files
    /// again (`settings_replaced`).
    pub(super) fn copy_now(&mut self) {
        let Some((other, dir)) = source() else {
            return;
        };
        match self.copy_between(&config::data_dir(), &dir) {
            Ok(words) => {
                log::info!("Fleet: copied from {}: {words}", other.name);
                host::notify(app().name, &format!("Copied from {}: {words}.", other.name));
            }
            Err(err) => {
                log::error!("Fleet: nothing copied from {}: {err}", other.name);
                let text = format!("Nothing was copied from {}: {err}.", other.name);
                host::notify(app().name, &text);
            }
        }
    }

    pub(super) fn copy_between(&mut self, own: &Path, source: &Path) -> Result<String, String> {
        // The window writes the list under this lock too.
        let state = std::sync::Arc::clone(&self.home.state);
        let mut state = state.lock().map_err(|_| "the list is busy".to_string())?;
        if state.written.is_some() && !state.writable {
            return Err("Fleet's own list is from a newer version".to_string());
        }
        let (taken, words) = copy(own, source)?;
        state.saved = taken.list.clone();
        if !state.saved.own_order {
            // The other app showed the newest message on top.
            let state = &mut *state;
            own_order::apply(&mut state.saved, &state.chats);
        }
        state.written = Some(taken.list);
        state.writable = true;
        state.favorites.changed = false;
        let settings = Value::Object(taken.settings);
        state.favorites.quick.copied(favorites::read(&settings));
        drop(state);
        if let Ok(mut shared) = self.shared.lock() {
            shared.copy_asks = false;
        }
        self.replaced = true;
        Ok(words)
    }
}

#[cfg(test)]
mod tests;
