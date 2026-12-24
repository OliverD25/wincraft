use std::collections::HashSet;
use std::sync::mpsc;
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use super::Pool;

const SOON: Duration = Duration::from_secs(20);

fn pool(keep: usize) -> &'static Pool {
    Box::leak(Box::new(Pool::new(keep)))
}

fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < SOON, "waited too long: {what}");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Runs one job and waits until its thread waits for the next.
fn one(pool: &'static Pool) -> ThreadId {
    let (send, receive) = mpsc::channel();
    let job = move || send.send(thread::current().id()).unwrap();
    pool.run(Box::new(job)).unwrap();
    let id = receive.recv_timeout(SOON).unwrap();
    until("the thread waits", || pool.line().waiting == 1);
    id
}

#[test]
fn one_job_after_another_uses_one_thread() {
    let pool = pool(8);
    let used: HashSet<ThreadId> = (0..50).map(|_| one(pool)).collect();
    assert_eq!(used.len(), 1);
}

#[test]
fn a_thread_goes_on_after_a_job_that_panics() {
    let pool = pool(8);
    let before = one(pool);
    pool.run(Box::new(|| std::panic::resume_unwind(Box::new("made up"))))
        .unwrap();
    until("the job was taken", || pool.line().jobs.is_empty());
    until("the thread waits again", || pool.line().waiting == 1);
    assert_eq!(one(pool), before);
}

#[test]
fn a_slow_job_never_holds_up_another_and_few_threads_stay() {
    let pool = pool(2);
    let (send, receive) = mpsc::channel();
    let gates: Vec<_> = (0..5)
        .map(|n| {
            let (open, gate) = mpsc::channel::<()>();
            let send = send.clone();
            let job = move || {
                send.send(n).unwrap();
                let _ = gate.recv();
            };
            pool.run(Box::new(job)).unwrap();
            open
        })
        .collect();
    // All five run although none has ended.
    let ran: HashSet<i32> = (0..5)
        .map(|_| receive.recv_timeout(SOON).unwrap())
        .collect();
    assert_eq!(ran.len(), 5);
    drop(gates);
    until("two threads wait", || pool.line().waiting == 2);
    // Both take a job at once, and the third job gets a new thread.
    let (open, gate) = mpsc::channel::<()>();
    let gate = std::sync::Arc::new(std::sync::Mutex::new(gate));
    for n in 0..3 {
        let (send, gate) = (send.clone(), gate.clone());
        let job = move || {
            send.send(n).unwrap();
            let _ = gate.lock().map(|gate| gate.recv());
        };
        pool.run(Box::new(job)).unwrap();
    }
    for _ in 0..3 {
        receive.recv_timeout(SOON).unwrap();
    }
    drop(open);
    until("two threads stay", || pool.line().waiting == 2);
}
