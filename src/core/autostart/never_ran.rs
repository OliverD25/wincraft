//! A logon task that exists but never runs. Seen on 2026-12-09: a Defender
//! restore put the old task file and registry keys back behind Task
//! Scheduler's back, so `schtasks /Query` found a healthy task whose sign-in
//! trigger was not live. Such a task says "has not run yet" (267011) although
//! the user signed in after it was made.

use std::path::Path;
use std::time::{Duration, SystemTime};

/// SCHED_S_TASK_HAS_NOT_RUN, as `schtasks /V` prints it.
const HAS_NOT_RUN: u32 = 0x0004_1303;

/// Column 6 ("Last Result") of `schtasks /Query /V /FO CSV /NH`. The column
/// order is the same in every Windows language; the headers are not.
pub(super) fn last_result_in_csv(text: &str) -> Option<u32> {
    let line = text.lines().find(|l| l.starts_with('"'))?;
    let fields: Vec<&str> = line.trim().trim_matches('"').split("\",\"").collect();
    fields.get(6)?.trim().parse().ok()
}

/// True when the task has never run although a sign-in happened after it
/// was written: its trigger did not start WinCraft at that sign-in.
pub(super) fn stale(last_result: Option<u32>, task_age: Duration, sign_in_age: Duration) -> bool {
    last_result == Some(HAS_NOT_RUN) && task_age > sign_in_age
}

/// How long ago the task's file in `System32\Tasks` was written.
pub(super) fn task_file_age(name: &str) -> Option<Duration> {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let file = Path::new(&system).join("System32").join("Tasks").join(name);
    let written = std::fs::metadata(file).ok()?.modified().ok()?;
    SystemTime::now().duration_since(written).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSV: &str = "\r\n\"RDE-HOME-PC\",\"\\WinCraft\",\"N/A\",\"Ready\",\"Interactive only\",\"11/30/1999 12:00:00 AM\",\"267011\",\"RDE-HOME-PC\\Admin\",\"C:\\wincraft.exe --from-task\"\r\n";

    #[test]
    fn reads_the_last_result_column() {
        assert_eq!(last_result_in_csv(CSV), Some(267011));
        assert_eq!(last_result_in_csv(&CSV.replace("267011", "0")), Some(0));
        assert_eq!(
            last_result_in_csv("ERROR: The system cannot find the file"),
            None
        );
    }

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
