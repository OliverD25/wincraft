//! A logon task that exists but never runs. Seen on 2026-12-09: a Defender
//! restore put the old task file and registry keys back behind Task
//! Scheduler's back, so a query found a healthy task whose sign-in
//! trigger was not live. Such a task says "has not run yet" (267011) although
//! the user signed in after it was made.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::scheduler::HAS_NOT_RUN;

/// True when the task has never run although a sign-in happened after it
/// was written: its trigger did not start WinCraft at that sign-in.
pub(super) fn stale(last_result: Option<u32>, task_age: Duration, sign_in_age: Duration) -> bool {
    last_result == Some(HAS_NOT_RUN) && task_age > sign_in_age
}

/// The file Task Scheduler keeps the task in.
pub(super) fn task_file(name: &str) -> PathBuf {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Path::new(&system).join("System32").join("Tasks").join(name)
}

/// How long ago that file was written.
pub(super) fn task_file_age(name: &str) -> Option<Duration> {
    let written = std::fs::metadata(task_file(name)).ok()?.modified().ok()?;
    SystemTime::now().duration_since(written).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_older_than_the_sign_in_that_never_ran_is_stale() {
        let hour = Duration::from_secs(3600);
        assert!(stale(Some(HAS_NOT_RUN), hour * 24, hour));
    }

    #[test]
    fn a_task_made_after_the_sign_in_waits_for_the_next_one() {
        let hour = Duration::from_secs(3600);
        assert!(!stale(Some(HAS_NOT_RUN), hour, hour * 24));
    }

    #[test]
    fn a_task_that_ran_is_never_stale() {
        let hour = Duration::from_secs(3600);
        assert!(!stale(Some(0), hour * 24, hour));
        assert!(!stale(None, hour * 24, hour));
    }
}
