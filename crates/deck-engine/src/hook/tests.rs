//! The decisions for a tool that tells only its events (no names, no
//! answers): marks work, and nothing is held.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::*;
use crate::agent::event::Event;
use crate::agent::AgentChat;
use crate::host::fake::Fake;

/// It reads `<session> <what>` and knows a turn's end and a message.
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
    fn event(&self, input: &str) -> Option<Event> {
        let (session, what) = input.split_once(' ')?;
        Some(Event {
            session: session.into(),
            folder: None,
            transcript: None,
            what: match what {
                "message" => What::Message,
                "approve" => What::Approval(None),
                said => What::TurnEnded(Some(said.into())),
            },
        })
    }
}

#[derive(Default)]
struct Told(Vec<String>);

impl App for Told {
    fn waits(&mut self, session: &str, ask: Ask) {
        self.0.push(format!("{session} waits {ask:?}"));
    }
    fn answered(&mut self, session: &str) {
        self.0.push(format!("{session} answered"));
    }
    fn hold(&mut self, _id: &str) -> u64 {
        panic!("nothing to hold")
    }
    fn denied(&self) -> &str {
        ""
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("deck-engine-plain-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_tool_that_tells_only_events_gets_its_marks() {
    let dir = scratch("marks");
    let hook = Hook {
        agent: &Plain,
        host: &Fake::default(),
        folder: &dir,
    };
    let mut told = Told::default();
    for input in [
        "a Which one?",
        "a message",
        "b Done.",
        "b approve",
        "not-an-event",
    ] {
        assert_eq!(hook.run(input, &mut told), None);
    }
    assert_eq!(
        told.0,
        ["a waits Question", "a answered", "b waits Approval",]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_state_file_name_keeps_only_safe_characters() {
    let dir = Path::new("x");
    assert_eq!(state_path(dir, "1b2c-3d_4"), dir.join("1b2c-3d_4.json"));
    assert_eq!(state_path(dir, r"..\..\evil"), dir.join("evil.json"));
    assert_eq!(state_path(dir, "///"), dir.join("unknown.json"));
}
