use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use deck_engine::claude::usage::files::Book;
use deck_engine::claude::usage::reader::{pass, summary};
use deck_engine::time::now_ms;

use super::local_slot;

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
