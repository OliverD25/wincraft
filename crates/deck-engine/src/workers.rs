//! Short background work on threads that are used again.
//!
//! Every thread that starts in a program with an OpenGL window costs memory
//! that never comes back: NVIDIA's driver keeps about 72 KB for each one,
//! also after it ended (measured 2026-12-24, driver 616.92). The app starts
//! a read about every second, so it grew by 3 MB a minute. A job here takes
//! a thread that waits, and a new one starts only when none does.
//!
//! For jobs that end by themselves. Work that runs as long as the app, or
//! that changes its thread (its priority), keeps a thread of its own.

use std::collections::VecDeque;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// How many threads wait for the next job; one more ends after its job.
const KEEP: usize = 8;

type Job = Box<dyn FnOnce() + Send>;

static POOL: Pool = Pool::new(KEEP);

/// Runs `job` on a thread of the pool, soon. Never waits for it. The error
/// is the one of a thread that could not start; the job is dropped then.
pub fn run(job: impl FnOnce() + Send + 'static) -> io::Result<()> {
    POOL.run(Box::new(job))
}

struct Pool {
    line: Mutex<Line>,
    bell: Condvar,
    keep: usize,
}

struct Line {
    /// Never more than `waiting`: each has a thread that takes it.
    jobs: VecDeque<Job>,
    waiting: usize,
}

impl Pool {
    const fn new(keep: usize) -> Pool {
        Pool {
            line: Mutex::new(Line {
                jobs: VecDeque::new(),
                waiting: 0,
            }),
            bell: Condvar::new(),
            keep,
        }
    }

    fn line(&self) -> MutexGuard<'_, Line> {
        self.line.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&'static self, job: Job) -> io::Result<()> {
        let mut line = self.line();
        if line.waiting > line.jobs.len() {
            line.jobs.push_back(job);
            self.bell.notify_one();
            return Ok(());
        }
        drop(line);
        std::thread::Builder::new()
            .name("worker".into())
            .spawn(move || self.work(job))
            .map(drop)
    }

    fn work(&self, mut job: Job) {
        loop {
            // The app's panic hook writes it to the log; the thread goes on.
            let _ = catch_unwind(AssertUnwindSafe(job));
            let mut line = self.line();
            if line.waiting >= self.keep {
                return;
            }
            line.waiting += 1;
            job = loop {
                if let Some(next) = line.jobs.pop_front() {
                    break next;
                }
                line = self.bell.wait(line).unwrap_or_else(PoisonError::into_inner);
            };
            line.waiting -= 1;
        }
    }
}

#[cfg(test)]
mod tests;
