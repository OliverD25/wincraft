use super::*;

const MIN: u64 = 60_000;
const HOUR_MS: u64 = 60 * MIN;
const DAY_MS: u64 = 24 * HOUR_MS;

const FULL: &str = r#"{
    "sessionId": "local_1",
    "cliSessionId": "cli-1",
    "title": " Fix the build ",
    "previousTitles": ["Old name", "", null],
    "createdAt": 1000,
    "lastActivityAt": 5000,
    "lastTurnEdgeAt": 4000,
    "latestUserFrameAt": 4500,
    "completedTurns": 3,
    "isArchived": false,
    "remoteMcpServersConfig": [{"name": "big", "tools": [1, 2, 3]}]
}"#;

fn session(title: &str, previous: &[&str], activity: u64) -> Session {
    Session {
        id: format!("local_{title}"),
        cli_session_id: String::new(),
        title: title.to_string(),
        previous_titles: previous.iter().map(|t| t.to_string()).collect(),
        last_activity: Some(activity),
        last_turn_edge: Some(10_000),
        latest_user: Some(1),
        archived: false,
        ..Session::default()
    }
}

#[test]
fn a_session_file_gives_every_field_it_has() {
    let session = parse_fast(FULL).expect("parses");
    assert_eq!(session.id, "local_1");
    assert_eq!(session.title, "Fix the build");
    assert_eq!(session.previous_titles, vec!["Old name".to_string()]);
    assert_eq!(session.last_activity, Some(5000));
    assert_eq!(session.last_turn_edge, Some(4000));
    assert_eq!(session.latest_user, Some(4500));
    assert!(!session.archived);
    assert_eq!(parse(FULL), Some(session));
}

const FORK: &str = r#"{
    "sessionId": "local_2",
    "title": "Fork",
    "cwd": "E:\\repo\\.claude\\worktrees\\wt",
    "originCwd": " E:\\repo ",
    "worktreeName": "wt",
    "branch": "claude/wt",
    "model": "claude-opus-5-5",
    "forkedFromSessionId": "local_1",
    "spawnedFrom": {"sessionId": "local_0", "taskId": "t", "title": "x"},
    "createdAt": 1794442881267,
    "lastFocusedAt": 1794442881454,
    "interruptedAwaitingPerson": null
}"#;

#[test]
fn a_session_file_gives_where_the_chat_runs_and_where_it_came_from() {
    let session = parse_fast(FORK).expect("parses");
    let lineage = &session.lineage;
    assert_eq!(
        lineage.cwd.as_deref(),
        Some(r"E:\repo\.claude\worktrees\wt")
    );
    assert_eq!(lineage.folder(), Some(r"E:\repo"));
    assert_eq!(lineage.worktree_name.as_deref(), Some("wt"));
    assert_eq!(lineage.branch.as_deref(), Some("claude/wt"));
    assert_eq!(lineage.model.as_deref(), Some("claude-opus-5-5"));
    assert_eq!(lineage.parent(), Some("local_1"));
    assert_eq!(lineage.spawned_from.as_deref(), Some("local_0"));
    assert_eq!(lineage.created, Some(1_794_442_881_267));
    assert_eq!(lineage.last_focused, Some(1_794_442_881_454));
    assert!(!lineage.interrupted);
    assert_eq!(parse(FORK), Some(session));
}

#[test]
fn odd_lineage_fields_fall_back_and_read_what_they_can() {
    // A spawnedFrom that is text, not an object, fails the fast read.
    let text = r#"{"title": "T", "spawnedFrom": "local_9", "cwd": "C:\\a",
        "interruptedAwaitingPerson": {"at": 5}, "branch": "  "}"#;
    let session = parse_fast(text).expect("parses");
    assert_eq!(session.lineage.spawned_from, None);
    assert_eq!(session.lineage.folder(), Some(r"C:\a"));
    assert_eq!(session.lineage.branch, None);
    assert!(session.lineage.interrupted);
    let session = parse_fast(r#"{"interruptedAwaitingPerson": false}"#).expect("parses");
    assert!(!session.lineage.interrupted);
    let session = parse_fast(r#"{"spawnedFrom": {"sessionId": "local_3"}}"#).expect("parses");
    assert_eq!(session.lineage.parent(), Some("local_3"));
}

#[test]
fn missing_or_odd_fields_mean_no_value_not_a_failure() {
    let session = parse_fast(r#"{"title": "Only a title"}"#).expect("parses");
    assert_eq!(session.title, "Only a title");
    assert_eq!(session.last_activity, None);
    assert_eq!(status(&session), None);
    // A time written as text counts as missing, and the rest still reads.
    let session = parse_fast(r#"{"title": "T", "lastTurnEdgeAt": "soon", "lastActivityAt": 7}"#)
        .expect("parses");
    assert_eq!(session.last_turn_edge, None);
    assert_eq!(session.last_activity, Some(7));
}

#[test]
fn archived_sessions_are_read_but_never_matched() {
    let mut archived = parse_fast(r#"{"title": "Gone", "isArchived": true}"#).expect("parses");
    assert!(archived.archived);
    archived.id = "a".into();
    assert_eq!(find(&[archived], &[], "Gone"), None);
}

#[test]
fn bad_json_is_none() {
    assert_eq!(parse("{not json"), None);
    assert_eq!(parse_fast("{not json"), None);
    assert_eq!(parse("[1, 2]"), None);
    assert_eq!(parse_fast(""), None);
}

#[test]
fn popouts_give_session_ids_and_titles() {
    let text = r#"{"version":1,"popouts":[
        {"sessionId":"local_a","title":"Verdict AI","bounds":{}},
        {"sessionId":"local_b","title":"  "},
        {"title":"no id"}]}"#;
    let popouts = parse_popouts(text);
    assert_eq!(popouts.len(), 2);
    assert_eq!(popouts[0].session_id, "local_a");
    assert_eq!(popouts[0].title, "Verdict AI");
    assert_eq!((popouts[0].width, popouts[0].height), (0, 0));
    assert_eq!(popouts[1].title, "");
    assert!(parse_popouts("nonsense").is_empty());
}

#[test]
fn working_lasts_until_the_edge_that_ends_the_turn() {
    let mut s = session("Chat", &[], 10);
    s.latest_user = Some(100_000);
    // The edge that starts the turn: a little before or after the message.
    for edge in [99_000, 100_000, 100_027, 101_104, 102_999] {
        s.last_turn_edge = Some(edge);
        assert_eq!(status(&s), Some(Status::Working), "edge {edge}");
    }
    // The edge that ends it, 3 s or more later.
    for edge in [103_000, 105_575, 149_658] {
        s.last_turn_edge = Some(edge);
        assert_eq!(status(&s), Some(Status::Idle), "edge {edge}");
    }
    s.latest_user = None;
    assert_eq!(status(&s), None);
}

#[test]
fn a_waiting_mark_wins_over_working_and_idle() {
    let mut working = session("Chat", &[], 10);
    working.latest_user = Some(200);
    working.last_turn_edge = Some(100);
    let card_now = card(Some(&working), Some(150), (0, None));
    assert_eq!(card_now.status, Some(Status::Waiting));
    assert_eq!(card_now.since, Some(150));
    assert_eq!(card_now.last_activity, Some(10));

    let card_now = card(Some(&working), None, (0, None));
    assert_eq!(card_now.status, Some(Status::Working));
    assert_eq!(card_now.since, Some(200));

    let idle = session("Chat", &[], 10);
    assert_eq!(
        card(Some(&idle), None, (0, None)).status,
        Some(Status::Idle)
    );
    assert_eq!(card(Some(&idle), None, (0, None)).since, None);
    // No session, but the hook said it waits.
    assert_eq!(card(None, Some(5), (0, None)).status, Some(Status::Waiting));
    assert_eq!(card(None, None, (0, None)), Card::default());
}

#[test]
fn age_steps_change_at_their_borders() {
    assert_eq!(Age::of(59 * MIN), Age::Fresh);
    assert_eq!(Age::of(HOUR_MS), Age::Cooling);
    assert_eq!(Age::of(23 * HOUR_MS + 59 * MIN), Age::Cooling);
    assert_eq!(Age::of(DAY_MS), Age::Cold);
    assert_eq!(Age::of(3 * DAY_MS - 1), Age::Cold);
    assert_eq!(Age::of(3 * DAY_MS), Age::Frozen);
    assert!(!Age::Cooling.is_cold());
    assert!(Age::Cold.is_cold() && Age::Frozen.is_cold());
    assert_eq!(Age::Fresh.picture_opacity(), 1.0);
    assert_eq!(Age::Frozen.picture_opacity(), 0.4);
}

#[test]
fn age_with_a_cold_time_moves_cold_and_frozen_with_it() {
    for cold in [DAY_MS, 2 * DAY_MS] {
        assert_eq!(Age::of_with(59 * MIN, cold), Age::Fresh);
        assert_eq!(Age::of_with(HOUR_MS, cold), Age::Cooling);
        assert_eq!(Age::of_with(cold - 1, cold), Age::Cooling);
        assert_eq!(Age::of_with(cold, cold), Age::Cold);
        assert_eq!(Age::of_with(cold + 2 * DAY_MS - 1, cold), Age::Cold);
        assert_eq!(Age::of_with(cold + 2 * DAY_MS, cold), Age::Frozen);
    }
    assert_eq!(Age::of_with(30 * HOUR_MS, 2 * DAY_MS), Age::Cooling);
    assert_eq!(Age::of_with(30 * HOUR_MS, DAY_MS), Age::Cold);
    for elapsed in [0, HOUR_MS, DAY_MS, 3 * DAY_MS - 1, 3 * DAY_MS, 9 * DAY_MS] {
        assert_eq!(Age::of(elapsed), Age::of_with(elapsed, DAY_MS));
    }
}

#[test]
fn age_and_duration_texts_are_short_and_plain() {
    assert_eq!(age_text(30_000), "now");
    assert_eq!(age_text(12 * MIN), "12 min");
    assert_eq!(age_text(59 * MIN + 59_000), "59 min");
    assert_eq!(age_text(5 * HOUR_MS + 10 * MIN), "5 h");
    assert_eq!(age_text(DAY_MS), "1 day");
    assert_eq!(age_text(2 * DAY_MS + HOUR_MS), "2 days");
    assert_eq!(duration_text(40_000), "40 s");
    assert_eq!(duration_text(4 * MIN), "4 min");
    assert_eq!(duration_text(0), "0 s");
}

#[test]
fn a_window_finds_its_session_by_title_previous_title_or_popout() {
    let sessions = vec![
        session("Fix the build", &["Setup"], 10),
        session("Other", &[], 20),
    ];
    assert_eq!(
        find(&sessions, &[], "Fix the build").map(|s| s.title.as_str()),
        Some("Fix the build")
    );
    assert_eq!(
        find(&sessions, &[], "  Setup ").map(|s| s.title.as_str()),
        Some("Fix the build")
    );
    let popouts = vec![popout("local_Other", "Short name", 0, 0)];
    assert_eq!(
        find(&sessions, &popouts, "Short name").map(|s| s.title.as_str()),
        Some("Other")
    );
    assert_eq!(find(&sessions, &[], "Nothing like it"), None);
    assert_eq!(find(&sessions, &[], ""), None);
}

#[test]
fn a_current_title_beats_an_old_one_and_newer_beats_older() {
    let sessions = vec![
        session("New", &["Shared"], 50),
        session("Shared", &[], 10),
        session("Twin", &[], 10),
        session("Twin", &[], 30),
    ];
    let found = find(&sessions, &[], "Shared").expect("found");
    assert_eq!(found.title, "Shared");
    let found = find(&sessions, &[], "Twin").expect("found");
    assert_eq!(found.last_activity, Some(30));
}

#[test]
fn a_renamed_window_matches_by_its_app_title() {
    // The host passes WindowNamer's app title for a renamed window, so the
    // name the user gave it never has to match.
    let sessions = vec![session("WinCraft Rust", &[], 10)];
    assert!(find(&sessions, &[], "My own name").is_none());
    assert!(find(&sessions, &[], "WinCraft Rust").is_some());
}

fn popout(id: &str, title: &str, width: i32, height: i32) -> Popout {
    Popout {
        session_id: id.to_string(),
        title: title.to_string(),
        width,
        height,
    }
}

fn window(hwnd: isize, title: &str, width: i32, height: i32) -> ShownWindow {
    ShownWindow {
        hwnd,
        title: title.to_string(),
        width,
        height,
        scale: 1.0,
    }
}

#[test]
fn popouts_read_their_saved_size() {
    let text = r#"{"popouts":[{"sessionId":"local_a","title":"A","bounds":{"x":0,"y":0,"width":2562,"height":1393}}]}"#;
    assert_eq!(
        parse_popouts(text),
        vec![popout("local_a", "A", 2562, 1393)]
    );
}

#[test]
fn a_popout_with_an_unknown_title_is_matched_by_its_size() {
    let sessions = vec![
        session("VerdictAI - UA Legal AI platform", &[], 10),
        session("Fix the build", &[], 10),
    ];
    let popouts = vec![popout(
        "local_VerdictAI - UA Legal AI platform",
        "Verdict AI",
        1000,
        800,
    )];
    let windows = vec![
        window(1, "Claude", 1000, 800), // the main window is never taken
        window(2, "Fix the build", 1000, 800), // claimed by its session
        window(3, "Verdict AI 2", 1020, 790), // 2 % off: this one
        window(4, "Something", 1100, 800), // 10 % off
    ];
    assert_eq!(
        match_by_size(&windows, &sessions, &popouts),
        vec![(3, "local_VerdictAI - UA Legal AI platform".to_string())]
    );
}

#[test]
fn size_matching_skips_shown_popouts_far_sizes_and_unknown_sizes() {
    let sessions = vec![session("Chat", &[], 10)];
    // The window shows the session by title: nothing to guess.
    let shown = vec![window(1, "Chat", 500, 500), window(2, "Other", 500, 500)];
    let popouts = vec![popout("local_Chat", "", 500, 500)];
    assert!(match_by_size(&shown, &sessions, &popouts).is_empty());
    // Too far off, or no saved size, or no such session: no match.
    let far = vec![window(2, "Other", 520, 500)];
    assert!(match_by_size(&far, &sessions, &popouts).is_empty());
    let unsized_popouts = vec![popout("local_Chat", "", 0, 0)];
    let near = vec![window(2, "Other", 500, 500)];
    assert!(match_by_size(&near, &sessions, &unsized_popouts).is_empty());
    let unknown = vec![popout("local_Gone", "", 500, 500)];
    assert!(match_by_size(&near, &sessions, &unknown).is_empty());
}

#[test]
fn a_size_match_counts_only_when_it_is_sure() {
    let sessions = vec![session("A", &[], 10), session("B", &[], 10)];
    // Two popouts that could both be the one window: neither gets it.
    let popouts = vec![
        popout("local_A", "", 800, 600),
        popout("local_B", "", 800, 600),
    ];
    let windows = vec![window(7, "x", 800, 600)];
    assert!(match_by_size(&windows, &sessions, &popouts).is_empty());
    // One popout, two windows of its size (both maximized): no guess.
    let one = vec![popout("local_A", "", 800, 600)];
    let two = vec![window(7, "x", 800, 600), window(8, "y", 800, 600)];
    assert!(match_by_size(&two, &sessions, &one).is_empty());
    assert_eq!(
        match_by_size(&windows, &sessions, &one),
        vec![(7, "local_A".to_string())]
    );
}

#[test]
fn the_saved_size_is_scaled_by_the_monitor() {
    let sessions = vec![session("A", &[], 10)];
    let popouts = vec![popout("local_A", "", 2576, 1408)];
    let mut big = window(7, "x", 3862, 2110);
    assert!(match_by_size(&[big.clone()], &sessions, &popouts).is_empty());
    big.scale = 1.5;
    assert_eq!(
        match_by_size(&[big], &sessions, &popouts),
        vec![(7, "local_A".to_string())]
    );
}

fn idle_session() -> Session {
    Session {
        latest_user: Some(1000),
        last_turn_edge: Some(20_000),
        last_activity: Some(20_000),
        ..Session::default()
    }
}

#[test]
fn a_running_job_turns_idle_into_background_since_the_oldest_job() {
    let got = card(Some(&idle_session()), None, (2, Some(7_000)));
    assert_eq!(got.status, Some(Status::Background));
    assert_eq!(got.since, Some(7_000));
    assert_eq!(got.jobs, 2);
    assert_eq!(got.last_activity, Some(20_000));
}

#[test]
fn idle_without_jobs_stays_idle() {
    let got = card(Some(&idle_session()), None, (0, None));
    assert_eq!(got.status, Some(Status::Idle));
    assert_eq!(got.jobs, 0);
}

#[test]
fn waiting_and_working_win_over_background() {
    let working = Session {
        latest_user: Some(20_000),
        last_turn_edge: Some(20_000),
        ..Session::default()
    };
    let got = card(Some(&working), None, (1, Some(5)));
    assert_eq!(got.status, Some(Status::Working));
    assert_eq!(got.jobs, 0);
    let got = card(Some(&idle_session()), Some(9_000), (1, Some(5)));
    assert_eq!(got.status, Some(Status::Waiting));
    assert_eq!(got.since, Some(9_000));
    assert_eq!(got.jobs, 0);
}

#[test]
fn the_session_file_gives_the_cli_session_id() {
    assert_eq!(parse_fast(FULL).expect("parses").cli_session_id, "cli-1");
}

fn ended(at: u64) -> Transcript {
    Transcript {
        ended: Some(at),
        ..Transcript::default()
    }
}

#[test]
fn a_turn_shorter_than_the_start_edge_ends_by_the_transcript() {
    // NewsroomCMS on 2026-12-14: the answer took 2.97 s, so the end edge
    // looked like the start of a turn.
    let mut s = session("Chat", &[], 10);
    s.latest_user = Some(1_797_265_860_125);
    s.last_turn_edge = Some(1_797_265_863_096);
    assert_eq!(status(&s), Some(Status::Working));
    assert_eq!(
        status_after(&s, Transcript::default()),
        Some(Status::Working)
    );
    // The transcript's last reply is older than the message: still working.
    assert_eq!(
        status_after(&s, ended(1_797_265_000_000)),
        Some(Status::Working)
    );
    assert_eq!(
        status_after(&s, ended(1_797_265_863_058)),
        Some(Status::Idle)
    );
    // With a background job it is Background, as any idle chat.
    let got = card_after(Some(&s), None, (1, Some(5)), ended(1_797_265_863_058));
    assert_eq!(got.status, Some(Status::Background));
    // A waiting mark still wins.
    let got = card_after(Some(&s), Some(9), (0, None), ended(1_797_265_863_058));
    assert_eq!(got.status, Some(Status::Waiting));
}

#[test]
fn a_turn_the_app_marks_open_is_working_from_its_start() {
    // WinCraft Rust on 2026-12-14: only the working chat's file had
    // `turnOpenAt`.
    let text = r#"{"sessionId":"local_1","lastTurnEdgeAt":1797300107881,"turnOpenAt":1797300107883,"latestUserFrameAt":1797300000000}"#;
    let s = parse(text).unwrap();
    assert_eq!(s.turn_open, Some(1_797_300_107_883));
    // The edge is far after the user's last message, which alone reads Idle.
    assert_eq!(status(&s), Some(Status::Working));
    // A transcript whose last turn ended does not override the app's mark.
    let got = card_after(Some(&s), None, (0, None), ended(1_797_300_100_000));
    assert_eq!(got.status, Some(Status::Working));
    assert_eq!(got.since, Some(1_797_300_107_883));
}

#[test]
fn an_open_turn_with_nothing_new_for_30_minutes_is_idle() {
    // Task 77, 2026-12-15: after a crash the app keeps `turnOpenAt`, so
    // the chat showed Working for ever.
    let text = r#"{"sessionId":"local_1","lastActivityAt":1797300107883,"turnOpenAt":1797300107883,"latestUserFrameAt":1797300000000}"#;
    let s = parse(text).unwrap();
    let wrote = 1_797_300_200_000;
    let checked = |now: u64| {
        Transcript {
            newest: Some(wrote),
            ..Transcript::default()
        }
        .at(now)
    };
    assert_eq!(
        status_after(&s, checked(wrote + STALE_MS)),
        Some(Status::Working)
    );
    let got = card_after(Some(&s), None, (0, None), checked(wrote + STALE_MS + 1));
    assert_eq!(got.status, Some(Status::Idle));
    assert_eq!(got.since, None);
    // A job still running makes it Background, as any idle chat.
    let got = card_after(Some(&s), None, (1, Some(7)), checked(wrote + STALE_MS + 1));
    assert_eq!(got.status, Some(Status::Background));
    // Without the time of the check, the limit is not used.
    assert_eq!(
        status_after(&s, Transcript::default()),
        Some(Status::Working)
    );
}

#[test]
fn a_compact_is_working_until_its_records_are_written() {
    // WinCraft Rust on 2026-12-14: `/compact` moved the edge but not the
    // user's last message, and wrote its records only when it ended.
    let mut s = session("Chat", &[], 10);
    s.latest_user = Some(1_797_263_300_000);
    s.last_turn_edge = Some(1_797_265_232_846);
    assert_eq!(status(&s), Some(Status::Idle));
    let running = Transcript {
        ended: Some(1_797_263_499_086),
        taken: Some(1_797_265_232_847),
        ..Transcript::default()
    };
    let got = card_after(Some(&s), None, (0, None), running);
    assert_eq!(got.status, Some(Status::Working));
    assert_eq!(got.since, Some(1_797_265_232_847));
    // Once its records are written, nothing is taken any more: Idle.
    let got = card_after(Some(&s), None, (0, None), ended(1_797_265_265_184));
    assert_eq!(got.status, Some(Status::Idle));
}

#[test]
fn the_reading_flag_is_cleared_when_the_read_panics() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static FLAG: AtomicBool = AtomicBool::new(true);
    let result = std::thread::spawn(|| {
        let _done = read::ClearOnDrop(&FLAG);
        panic!("a bad session file");
    })
    .join();
    assert!(result.is_err());
    assert!(!FLAG.load(Ordering::Acquire));
}

#[test]
fn an_instant_has_one_unix_time() {
    let at = std::time::Instant::now();
    let first = instant_ms(at);
    assert!(first.abs_diff(now_ms()) < 5_000);
    for _ in 0..100 {
        std::thread::sleep(std::time::Duration::from_micros(700));
        assert_eq!(instant_ms(at), first);
    }
    let hour = std::time::Duration::from_secs(3600);
    if let Some(before) = at.checked_sub(hour) {
        assert!(first.abs_diff(instant_ms(before) + 3_600_000) <= 1);
    }
}
