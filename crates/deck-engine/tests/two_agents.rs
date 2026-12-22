//! Two agent tools in one engine: Claude Code on made-up files, and a
//! made-up tool with simple chats, no jobs and no prices. It proves that
//! the `Agent` trait does not need what only Claude Code has.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use deck_engine::agent::{Agent, AgentChat, End, Last, Open, Told};
use deck_engine::chats::{Activity, ChatId, ChatRecord, Doing};
use deck_engine::claude::{Claude, Places};
use deck_engine::engine::Engine;
use deck_engine::host::Host;
use deck_engine::list::arrange::arrange;
use deck_engine::list::chat::{Archived, Chat};
use deck_engine::list::mark::Mark;
use deck_engine::list::model::{lines, Line, View};
use deck_engine::list::store::Saved;
use deck_engine::time::Slot;

const NOW: u64 = 1_800_000_000_000;
const MIN: u64 = 60_000;
const DAY: u64 = 24 * 60 * MIN;

/// The made-up tool: three chats it knows by a number.
#[derive(Default)]
struct Simple {
    watched: Mutex<Vec<String>>,
    stopped: Arc<AtomicUsize>,
}

impl Simple {
    fn all(&self) -> Vec<AgentChat> {
        let chat = |id: &str, title: &str, doing, archived| AgentChat {
            record: ChatRecord {
                id: ChatId::new(self.name(), id),
                title: title.into(),
                folder: Some("/home/me/shop".into()),
                last_activity: Some(NOW - 5 * MIN),
                archived,
                ..ChatRecord::default()
            },
            told: Told {
                activity: Activity {
                    doing: Some(doing),
                    ..Activity::default()
                },
                last: Some(Last {
                    end: End::Replied,
                    text: Some("Done.".into()),
                    ..Last::default()
                }),
                ..Told::default()
            },
        };
        vec![
            chat("1", "Count the stock", Doing::Working, false),
            chat("2", "Write the label", Doing::Idle, false),
            chat("3", "An old one", Doing::Idle, true),
        ]
    }
}

impl Agent for Simple {
    fn name(&self) -> &'static str {
        "simple"
    }

    fn shown_name(&self) -> &'static str {
        "Simple"
    }

    fn read_soon(self: Arc<Self>) {}

    fn read_now(&self) {}

    fn stop(&self) {
        self.stopped.fetch_add(1, Ordering::SeqCst);
    }

    fn chats(&self, _now: u64) -> Vec<AgentChat> {
        let mut all = self.all();
        all.retain(|chat| !chat.record.archived);
        all
    }

    fn find(&self, wanted: &dyn Fn(&str) -> bool, _now: u64) -> Vec<AgentChat> {
        let mut all = self.all();
        all.retain(|chat| wanted(chat.record.id.id()));
        all
    }

    fn watch(&self, ids: &[&str]) {
        *self.watched.lock().unwrap() = ids.iter().map(|id| id.to_string()).collect();
    }

    /// Its chats and its sessions are the same.
    fn chat_of(&self, session: &str) -> Option<String> {
        self.all()
            .iter()
            .map(|chat| chat.record.id.id().to_string())
            .find(|id| id == session)
    }
}

struct Clock;

impl Host for Clock {
    fn now_ms(&self) -> u64 {
        NOW
    }

    fn uptime(&self) -> Duration {
        Duration::ZERO
    }

    fn local_slot(&self, at_ms: u64) -> Slot {
        ((at_ms / DAY) as i32, 0)
    }

    fn save(&self, _path: &Path, _text: String, _what: &'static str) {}
}

/// Claude Code's files for one chat, removed at the end.
struct Files(PathBuf);

impl Files {
    fn new(name: &str) -> Files {
        let root = std::env::temp_dir().join(format!("deck-two-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let sessions = root.join("app/claude-code-sessions/a/b");
        std::fs::create_dir_all(&sessions).unwrap();
        std::fs::create_dir_all(root.join("projects/p")).unwrap();
        let (user, edge) = (NOW - 10 * MIN, NOW - 9 * MIN);
        let file = format!(
            r#"{{"sessionId":"local_a","cliSessionId":"cli-a","title":"Fix the build","originCwd":"C:\\code\\shop","latestUserFrameAt":{user},"lastTurnEdgeAt":{edge},"lastActivityAt":{edge}}}"#
        );
        std::fs::write(sessions.join("local_a.json"), file).unwrap();
        let line = r#"{"parentUuid":"p","isSidechain":false,"message":{"model":"m","type":"message","role":"assistant","content":[{"type":"text","text":"All tests pass."}]},"type":"assistant","uuid":"a","timestamp":"2027-01-15T07:50:00.000Z"}"#;
        std::fs::write(root.join("projects/p/cli-a.jsonl"), format!("{line}\n")).unwrap();
        Files(root)
    }

    fn claude(&self) -> Arc<Claude> {
        let places = Places {
            app: Some(self.0.join("app")),
            projects: Some(self.0.join("projects")),
            ..Places::default()
        };
        Arc::new(Claude::new(places, Arc::new(Clock)))
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn both_tools_chats_stand_in_one_list_under_their_own_ids() {
    let files = Files::new("list");
    let engine = Engine::new(vec![files.claude(), Arc::new(Simple::default())]);
    assert_eq!(engine.chats(NOW).len(), 2, "no session file is read yet");
    engine.read_now();
    let chats: Vec<Chat> = engine
        .chats(NOW)
        .iter()
        .map(|known| Chat::new(&known.record, &known.told.activity, None, (NOW, DAY)))
        .collect();
    let saved = arrange(&Saved::default(), &chats, NOW, DAY);
    let view = View {
        saved,
        ..View::default()
    };
    let mut rows: Vec<(String, Mark)> = lines(&chats, &Archived::new(), &view, NOW)
        .into_iter()
        .filter_map(|line| match line {
            Line::Chat(row) => Some((row.chat.id.key().to_string(), row.chat.mark)),
            _ => None,
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let ids: Vec<&str> = rows.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["agent:simple:1", "agent:simple:2", "local_a"]);
    assert_eq!(rows[0].1, Mark::Working);
    assert!(matches!(rows[2].1, Mark::Idle(_)));
}

#[test]
fn each_question_goes_to_the_tool_the_chat_belongs_to() {
    let files = Files::new("ask");
    let claude = files.claude();
    let simple = Arc::new(Simple::default());
    let engine = Engine::new(vec![claude.clone(), simple.clone()]);
    engine.read_now();
    let ours = ChatId::from("local_a");
    let theirs = ChatId::new("simple", "2");
    engine.watch(&[ours.clone(), theirs.clone()]);
    assert_eq!(*simple.watched.lock().unwrap(), ["2"]);
    claude.read_transcripts();
    let replies = engine.replies(&ours).expect("its transcript was read");
    assert_eq!(replies[0].text, "All tests pass.");
    assert!(engine.replies(&theirs).is_none() && engine.launches(&theirs).is_none());
    assert!(matches!(engine.open(&ours), Some(Open::Link(_))));
    assert_eq!(engine.open(&theirs), None);
    assert_eq!(engine.chat_of("cli-a"), Some(ours.clone()));
    assert_eq!(engine.chat_of("2"), Some(theirs.clone()));
    assert_eq!(engine.chat_of("nobody"), None);
    assert!(engine.is_here(&ours) && engine.is_here(&theirs));
    assert!(!engine.is_here(&ChatId::new("not-connected", "2")));
    let simple = engine.agent(&theirs).expect("connected");
    assert!(simple.tokens().is_none() && simple.event("{}").is_none());
}

#[test]
fn an_archived_chat_is_found_by_its_key_and_not_listed() {
    let engine = Engine::new(vec![Arc::new(Simple::default())]);
    let found = engine.find(|key| key == "agent:simple:3", NOW);
    assert_eq!(found.len(), 1);
    assert!(found[0].record.archived);
    assert!(engine.chats(NOW).iter().all(|chat| !chat.record.archived));
}

#[test]
fn an_engine_that_goes_away_stops_its_tools() {
    let simple = Simple::default();
    let stopped = Arc::clone(&simple.stopped);
    drop(Engine::new(vec![Arc::new(simple)]));
    assert_eq!(stopped.load(Ordering::SeqCst), 1);
}

#[test]
fn each_tool_reads_the_chats_the_deck_shows_and_no_old_ones() {
    let files = Files::new("shown");
    let simple = Arc::new(Simple::default());
    let engine = Engine::new(vec![files.claude(), simple.clone()]);
    engine.read_now();
    let watched = || simple.watched.lock().unwrap().clone();
    engine.watch_shown(|_| false, NOW, DAY);
    assert_eq!(watched(), ["1", "2"], "both active five minutes ago");
    engine.watch_shown(|_| false, NOW, 5 * MIN);
    assert!(watched().is_empty(), "too long ago");
    engine.watch_shown(|chat| chat.key() == "agent:simple:2", NOW, 5 * MIN);
    assert_eq!(watched(), ["2"], "a window is open");
}
