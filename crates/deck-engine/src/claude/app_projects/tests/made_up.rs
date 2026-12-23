//! Made-up projects, and a folder that holds them as the app's would.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use super::super::Reader;
use super::writers::{database_key, entry_key, stored, text, Write, J};
use crate::spaces::Spaces;

pub(super) const GARDEN: &str = "chan_01GardenShop";
pub(super) const BAKERY: &str = "chan_01BakeryNews";

/// The desktop app's folder of data, made up; removed when dropped.
pub(super) struct App(pub(super) PathBuf);

impl App {
    pub(super) fn new() -> App {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "deck-projects-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("a scratch folder");
        App(root)
    }

    pub(super) fn database(&self) -> PathBuf {
        self.0
            .join("IndexedDB")
            .join("https_claude.ai_0.indexeddb.leveldb")
    }

    pub(super) fn put(&self, name: &str, bytes: &[u8]) {
        fs::create_dir_all(self.database()).expect("the database folder");
        fs::write(self.database().join(name), bytes).expect("a database file");
    }

    pub(super) fn reader(&self) -> Reader {
        Reader::new(self.0.clone())
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn found(spaces: Spaces) -> Vec<crate::spaces::Space> {
    match spaces {
        Spaces::Found(found) => found,
        Spaces::Unreadable(why) => panic!("unreadable: {why}"),
    }
}

/// The write that makes the database known as number 6.
pub(super) fn database() -> Write {
    (1, database_key("claude-conversation-store"), Some(vec![6]))
}

pub(super) fn entry(seq: u64, id: &str, value: &J) -> Write {
    (
        seq,
        entry_key(6, &format!("project:{id}")),
        Some(stored(value)),
    )
}

pub(super) fn coordinator(name: &str, worker: &str, bucket: &str, category: &str) -> J {
    J::Object(vec![
        ("title", text(&format!("Project coordinator (\"{name}\")"))),
        ("tags", J::Array(vec![text("x"), text("hearth-overview")])),
        ("worker_status", text(worker)),
        ("status_bucket", text(bucket)),
        (
            "post_turn_summary",
            J::Object(vec![("status_category", text(category))]),
        ),
    ])
}

pub(super) fn thread(id: &str, status: &str, at: &str, body: &str) -> J {
    J::Object(vec![
        ("id", J::Text(id.to_string())),
        ("thread_status", text(status)),
        ("created_at", text("2026-01-01T00:00:00Z")),
        ("last_reply_at", text(at)),
        ("body", text(body)),
        ("bound_sessions", J::Array(Vec::new())),
    ])
}

pub(super) fn said(at: &str, body: &str) -> J {
    J::Object(vec![("created_at", text(at)), ("body", text(body))])
}

pub(super) fn value(written: f64, sessions: Vec<J>, rows: Vec<J>, chat: Vec<J>) -> J {
    let list = |name: &'static str, items| J::Object(vec![(name, J::Array(items))]);
    J::Object(vec![
        ("writtenAt", J::Num(written)),
        (
            "tree",
            J::Object(vec![
                ("kind", text("code_project")),
                ("sessions", list("sessions", sessions)),
                ("threadList", list("rows", rows)),
                ("chat", list("rows", chat)),
            ]),
        ),
    ])
}

/// A project with nothing in it but its name.
pub(super) fn plain(written: f64, name: &str) -> J {
    let session = coordinator(name, "idle", "review_ready", "done");
    value(written, vec![session], Vec::new(), Vec::new())
}
