//! What a tab looks like: the status mark, the icon and the name of its
//! chat, as the list has them now. Nothing of it is kept.

use deck_engine::list::icons::Slot;
use deck_engine::list::spaces::{mark, SpaceLine};

use super::super::model::{group_name, Line, Mark, NO_PROJECT};
use super::super::page;
use super::super::projects;
use super::super::window::DeckUi;
use super::rules::{Of, Tab};

pub struct Face {
    pub slot: u64,
    pub name: String,
    /// The project of the chat.
    pub project: String,
    pub mark: Option<Mark>,
    pub icon: Slot,
    /// A reply the user has not seen.
    pub news: bool,
    pub picked: bool,
    pub preview: bool,
    /// The preview can stay.
    pub can_stay: bool,
    pub pinned: bool,
    pub used_ms: u64,
}

/// A tab that was closed lately.
pub struct Gone {
    pub chat: String,
    pub face: Face,
    pub closed_ms: u64,
}

/// The tabs closed lately whose chats are there and have no tab now, the
/// newest first.
pub fn closed(state: &DeckUi) -> Vec<Gone> {
    let row = &state.chat_tabs.row;
    let closed = row.memory.closed().iter().rev();
    let closed = closed.filter(|closed| super::is_listed(state, &closed.chat));
    let closed = closed.filter(|closed| row.find(&Of::Chat(closed.chat.clone())).is_none());
    let gone = closed.filter_map(|closed| {
        Some(Gone {
            chat: closed.chat.clone(),
            face: chat(state, &closed.chat, blank())?,
            closed_ms: closed.closed_ms,
        })
    });
    gone.collect()
}

fn blank() -> Face {
    Face {
        slot: 0,
        name: String::new(),
        project: String::new(),
        mark: None,
        icon: Slot::Off,
        news: false,
        picked: false,
        preview: false,
        can_stay: false,
        pinned: false,
        used_ms: 0,
    }
}

/// The faces of all tabs, left to right. A saved tab whose chat was not read
/// yet has none.
pub fn all(state: &DeckUi) -> Vec<Face> {
    let row = &state.chat_tabs.row;
    row.all().filter_map(|tab| of(state, tab)).collect()
}

pub fn of(state: &DeckUi, tab: &Tab) -> Option<Face> {
    let row = &state.chat_tabs.row;
    let face = Face {
        slot: tab.slot,
        picked: state.chat_tabs.slot() == tab.slot,
        preview: row.is_preview(tab.slot),
        can_stay: super::can_stay(state, Some(&tab.of)),
        pinned: tab.pinned,
        used_ms: tab.used_ms,
        ..blank()
    };
    match &tab.of {
        Of::Chat(id) => chat(state, id, face),
        Of::Space(key) => {
            let line = projects::find(state, key)?;
            let (doing, project) = match &line {
                SpaceLine::Space(space) => (space.doing, projects::NAME.to_string()),
                SpaceLine::Thread(line) => (line.thread.doing, line.space.clone()),
            };
            Some(Face {
                name: line.name().to_string(),
                project,
                mark: Some(mark(doing)),
                ..face
            })
        }
    }
}

fn chat(state: &DeckUi, id: &str, face: Face) -> Option<Face> {
    let Some(chat) = state.chats.iter().find(|chat| chat.id == id) else {
        let (title, server) = page::away(state, id)?;
        return Some(Face {
            name: title.to_string(),
            project: server.to_string(),
            ..face
        });
    };
    let folder = chat.folder.as_deref();
    Some(Face {
        name: chat.title.clone(),
        project: folder.map_or_else(|| NO_PROJECT.to_string(), group_name),
        mark: Some(chat.mark),
        icon: icon(state, id),
        news: chat.news,
        ..face
    })
}

/// The emoji of the chat's row, also a faded one of its group; a chat with no
/// row has only its own.
fn icon(state: &DeckUi, id: &str) -> Slot {
    let row = state.cache.lines.iter().find_map(|line| match line {
        Line::Chat(line) if line.chat.id == id => Some(line.icon.clone()),
        _ => None,
    });
    row.unwrap_or_else(|| {
        let own = state.saved.icons.get(id).cloned();
        own.map_or(Slot::Off, Slot::Own)
    })
}
