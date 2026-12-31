//! The tabs that stay, in a small file of Fleet's own: their chats, their
//! order, the place of each and the one that was picked; the tabs that were
//! closed lately, and the places of chats that have no tab. The preview is
//! only in it by its place. An older Fleet reads the file too: it leaves out
//! what it does not know.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::super::page::{walk, Page};
use super::memory::Closed;
use super::rules::{self, Of, Place, Row, USED_STEP_MS};
use crate::core::{config, renamed};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub tabs: Vec<SavedTab>,
    /// The chat of the tab that was used last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picked: Option<String>,
    /// The tabs closed lately, the newest at the end.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closed: Vec<SavedClosed>,
    /// Where the user was in chats that have no tab.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<SavedTab>,
    /// The user was told that a tab closed by itself.
    #[serde(skip_serializing_if = "is_none")]
    pub told: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTab {
    pub chat: String,
    pub page: String,
    /// The project of its page Tasks, the open task and its step.
    #[serde(skip_serializing_if = "is_none")]
    pub project: String,
    #[serde(skip_serializing_if = "is_none")]
    pub task: Option<u32>,
    #[serde(skip_serializing_if = "is_none")]
    pub step: Option<String>,
    /// 0 in a file of an older version.
    #[serde(skip_serializing_if = "is_none")]
    pub used_ms: u64,
    #[serde(skip_serializing_if = "is_none")]
    pub pinned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedClosed {
    pub chat: String,
    pub at: usize,
    pub closed_ms: u64,
    #[serde(skip_serializing_if = "is_none")]
    pub pinned: bool,
}

fn is_none<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

impl Saved {
    /// Whether only the times differ, and by so little that the file is not
    /// written for it.
    pub fn is_like(&self, other: &Saved) -> bool {
        let near = |a: &SavedTab, b: &SavedTab| a.used_ms.abs_diff(b.used_ms) < USED_STEP_MS;
        let mut other = other.clone();
        if self.tabs.len() == other.tabs.len() {
            for (own, tab) in self.tabs.iter().zip(&mut other.tabs) {
                if near(own, tab) {
                    tab.used_ms = own.used_ms;
                }
            }
        }
        *self == other
    }
}

impl SavedTab {
    fn of(chat: &str, place: &Place) -> Self {
        let walk = place.walk.as_ref().map(walk::Place::saved);
        let walk = walk.unwrap_or_default();
        Self {
            chat: chat.to_string(),
            page: place.page.word().to_string(),
            project: walk.project,
            task: walk.task,
            step: walk.step,
            ..Self::default()
        }
    }

    fn place(&self) -> Place {
        Place {
            page: Page::of_word(&self.page),
            walk: walk::Place::of_saved(walk::SavedPlace {
                project: self.project.clone(),
                task: self.task,
                step: self.step.clone(),
            }),
            ..Place::default()
        }
    }
}

pub fn path() -> PathBuf {
    renamed::file("tabs")
}

/// The tabs of the file; none when it is missing or broken.
pub fn load(path: &Path) -> Saved {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                log::warn!("Fleet: could not read the open tabs: {err}");
            }
            return Saved::default();
        }
    };
    serde_json::from_str(&text).unwrap_or_else(|err| {
        log::warn!("Fleet: the file of the open tabs is broken: {err}");
        Saved::default()
    })
}

pub fn save(path: &Path, saved: &Saved) {
    let Ok(text) = serde_json::to_string(saved) else {
        return;
    };
    if let Err(err) = config::write_atomic(path, &text) {
        log::warn!("Fleet: could not save the open tabs: {err}");
    }
}

/// What the file holds of these tabs.
pub fn of(row: &Row, told: bool) -> Saved {
    let chat = |of: &Of| match of {
        Of::Chat(id) => Some(id.clone()),
        Of::Space(_) => None,
    };
    let tabs = row.kept().iter().filter_map(|tab| {
        Some(SavedTab {
            used_ms: tab.used_ms,
            pinned: tab.pinned,
            ..SavedTab::of(&chat(&tab.of)?, &tab.place)
        })
    });
    let closed = row.memory.closed().iter().map(|closed| SavedClosed {
        chat: closed.chat.clone(),
        at: closed.at,
        closed_ms: closed.closed_ms,
        pinned: closed.pinned,
    });
    // The preview is not there after a restart, but its chat goes on where
    // the user was in it.
    let preview = row.all().find(|tab| row.is_preview(tab.slot));
    let preview = preview.filter(|tab| tab.place.own);
    let preview = preview.and_then(|tab| Some((chat(&tab.of)?, &tab.place)));
    let is_other = |id: &str| preview.as_ref().is_none_or(|(of, _)| of != id);
    let places = row.memory.places().iter();
    let places = places.filter(|(id, _)| is_other(id) && row.find(&Of::Chat(id.clone())).is_none());
    let places = places.map(|(id, place)| SavedTab::of(id, place));
    let own = preview.iter().map(|(id, place)| SavedTab::of(id, place));
    let mut used = row.round().iter().filter(|slot| !row.is_preview(**slot));
    Saved {
        tabs: tabs.collect(),
        picked: used
            .next()
            .and_then(|slot| row.get(*slot))
            .and_then(|tab| chat(&tab.of)),
        closed: closed.collect(),
        places: places.chain(own).collect(),
        told,
    }
}

/// Opens the tabs of the file, and takes in what it remembers.
pub fn restore(row: &mut Row, saved: &Saved) {
    let tabs = saved.tabs.iter().filter(|tab| !tab.chat.is_empty());
    let tabs = tabs.map(|tab| rules::Saved {
        chat: tab.chat.clone(),
        place: tab.place(),
        pinned: tab.pinned,
        used_ms: tab.used_ms,
    });
    row.restore(tabs.collect(), saved.picked.as_deref());
    for closed in saved.closed.iter().filter(|closed| !closed.chat.is_empty()) {
        row.memory.close(Closed {
            chat: closed.chat.clone(),
            at: closed.at,
            slot: None,
            closed_ms: closed.closed_ms,
            pinned: closed.pinned,
            known: false,
        });
    }
    for place in saved.places.iter().filter(|place| !place.chat.is_empty()) {
        row.memory.keep_place(&place.chat, place.place());
    }
}
