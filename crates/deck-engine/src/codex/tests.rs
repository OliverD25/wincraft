//! The adapter on made-up session files.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use super::rollout::tests::{line, prompt};
use super::tail::HEAD_WINDOW;
use super::*;
use crate::agent::{Agent, AgentChat, End, Open};
use crate::chats::{ChatId, Doing};
use crate::engine::Engine;
use crate::files::FIRST_WINDOW;
use crate::host::fake::Fake;
use crate::time::timestamp_ms;
use crate::time::Slot;

const MIN: u64 = 60_000;
pub(super) const ONE: &str = "00000000-0000-0000-0000-000000000001";
pub(super) const TWO: &str = "00000000-0000-0000-0000-000000000002";

/// A clock near the lines' times and the files' own.
struct Clock(Fake, u64);

impl Host for Clock {
    fn now_ms(&self) -> u64 {
        self.1
    }

    fn uptime(&self) -> Duration {
        self.0.uptime()
    }

    fn local_slot(&self, at_ms: u64) -> Slot {
        self.0.local_slot(at_ms)
    }

    fn save(&self, path: &Path, text: String, what: &'static str) {
        self.0.save(path, text, what);
    }
}

/// A made-up `.codex` folder, removed at the end.
pub(super) struct Home(pub(super) PathBuf);

impl Home {
    pub(super) fn new(name: &str) -> Home {
        let root = std::env::temp_dir().join(format!("deck-codex-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("sessions/2027/01/15")).unwrap();
        Home(root)
    }

    pub(super) fn path(&self, id: &str) -> PathBuf {
        self.0.join(format!(
            "sessions/2027/01/15/rollout-2027-01-15T07-50-00-{id}.jsonl"
        ))
    }

    pub(super) fn write(&self, id: &str, lines: &[String]) {
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(self.path(id), text).unwrap();
        self.touch(id);
    }

    /// The file's time fits the lines', whatever the day of the test.
    fn touch(&self, id: &str) {
        let at = UNIX_EPOCH + Duration::from_millis(base() + 5000);
        let file = fs::OpenOptions::new()
            .write(true)
            .open(self.path(id))
            .unwrap();
        file.set_modified(at).unwrap();
    }

    fn append(&self, id: &str, text: &str) {
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(self.path(id))
            .unwrap();
        file.write_all(text.as_bytes()).unwrap();
        drop(file);
        self.touch(id);
    }

    /// An adapter whose clock stands at `now`.
    fn codex(&self, now: u64) -> Arc<Codex> {
        let places = Places {
            home: Some(self.0.clone()),
            terminals: vec![self.0.join("terminals")],
        };
        Arc::new(Codex::new(places, Arc::new(Clock(Fake::default(), now))))
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The time of second 0 of the made-up lines.
fn base() -> u64 {
    timestamp_ms("\"timestamp\":\"2027-01-15T07:50:00.000Z\"").unwrap()
}

pub(super) fn meta(originator: &str, more: &str) -> String {
    let payload = format!(
        r#"{{"timestamp":"2027-01-15T07:50:00.000Z","cwd":"/work/shop/.claude/worktrees/w1","originator":"{originator}"{more}}}"#
    );
    line(0, "session_meta", &payload)
}

fn event(second: u32, payload: &str) -> String {
    line(second, "event_msg", payload)
}

pub(super) fn started(second: u32) -> String {
    event(
        second,
        r#"{"type":"task_started","model_context_window":1000}"#,
    )
}

pub(super) fn finished(second: u32) -> String {
    event(
        second,
        r#"{"type":"task_complete","last_agent_message":"Twelve items."}"#,
    )
}

fn turn() -> Vec<String> {
    vec![
        meta("codex-tui", ""),
        started(1),
        line(1, "turn_context", r#"{"model":"gpt-6-luna"}"#),
        prompt(2, "Count the stock"),
        event(
            3,
            r#"{"type":"token_count","info":{"last_token_usage":{"input_tokens":250},"model_context_window":1000}}"#,
        ),
    ]
}

/// A moment after the lines and the files' times.
pub(super) fn soon() -> u64 {
    base() + 10_000
}

fn only(codex: &Codex, now: u64) -> AgentChat {
    let mut chats = codex.chats(now);
    assert_eq!(chats.len(), 1, "{chats:?}");
    chats.remove(0)
}

#[test]
fn a_session_gives_its_record_and_follows_its_turn() {
    let home = Home::new("turn");
    home.write(ONE, &turn());
    let codex = home.codex(soon());
    assert!(codex.chats(soon()).is_empty(), "nothing before a read");
    assert!(!codex.is_here(ONE));
    codex.read_now();

    let chat = only(&codex, soon());
    let record = &chat.record;
    assert_eq!(record.id, ChatId::new(AGENT, ONE));
    assert_eq!(record.title, "Count the stock");
    assert_eq!(record.folder.as_deref(), Some("/work/shop"));
    assert_eq!(record.model.as_deref(), Some("gpt-6-luna"));
    assert_eq!(codex.short_model("gpt-6-luna"), "6-luna");
    assert_eq!(record.created, Some(base()));
    assert_eq!(record.last_activity, Some(base() + 3000));
    assert_eq!(chat.told.activity.doing, Some(Doing::Working));
    assert_eq!(chat.told.activity.since, Some(base() + 1000));
    assert_eq!(chat.told.asked_at, Some(base() + 2000));
    let fill = chat.told.context.unwrap();
    assert_eq!((fill.tokens, fill.limit), (250, 1000));

    // A half-written last line waits for its end.
    let done = finished(9);
    let (first, second) = done.split_at(40);
    home.append(ONE, first);
    codex.read_now();
    assert_eq!(
        only(&codex, soon()).told.activity.doing,
        Some(Doing::Working)
    );
    home.append(ONE, &format!("{second}\n"));
    codex.read_now();
    let told = only(&codex, soon()).told;
    assert_eq!(told.activity.doing, Some(Doing::Idle));
    let last = told.last.unwrap();
    assert_eq!(
        (last.end, last.text.as_deref()),
        (End::Replied, Some("Twelve items."))
    );
    assert_eq!(codex.replies(ONE).unwrap()[0].text, "Twelve items.");
}

#[test]
fn a_silent_open_turn_is_not_working_for_ever() {
    let home = Home::new("stale");
    home.write(ONE, &turn());
    let codex = home.codex(soon());
    codex.read_now();
    let later = base() + 31 * MIN;
    assert_eq!(only(&codex, later).told.activity.doing, Some(Doing::Idle));
}

#[test]
fn the_list_keeps_two_weeks_an_exec_an_hour_and_no_subagent() {
    let home = Home::new("listed");
    home.write(ONE, &[meta("codex_exec", ""), started(1), finished(2)]);
    home.write(
        TWO,
        &[
            meta("codex-tui", r#","thread_source":"subagent""#),
            started(1),
        ],
    );
    let codex = home.codex(soon());
    codex.read_now();
    assert_eq!(codex.chats(soon()).len(), 1, "the exec, just ended");
    assert!(codex.chats(base() + 61 * MIN).is_empty());
    assert_eq!(codex.chat_of(ONE).as_deref(), Some(ONE));
    assert_eq!(codex.chat_of(TWO), None);
    assert_eq!(codex.chat_of("no-such"), None);
    assert!(codex.find(&|id| id == TWO, soon()).is_empty());

    home.write(ONE, &turn());
    let codex = home.codex(soon());
    codex.read_now();
    assert_eq!(codex.chats(base() + 13 * DAY_MS).len(), 1);
    assert!(codex.chats(base() + 15 * DAY_MS).is_empty());
}

#[test]
fn an_old_or_archived_chat_is_read_when_asked_for() {
    let home = Home::new("asked");
    fs::create_dir_all(home.0.join("archived_sessions")).unwrap();
    home.write(ONE, &turn());
    let archived = home
        .0
        .join(format!("archived_sessions/rollout-x-{ONE}.jsonl"));
    fs::rename(home.path(ONE), archived).unwrap();
    let codex = home.codex(soon());
    codex.read_now();
    assert!(codex.chats(soon()).is_empty());
    assert!(!codex.is_here(ONE), "not read yet, so not gone");
    assert!(codex.find(&|id| id == ONE, soon()).is_empty());
    codex.read_now();
    let found = codex.find(&|id| id == ONE, soon());
    assert!(found[0].record.archived);
    assert!(codex.is_here(ONE));
    assert!(codex.is_here(TWO), "no file: the chat is gone");
    assert!(!codex.is_here("local_a"));
}

#[test]
fn a_compressed_file_is_known_and_not_read() {
    let home = Home::new("packed");
    let packed = home.path(ONE).with_extension("jsonl.zst");
    fs::write(packed, [0x28, 0xb5, 0x2f, 0xfd]).unwrap();
    let codex = home.codex(soon());
    codex.read_now();
    assert!(codex.find(&|id| id == ONE, soon()).is_empty());
    codex.read_now();
    assert!(codex.chats(soon()).is_empty());
    assert!(!codex.is_here(ONE), "its chat is not gone");
}

#[test]
fn a_big_file_is_read_at_its_head_and_near_its_end() {
    let home = Home::new("big");
    let filler = line(
        3,
        "world_state",
        &format!(r#"{{"text":"{}"}}"#, "x".repeat(64 * 1024)),
    );
    let mut lines = turn();
    lines.push(finished(4));
    let count = (HEAD_WINDOW + FIRST_WINDOW) as usize / filler.len() + 4;
    lines.extend(std::iter::repeat_n(filler, count));
    lines.push(started(8));
    home.write(ONE, &lines);
    let codex = home.codex(soon());
    codex.read_now();
    let chat = only(&codex, soon());
    assert_eq!(chat.record.title, "Count the stock");
    assert_eq!(chat.told.activity.doing, Some(Doing::Working));
    assert_eq!(chat.told.asked_at, None, "the head's turn is old news");
    assert!(codex.replies(ONE).unwrap().is_empty());
}

#[test]
fn the_budget_leaves_the_rest_for_the_next_pass() {
    let home = Home::new("budget");
    home.write(ONE, &turn());
    let codex = home.codex(soon());
    codex.pass(100);
    assert!(codex.chats(soon()).is_empty(), "the head is not read");
    assert!(!codex.is_here(ONE));
    codex.pass(FIRST_READ_BUDGET);
    assert_eq!(only(&codex, soon()).record.title, "Count the stock");
}

#[test]
fn it_opens_and_forks_with_the_command_line() {
    let home = Home::new("open");
    home.write(ONE, &turn());
    let codex = home.codex(soon());
    codex.read_now();
    let Some(Open::Run(command)) = codex.open(ONE) else {
        panic!("a command");
    };
    assert_eq!(command.program, "codex");
    assert_eq!(command.args, ["resume", ONE]);
    assert_eq!(
        command.folder.as_deref(),
        Some("/work/shop/.claude/worktrees/w1")
    );
    let fork = only(&codex, soon()).told.fork.unwrap();
    let command = codex.fork(&fork, "unused").unwrap();
    assert_eq!(command.args, ["fork", ONE]);
    assert_eq!(codex.open(TWO), None);
}

#[test]
fn the_engine_keys_its_chats_with_the_agents_name() {
    let home = Home::new("engine");
    home.write(ONE, &turn());
    let engine = Engine::new(vec![home.codex(soon())]);
    engine.read_now();
    let id = ChatId::new("codex", ONE);
    assert_eq!(engine.chats(soon())[0].record.id, id);
    assert_eq!(engine.chat_of(ONE), Some(id.clone()));
    assert!(engine.is_here(&id));
}

/// Reads the real files of this machine and prints only counts. It writes
/// nothing. Run: `cargo test -p deck-engine real_files -- --ignored
/// --nocapture`.
#[test]
#[ignore = "reads the real files of this machine"]
fn real_files_give_counts() {
    use std::collections::BTreeMap;

    use super::rollout::{Rollout, Seen};
    use super::tail::Tail;

    let root = std::env::home_dir().expect("a home").join(".codex");
    let mut unknown: BTreeMap<String, usize> = BTreeMap::new();
    let (mut files, mut bad, mut lines, mut failed) = (0, 0, 0, 0);
    let (mut titled, mut exec, mut subagent, mut branches) = (0, 0, 0, 0);
    let mut packed = 0;
    let mut folders = vec![root.join("sessions"), root.join("archived_sessions")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if path.extension().is_some_and(|ext| ext == "zst") {
                packed += 1;
                continue;
            }
            files += 1;
            let mut rollout = Rollout::default();
            let mut budget = u64::MAX;
            let read =
                Tail::default().read(&path, &mut rollout, &mut budget, |_| false, &mut |seen| {
                    lines += 1;
                    match seen {
                        Seen::Known => {}
                        Seen::Unknown(name) => *unknown.entry(name).or_default() += 1,
                        Seen::Bad => bad += 1,
                    }
                });
            failed += usize::from(read.is_err());
            titled += usize::from(rollout.title.is_some());
            exec += usize::from(rollout.exec);
            subagent += usize::from(rollout.subagent);
            branches += usize::from(rollout.branch.is_some());
        }
    }
    let places = Places {
        home: Some(root),
        terminals: Vec::new(),
    };
    let now = crate::time::now_ms();
    let codex = Codex::new(places, Arc::new(Clock(Fake::default(), now)));
    codex.read_now();
    let listed = codex.chats(now);
    let contexts = listed.iter().filter(|c| c.told.context.is_some()).count();
    println!(
        "compressed {packed}, files {files}, lines {lines}, bad lines {bad}, unreadable {failed}, titled {titled}, \
         exec {exec}, subagent {subagent}, with branch {branches}, listed {}, \
         listed with context {contexts}, unknown {unknown:?}",
        listed.len()
    );
}

/// What Codex adds to the time of one look at the real files of this
/// machine. It writes nothing. Run: `cargo test --release -p deck-engine
/// real_pass_time -- --ignored --nocapture`.
#[test]
#[ignore = "reads the real files of this machine"]
fn real_pass_time() {
    use std::time::Instant;

    use crate::claude::{self, Claude};

    let home = std::env::home_dir().expect("a home");
    let now = crate::time::now_ms();
    let claude_code = || {
        let places = claude::Places {
            app: Some(home.join("AppData/Roaming/Claude")),
            app_data: None,
            projects: Some(home.join(".claude/projects")),
            settings: Some(home.join(".claude/settings.json")),
            terminals: Vec::new(),
            book: None,
        };
        Arc::new(Claude::new(places, Arc::new(Clock(Fake::default(), now))))
    };
    let codex = || {
        let places = Places {
            home: Some(home.join(".codex")),
            terminals: Vec::new(),
        };
        Arc::new(Codex::new(places, Arc::new(Clock(Fake::default(), now))))
    };
    let time = |name: &str, engine: Engine| {
        let look = || {
            let began = Instant::now();
            engine.read_now();
            let chats = engine.chats(now).len();
            (began.elapsed().as_secs_f64() * 1000.0, chats)
        };
        let (first, chats) = look();
        let mut later: Vec<f64> = (0..41).map(|_| look().0).collect();
        later.sort_by(f64::total_cmp);
        println!(
            "{name}: first {first:.1} ms, later {:.2} ms, {chats} chats",
            later[20]
        );
    };
    for _ in 0..2 {
        time("before", Engine::new(vec![claude_code()]));
        time("after", Engine::new(vec![claude_code(), codex()]));
        time("only the new one", Engine::new(vec![codex()]));
    }
}

/// A host whose clocks the test moves.
struct Moving(Mutex<(u64, Duration)>);

impl Moving {
    fn pass(&self, time: Duration) {
        let mut at = self.0.lock().unwrap();
        at.0 += time.as_millis() as u64;
        at.1 += time;
    }
}

impl Host for Moving {
    fn now_ms(&self) -> u64 {
        self.0.lock().unwrap().0
    }

    fn uptime(&self) -> Duration {
        self.0.lock().unwrap().1
    }

    fn local_slot(&self, at_ms: u64) -> Slot {
        Fake::default().local_slot(at_ms)
    }

    fn save(&self, _: &Path, _: String, _: &'static str) {}
}

#[test]
fn a_read_counts_as_a_change_only_when_it_found_something_new() {
    let home = Home::new("changes");
    home.write(ONE, &turn());
    let codex = home.codex(soon());
    let read = || {
        let before = codex.changes().unwrap();
        codex.read_now();
        codex.changes().unwrap() != before
    };
    assert!(read(), "the first read");
    assert!(!read(), "the same files");
    home.append(ONE, &format!("{}\n", started(30)));
    assert!(read(), "a chat went on");
    home.write(TWO, &turn());
    assert!(read(), "a new chat");
    fs::remove_file(home.path(TWO)).unwrap();
    assert!(read(), "a chat is gone");
    assert!(!read());
}

#[test]
fn a_session_older_than_a_day_is_looked_at_less_often_while_nobody_looks() {
    let home = Home::new("rests");
    home.write(ONE, &turn());
    let clocks = (soon() + 2 * DAY_MS, Duration::from_secs(100));
    let host = Arc::new(Moving(Mutex::new(clocks)));
    let places = Places {
        home: Some(home.0.clone()),
        terminals: Vec::new(),
    };
    let codex = Codex::new(places, Arc::clone(&host) as Arc<dyn Host>);
    // Whether a read after this time looks at the file itself.
    let looks = |seconds: u64| {
        host.pass(Duration::from_secs(seconds));
        let before = codex.store.looks();
        codex.read_now();
        codex.store.looks() != before
    };
    codex.unwatched(true);
    assert!(looks(3), "the first read");
    assert!(!looks(3), "it rests");
    assert!(looks(30), "half a minute later");
    assert!(!looks(3));
    codex.unwatched(false);
    assert!(looks(3), "the deck is open");
    codex.unwatched(true);
    assert!(!looks(3));
    home.append(ONE, &format!("{}\n", started(30)));
    let before = codex.changes();
    assert!(looks(3), "the folder tells that it grew");
    assert_ne!(codex.changes(), before);
}
