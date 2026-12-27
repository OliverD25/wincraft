//! The sessions the quick jump finds: every chat of this PC that Fleet knows,
//! listed or not, the hidden ones, the archived ones it still has, and the
//! chats on the servers.

use std::cmp::Reverse;
use std::collections::HashMap;

use deck_engine::list::icons::Slot;
use deck_engine::view::search::{self, Searched};

use super::super::chat_tabs;
use super::super::find::palette;
use super::super::keep;
use super::super::rows::Look;
use super::super::servers::group_name;
use super::super::store::Saved;
use super::super::window::DeckUi;

/// The small grey word after a hidden session.
pub const HIDDEN: &str = "hidden";

/// Why a session comes after the usual ones, in their order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Usual,
    Hidden,
    /// Archived, or gone from its app.
    Gone(&'static str),
    /// The server's name as the list says it.
    Server(String),
}

impl Kind {
    /// The small grey word.
    pub fn word(&self) -> Option<&str> {
        match self {
            Kind::Usual => None,
            Kind::Hidden => Some(HIDDEN),
            Kind::Gone(word) => Some(word),
            Kind::Server(name) => Some(name),
        }
    }
}

pub struct Session {
    pub chat: Searched,
    pub kind: Kind,
    pub icon: Slot,
    /// The right part has a page for it.
    pub has_page: bool,
    /// It has a tab, the preview too.
    pub open: bool,
}

/// All sessions: those of `order` first, then the usual ones, the hidden, the
/// archived and those on servers, in each the last active first.
pub fn all(look: &Look, state: &DeckUi, order: &[String]) -> Vec<Session> {
    let (chats, archived, saved) = (&state.chats, &state.archived, &state.saved);
    let times = (look.now, look.settings.cold_ms());
    let own = palette::from_chats(chats, archived, saved, look.settings, look.now);
    let gone = search::from_archived(chats, (&state.family.attic, archived), saved, times);
    let own = own.into_iter().chain(gone).map(|chat| (chat, Kind::Usual));
    let hidden = search::from_hidden(chats, saved).into_iter();
    let hidden = hidden.map(|chat| (chat, Kind::Hidden));
    let away = own.chain(hidden).map(|(chat, kind)| {
        let gone = chat.away.map(|away| Kind::Gone(keep::tag(away)));
        (chat, gone.unwrap_or(kind))
    });
    // Also the hidden ones: the name of the server stands on each.
    let nothing_hidden = Saved {
        hidden: Default::default(),
        ..saved.clone()
    };
    let views = state.servers.views_with(|_| true);
    let on_servers = views.iter().flat_map(|(server, host)| {
        let name = group_name(server);
        let chats = search::from_server(&host.chats, (server, &name), &nothing_hidden);
        chats
            .into_iter()
            .map(move |chat| (chat, Kind::Server(name.clone())))
    });
    let mut all: Vec<Session> = away
        .chain(on_servers)
        .map(|(chat, kind)| Session {
            icon: chat.icon.clone().map_or(Slot::Off, Slot::Own),
            has_page: chat.server.is_none() && chat_tabs::is_listed(state, &chat.id),
            open: chat_tabs::has_tab(state, &chat.id),
            chat,
            kind,
        })
        .collect();
    let order = order.iter().enumerate();
    let order: HashMap<&str, usize> = order.map(|(at, id)| (id.as_str(), at)).collect();
    all.sort_by_cached_key(|one| {
        let at = order.get(one.chat.id.as_str()).copied();
        (
            at.unwrap_or(usize::MAX),
            one.kind.clone(),
            Reverse(one.chat.since),
        )
    });
    all
}

/// The server a chat runs on, and its folder there.
pub fn on_server(state: &DeckUi, id: &str) -> Option<(String, Option<String>)> {
    let views = state.servers.views_with(|chat| chat.id == *id);
    let (server, host) = views.into_iter().next()?;
    let chat = host.chats.into_iter().next()?;
    Some((server, chat.folder))
}

/// The name of an archived chat that is not among the chats.
pub fn archived_title(state: &DeckUi, id: &str) -> Option<String> {
    let sub = state.family.attic.get(id).map(|record| &record.title);
    sub.or(state.archived.get(id)).cloned()
}
