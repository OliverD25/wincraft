//! The user's own arrangement of the deck's list, kept in one small file
//! next to the window's place: the groups (name, colour, fold, order), which
//! chat sits in which group and where, the choice for each sub-session
//! (`subs`), hidden and pinned chats, whether the Favorites group is folded, the user's notes on
//! chats, the emoji of chats and groups, and when each chat had its last
//! message. All of it is about the deck's list only; nothing here touches a
//! real chat.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files::strip_bom;

/// The form of the file. A file from a newer version is read but never
/// written, so fields this copy does not know are not lost.
pub const VERSION: u32 = 1;

/// The colours a group can have: a small fixed set of theme colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Colour {
    Blue,
    Green,
    Yellow,
    Red,
    Grey,
}

impl Colour {
    pub const ALL: [Colour; 5] = [
        Colour::Blue,
        Colour::Green,
        Colour::Yellow,
        Colour::Red,
        Colour::Grey,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Colour::Blue => "Blue",
            Colour::Green => "Green",
            Colour::Yellow => "Yellow",
            Colour::Red => "Red",
            Colour::Grey => "Grey",
        }
    }
}

/// One group of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub colour: Option<Colour>,
    pub folded: bool,
    /// The project folder (lower case) an older version made the group for.
    pub folder: Option<String>,
    /// The user made or changed it: it stays even with no chats in it.
    pub keep: bool,
    /// The group's emoji (`icons`): its chats show it until they get
    /// their own. Older versions ignore the field.
    pub icon: Option<String>,
    /// The chats at the top of their family, in the user's order
    /// (`own_order`). A fork is not here: it hangs under its chat.
    pub chats: Vec<String>,
}

/// Everything the file holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub version: u32,
    pub groups: Vec<Group>,
    /// Chats left out of the list (with everything below them).
    pub hidden: BTreeSet<String>,
    /// Before favorites: chats kept at the top of their group. Now only
    /// server chats; the first start with favorites moved the rest
    /// (`favorites_ready`).
    pub pinned: BTreeSet<String>,
    /// The pinned chats became favorites.
    pub favorites_ready: bool,
    /// The Favorites group is folded. The order of the favorites is the
    /// setting `favorites`, not this file.
    pub favorites_folded: bool,
    /// "All chats" is folded.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub all_folded: bool,
    /// The groups are only the user's own (`one_list`). An older version
    /// drops the mark when it writes the file, and then the move is made
    /// again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub one_list: bool,
    /// The chats of each group stand in the user's order (`own_order`). An
    /// older version drops the mark when it writes the file; the app knows
    /// then from a small file beside it that the order was written once.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub own_order: bool,
    /// The parts of the Inbox the user folded, and the last one when the
    /// user unfolded it (`view::inbox::Part`).
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub inbox_turned: BTreeSet<String>,
    /// The line of the forgotten sub-sessions is open. Older versions ignore
    /// this and the next three.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub forgotten_open: bool,
    /// Sub-sessions the user hid from the list (`subs::hide`). Its
    /// name is that of the mark before, "Not needed", so that what was marked
    /// stays hidden. It is only ours; nothing happens to the chat.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub not_needed: BTreeSet<String>,
    /// Sub-sessions the user put into the list while their main chat had no
    /// row: each brings its main chat in, also with "Only open windows".
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub shown_subs: BTreeSet<String>,
    /// Main chats whose sub-sessions the user folded in the list, and at the
    /// right (`folded`). `subs_folded` and `folded_chats` were fields of
    /// another kind once, so a file can still hold those names.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub folded_subs_list: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub folded_subs_right: BTreeSet<String>,
    /// Saved chats that are not listed now, with when they were first
    /// missed (Unix ms). Dropped after `KEEP_GONE_MS`.
    pub gone: BTreeMap<String, u64>,
    /// When the newest message of each chat came (`order`), in Unix ms.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub messages: BTreeMap<String, u64>,
    /// The user's one-line note on a chat, by chat id. Older versions
    /// ignore the field.
    pub notes: BTreeMap<String, String>,
    /// Chats marked "Always keep", with their last known name, by chat
    /// id. Nothing of theirs is ever dropped.
    pub kept: BTreeMap<String, String>,
    /// The emoji the user gave a chat (`icons`), by chat id. Kept and
    /// dropped with the chat, like its note. Older versions ignore it.
    pub icons: BTreeMap<String, String>,
}

impl Saved {
    /// Whether this part of the list is folded: a group, or "All chats".
    pub fn is_folded(&self, id: &str) -> bool {
        if id == super::order::ALL_ID {
            return self.all_folded;
        }
        self.groups
            .iter()
            .any(|group| group.id == id && group.folded)
    }
}

/// How long a chat that is no longer listed keeps its place.
pub const KEEP_GONE_MS: u64 = 30 * super::model::DAY_MS;

/// What reading the file found.
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded {
    /// No file yet: the first run.
    Missing,
    Read(Saved),
    /// A file from a newer version: used, but never written.
    Newer(Saved),
    /// A file that could not be read. It was moved aside to the path given
    /// (None when that failed, and then nothing may be written).
    Broken(Option<PathBuf>),
}

impl Loaded {
    /// The arrangement to start from, and whether it may be written.
    pub fn start(self) -> (Saved, bool) {
        match self {
            Loaded::Missing | Loaded::Broken(Some(_)) => (Saved::default(), true),
            Loaded::Read(saved) => (saved, true),
            Loaded::Newer(saved) => (saved, false),
            Loaded::Broken(None) => (Saved::default(), false),
        }
    }
}

pub fn load(path: &Path) -> Loaded {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Loaded::Missing,
        Err(err) => {
            log::warn!("Fleet: could not read {}: {err}", path.display());
            return Loaded::Broken(None);
        }
    };
    match serde_json::from_str::<Saved>(strip_bom(&text)) {
        Ok(saved) if saved.version > VERSION => Loaded::Newer(saved),
        Ok(saved) => Loaded::Read(saved),
        Err(err) => {
            log::warn!("Fleet: {} is broken ({err})", path.display());
            Loaded::Broken(put_aside(path))
        }
    }
}

/// Moves a broken file to `<name>.bad` (or `.bad.1` to `.bad.9` when that
/// is taken), so it is never overwritten with an empty list.
fn put_aside(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy().to_string();
    let aside = (0..10)
        .map(|n| match n {
            0 => path.with_file_name(format!("{name}.bad")),
            n => path.with_file_name(format!("{name}.bad.{n}")),
        })
        .find(|aside| !aside.exists())?;
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            log::warn!("Fleet: kept the broken file as {}", aside.display());
            Some(aside)
        }
        Err(err) => {
            log::warn!("Fleet: could not move the broken file aside: {err}");
            None
        }
    }
}

/// The file's text for this arrangement.
pub fn text(saved: &Saved) -> Option<String> {
    let saved = Saved {
        version: VERSION,
        ..saved.clone()
    };
    serde_json::to_string_pretty(&saved).ok()
}
