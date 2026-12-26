//! The tabs that stay, in a small file of Fleet's own: their chats, their
//! order, the page of each and the one that was picked. The preview is not
//! in it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::super::page::Page;
use super::rules::{Of, Row, MOST};
use crate::core::{config, renamed};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub tabs: Vec<SavedTab>,
    /// The chat of the tab that was used last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picked: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTab {
    pub chat: String,
    pub page: String,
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
pub fn of(row: &Row) -> Saved {
    let chat = |of: &Of| match of {
        Of::Chat(id) => Some(id.clone()),
        Of::Space(_) => None,
    };
    let tabs = row.kept().iter().filter_map(|tab| {
        Some(SavedTab {
            chat: chat(&tab.of)?,
            page: tab.place.page.word().to_string(),
        })
    });
    let mut used = row.round().iter().filter(|slot| !row.is_preview(**slot));
    Saved {
        tabs: tabs.collect(),
        picked: used
            .next()
            .and_then(|slot| row.get(*slot))
            .and_then(|tab| chat(&tab.of)),
    }
}

/// Opens the tabs of the file.
pub fn restore(row: &mut Row, saved: &Saved) {
    let tabs = saved.tabs.iter().filter(|tab| !tab.chat.is_empty());
    let tabs = tabs.map(|tab| (tab.chat.clone(), Page::of_word(&tab.page)));
    row.restore(tabs.take(MOST).collect(), saved.picked.as_deref());
}
