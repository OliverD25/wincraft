use super::*;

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
fn archived_sessions_are_read_but_never_matched() {
    let mut archived = parse_fast(r#"{"title": "Gone", "isArchived": true}"#).expect("parses");
    assert!(archived.archived);
    archived.id = "a".into();
    assert_eq!(find(&[archived], &[], "Gone"), None);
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
