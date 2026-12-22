use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::files::{self, FileState};
use super::parse;
use super::*;

fn line(id: &str, model: &str, stamp: &str, usage: &str) -> String {
    format!(
        "{{\"parentUuid\":\"p\",\"isSidechain\":false,\"message\":{{\"model\":\"{model}\",\"id\":\"{id}\",\"type\":\"message\",\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"hi \\\"usage\\\":{{}}\"}}],\"usage\":{usage}}},\"type\":\"assistant\",\"uuid\":\"u\",\"timestamp\":\"{stamp}\"}}\n"
    )
}

const USAGE: &str = "{\"input_tokens\":2,\"cache_creation_input_tokens\":100,\"cache_read_input_tokens\":1000,\"output_tokens\":50,\"cache_creation\":{\"ephemeral_1h_input_tokens\":100,\"ephemeral_5m_input_tokens\":0},\"iterations\":[{\"input_tokens\":2}]}";

/// UTC slots, so the tests do not depend on the PC's time zone.
fn utc(at_ms: u64) -> files::Slot {
    (
        (at_ms / 86_400_000) as i32,
        ((at_ms / 3_600_000) % 24) as u8,
    )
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

/// Times a first and a later pass over the real transcripts, read-only;
/// the book stays in memory. Run by hand:
/// `cargo test --release real_transcripts -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_transcripts_timing() {
    let projects = PathBuf::from(std::env::var_os("USERPROFILE").unwrap())
        .join(".claude")
        .join("projects");
    let stop = AtomicBool::new(false);
    let mut book = Book::default();
    let now = now_ms();
    let started = std::time::Instant::now();
    pass(&mut book, &projects, now, &local_slot, &mut |_| {}, &stop);
    let first = started.elapsed();
    let bytes: u64 = book.files.values().map(|f| f.offset).sum();
    let started = std::time::Instant::now();
    pass(
        &mut book,
        &projects,
        now_ms(),
        &local_slot,
        &mut |_| {},
        &stop,
    );
    let later = started.elapsed();
    let snapshot = summary(&book, local_slot(now).0);
    let saved = serde_json::to_string(&book).unwrap().len();
    println!(
        "files {} bytes {} first {:?} later {:?} chats {} book {} bytes",
        book.files.len(),
        bytes,
        first,
        later,
        snapshot.week.chats.len(),
        saved
    );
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
    let reader = Reader::start_with(projects.clone(), book);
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
