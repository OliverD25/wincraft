//! The hook's file of a session in a terminal, for a made-up tool.

use std::sync::Arc;

use super::*;
use crate::agent::event::{Call, Event};
use crate::agent::AgentChat;
use crate::hook::{App, Hook};
use crate::host::fake::Fake;

const NOW: u64 = 1_800_000_000_000;
const AGENT_PROCESS: Process = Process {
    pid: 40,
    started: 400,
};

/// It reads `<what> <model>`; its variable `PLACE` says where it runs.
struct Plain;

impl Agent for Plain {
    fn name(&self) -> &'static str {
        "plain"
    }
    fn shown_name(&self) -> &'static str {
        "Plain"
    }
    fn read_soon(self: Arc<Self>) {}
    fn read_now(&self) {}
    fn chats(&self, _now: u64) -> Vec<AgentChat> {
        Vec::new()
    }
    fn find(&self, _wanted: &dyn Fn(&str) -> bool, _now: u64) -> Vec<AgentChat> {
        Vec::new()
    }
    fn chat_of(&self, _session: &str) -> Option<String> {
        None
    }
    fn in_terminal(&self, _event: &Event, variable: &dyn Fn(&str) -> Option<String>) -> bool {
        variable("PLACE").as_deref() == Some("terminal")
    }
    fn is_program(&self, program: &Program) -> bool {
        program.name() == "plain"
    }
    fn hook(&self, input: &str) -> Option<HookCall> {
        let (what, model) = input.split_once(' ')?;
        let event = Event {
            session: "s-1".into(),
            folder: Some("C:/work".into()),
            transcript: Some("C:/t/s-1.jsonl".into()),
            what: match what {
                "start" => What::Started,
                "message" => What::Message,
                "tool" => What::ToolDone(Call {
                    tool: "Shell".into(),
                    id: None,
                }),
                "done" => What::TurnEnded(None),
                _ => What::Ended,
            },
        };
        Some(HookCall {
            model: (!model.is_empty()).then(|| model.to_string()),
            ..HookCall::from(event)
        })
    }
}

struct Made {
    root: PathBuf,
    host: Arc<Fake>,
}

struct Nobody;

impl App for Nobody {
    fn waits(&mut self, _session: &str, _ask: crate::chats::Ask) {}
    fn answered(&mut self, _session: &str) {}
    fn hold(&mut self, _id: &str) -> u64 {
        0
    }
    fn denied(&self) -> &str {
        ""
    }
}

impl Made {
    fn new(name: &str, place: &'static str) -> Made {
        let root = std::env::temp_dir().join(format!("deck-term-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let host = Arc::new(Fake::default());
        *host.now.lock().unwrap() = NOW;
        *host.variables.lock().unwrap() = vec![("PLACE", place)];
        *host.parents.lock().unwrap() = vec![
            (
                Process {
                    pid: 9,
                    started: 900,
                },
                "C:/Git/bash.exe",
                "bash -c x",
            ),
            (AGENT_PROCESS, r"C:\bin\Plain.exe", "plain"),
            (
                Process {
                    pid: 3,
                    started: 30,
                },
                "cmd.exe",
                "",
            ),
        ];
        Made { root, host }
    }

    fn at(&self, after: u64, input: &str) {
        *self.host.now.lock().unwrap() = NOW + after;
        let hook = Hook {
            agent: &Plain,
            host: &*self.host,
            folder: &self.root,
        };
        assert_eq!(hook.run(input, &mut Nobody), None);
    }

    fn file(&self) -> Option<Terminal> {
        read(&state_path(&dir_in(&self.root), "s-1"))
    }

    fn live(&self) -> Vec<String> {
        live_in(&*self.host, &[dir_in(&self.root)], "plain")
            .into_iter()
            .map(|terminal| terminal.session)
            .collect()
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn the_first_event_of_any_kind_writes_the_session_down() {
    let made = Made::new("first", "terminal");
    made.at(0, "tool ");
    let file = made.file().expect("a file");
    assert_eq!(
        file,
        Terminal {
            agent: "plain".into(),
            session: "s-1".into(),
            folder: Some("C:/work".into()),
            transcript: Some("C:/t/s-1.jsonl".into()),
            model: None,
            process: AGENT_PROCESS,
            console: 400,
            first: NOW,
            last: NOW,
            asked: None,
            turned: None,
        }
    );
}

#[test]
fn later_events_note_the_message_the_turns_end_and_the_model() {
    let made = Made::new("later", "terminal");
    made.at(0, "start m-1");
    made.at(1_000, "message ");
    made.at(2_000, "tool ");
    let file = made.file().unwrap();
    assert_eq!((file.asked, file.last), (Some(NOW + 1_000), NOW + 1_000));
    made.at(40_000, "tool ");
    assert_eq!(made.file().unwrap().last, NOW + 40_000);
    made.at(41_000, "done ");
    let file = made.file().unwrap();
    assert_eq!(file.turned, Some(NOW + 41_000));
    assert_eq!(file.first, NOW);
    assert_eq!(file.model.as_deref(), Some("m-1"));
    made.at(42_000, "end ");
    assert_eq!(made.file(), None);
}

#[test]
fn a_session_in_no_terminal_or_with_no_process_is_not_written_down() {
    let made = Made::new("app", "app");
    made.at(0, "message ");
    assert_eq!(made.file(), None);
    let made = Made::new("lost", "terminal");
    made.host.parents.lock().unwrap().remove(1);
    made.at(0, "message ");
    assert_eq!(made.file(), None, "its process was not found");
}

#[test]
fn a_session_opened_again_belongs_to_its_new_process() {
    let made = Made::new("again", "terminal");
    made.at(0, "message ");
    made.at(1_000, "done ");
    let new = Process {
        pid: AGENT_PROCESS.pid,
        started: 777,
    };
    made.host.parents.lock().unwrap()[1].0 = new;
    made.at(9_000, "start ");
    let file = made.file().unwrap();
    assert_eq!((file.process, file.first), (new, NOW + 9_000));
    assert_eq!((file.asked, file.turned), (None, None));
}

#[test]
fn a_file_goes_with_its_process_and_other_files_stay() {
    let made = Made::new("gone", "terminal");
    made.at(0, "message ");
    let folder = dir_in(&made.root);
    let theirs = [
        ("notes.json", r#"{"agent":"plain","session":"s-9"}"#),
        ("s-8.json", r#"{"agent":"other","session":"s-8"}"#),
        ("s-7.json", "not ours"),
    ];
    for (name, text) in theirs {
        std::fs::write(folder.join(name), text).unwrap();
    }
    assert_eq!(made.live(), ["s-1"]);
    // The same number, another start: the process of the session is gone.
    made.host.parents.lock().unwrap()[1].0.started = 401;
    assert!(made.live().is_empty());
    assert_eq!(made.file(), None);
    for (name, _) in theirs {
        assert!(folder.join(name).is_file(), "{name}");
    }
}

#[test]
fn a_process_shows_the_session_it_has_now() {
    let made = Made::new("cleared", "terminal");
    made.at(0, "message ");
    let mut next = made.file().unwrap();
    next.session = "s-2".into();
    next.last += 1;
    let path = state_path(&dir_in(&made.root), "s-2");
    made.host
        .write(&path, &serde_json::to_string(&next).unwrap())
        .unwrap();
    assert_eq!(made.live(), ["s-2"], "it started a new session");
    assert_eq!(made.file(), None);
}

#[test]
fn a_shorter_text_leaves_nothing_of_the_longer_one() {
    let folder = std::env::temp_dir().join(format!("deck-over-{}", std::process::id()));
    let path = folder.join("s.json");
    let terminal = |folder: &str| Terminal {
        session: "s".to_string(),
        folder: Some(folder.to_string()),
        ..Terminal::default()
    };
    let text = |terminal: &Terminal| serde_json::to_string(terminal).unwrap();
    let long = terminal("/work/\u{43a}\u{440}\u{430}\u{43c}\u{43d}\u{438}\u{446}\u{44f}");
    write_whole(&path, &text(&long)).unwrap();
    let size = || std::fs::metadata(&path).unwrap().len();
    let before = size();
    let short = terminal("/\u{43a}");
    for _ in 0..3 {
        write_over(&path, &text(&short)).unwrap();
    }
    assert_eq!(read(&path), Some(short));
    assert_eq!(size(), before);
    assert!(write_over(&folder.join("none.json"), "{}").is_err());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_program_is_named_by_its_file() {
    for path in [r"C:\bin\Plain.exe", "/usr/bin/plain", "plain"] {
        assert_eq!(Program { path, command: "" }.name(), "plain");
    }
}
