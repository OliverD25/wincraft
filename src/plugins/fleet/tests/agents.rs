//! Fleet lists the chats of any agent: here Claude Code's next to
//! those of a made-up one that tells little.

use std::collections::BTreeMap;
use std::sync::Arc;

use deck_engine::agent::{Agent, AgentChat, Told};
use deck_engine::chats::{Activity, ChatId, ChatRecord, Doing};
use deck_engine::engine::Engine;

use super::*;
use crate::plugins::fleet::keep;

/// An agent with a list of chats and nothing more.
pub(super) struct Plain {
    pub name: &'static str,
    pub chats: Vec<AgentChat>,
}

impl Agent for Plain {
    fn name(&self) -> &'static str {
        self.name
    }

    fn shown_name(&self) -> &'static str {
        "Made up"
    }

    fn read_soon(self: Arc<Self>) {}

    fn read_now(&self) {}

    fn chats(&self, _now: u64) -> Vec<AgentChat> {
        self.chats.clone()
    }

    fn find(&self, wanted: &dyn Fn(&str) -> bool, now: u64) -> Vec<AgentChat> {
        let mut chats = self.chats(now);
        chats.retain(|chat| wanted(chat.record.id.id()));
        chats
    }

    fn chat_of(&self, session: &str) -> Option<String> {
        self.find(&|id| id == session, 0)
            .pop()
            .map(|chat| chat.record.id.id().to_string())
    }
}

fn engine() -> Engine {
    let theirs = AgentChat {
        record: ChatRecord {
            id: ChatId::new("made-up", "7"),
            title: "Their chat".into(),
            folder: Some(r"E:\code\WinCraft".into()),
            last_activity: Some(NOW - MIN),
            ..ChatRecord::default()
        },
        told: Told {
            activity: Activity {
                doing: Some(Doing::Working),
                since: Some(NOW - MIN),
                jobs: 0,
            },
            ..Told::default()
        },
    };
    let mut ours = session("local_a");
    ours.lineage.forked_from = None;
    ours.lineage.spawned_from = None;
    let ours = AgentChat {
        record: ours.record(),
        told: told(&ours, None, (0, None), None, NOW),
    };
    let agent = |name, chats| Arc::new(Plain { name, chats });
    Engine::new(vec![
        agent(deck_engine::claude::AGENT, vec![ours]),
        agent("made-up", vec![theirs]),
    ])
}

#[test]
fn another_agents_chat_is_listed_next_to_claudes_under_its_own_id() {
    let aliases = Aliases::build(&[], None);
    let (shown, waits) = picture(&engine(), (&[], &Seen::default()), &aliases, (NOW, DAY_MS));
    assert!(waits.is_empty());
    let chats = shown.chats;
    let view = View {
        saved: shown.saved,
        ..View::default()
    };
    let mut rows = shape(&lines(&chats, &Archived::new(), &view, NOW));
    rows.sort();
    assert_eq!(
        rows,
        ["C agent:made-up:7 0", "C local_a 0", "G All chats 2"]
    );
    let theirs = chats.iter().find(|chat| chat.id.agent() == "made-up");
    let theirs = theirs.expect("the other agent's chat");
    assert_eq!(theirs.mark, Mark::Working);
    assert_eq!(theirs.text, None, "it tells no last words");
    assert!(theirs.context.is_none() && theirs.fork.is_none());
}

#[test]
fn a_kept_chat_of_an_agent_that_is_not_connected_is_not_called_gone() {
    let kept = BTreeMap::from([
        ("local_gone".to_string(), String::new()),
        ("agent:made-up:7".to_string(), String::new()),
        ("home2/-home-x/0f3a".to_string(), String::new()),
        ("local_hidden".to_string(), String::new()),
    ]);
    let saved = Saved {
        kept,
        // The user hid this sub-session, so it gets no row of its own.
        not_needed: ["local_hidden".to_string()].into(),
        ..Saved::default()
    };
    let missing = keep::missing(crate::core::agents::engine(), &[], &saved);
    assert_eq!(missing.into_iter().collect::<Vec<_>>(), ["local_gone"]);
}
