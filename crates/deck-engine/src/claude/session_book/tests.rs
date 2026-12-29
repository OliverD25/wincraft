use std::io::Write;

use serde_json::json;

use super::made::{states, HOUR, MIDNIGHT, MIN};
use super::*;
use crate::agent::session::StepState;
use crate::host::fake::Fake;

const TEN: u64 = MIDNIGHT + 10 * HOUR;
const CHAT: &str = "local_a";
const SESSION: &str = "0f3a";

/// A made-up `projects` folder and the saved book, removed at the end.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let root = std::env::temp_dir().join(format!("deck-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("projects/other")).unwrap();
        std::fs::create_dir_all(root.join("projects/app").join(SESSION).join("subagents")).unwrap();
        Home(root)
    }

    fn main(&self) -> PathBuf {
        self.0.join("projects/app").join(format!("{SESSION}.jsonl"))
    }

    fn subagent(&self) -> PathBuf {
        let folder = self.0.join("projects/app").join(SESSION);
        folder.join("subagents/agent-1.jsonl")
    }

    fn reader(&self) -> Reader {
        let host = Fake::default();
        *host.now.lock().unwrap() = TEN + 30 * MIN;
        Reader {
            projects: self.0.join("projects"),
            book_file: self.0.join("book.json"),
            session_of: Box::new(session_of),
            host: Arc::new(host),
            book: Book::load(&self.0.join("book.json")),
            folders: HashMap::new(),
            counted: HashSet::new(),
            unsaved: false,
            saved_at: None,
        }
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn session_of(chat: &str) -> Option<String> {
    (chat == CHAT).then(|| SESSION.to_string())
}

fn append(path: &Path, lines: &[String]) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(lines.concat().as_bytes()).unwrap();
}

/// What one pass hands on, in order.
fn pass(reader: &mut Reader, chat: &str) -> Vec<SessionStats> {
    let told = std::cell::RefCell::new(Vec::new());
    reader.pass(chat, &|| true, &|stats| told.borrow_mut().push(stats));
    told.into_inner()
}

fn last(reader: &mut Reader) -> SessionStats {
    pass(reader, CHAT).pop().expect("a result")
}

#[test]
fn a_session_is_read_with_its_subagents_and_priced() {
    let home = Home::new("sums");
    append(
        &home.main(),
        &[
            made::typed(TEN, "Go"),
            made::list(TEN + MIN, "n-"),
            made::said(TEN + 5 * MIN),
        ],
    );
    let unknown = made::said(TEN + 3 * MIN).replace("claude-opus-5-6", "claude-opus-9");
    let haiku = made::said(TEN + 4 * MIN)
        .replace("claude-opus-5-6", "claude-haiku-5-5")
        .replace("\"input_tokens\":100", "\"input_tokens\":200000");
    append(
        &home.subagent(),
        &[made::said(TEN + 2 * MIN), unknown, haiku],
    );
    let mut reader = home.reader();
    let told = pass(&mut reader, CHAT);
    let counting: Vec<bool> = told.iter().map(|stats| stats.counting).collect();
    assert_eq!(counting, [true, true, false], "it shows what it has early");
    let stats = told.last().unwrap();
    assert_eq!((stats.all_time.input, stats.all_time.output), (200_400, 50));
    // 100 in and 10 out on Opus 5.6; the long prompt on Haiku costs 5 times
    // its normal price.
    let opus = (100.0 * 4.0 + 10.0 * 20.0) / 1e6;
    let long = 5.0 * (200_000.0 * 0.10 + 10.0 * 0.50) / 1e6;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert_eq!(stats.models.len(), 2, "no price is made up");
    assert!(stats.other_model);
    assert_eq!(stats.models[0].0, "claude-haiku-5-5");
    assert!(near(stats.models[0].1, long) && near(stats.models[1].1, 3.0 * opus));
    assert!(near(stats.all_time_cost, 3.0 * opus + long));
    assert!(near(stats.subagents_cost, opus + long));
    assert_eq!(stats.started_ms, Some(TEN));
    assert_eq!(stats.messages_today, 1);
    assert_eq!(states(stats.plan.clone()), "n-");
    assert_eq!(stats.days.len(), 7);
    assert_eq!(stats.days[6].worked_ms, 5 * MIN);
    assert_eq!(stats.days[6].waited_ms, 25 * MIN);
}

#[test]
fn only_what_was_added_is_read() {
    let home = Home::new("added");
    append(
        &home.main(),
        &[made::typed(TEN, "Go"), made::list(TEN + MIN, "n--")],
    );
    let mut reader = home.reader();
    assert_eq!(last(&mut reader).all_time.output, 10);
    // The part that was read is destroyed. Reading it again would lose its
    // tokens and its plan.
    let size = std::fs::metadata(home.main()).unwrap().len() as usize;
    std::fs::write(home.main(), format!("{}\n", " ".repeat(size - 1))).unwrap();
    append(
        &home.main(),
        &[made::plan(TEN + 2 * MIN, json!({"advance": true}))],
    );
    let stats = last(&mut reader);
    assert_eq!(stats.all_time.output, 20);
    assert_eq!(states(stats.plan), "xn-");
    let kept = &reader.book.sessions[SESSION];
    assert_eq!(
        kept.main.offset,
        std::fs::metadata(home.main()).unwrap().len()
    );
}

#[test]
fn a_file_that_shrank_is_read_from_the_start() {
    let home = Home::new("shrank");
    append(
        &home.main(),
        &[made::typed(TEN, "Go"), made::list(TEN + MIN, "n--")],
    );
    let mut reader = home.reader();
    pass(&mut reader, CHAT);
    std::fs::write(home.main(), made::said(TEN + 2 * MIN)).unwrap();
    let stats = last(&mut reader);
    assert_eq!((stats.all_time.output, stats.messages_today), (10, 0));
    assert_eq!(stats.plan, None);
    assert_eq!(stats.started_ms, Some(TEN + 2 * MIN));
}

#[test]
fn after_a_restart_the_sums_are_there_and_the_plan_is_found_again() {
    let home = Home::new("restart");
    append(
        &home.main(),
        &[
            made::typed(TEN, "Go"),
            made::list(TEN + MIN, "n--"),
            made::plan(TEN + 2 * MIN, json!({"advance": true})),
        ],
    );
    let mut reader = home.reader();
    let before = last(&mut reader);
    reader.save();
    let saved = std::fs::read_to_string(home.0.join("book.json")).unwrap();
    assert!(
        !saved.contains("Step 1") && !saved.contains("Go"),
        "{saved}"
    );
    let mut reader = home.reader();
    let told = pass(&mut reader, CHAT);
    assert_eq!(told, [before], "nothing was added, so it is right at once");
    append(
        &home.main(),
        &[made::plan(TEN + 3 * MIN, json!({"advance": true}))],
    );
    assert_eq!(states(last(&mut reader).plan), "xxn");
}

#[test]
fn a_deleted_subagent_file_still_counts() {
    let home = Home::new("deleted");
    append(&home.main(), &[made::said(TEN)]);
    append(&home.subagent(), &[made::said(TEN)]);
    let mut reader = home.reader();
    pass(&mut reader, CHAT);
    std::fs::remove_file(home.subagent()).unwrap();
    assert_eq!(last(&mut reader).all_time.output, 20);
}

#[test]
fn a_chat_without_a_transcript_is_missing_and_so_is_an_unknown_one() {
    let home = Home::new("none");
    let mut reader = home.reader();
    let stats = last(&mut reader);
    assert_eq!((stats.counting, stats.all_time.total()), (false, 0));
    assert_eq!(stats.days.len(), 7);
    assert!(stats.missing);
    let unknown = pass(&mut reader, "server/x");
    assert!(unknown.len() == 1 && unknown[0].missing);
}

#[test]
fn a_read_that_ends_early_goes_on_from_there() {
    let home = Home::new("early");
    append(
        &home.main(),
        &[
            made::typed(TEN, "Go"),
            made::said(TEN + MIN),
            made::said(TEN + 2 * MIN),
        ],
    );
    let mut reader = home.reader();
    let lines = std::cell::Cell::new(0);
    let two = || {
        lines.set(lines.get() + 1);
        lines.get() < 2
    };
    let told = std::cell::RefCell::new(Vec::new());
    reader.pass(CHAT, &two, &|stats| told.borrow_mut().push(stats.counting));
    assert!(told.into_inner().iter().all(|counting| *counting));
    let stats = last(&mut reader);
    assert_eq!((stats.all_time.output, stats.counting), (20, false));
}

#[test]
fn a_long_file_shows_its_plan_before_it_is_read() {
    let home = Home::new("long");
    let filler = format!("{{\"type\":\"mode\",\"x\":\"{}\"}}\n", "x".repeat(1 << 20));
    append(&home.main(), &[made::typed(TEN, "Go")]);
    append(&home.main(), &vec![filler; (kept::END >> 20) as usize + 1]);
    append(&home.main(), &[made::list(TEN + MIN, "xn-")]);
    let mut reader = home.reader();
    let told = pass(&mut reader, CHAT);
    assert_eq!(told[0].started_ms, Some(TEN));
    assert_eq!(states(told[0].plan.clone()), "xn-");
    assert_eq!((told[0].counting, told[0].all_time.total()), (true, 0));
    assert_eq!(told.last().unwrap().all_time.output, 10);
}

#[test]
fn a_read_that_stopped_does_not_bring_an_old_plan_back() {
    let home = Home::new("stopped");
    let filler = format!("{{\"type\":\"mode\",\"x\":\"{}\"}}\n", "x".repeat(1 << 20));
    append(&home.main(), &[made::typed(TEN, "Go")]);
    append(&home.main(), &[made::list(TEN + MIN, "n--")]);
    append(&home.main(), &vec![filler; (kept::END >> 20) as usize + 1]);
    append(&home.main(), &[made::list(TEN + 2 * MIN, "xx")]);
    let mut reader = home.reader();
    let lines = std::cell::Cell::new(0);
    let three = || {
        lines.set(lines.get() + 1);
        lines.get() < 3
    };
    reader.pass(CHAT, &three, &|_| {});
    let told = pass(&mut reader, CHAT);
    assert!(told.len() > 1 && told[0].counting);
    for stats in told {
        assert_eq!(states(stats.plan), "xx");
    }
}

#[test]
fn the_thread_answers_a_look_and_ends_when_the_book_is_dropped() {
    let home = Home::new("thread");
    append(
        &home.main(),
        &[made::typed(TEN, "Go"), made::list(TEN + MIN, "n-")],
    );
    let host = Arc::new(Fake::default());
    *host.now.lock().unwrap() = TEN + 2 * MIN;
    let book = Sessions::start(
        home.0.join("projects"),
        home.0.join("book.json"),
        Box::new(session_of),
        Arc::clone(&host) as Arc<dyn Host>,
    );
    assert_eq!(book.latest(CHAT), None, "nobody looked yet");
    book.look(CHAT);
    let until = Instant::now() + Duration::from_secs(20);
    let done = loop {
        match book.latest(CHAT).filter(|stats| !stats.counting) {
            Some(stats) => break stats,
            None => assert!(Instant::now() < until, "no answer"),
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(done.plan.as_ref().unwrap()[0].state, StepState::Now);
    drop(book);
    while Arc::strong_count(&host) > 1 {
        assert!(Instant::now() < until, "the thread goes on");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(home.0.join("book.json").is_file());
}

#[test]
fn a_page_that_comes_and_goes_starts_no_new_threads_and_leaves_none_calm() {
    let home = Home::new("again");
    let host = Arc::new(Fake::default());
    let threads = Arc::new(Mutex::new(HashSet::new()));
    let until = Instant::now() + Duration::from_secs(20);
    for _ in 0..30 {
        let (send, asked) = std::sync::mpsc::channel();
        let (seen, calm) = (Arc::clone(&threads), Arc::clone(&host));
        let book = Sessions::start(
            home.0.join("projects"),
            home.0.join("book.json"),
            Box::new(move |_| {
                let own = std::thread::current().id();
                assert!(calm.calm.lock().unwrap().contains(&own));
                seen.lock().unwrap().insert(own);
                let _ = send.send(());
                None
            }),
            Arc::clone(&host) as Arc<dyn Host>,
        );
        book.look(CHAT);
        asked.recv_timeout(Duration::from_secs(20)).unwrap();
        drop(book);
        while Arc::strong_count(&host) > 1 {
            assert!(Instant::now() < until, "the thread goes on");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(host.calm.lock().unwrap().is_empty());
        // The thread is back in the pool a moment after its last work.
        std::thread::sleep(Duration::from_millis(2));
    }
    // Other tests use the pool at the same time.
    let count = threads.lock().unwrap().len();
    assert!(count < 15, "{count} threads for 30 pages");
}

#[test]
fn the_book_keeps_only_the_sessions_looked_at_last() {
    let mut book = Book::default();
    for at in 0..40u64 {
        let kept = Kept {
            used_ms: at,
            ..Kept::default()
        };
        book.sessions.insert(format!("s{at}"), kept);
    }
    book.saved_text().unwrap();
    assert_eq!(book.sessions.len(), 30);
    assert!(!book.sessions.contains_key("s9") && book.sessions.contains_key("s10"));
}

/// Run by hand in release mode, for the time a big file takes:
/// `cargo test --release -p deck-engine session_book -- --ignored --nocapture`
#[test]
#[ignore]
fn a_big_file_is_read_in_seconds() {
    for megabytes in [50u64, 300] {
        let home = Home::new(&format!("big{megabytes}"));
        // About what a real transcript holds: many small records, and big
        // results and copies between them.
        let big = "x".repeat(200_000);
        let mut at = TEN - 5 * 24 * HOUR;
        let mut file = std::io::BufWriter::new(std::fs::File::create(home.main()).unwrap());
        let mut size = 0;
        while size < megabytes << 20 {
            let mut lines = vec![made::typed(at, "Go"), made::list(at + 1000, "n--")];
            for call in 0..20 {
                let then = at + 2000 + call * 1000;
                lines.push(made::called(then, "Read", json!({"file": "a.rs"})));
                lines.push(made::result(then + 500, &made::call_id(then)));
            }
            lines.push(made::user(
                at + 23_000,
                json!([{"type": "tool_result", "content": big}]),
                "",
            ));
            lines.push(format!(
                "{{\"type\":\"api-request-blob\",\"x\":\"{big}\"}}\n"
            ));
            lines.push(made::said(at + 25_000));
            for line in lines {
                size += line.len() as u64;
                file.write_all(line.as_bytes()).unwrap();
            }
            at += 5 * MIN / 2;
        }
        drop(file);
        let mut reader = home.reader();
        report(&mut reader, CHAT);
    }
}

/// Prints how long a session takes, and its numbers but no texts.
fn report(reader: &mut Reader, chat: &str) {
    let started = Instant::now();
    let first = std::cell::Cell::new(None);
    let done = std::cell::RefCell::new(None);
    reader.pass(chat, &|| true, &|stats| {
        if first.get().is_none() {
            first.set(Some((started.elapsed(), stats.plan.is_some())));
        }
        *done.borrow_mut() = Some(stats);
    });
    let whole = started.elapsed();
    let again = Instant::now();
    reader.pass(chat, &|| true, &|_| {});
    println!("first result (time, has a plan): {:?}", first.get());
    println!(
        "all read: {whole:?}, a look at nothing new: {:?}",
        again.elapsed()
    );
    let mut stats = done.into_inner().expect("a result");
    println!("plan: {}", states(stats.plan.take()));
    for day in &mut stats.days {
        println!(
            "day {}: worked {} min, waited {} min, {} stretches, longest work {} min",
            day.day,
            day.worked_ms / MIN,
            day.waited_ms / MIN,
            day.stretches.len(),
            day.stretches
                .iter()
                .filter(|s| s.worked)
                .map(|s| (s.to_ms - s.from_ms) / MIN)
                .max()
                .unwrap_or(0)
        );
    }
    stats.days.clear();
    println!("{stats:?}");
}
