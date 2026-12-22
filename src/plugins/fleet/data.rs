//! What ClaudeDeck adds to the chats the engine lists: which of them wait
//! on a listed server, the servers' jobs and the forks in a terminal.

use deck_engine::agent::Last;
use deck_engine::snapshot::Adds;

use crate::core::agents::engine;
use crate::core::app::app;

use super::forks;
use super::labels::UNKNOWN_LINE;
use super::model::{Chat, Mark};
use super::servers::{self, Aliases, Deck, Wait};

/// What one read of the deck adds, and the servers it takes from.
pub struct Own<'a> {
    servers: &'a mut Deck,
    waits: Vec<Wait>,
    /// Now and the cold time, in ms.
    times: (u64, u64),
}

impl<'a> Own<'a> {
    pub fn new(servers: &'a mut Deck, times: (u64, u64)) -> Own<'a> {
        Own {
            servers,
            waits: Vec::new(),
            times,
        }
    }
}

impl Adds for Own<'_> {
    fn chat(&mut self, chat: Chat, last: Option<&Last>) -> Chat {
        own_words(chat, last, self.servers.aliases(), &mut self.waits)
    }

    fn rows(&mut self, chats: &mut Vec<Chat>) {
        let (now, cold_ms) = self.times;
        self.servers.waits = std::mem::take(&mut self.waits);
        servers::jobs::refresh(self.servers, chats, engine(), now);
        forks::add_rows(chats, now, cold_ms);
        servers::busy::warn_pc(chats, &self.servers.views());
    }
}

/// The chat with the words only ClaudeDeck has for it.
pub fn own_words(
    mut chat: Chat,
    last: Option<&Last>,
    aliases: &Aliases,
    waits: &mut Vec<Wait>,
) -> Chat {
    if chat.mark == Mark::Unknown {
        chat.text = Some(app().words(UNKNOWN_LINE).into_owned());
    }
    waits_on_server(chat, last, aliases, waits)
}

/// A working chat whose open tool call is a foreground ssh command to a
/// listed server waits on that server. A chat that needs approval for it
/// still needs approval: that is more urgent.
pub fn waits_on_server(
    mut chat: Chat,
    last: Option<&Last>,
    aliases: &Aliases,
    waits: &mut Vec<Wait>,
) -> Chat {
    if chat.mark != Mark::Working {
        return chat;
    }
    let Some(server) = servers::waits_on(last, aliases) else {
        return chat;
    };
    let Some(ssh) = last.and_then(|last| last.ssh.as_ref()) else {
        return chat;
    };
    chat.mark = Mark::WaitsOnServer;
    chat.since = ssh.at.or(chat.since);
    chat.text = Some(servers::wait_line(server, &ssh.command));
    chat.full = Some(servers::wait_full(&ssh.command));
    waits.push(Wait {
        chat: chat.id.to_string(),
        server: server.to_string(),
        since: chat.since,
        title: chat.title.clone(),
    });
    chat
}
