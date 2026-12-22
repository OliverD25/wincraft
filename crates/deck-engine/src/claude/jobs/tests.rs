use super::*;

const MIN: u64 = 60_000;
pub(in crate::claude) const NOW: u64 = 1_794_384_000_000 + 5 * MIN;

pub(in crate::claude) fn start(id: &str) -> String {
    format!(
        "{{\"type\":\"user\",\"timestamp\":\"2026-11-11T08:00:00.000Z\",\"toolUseResult\":{{\"stdout\":\"\",\"backgroundTaskId\":\"{id}\",\"backgroundCwdHint\":\"x\"}}}}\n"
    )
}

fn agent_start(id: &str) -> String {
    format!(
        "{{\"timestamp\":\"2026-11-11T08:00:00.000Z\",\"toolUseResult\":{{\"isAsync\":true,\"status\":\"async_launched\",\"agentId\":\"{id}\"}}}}\n"
    )
}

pub(in crate::claude) fn end(id: &str, status: &str) -> String {
    format!(
        "{{\"type\":\"user\",\"content\":\"<task-notification>\\n<task-id>{id}</task-id>\\n<tool-use-id>toolu_1</tool-use-id>\\n<status>{status}</status>\"}}\n"
    )
}

/// The result of `SendMessage` to a finished background subagent, as the
/// transcript holds it: JSON inside an escaped string.
fn agent_resume(id: &str, minute: u32) -> String {
    format!(
        "{{\"type\":\"user\",\"timestamp\":\"2026-11-11T08:{minute:02}:00.000Z\",\"message\":{{\"content\":[{{\"type\":\"tool_result\",\"content\":[{{\"type\":\"text\",\"text\":\"{{\\\"success\\\":true,\\\"message\\\":\\\"Resuming agent ab12\\\",\\\"resumedAgentId\\\":\\\"{id}\\\"}}\"}}]}}]}}}}\n"
    )
}

fn stop(id: &str) -> String {
    format!("{{\"name\":\"TaskStop\",\"input\":{{\"task_id\":\"{id}\"}},\"caller\":{{}}}}\n")
}

pub(in crate::claude) fn scan(text: &str) -> Scan {
    let mut scan = Scan::default();
    scan.feed(text.as_bytes(), NOW);
    scan
}

#[test]
fn a_start_and_an_end_leave_no_job() {
    let text = format!("{}{}", start("b1"), end("b1", "completed"));
    assert_eq!(scan(&text).running(NOW), (0, None));
}

#[test]
fn a_start_alone_is_one_job_with_its_own_time() {
    let found = scan(&start("b1")).running(NOW);
    let started = timestamp_ms("\"timestamp\":\"2026-11-11T08:00:00.000Z\"").unwrap();
    assert_eq!(found, (1, Some(started)));
}

#[test]
fn task_stop_ends_a_job() {
    let text = format!("{}{}", start("b1"), stop("b1"));
    assert_eq!(scan(&text).running(NOW).0, 0);
}

#[test]
fn a_background_agent_counts_and_any_end_status_ends_it() {
    let text = agent_start("a1");
    assert_eq!(scan(&text).running(NOW).0, 1);
    for status in ["completed", "failed", "killed", "something-new"] {
        let text = format!("{}{}", agent_start("a1"), end("a1", status));
        assert_eq!(scan(&text).running(NOW).0, 0, "{status}");
    }
}

#[test]
fn only_the_ended_job_goes() {
    let text = format!("{}{}{}", start("b1"), start("b2"), end("b1", "completed"));
    assert_eq!(scan(&text).running(NOW).0, 1);
}

#[test]
fn an_escaped_result_still_counts() {
    let text = "{\"content\":\"{\\\"backgroundTaskId\\\":\\\"b9\\\"}\"}\n";
    assert_eq!(scan(text).running(NOW).0, 1);
}

#[test]
fn unknown_lines_mean_no_job() {
    let text = "not json at all\n{}\n{\"backgroundTaskId\":5}\n<task-id></task-id>\n\
                {\"agentId\":\"x1\"}\n\u{fffd}\u{fffd}\n";
    assert_eq!(scan(text).running(NOW), (0, None));
    // A task id in plain text with no status is not an end.
    let text = format!("{}{}", start("b1"), "doc: `status <task-id>` polls\n");
    assert_eq!(scan(&text).running(NOW).0, 1);
}

#[test]
fn a_partial_last_line_waits_for_the_next_read() {
    let text = start("b1");
    let (first, second) = text.as_bytes().split_at(text.len() / 2);
    let mut scan = Scan::default();
    scan.feed(first, NOW);
    assert_eq!(scan.running(NOW).0, 0);
    scan.feed(second, NOW);
    assert_eq!(scan.running(NOW).0, 1);
}

#[test]
fn a_read_in_pieces_gives_the_same_as_a_full_read() {
    let text = format!(
        "{}{}{}{}{}",
        start("b1"),
        agent_start("a1"),
        end("b1", "completed"),
        start("b2"),
        stop("a1")
    );
    let whole = scan(&text);
    for piece in [1usize, 7, 50, 333] {
        let mut parts = Scan::default();
        for chunk in text.as_bytes().chunks(piece) {
            parts.feed(chunk, NOW);
        }
        assert_eq!(parts, whole, "pieces of {piece}");
    }
    assert_eq!(whole.running(NOW).0, 1);
}

#[test]
fn a_job_older_than_three_hours_is_ignored() {
    let mut scan = Scan::default();
    scan.open.insert("old".into(), NOW - MAX_JOB_AGE_MS);
    scan.open.insert("edge".into(), NOW - MAX_JOB_AGE_MS + 1);
    scan.open.insert("new".into(), NOW - MIN);
    assert_eq!(
        scan.running(NOW),
        (2, Some(NOW - MAX_JOB_AGE_MS + 1)),
        "the border job at exactly 3 hours is out, one ms younger is in"
    );
}

#[test]
fn a_quoted_start_after_the_end_does_not_reopen_the_job() {
    let text = start("b1") + &end("b1", "completed") + &start("b1");
    assert_eq!(scan(&text).running(NOW), (0, None));
}

#[test]
fn a_finished_subagent_that_is_resumed_runs_again_until_its_next_notice() {
    let id = "ade60ab8280c7b1ef";
    let first = format!("{}{}", agent_start(id), end(id, "completed"));
    assert_eq!(scan(&first).running(NOW).0, 0, "the first run ended");
    let resumed = format!("{first}{}", agent_resume(id, 3));
    let (count, since) = scan(&resumed).running(NOW);
    assert_eq!(count, 1, "the resumed subagent works in the background");
    assert_eq!(
        since,
        timestamp_ms("\"timestamp\":\"2026-11-11T08:03:00.000Z\"")
    );
    let done = format!("{resumed}{}", end(id, "completed"));
    assert_eq!(scan(&done).running(NOW).0, 0, "its next notice ends it");
}

#[test]
fn a_request_copy_is_known_by_its_head_only() {
    assert!(is_request_copy(
        "{\"type\":\"api-request-blob\",\"sessionId\":\"s\",\"hash\":\"h\",\"message\":{}}"
    ));
    let quoted = format!(
        "{{\"parentUuid\":\"p\",\"type\":\"user\",\"message\":{{\"content\":\"{}\\\"type\\\":\\\"api-request-blob\\\"\"}}}}",
        "x".repeat(300)
    );
    assert!(!is_request_copy(&quoted));
    assert!(!is_request_copy("\u{e9}\u{e9}"));
}

#[test]
fn a_task_id_in_a_request_copy_starts_no_job() {
    let copy = "{\"type\":\"api-request-blob\",\"hash\":\"h\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"content\":\"{\\\"backgroundTaskId\\\":\\\"b9\\\"}\"}]}}\n";
    assert_eq!(scan(copy).running(NOW), (0, None));
}

/// The three copies Claude Code writes of one notice: queued when it
/// arrives, then taken and read by the chat.
fn queued(id: &str, op: &str) -> String {
    format!(
        "{{\"type\":\"queue-operation\",\"operation\":\"{op}\",\"timestamp\":\"2026-11-11T08:02:00.000Z\",\"content\":\"<task-notification>\\n<task-id>{id}</task-id>\\n<status>completed</status>\"}}\n"
    )
}

/// The read copy holds the notice more than once, as the real attachment
/// does.
fn read_notice(id: &str) -> String {
    format!(
        "{{\"isSidechain\":false,\"attachment\":{{\"type\":\"queued_command\",\"prompt\":\"<task-notification>\\n<task-id>{id}</task-id>\\n<status>completed</status>\",\"origin\":{{\"kind\":\"task-notification\",\"text\":\"<task-id>{id}</task-id>\\n<status>completed</status>\"}}}}}}\n"
    )
}

/// The Agent tool called without `run_in_background`: its result is the
/// subagent's answer, with no `async_launched`.
fn foreground_agent(id: &str) -> String {
    format!(
        "{{\"type\":\"user\",\"toolUseResult\":{{\"status\":\"completed\",\"agentId\":\"{id}\",\"content\":[]}}}}\n"
    )
}

#[test]
fn a_shell_job_and_a_background_agent_both_count() {
    let text = format!("{}{}", start("b1"), agent_start("a1"));
    assert_eq!(scan(&text).running(NOW).0, 2);
}

#[test]
fn a_foreground_agent_is_not_a_job() {
    assert_eq!(scan(&foreground_agent("a1")).running(NOW).0, 0);
}

#[test]
fn two_background_agents_one_ended_leave_one_job() {
    let text = format!(
        "{}{}{}{}{}",
        agent_start("a1"),
        agent_start("a2"),
        queued("a1", "enqueue"),
        queued("a1", "remove"),
        read_notice("a1")
    );
    assert_eq!(scan(&text).running(NOW).0, 1);
}

#[test]
fn a_queued_notice_ends_the_agent_and_its_copies_change_nothing() {
    let text = format!("{}{}", agent_start("a1"), queued("a1", "enqueue"));
    assert_eq!(scan(&text).running(NOW).0, 0, "the queued notice ends it");
    let read = format!("{text}{}{}", queued("a1", "remove"), read_notice("a1"));
    assert_eq!(scan(&read).running(NOW).0, 0);
}

#[test]
fn a_notice_read_after_the_agent_was_resumed_does_not_end_the_new_run() {
    // 2026-12-17: the notice was queued, the chat resumed the subagent,
    // and only then read the old notice; ClaudeDeck showed Done while the
    // subagent worked for 22 minutes.
    let id = "a21b1190eb178b9";
    let text = format!(
        "{}{}{}{}{}",
        agent_start(id),
        queued(id, "enqueue"),
        agent_resume(id, 3),
        queued(id, "remove"),
        read_notice(id)
    );
    let (count, since) = scan(&text).running(NOW);
    assert_eq!(count, 1, "the resumed subagent still works");
    assert_eq!(
        since,
        timestamp_ms("\"timestamp\":\"2026-11-11T08:03:00.000Z\"")
    );
    let done = format!("{text}{}", queued(id, "enqueue"));
    assert_eq!(scan(&done).running(NOW).0, 0, "its own notice ends it");
}

#[test]
fn a_notice_read_without_a_queued_copy_still_ends_the_job() {
    let text = format!("{}{}", agent_start("a1"), read_notice("a1"));
    assert_eq!(scan(&text).running(NOW).0, 0);
}
