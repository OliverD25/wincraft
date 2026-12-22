//! `Claude` on made-up folders: what is read, how often, and that a read
//! can be stopped.

use std::path::PathBuf;
use std::time::Duration;

use super::sessions::files::READ_EVERY;
use super::*;
use crate::host::fake::Fake;

struct Made {
    root: PathBuf,
    host: Arc<Fake>,
    claude: Arc<Claude>,
}

impl Made {
    fn new(name: &str) -> Made {
        let root = std::env::temp_dir().join(format!("deck-claude-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("app/claude-code-sessions/account/space")).unwrap();
        std::fs::create_dir_all(root.join("projects/folder")).unwrap();
        let host = Arc::new(Fake::default());
        let places = Places {
            app: Some(root.join("app")),
            app_data: Some(root.join("Claude-Data")),
            projects: Some(root.join("projects")),
            settings: Some(root.join("settings.json")),
            terminals: vec![root.join("terminals")],
            book: Some(root.join("book.json")),
        };
        let claude = Arc::new(Claude::new(places, host.clone()));
        Made { root, host, claude }
    }

    fn session(&self, id: &str, archived: bool) {
        let file = self.root.join(format!(
            "app/claude-code-sessions/account/space/local_{id}.json"
        ));
        let text = format!(
            r#"{{"sessionId":"local_{id}","cliSessionId":"cli-{id}","title":"Chat {id}","isArchived":{archived}}}"#
        );
        std::fs::write(file, text).unwrap();
    }

    /// The ids read, once the read under way has ended.
    fn ids(&self) -> Vec<String> {
        while self.claude.reading.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let (sessions, _) = self.claude.sessions();
        let mut ids: Vec<String> = sessions.iter().map(|s| s.id.clone()).collect();
        ids.sort();
        ids
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn the_files_are_read_when_asked_and_not_again_too_soon() {
    let made = Made::new("often");
    made.session("a", false);
    made.session("old", true);
    assert!(made.ids().is_empty(), "nothing is read before someone asks");
    made.claude.read_soon();
    assert_eq!(made.ids(), ["local_a"]);
    let all = made.claude.sessions_where(|session| session.archived);
    assert_eq!(all[0].id, "local_old");
    made.session("b", false);
    made.host.pass(READ_EVERY - Duration::from_millis(1));
    made.claude.read_soon();
    assert_eq!(made.ids(), ["local_a"], "the last read is still fresh");
    made.host.pass(Duration::from_millis(1));
    made.claude.read_soon();
    assert_eq!(made.ids(), ["local_a", "local_b"]);
}

#[test]
fn a_session_file_that_goes_away_is_forgotten() {
    let made = Made::new("gone");
    made.session("a", false);
    made.session("b", false);
    made.claude.read_now();
    let file = "app/claude-code-sessions/account/space/local_a.json";
    std::fs::remove_file(made.root.join(file)).unwrap();
    made.claude.read_now();
    assert_eq!(made.ids(), ["local_b"]);
}

#[test]
fn a_stopped_reader_reads_nothing_more() {
    let made = Made::new("stop");
    made.session("a", false);
    made.claude.stop();
    made.claude.read_soon();
    made.claude.read_now();
    assert!(made.ids().is_empty());
}

#[test]
fn a_place_that_is_not_known_is_not_read() {
    let claude = Arc::new(Claude::new(Places::default(), Arc::new(Fake::default())));
    claude.read_soon();
    claude.read_now();
    claude.read_transcripts();
    assert!(claude.sessions().0.is_empty());
    assert!(claude.compact_setting().is_none() && claude.tokens().is_none());
}

#[test]
fn the_setting_is_read_at_most_once_a_minute() {
    let made = Made::new("setting");
    let write = |window: u64| {
        let text = format!(r#"{{"autoCompactWindow":{window}}}"#);
        std::fs::write(made.root.join("settings.json"), text).unwrap();
    };
    write(500_000);
    assert_eq!(made.claude.compact_setting(), Some(500_000));
    write(300_000);
    made.host.pass(setting::EVERY - Duration::from_millis(1));
    assert_eq!(made.claude.compact_setting(), Some(500_000));
    made.host.pass(Duration::from_millis(1));
    assert_eq!(made.claude.compact_setting(), Some(300_000));
}

#[test]
fn all_who_ask_share_one_token_reader_and_it_ends_with_the_last() {
    let made = Made::new("tokens");
    let one = made.claude.tokens().unwrap();
    let two = made.claude.tokens().unwrap();
    assert!(Arc::ptr_eq(&one, &two));
    drop((one, two));
    assert!(made.claude.tokens.lock().unwrap().upgrade().is_none());
}

#[test]
fn a_look_at_a_chat_reads_the_session_behind_it() {
    let made = Made::new("book");
    made.session("a", false);
    made.claude.read_now();
    let line = r#"{"parentUuid":"p","isSidechain":false,"type":"user","message":{"role":"user","content":"Go"},"origin":{"kind":"human"},"timestamp":"2026-12-22T08:00:00.000Z"}"#;
    let file = made.root.join("projects/folder/cli-a.jsonl");
    std::fs::write(file, format!("{line}\n")).unwrap();
    let agent: Arc<dyn crate::agent::Agent> = made.claude.clone();
    let book = agent.sessions().expect("a book");
    book.look("local_a");
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while book.latest("local_a").is_none_or(|stats| stats.counting) {
        assert!(std::time::Instant::now() < until, "no answer");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(book.latest("local_a").unwrap().started_ms.is_some());
    assert!(Arc::ptr_eq(&book, &agent.sessions().unwrap()), "one reader");
    drop(book);
    assert!(made.claude.book.lock().unwrap().upgrade().is_none());
}

#[test]
fn the_reading_flag_is_cleared_when_the_read_panics() {
    static FLAG: AtomicBool = AtomicBool::new(true);
    let result = std::thread::spawn(|| {
        let _done = ClearOnDrop(&FLAG);
        panic!("a bad session file");
    })
    .join();
    assert!(result.is_err());
    assert!(!FLAG.load(Ordering::Acquire));
}

/// A session file under this folder of the test, written `ago` seconds ago.
fn session_in(made: &Made, app: &str, id: &str, ago: u64) {
    let dir = made
        .root
        .join(app)
        .join("claude-code-sessions/account/space");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("local_{id}.json"));
    std::fs::write(
        &path,
        format!(r#"{{"sessionId":"local_{id}","title":"{id}"}}"#),
    )
    .unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let at = std::time::SystemTime::now() - Duration::from_secs(ago);
    file.set_modified(at).unwrap();
}

fn ids_now(made: &Made) -> Vec<String> {
    made.claude.read_now();
    made.ids()
}

/// Seen on a laptop with Claude 19.28495 on 2026-12-22: its list was empty.
#[test]
fn a_newer_app_keeps_its_files_in_claude_data() {
    let made = Made::new("claude-data");
    std::fs::remove_dir_all(made.root.join("app")).unwrap();
    assert!(ids_now(&made).is_empty(), "no app yet");
    std::fs::create_dir_all(made.root.join("Claude-Data/logs")).unwrap();
    session_in(&made, "Claude-Data/claude_pzs", "a", 0);
    assert_eq!(ids_now(&made), ["local_a"], "installed while this runs");
}

#[test]
fn of_two_folders_the_one_used_last_counts() {
    let made = Made::new("moved");
    session_in(&made, "app", "a", 20);
    session_in(&made, "app", "b", 90);
    session_in(&made, "Claude-Data/claude_pzs", "a", 60);
    assert_eq!(ids_now(&made), ["local_a", "local_b"]);
    // The app moved: the old folder keeps chats it does not have any more.
    session_in(&made, "Claude-Data/claude_pzs", "c", 5);
    assert_eq!(ids_now(&made), ["local_a", "local_c"]);
    // An empty folder never wins.
    std::fs::create_dir_all(made.root.join("Claude-Data/other/claude-code-sessions")).unwrap();
    assert_eq!(ids_now(&made), ["local_a", "local_c"]);
}
