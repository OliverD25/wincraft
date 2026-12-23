//! The invented chats as an agent tool of their own, next to nothing else:
//! the scenes show what the engine makes of what this tool tells, so they
//! also prove that the deck needs no particular tool.

use std::sync::Arc;

use deck_engine::agent::session::SessionBook;
use deck_engine::agent::{Agent, AgentChat, End, Last, Open, Told, Tool};
use deck_engine::chats::{Activity, Ask, ChatId, ChatRecord, Doing, Wait};
use deck_engine::engine::Engine;
use deck_engine::list::chat::{Chat, Fill};
use deck_engine::list::status::Seen;
use deck_engine::snapshot::{Adds, Given, Shown, Snapshot};

use super::super::store::Saved;
use super::chats::{Does, Row, HOUR, ROWS};
use super::numbers::Book;

const NAME: &str = "demo";

pub struct Demo;

impl Row {
    /// The chat this row invents, `at` its place in the table.
    fn chat(&self, at: usize, now: u64) -> AgentChat {
        let since = now.saturating_sub(self.ago);
        let (doing, jobs) = match self.does {
            Does::WantsOk | Does::Asks | Does::Works(_) => (Doing::Working, 0),
            Does::Jobs(jobs) => (Doing::Background, jobs),
            _ => (Doing::Idle, 0),
        };
        let end = match self.does {
            Does::WantsOk | Does::Asks | Does::Works(Some(_)) => End::ToolCalled,
            Does::Works(None) => End::UserMessage,
            Does::WasStopped => End::Interrupted,
            Does::Failed => End::Failed,
            Does::Replied | Does::RepliedUnseen | Does::Jobs(_) => End::Replied,
        };
        let tool = match self.does {
            Does::WantsOk => Some("Running a command"),
            Does::Works(tool) => tool,
            _ => None,
        };
        AgentChat {
            record: ChatRecord {
                id: self.id.into(),
                title: self.title.to_string(),
                folder: Some(format!("C:\\code\\{}", self.project)),
                branch: Some(self.branch.to_string()),
                model: Some(self.model.to_string()),
                parent: self.parent.map(ChatId::from),
                started: false,
                created: Some(now.saturating_sub(100 * HOUR) + at as u64 * HOUR),
                archived: false,
                last_activity: Some(since),
            },
            told: Told {
                activity: Activity {
                    doing: Some(doing),
                    since: (doing != Doing::Idle).then_some(since),
                    jobs,
                },
                last: Some(Last {
                    end,
                    text: Some(self.text.to_string()),
                    question: (self.does == Does::Asks).then(|| self.text.to_string()),
                    tool: tool.map(|doing| Tool {
                        doing: doing.to_string(),
                        to: "run a command".to_string(),
                    }),
                    ssh: None,
                }),
                turned_at: Some(since),
                focused_at: (self.does != Does::RepliedUnseen).then_some(now),
                context: self.context.map(|tokens| Fill {
                    tokens,
                    limit: 200_000,
                    compactions: 0,
                }),
                ..Told::default()
            },
        }
    }

    /// The wait the hook of a real tool would have told.
    fn wait(&self, now: u64) -> Option<Wait> {
        let ask = match self.does {
            Does::WantsOk => Ask::Approval,
            Does::Asks => Ask::Question,
            _ => return None,
        };
        Some(Wait {
            ask,
            text: None,
            since: now.saturating_sub(self.ago),
        })
    }
}

impl Agent for Demo {
    fn name(&self) -> &'static str {
        NAME
    }

    fn shown_name(&self) -> &'static str {
        "Demo"
    }

    fn read_soon(self: Arc<Self>) {}

    fn read_now(&self) {}

    fn chats(&self, now: u64) -> Vec<AgentChat> {
        ROWS.iter()
            .enumerate()
            .map(|(at, row)| row.chat(at, now))
            .collect()
    }

    fn find(&self, wanted: &dyn Fn(&str) -> bool, now: u64) -> Vec<AgentChat> {
        let mut chats = self.chats(now);
        chats.retain(|chat| wanted(chat.record.id.id()));
        chats
    }

    fn chat_of(&self, _session: &str) -> Option<String> {
        None
    }

    fn sessions(&self) -> Option<Arc<dyn SessionBook>> {
        Some(Arc::new(Book))
    }

    /// The rows show the model as they do for the chats the scene stands for.
    fn short_model<'a>(&self, model: &'a str) -> &'a str {
        model.strip_prefix("claude-").unwrap_or(model)
    }

    /// A test instance opens no link, so the address does not matter; that
    /// there is one gives the chat its menu.
    fn open(&self, id: &str) -> Option<Open> {
        Some(Open::Link(format!("demo:{id}")))
    }
}

/// What the scene shows and no agent tells.
struct Scene;

impl Adds for Scene {
    fn chat(&mut self, mut chat: Chat, _last: Option<&Last>) -> Chat {
        let row = ROWS.iter().find(|row| chat.id == row.id);
        match row.map(|row| (row.does, row.text)) {
            Some((Does::Jobs(_), text)) => chat.text = Some(text.to_string()),
            Some((Does::RepliedUnseen, _)) => chat.news = true,
            _ => {}
        }
        chat
    }
}

/// The scene's list. The deck has watched from the start, so a chat that
/// ended and was not looked at shows as done.
pub fn snapshot(engine: &Engine, saved: &Saved, times: (u64, u64)) -> Snapshot {
    let shown: Vec<Shown> = ROWS
        .iter()
        .map(|row| Shown {
            chat: row.id.into(),
            window: None,
            wait: row.wait(times.0),
        })
        .collect();
    let given = Given {
        shown: &shown,
        seen: &Seen::watching_since(0),
        saved,
        times,
    };
    engine.snapshot(given, &mut Scene)
}
