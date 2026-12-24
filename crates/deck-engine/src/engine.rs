//! The engine: all agent tools of one machine behind one door. It asks each
//! tool's adapter and puts the answers side by side, with every chat under
//! its `ChatId`.

use std::sync::Arc;

use crate::agent::words;
use crate::agent::{Agent, AgentChat, Command, Launch, Open, Reply, SessionEnd};
use crate::chats::{ChatId, Fork};
use crate::list::outside::Attic;
use crate::terminal::Running;

pub struct Engine {
    agents: Vec<Arc<dyn Agent>>,
}

/// The ids of this tool's chats among `chats`, as the tool knows them.
fn ids_of<'a>(agent: &dyn Agent, chats: &'a [ChatId]) -> Vec<&'a str> {
    let name = agent.name();
    chats
        .iter()
        .filter(|chat| chat.agent() == name)
        .map(ChatId::id)
        .collect()
}

impl Engine {
    pub fn new(agents: Vec<Arc<dyn Agent>>) -> Engine {
        Engine { agents }
    }

    pub fn agents(&self) -> &[Arc<dyn Agent>] {
        &self.agents
    }

    /// The tool this chat belongs to; None for one that is not connected.
    pub fn agent(&self, chat: &ChatId) -> Option<&Arc<dyn Agent>> {
        self.named(chat.agent())
    }

    /// The tool with this short name; None when it is not connected.
    pub fn named(&self, name: &str) -> Option<&Arc<dyn Agent>> {
        self.agents.iter().find(|agent| agent.name() == name)
    }

    /// Starts reading what changed. Never waits.
    pub fn read_soon(&self) {
        for agent in &self.agents {
            Arc::clone(agent).read_soon();
        }
    }

    /// Reads the chats on this thread, for a command that runs once.
    pub fn read_now(&self) {
        for agent in &self.agents {
            agent.read_now();
        }
    }

    /// What each tool says to `Agent::changes`; None when one of them does
    /// not say.
    pub fn changes(&self) -> Option<Vec<u64>> {
        self.agents.iter().map(|agent| agent.changes()).collect()
    }

    /// Whether nobody looks at the deck now (`Agent::unwatched`).
    pub fn unwatched(&self, on: bool) {
        for agent in &self.agents {
            agent.unwatched(on);
        }
    }

    /// The chats of every tool as read last, without archived ones.
    pub fn chats(&self, now: u64) -> Vec<AgentChat> {
        self.agents
            .iter()
            .flat_map(|agent| agent.chats(now))
            .collect()
    }

    /// The chats, archived ones too, whose key `wanted` picks.
    pub fn find(&self, wanted: impl Fn(&str) -> bool, now: u64) -> Vec<AgentChat> {
        self.agents
            .iter()
            .flat_map(|agent| {
                let name = agent.name();
                agent.find(&|id| wanted(ChatId::new(name, id).key()), now)
            })
            .collect()
    }

    /// The archived chats that came from another chat, by id.
    pub fn attic(&self) -> Attic {
        self.agents
            .iter()
            .flat_map(|agent| agent.archived_subs())
            .map(|record| (record.id.to_string(), record))
            .collect()
    }

    /// Tells each tool which of its chats the deck shows now.
    pub fn watch(&self, chats: &[ChatId]) {
        for agent in &self.agents {
            agent.watch(&ids_of(&**agent, chats));
        }
    }

    /// Tells each tool which of its chats an open window list shows, next to
    /// the deck.
    pub fn watch_windows(&self, chats: &[ChatId]) {
        for agent in &self.agents {
            agent.watch_windows(&ids_of(&**agent, chats));
        }
    }

    /// Tells each tool that the deck shows its chats with an open window and
    /// those active in the last `within` ms.
    pub fn watch_shown(&self, has_window: impl Fn(&ChatId) -> bool, now: u64, within: u64) {
        let shown: Vec<ChatId> = self
            .chats(now)
            .into_iter()
            .map(|chat| chat.record)
            .filter(|chat| {
                has_window(&chat.id)
                    || chat
                        .last_activity
                        .is_some_and(|at| now.saturating_sub(at) < within)
            })
            .map(|chat| chat.id)
            .collect();
        self.watch(&shown);
    }

    /// Whether a connected tool keeps this chat on this machine.
    pub fn is_here(&self, chat: &ChatId) -> bool {
        self.agent(chat)
            .is_some_and(|agent| agent.is_here(chat.id()))
    }

    /// The chat with this session id.
    pub fn chat_of(&self, session: &str) -> Option<ChatId> {
        self.agents.iter().find_map(|agent| {
            let id = agent.chat_of(session)?;
            Some(ChatId::new(agent.name(), &id))
        })
    }

    /// The sessions of every tool that run in a terminal now, each with its
    /// chat.
    pub fn terminals(&self) -> Vec<(ChatId, Running)> {
        self.agents
            .iter()
            .flat_map(|agent| {
                let name = agent.name();
                agent
                    .terminals()
                    .into_iter()
                    .map(move |running| (ChatId::new(name, &running.id), running))
            })
            .collect()
    }

    pub fn replies(&self, chat: &ChatId) -> Option<Arc<Vec<Reply>>> {
        self.agent(chat)?.replies(chat.id())
    }

    /// The end of a session that is not listed, of the tool `chat` belongs
    /// to.
    pub fn session_end(&self, chat: &ChatId, session: &str) -> Option<SessionEnd> {
        self.agent(chat)?.session_end(session)
    }

    pub fn launches(&self, chat: &ChatId) -> Option<Arc<Vec<Launch>>> {
        self.agent(chat)?.launches(chat.id())
    }

    pub fn short_model<'a>(&self, chat: &ChatId, model: &'a str) -> &'a str {
        self.agent(chat)
            .map_or(model, |agent| agent.short_model(model))
    }

    /// A model's name as people say it, by the tool that knows its id.
    pub fn model_name(&self, id: &str) -> String {
        let known = self.agents.iter().map(|agent| agent.short_model(id));
        words::model_name(known.into_iter().find(|short| *short != id).unwrap_or(id))
    }

    pub fn open(&self, chat: &ChatId) -> Option<Open> {
        self.agent(chat)?.open(chat.id())
    }

    /// The command that forks this chat in a terminal.
    pub fn fork(&self, chat: &ChatId, fork: &Fork, new_session: &str) -> Option<Command> {
        self.agent(chat)?.fork(fork, new_session)
    }
}

/// A read under way holds its adapter, so it must be told to end.
impl Drop for Engine {
    fn drop(&mut self) {
        for agent in &self.agents {
            agent.stop();
        }
    }
}
