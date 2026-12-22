use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::*;
use crate::claude::usage::parse;
use crate::host::fake::Fake;

fn line(id: &str, model: &str, stamp: &str, usage: &str) -> String {
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"message\":{{\"model\":\"{model}\",\"id\":\"{id}\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"hi \\\"usage\\\":{{}}\"}}],\"usage\":{usage}}},\"type\":\"assistant\",\"uuid\":\"u\",\"timestamp\":\"{stamp}\"}}\n"
    )
}

const USAGE: &str = "{\"input_tokens\":2,\"cache_creation_input_tokens\":100,\"cache_read_input_tokens\":1000,\"output_tokens\":50,\"cache_creation\":{\"ephemeral_1h_input_tokens\":100,\"ephemeral_5m_input_tokens\":0},\"iterations\":[{\"input_tokens\":2}]}";

fn utc(at_ms: u64) -> Slot {
    Fake::default().local_slot(at_ms)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wincraft-usage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn append(path: &Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

#[test]
fn only_new_bytes_are_read_and_a_shrunk_file_starts_again() {
    let dir = scratch("offsets");
    let path = dir.join("a.jsonl");
    let first = line("msg_1", "claude-opus-5-5", "2026-11-18T10:00:00Z", USAGE);
    append(&path, &first);
    // A line still being written is left for the next pass.
    append(&path, "{\"half\":");
    let mut state = FileState::default();
    files::read_new(&path, &mut state, &utc).unwrap();
    assert_eq!(state.offset, first.len() as u64);
    assert_eq!(state.buckets[0].tokens.output, 50);
    std::fs::write(
        &path,
        format!(
            "{first}{}",
            line("msg_2", "claude-opus-5-5", "2026-11-18T10:05:00Z", USAGE)
        ),
    )
    .unwrap();
    files::read_new(&path, &mut state, &utc).unwrap();
    assert_eq!(
        state.buckets[0].tokens.output, 100,
        "only the new line is added"
    );
    let short = line(
        "msg_9",
        "claude-opus-5-5",
        "2026-11-18T11:00:00Z",
        "{\"output_tokens\":7}",
    );
    std::fs::write(&path, &short).unwrap();
    files::read_new(&path, &mut state, &utc).unwrap();
    assert_eq!(state.offset, short.len() as u64);
    assert_eq!(state.buckets.len(), 1, "the old buckets went");
    assert_eq!(state.buckets[0].tokens.output, 7);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn subagents_add_to_their_chat_and_to_its_subagent_share() {
    let dir = scratch("tree");
    let folder = dir.join("E--code--app");
    let session = "11111111-2222-3333-4444-555555555555";
    std::fs::create_dir_all(folder.join(session).join("subagents")).unwrap();
    append(
        &folder.join(format!("{session}.jsonl")),
        &line("msg_1", "claude-opus-5-5", "2026-11-18T10:00:00Z", USAGE),
    );
    append(
        &folder
            .join(session)
            .join("subagents")
            .join("agent-a1.jsonl"),
        &line("msg_2", "claude-sonnet-5-5", "2026-11-18T22:00:00Z", USAGE),
    );
    let mut book = Book::default();
    let now = parse::reply(&line("m", "claude-opus-5-5", "2026-11-18T23:00:00Z", USAGE))
        .unwrap()
        .at_ms;
    let stop = AtomicBool::new(false);
    let mut seen = Vec::new();
    assert!(pass(
        &mut book,
        &dir,
        now,
        &utc,
        &mut |p| seen.push(p),
        &stop
    ));
    assert_eq!(seen.last(), Some(&Progress { done: 2, total: 2 }));
    let snapshot = summary(&book, utc(now).0);
    let chat = &snapshot.week.chats[0];
    assert_eq!(snapshot.week.chats.len(), 1);
    assert_eq!(chat.session, session);
    assert_eq!(chat.folder, "E--code--app");
    assert_eq!(chat.tokens.output, 100);
    assert_eq!(chat.subagent_tokens.output, 50);
    assert!(chat.subagent_weight > 0.0 && chat.subagent_weight < chat.weight);
    assert_eq!(chat.context, Some(1102), "the main chat's last reply");
    assert!(
        snapshot.week.hours[10] > snapshot.week.hours[22],
        "Opus costs more"
    );
    assert_eq!(snapshot.week.models[0].model, "claude-opus-5-5");
    let parts: Vec<&str> = chat.models.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(
        parts,
        ["claude-opus-5-5", "claude-sonnet-5-5"],
        "biggest first"
    );
    let summed: f64 = chat.models.iter().map(|(_, w)| w).sum();
    assert!(
        (summed - chat.weight).abs() < 1e-9,
        "the parts add up to the chat"
    );
    // Nothing changed: the second pass reads nothing.
    let mut again = Vec::new();
    assert!(!pass(
        &mut book,
        &dir,
        now,
        &utc,
        &mut |p| again.push(p),
        &stop
    ));
    assert_eq!(again, vec![Progress { done: 0, total: 0 }]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_broken_or_missing_book_is_empty() {
    let dir = scratch("book");
    assert_eq!(load(&dir.join("none.json")), Book::default());
    std::fs::write(dir.join("bad.json"), "{nope").unwrap();
    assert_eq!(load(&dir.join("bad.json")), Book::default());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_list_leaves_out_old_transcripts_but_finds_new_subagents_of_old_chats() {
    let projects = scratch("list");
    let folder = projects.join("E--work");
    std::fs::create_dir_all(folder.join("old").join("subagents")).unwrap();
    let new = folder.join("new.jsonl");
    let old = folder.join("old.jsonl");
    let agent = folder.join("old").join("subagents").join("agent-1.jsonl");
    for path in [&new, &old, &agent] {
        std::fs::write(path, "{}\n").unwrap();
    }
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    std::fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(long_ago)
        .unwrap();
    let since = 1_500_000_000_000;
    let mut found: Vec<(String, bool)> = files::list(&projects, since)
        .into_iter()
        .map(|f| (f.session, f.subagent))
        .collect();
    found.sort();
    assert_eq!(found, [("new".into(), false), ("old".into(), true)]);
    std::fs::remove_dir_all(&projects).ok();
}

#[test]
fn a_reader_nobody_wants_sleeps_until_asked_and_then_answers() {
    let projects = scratch("reader");
    let book = projects.join("book.json");
    let reader = Reader::start(projects.clone(), book, Arc::new(Fake::default()));
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(reader.latest().is_none());
    reader.want();
    let asked = std::time::Instant::now();
    while reader.latest().is_none() && asked.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(reader.latest().is_some());
    drop(reader);
    std::fs::remove_dir_all(&projects).ok();
}

/// A book as WinCraft 0.25.0 wrote it.
const SAVED: &str = r#"{"version":1,"files":{"E:\\p\\a.jsonl":{"session":"a","folder":"p","subagent":false,"offset":10,"size":12,"modified_ms":5,"buckets":[{"day":20000,"hour":7,"model":"claude-opus-5-5","tokens":{"i":2,"o":50,"r":1000,"w":100,"w1":100}}],"last_id":"msg_1","last_bucket":0,"last_tokens":{"i":2,"o":50,"r":1000,"w":100,"w1":100},"context":[7,1102]}}}"#;

#[test]
fn a_saved_book_reads_back_and_is_written_with_the_same_bytes() {
    let dir = scratch("bytes");
    let path = dir.join("book.json");
    std::fs::write(&path, SAVED).unwrap();
    let book = load(&path);
    assert_eq!(book.files.len(), 1);
    assert_eq!(serde_json::to_string(&book).unwrap(), SAVED);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_reader_saves_its_book_through_the_host() {
    let projects = scratch("saves");
    std::fs::create_dir_all(projects.join("p")).unwrap();
    let path = projects.join("p").join("a.jsonl");
    append(
        &path,
        &line("m1", "claude-opus-5-5", "2026-11-18T10:00:00Z", USAGE),
    );
    let book = projects.join("book.json");
    let reader = Reader::start(projects.clone(), book.clone(), Arc::new(Fake::default()));
    reader.want();
    let asked = std::time::Instant::now();
    while load(&book).files.is_empty() && asked.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(load(&book).files.len(), 1);
    drop(reader);
    std::fs::remove_dir_all(&projects).ok();
}
