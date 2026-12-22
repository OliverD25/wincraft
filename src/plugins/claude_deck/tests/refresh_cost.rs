//! How long one refresh takes, from the files to the deck's chats, on a
//! made-up folder of 200 chats and about 50 MB of transcripts. Ignored:
//! run by hand with
//! `cargo test --release refresh_cost -- --ignored --nocapture`.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::json;

use deck_engine::claude::usage::{files::Book, reader::pass};

use crate::core::claude_usage;
use crate::core::{agents::claude, claude_jobs, claude_sessions};
use crate::plugins::claude_deck::data;
use crate::plugins::claude_deck::servers::Aliases;
use crate::plugins::claude_deck::status::Seen;

const CHATS: usize = 200;
const SESSION_BYTES: usize = 100 * 1024;
const TRANSCRIPT_BYTES: usize = 256 * 1024;
const COLD_MS: u64 = 24 * 60 * 60 * 1000;

fn transcript(chat: usize) -> String {
    let words = "It reads the parts one by one and writes down what it finds. ".repeat(12);
    let mut text = String::new();
    let mut at = 0;
    while text.len() < TRANSCRIPT_BYTES {
        let stamp = format!("2026-12-20T{:02}:{:02}:00.000Z", at / 60 % 24, at % 60);
        let user = r#"{"parentUuid":"p","isSidechain":false,"promptId":"x","type":"user","message":{"role":"user","content":""#;
        writeln!(
            text,
            r#"{user}Go on with part {at}"}},"uuid":"u","timestamp":"{stamp}"}}"#
        )
        .unwrap();
        writeln!(text, r#"{{"parentUuid":"p","isSidechain":false,"message":{{"model":"claude-opus-5-5","id":"msg_{chat}_{at}","type":"message","role":"assistant","content":[{{"type":"text","text":"{words}"}}],"usage":{{"input_tokens":2,"cache_creation_input_tokens":100,"cache_read_input_tokens":{at}000,"output_tokens":50}}}},"requestId":"r","type":"assistant","uuid":"a","timestamp":"{stamp}"}}"#).unwrap();
        writeln!(text, r#"{{"type":"progress","text":"{words}{words}"}}"#).unwrap();
        at += 1;
    }
    text
}

fn make(root: &Path) {
    let sessions = root.join("Claude/claude-code-sessions/account/space");
    std::fs::create_dir_all(&sessions).unwrap();
    let now = claude_sessions::now_ms();
    let filler = "x".repeat(SESSION_BYTES);
    for chat in 0..CHATS {
        let ago = |minutes: u64| now - (minutes + chat as u64) * 60_000;
        let file = json!({
            "sessionId": format!("local_{chat}"),
            "cliSessionId": format!("cli-{chat}"),
            "title": format!("Chat {chat}"),
            "originCwd": format!("C:\\made\\project{}", chat % 20),
            "branch": "main",
            "model": "claude-opus-5-5",
            "latestUserFrameAt": ago(3),
            "lastTurnEdgeAt": ago(2),
            "lastActivityAt": ago(2),
            "tools": filler,
        });
        std::fs::write(
            sessions.join(format!("local_{chat}.json")),
            file.to_string(),
        )
        .unwrap();
        let projects = root.join(format!(".claude/projects/C--made-project{}", chat % 20));
        std::fs::create_dir_all(&projects).unwrap();
        std::fs::write(projects.join(format!("cli-{chat}.jsonl")), transcript(chat)).unwrap();
    }
}

fn millis(began: Instant) -> f64 {
    began.elapsed().as_secs_f64() * 1000.0
}

/// The middle of several timings, in ms.
fn middle(times: usize, mut run: impl FnMut()) -> f64 {
    let mut all: Vec<f64> = (0..times)
        .map(|_| {
            let began = Instant::now();
            run();
            millis(began)
        })
        .collect();
    all.sort_by(f64::total_cmp);
    all[times / 2]
}

#[test]
#[ignore]
fn refresh_cost() {
    let root: PathBuf =
        std::env::temp_dir().join(format!("wincraft-refresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    make(&root);
    std::env::set_var("APPDATA", &root);
    std::env::set_var("USERPROFILE", &root);
    std::env::remove_var("CLAUDE_CONFIG_DIR");
    let wanted: Vec<String> = (0..CHATS).map(|chat| format!("cli-{chat}")).collect();
    let aliases = Aliases::build(&["rdehome2".to_string()], None);
    let seen = Seen::default();
    let build = || {
        let (sessions, _) = claude_sessions::sessions();
        let times = (claude_sessions::now_ms(), COLD_MS);
        data::chats(&sessions, &[], &seen, &aliases, times).0.len()
    };
    let read = || {
        claude_sessions::read_now();
        claude().read_transcripts();
    };
    claude_jobs::want_for_deck(wanted);
    let began = Instant::now();
    read();
    assert_eq!(build(), CHATS);
    let first = millis(began);
    assert!(claude_jobs::turn("cli-0").is_some());
    let quiet = middle(41, || {
        read();
        build();
    });
    let built = middle(201, || {
        build();
    });
    claude_jobs::want_for_deck(Vec::new());
    let projects = root.join(".claude/projects");
    let count = middle(5, || {
        let mut book = Book::default();
        pass(
            &mut book,
            &projects,
            claude_sessions::now_ms(),
            &claude_usage::local_slot,
            &mut |_| {},
            &std::sync::atomic::AtomicBool::new(false),
        );
        assert_eq!(book.files.len(), CHATS);
    });
    println!("REFRESH COST: first {first:.0} ms, nothing new {quiet:.2} ms, chats alone {built:.3} ms, tokens {count:.0} ms");
    let _ = std::fs::remove_dir_all(&root);
}
