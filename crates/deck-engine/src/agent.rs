//! What an agent tool must tell the engine, and what it may tell. One
//! adapter per tool implements `Agent`; the deck asks through it and never
//! learns which tool it talks to.
//!
//! Only the names, the reading and the list of chats are required. All the
//! rest has an answer for "this tool cannot tell": None, or an empty
//! `Told`. The ids given and taken here are the tool's own (`ChatId::id`);
//! `Engine` turns them into `ChatId`s and back.

use std::sync::Arc;

use serde_json::Value;

pub mod event;
pub mod hook;
pub mod session;
pub mod tokens;
mod turn;
pub mod words;

pub use turn::{End, Last, Launch, Outcome, Reply, SshCall, Tool};

use crate::card::approval::Wants;
use crate::card::form::Question;
use crate::chats::{Activity, ChatRecord, Fork};
use crate::hold::Reply as Answer;
use crate::host::Host;
use crate::list::chat::Fill;
use crate::terminal::{Console, Process, Program, Running};
use event::{Event, What};
use hook::{Asks, HookCall};
use session::SessionBook;
use tokens::TokenCount;

pub trait Agent: Send + Sync {
    /// The short name in a `ChatId`; it never changes and has no colon.
    fn name(&self) -> &'static str;

    /// The name the user knows.
    fn shown_name(&self) -> &'static str;

    /// Starts reading what changed, on a thread of its own, unless that was
    /// done a moment ago. Never waits. Nothing is read before the first
    /// call.
    fn read_soon(self: Arc<Self>);

    /// Reads the chats on this thread and waits for it, for a command that
    /// runs once.
    fn read_now(&self);

    /// Ends a read that runs now, and starts none any more.
    fn stop(&self) {}

    /// A number that is another one after each read that found something
    /// new, so the deck does not have to be built again from the same. None
    /// for a tool that does not say: then it always is.
    fn changes(&self) -> Option<u64> {
        None
    }

    /// Whether nobody looks at the deck now: its window is hidden. A chat
    /// that has been quiet for long may be looked at less often then.
    fn unwatched(&self, _on: bool) {}

    /// The chats as read last, without archived ones.
    fn chats(&self, now: u64) -> Vec<AgentChat>;

    /// The chats, archived ones too, whose id `wanted` picks.
    fn find(&self, wanted: &dyn Fn(&str) -> bool, now: u64) -> Vec<AgentChat>;

    /// The archived chats that came from another chat, as read last. It
    /// must not have more read.
    fn archived_subs(&self) -> Vec<ChatRecord> {
        Vec::new()
    }

    /// The chats the deck shows now. A tool whose chats are costly to read
    /// reads the last turns, replies and jobs of these only.
    fn watch(&self, _ids: &[&str]) {}

    /// The chats whose windows an open window list shows, such as
    /// WindowDeck's cards: it needs their running jobs only. The two lists
    /// are apart, so neither drops the other's chats.
    fn watch_windows(&self, _ids: &[&str]) {}

    /// Whether this is the id of a chat the tool keeps on this machine. When
    /// it is, and `find` does not have it, the chat is gone.
    fn is_here(&self, _id: &str) -> bool {
        true
    }

    /// The chat with this session id. Hook events and counted tokens name a
    /// chat by its session.
    fn chat_of(&self, session: &str) -> Option<String>;

    /// The chat's finished replies, oldest first.
    fn replies(&self, _id: &str) -> Option<Arc<Vec<Reply>>> {
        None
    }

    /// The ssh commands the chat ran in the last week, oldest first.
    fn launches(&self, _id: &str) -> Option<Arc<Vec<Launch>>> {
        None
    }

    /// The end of a session that is not in the tool's list of chats, read
    /// now from its file: a fork that runs in a terminal.
    fn session_end(&self, _session: &str) -> Option<SessionEnd> {
        None
    }

    /// Counts the tokens the chats used, weighed by price, while it is held.
    fn tokens(&self) -> Option<Arc<dyn TokenCount>> {
        None
    }

    /// Reads one session for the page about it; None for a tool whose files
    /// do not say it.
    fn sessions(&self) -> Option<Arc<dyn SessionBook>> {
        None
    }

    /// A model's id without what all of the tool's models start with.
    fn short_model<'a>(&self, model: &'a str) -> &'a str {
        model
    }

    /// What the input of the tool's hook says; None for an event the deck
    /// has no use for.
    fn event(&self, _input: &str) -> Option<Event> {
        None
    }

    /// `event`, with the tool's own name for it and what the hook can answer.
    /// A tool whose hook cannot give an answer back leaves this out.
    fn hook(&self, input: &str) -> Option<HookCall> {
        self.event(input).map(HookCall::from)
    }

    /// Whether the hook runs for a session a person uses in a terminal: not
    /// for one of the tool's own app, and not for a run without a person.
    /// `variable` reads the hook's environment.
    fn in_terminal(&self, _event: &Event, _variable: &dyn Fn(&str) -> Option<String>) -> bool {
        false
    }

    /// Whether this program is the tool itself. The hook looks for it among
    /// the processes above its own.
    fn is_program(&self, _program: &Program) -> bool {
        false
    }

    /// The process of the terminal that shows the session of this event; the
    /// hook asks. `taken` are the processes other sessions were seen in.
    fn terminal_process(
        &self,
        _event: &Event,
        _taken: &[Process],
        host: &dyn Host,
    ) -> Option<Process> {
        host.parent(&|program| self.is_program(program))
    }

    /// The sessions listed now that run in a terminal.
    fn terminals(&self) -> Vec<Running> {
        Vec::new()
    }

    /// Whether the tool asks nothing itself while its hook waits for an
    /// approval. Then no other event of the session can be the answer: a
    /// message, another tool, or the end of the turn.
    fn hook_holds_approval(&self) -> bool {
        false
    }

    /// Whether the turn that just ended leaves the user a question.
    fn turn_asks(&self, event: &Event) -> bool {
        matches!(&event.what, What::TurnEnded(Some(text)) if hook::last_paragraph_asks(text))
    }

    /// What the hook prints to give the tool the user's answer; None when
    /// the answer does not fit the question. `denied` is what the agent
    /// reads when the user denied it.
    fn answer(&self, _asks: &Asks, _answer: &Answer, _denied: &str) -> Option<String> {
        None
    }

    /// The questions in the input of a question tool, for the card.
    fn questions(&self, _input: &Value) -> Vec<Question> {
        Vec::new()
    }

    /// The tool's name on the card.
    fn shown_tool<'a>(&self, tool: &'a str) -> &'a str {
        tool
    }

    /// What this tool call wants to do, for the card.
    fn wants(&self, tool: &str, input: &Value) -> Wants {
        let text = match input {
            Value::Null => tool.to_string(),
            input => input.to_string(),
        };
        Wants { text, shell: false }
    }

    /// How the tool's own app shows the chat.
    fn open(&self, _id: &str) -> Option<Open> {
        None
    }

    /// The command that starts a fork of the chat in a terminal. The fork
    /// gets the session id `new_session` where the tool takes one.
    fn fork(&self, _fork: &Fork, _new_session: &str) -> Option<Command> {
        None
    }
}

/// One chat: what its files say, and what the agent does in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentChat {
    pub record: ChatRecord,
    pub told: Told,
}

/// What an agent tells about a chat beyond its record. The default says
/// "not known" to all of it. Times are Unix ms.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub activity: Activity,
    /// The last turn; None when it was not read.
    pub last: Option<Last>,
    /// The user's last message.
    pub asked_at: Option<u64>,
    /// When a turn last started or ended.
    pub turned_at: Option<u64>,
    /// When the agent's own app last had the chat in front.
    pub focused_at: Option<u64>,
    pub context: Option<Fill>,
    /// None when the chat cannot be forked in a terminal.
    pub fork: Option<Fork>,
    /// Set while the chat runs in a terminal: the folder it runs in.
    pub terminal: Option<String>,
}

/// The end of one session's records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionEnd {
    pub last: Last,
    /// The name its records give it.
    pub title: Option<String>,
    /// Since something was last written.
    pub quiet_ms: u64,
}

/// How a chat is shown. The engine only says it; the app does it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open {
    /// A link the system opens.
    Link(String),
    /// A command to run in a terminal.
    Run(Command),
    /// It runs in a terminal now: that terminal comes to the front.
    Terminal(Console),
}

/// A command line, in parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Command {
    /// The program's name without a folder or an ending.
    pub program: String,
    pub args: Vec<String>,
    /// The folder it runs in.
    pub folder: Option<String>,
}
