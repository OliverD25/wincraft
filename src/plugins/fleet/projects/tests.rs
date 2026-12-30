//! The parts that need no window: the reading thread, the words and the
//! ages. The rows and the page are in `fleet::tests::projects`.

use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use deck_engine::spaces::{Doing, Space, Thread};

use super::read::new_reason;
use super::*;

thread_local! {
    /// The links the test's keys and clicks would have opened, and the
    /// names they would have copied.
    pub static OPENED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    pub static COPIED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

const MIN: u64 = 60_000;

fn wait_until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(5), "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn nothing_is_read_while_the_switch_is_off_and_the_reading_ends_with_it() {
    let mut projects = Projects::default();
    projects.tick_with(false, || panic!("off reads nothing"));
    assert!(projects.found.is_none() && projects.poller.is_none());

    let reads = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&reads);
    let woken = Arc::new(AtomicUsize::new(0));
    let wakes = Arc::clone(&woken);
    let start = move || {
        let read = move || {
            count.fetch_add(1, Ordering::SeqCst);
            Spaces::Found(Vec::new())
        };
        let wake = move || {
            wakes.fetch_add(1, Ordering::SeqCst);
        };
        Poller::start(read, Arc::new(wake))
    };
    projects.tick_with(true, start);
    wait_until("the first read wakes the window", || {
        woken.load(Ordering::SeqCst) == 1
    });
    projects.tick_with(true, || panic!("it reads already"));
    assert_eq!(projects.found.as_deref(), Some(&Spaces::Found(Vec::new())));
    projects.tick_with(false, || panic!("off reads nothing"));
    assert!(projects.found.is_none() && projects.poller.is_none());
    wait_until("the thread lets go of the reader", || {
        Arc::strong_count(&reads) == 1
    });
    assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[test]
fn a_reason_goes_to_the_log_once() {
    let why = |words: &str| Spaces::Unreadable(words.to_string());
    let (version, field) = (why("version 9"), why("no field"));
    assert_eq!(new_reason(None, &version), Some("version 9"));
    assert_eq!(new_reason(Some(&version), &version), None);
    assert_eq!(new_reason(Some(&version), &field), Some("no field"));
    let found = Spaces::Found(Vec::new());
    assert_eq!(new_reason(Some(&field), &found), None);
    assert_eq!(new_reason(Some(&found), &field), Some("no field"));
}

#[test]
fn the_age_of_the_copy_is_said_in_words() {
    let now = 1000 * 24 * 60 * MIN;
    let ago = |ms: u64| words::as_of(now - ms, now);
    assert_eq!(ago(0), "as of less than a minute ago");
    assert_eq!(ago(MIN - 1), "as of less than a minute ago");
    assert_eq!(ago(MIN), "as of 1 minute ago");
    assert_eq!(ago(8 * MIN), "as of 8 minutes ago");
    assert_eq!(ago(60 * MIN), "as of 1 hour ago");
    assert_eq!(ago(150 * MIN), "as of 2 hours ago");
    assert_eq!(ago(24 * 60 * MIN), "as of 1 day ago");
    assert_eq!(ago(80 * 60 * MIN), "as of 3 days ago");
    assert_eq!(
        words::as_of(now + MIN, now),
        "as of less than a minute ago",
        "a clock that went back"
    );
}

#[test]
fn the_threads_are_counted_in_words() {
    let space = |doing: &[Doing]| {
        let thread = |doing: &Doing| Thread {
            id: String::new(),
            name: String::new(),
            doing: *doing,
            since: None,
            link: String::new(),
        };
        Space {
            id: String::new(),
            name: String::new(),
            doing: Doing::Idle,
            as_of: 0,
            newest: None,
            threads: doing.iter().map(thread).collect(),
            link: String::new(),
        }
    };
    let said = |doing: &[Doing]| words::threads(&space(doing));
    assert_eq!(said(&[]), "None is active");
    assert_eq!(said(&[Doing::Asks, Doing::Works]), "1 asks you, 1 works");
    assert_eq!(said(&[Doing::Works, Doing::Works]), "2 work");
    assert_eq!(said(&[Doing::Asks, Doing::Asks]), "2 ask you");
}
