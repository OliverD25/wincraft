//! The hold's files on scratch folders.

use super::*;
use crate::host::fake::Fake;

fn write_request(dir: &Path, request: &Request) -> Result<(), String> {
    super::write_request(&Fake::default(), dir, request)
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("deck-engine-hold-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn request(id: &str) -> Request {
    Request {
        id: id.to_string(),
        asks: String::new(),
        session: "s-1".to_string(),
        approval: false,
        tool_name: "Ask".to_string(),
        tool_input: serde_json::json!({"questions": []}),
        cwd: "/a".to_string(),
        pid: 7,
        at: 1000,
        prints: false,
    }
}

fn taken(reply: Reply) -> Taken {
    Taken { reply, print: None }
}

#[test]
fn ids_are_safe_file_names() {
    assert_eq!(safe_id("toolu_01AB-c"), "toolu_01AB-c");
    assert_eq!(safe_id(r"..\..\x y"), "xy");
    let dir = Path::new("d");
    assert_eq!(ask_path(dir, "a/b"), dir.join("ab.ask.json"));
    assert_eq!(reply_path(dir, "a"), dir.join("a.reply.json"));
}

#[test]
fn the_first_answer_wins_and_the_hook_takes_it_once() {
    let dir = scratch("first");
    write_request(&dir, &request("t1")).unwrap();
    assert_eq!(read_request(&dir, "t1"), Some(request("t1")));
    assert!(waiting(&dir, "t1"));
    let answers = Reply::Answers {
        answers: vec![("Which one?".into(), "Blue".into())],
    };
    assert_eq!(answer(&dir, "t1", &answers), Sent::Taken);
    assert_eq!(answer(&dir, "t1", &Reply::PASS), Sent::Already);
    assert_eq!(
        take_reply(&dir, "t1").map(|taken| taken.reply),
        Some(answers)
    );
    assert_eq!(
        take_reply(&dir, "t1").map(|taken| taken.reply),
        None,
        "taken once"
    );
    finish(&dir, "t1");
    assert!(!waiting(&dir, "t1"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_answer_after_the_hook_stopped_is_too_late_and_taken_back() {
    let dir = scratch("late");
    assert_eq!(answer(&dir, "gone", &Reply::Allow), Sent::TooLate);
    assert!(!reply_path(&dir, "gone").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_hook_waits_up_to_the_hold_and_then_gives_up_quietly() {
    let dir = scratch("wait");
    write_request(&dir, &request("t2")).unwrap();
    let start = Instant::now();
    let got = wait(
        &dir,
        "t2",
        Duration::from_millis(120),
        Duration::from_millis(20),
        || true,
    );
    assert_eq!(got, Waited::Nobody);
    assert!(start.elapsed() >= Duration::from_millis(120));
    assert!(!waiting(&dir, "t2"), "the request is gone after the wait");
    assert_eq!(answer(&dir, "t2", &Reply::Allow), Sent::TooLate);

    write_request(&dir, &request("t3")).unwrap();
    let writer = {
        let dir = dir.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            answer(&dir, "t3", &Reply::Deny)
        })
    };
    let got = wait(
        &dir,
        "t3",
        Duration::from_secs(5),
        Duration::from_millis(10),
        || true,
    );
    assert_eq!(got, Waited::Answered(taken(Reply::Deny)));
    assert_eq!(writer.join().unwrap(), Sent::Taken);
    assert!(!waiting(&dir, "t3"));
    assert!(!reply_path(&dir, "t3").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hook_whose_app_is_gone_stops_waiting_at_once_and_keeps_the_request() {
    let dir = scratch("gone");
    let look = Duration::from_millis(5);
    write_request(&dir, &request("t4")).unwrap();
    let start = Instant::now();
    let mut looks = 0;
    let got = wait(&dir, "t4", Duration::from_secs(60), look, || {
        looks += 1;
        looks < 4
    });
    assert_eq!(got, Waited::AppGone);
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(waiting(&dir, "t4"), "another app can still hold it");
    // The answer of an app that ended right after it counts.
    assert_eq!(answer(&dir, "t4", &Reply::Allow), Sent::Taken);
    let got = wait(&dir, "t4", Duration::from_secs(60), look, || false);
    assert_eq!(got, Waited::Answered(taken(Reply::Allow)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_request_is_found_in_the_folder_of_either_app() {
    let (one, two) = (scratch("one"), scratch("two"));
    write_request(&two, &request("t5")).unwrap();
    let dirs = [one.clone(), two.clone()];
    assert_eq!(folder_of(&dirs, "t5"), Some(&two));
    assert_eq!(folder_of(&dirs, "t6"), None);
    for dir in dirs {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn replies_keep_their_shape_on_disk() {
    let text = serde_json::to_string(&Reply::Answers {
        answers: vec![("Q".into(), "A, B".into())],
    })
    .unwrap();
    assert_eq!(text, r#"{"reply":"answers","answers":[["Q","A, B"]]}"#);
    assert_eq!(
        serde_json::to_string(&Reply::PASS).unwrap(),
        r#"{"reply":"pass"}"#
    );
}

#[test]
fn old_requests_are_swept() {
    let dir = scratch("sweep");
    write_request(&dir, &request("old")).unwrap();
    let mut fresh = request("new");
    fresh.at = STALE_MS + 5000;
    write_request(&dir, &fresh).unwrap();
    sweep(&dir, STALE_MS + 6000);
    assert!(!waiting(&dir, "old"));
    assert!(waiting(&dir, "new"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A hook and an app of two versions work together during an update, so the
/// request is pinned to its bytes.
#[test]
fn a_request_keeps_its_shape_on_disk() {
    let dir = scratch("shape");
    write_request(&dir, &request("t9")).unwrap();
    let text = r#"{"id":"t9","session":"s-1","approval":false,"tool_name":"Ask","tool_input":{"questions":[]},"cwd":"/a","pid":7,"at":1000}"#;
    assert_eq!(std::fs::read_to_string(ask_path(&dir, "t9")).unwrap(), text);
    let more = r#"{"id":"t8","session":"s-2","added_later":true}"#;
    std::fs::write(ask_path(&dir, "t8"), more).unwrap();
    assert_eq!(read_request(&dir, "t8").unwrap().session, "s-2");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Hooks before Fleet 0.14.1 know "pass" with nothing in it.
#[test]
fn an_old_hook_and_an_old_app_read_a_pass_with_answers() {
    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(tag = "reply", rename_all = "snake_case")]
    enum Old {
        Allow,
        Pass,
    }
    let given = Reply::Pass {
        given: vec![("One?".into(), "Yes".into())],
    };
    let text = serde_json::to_string(&given).unwrap();
    assert_eq!(text, r#"{"reply":"pass","given":[["One?","Yes"]]}"#);
    assert_eq!(serde_json::from_str::<Old>(&text).unwrap(), Old::Pass);
    let allow = serde_json::from_str::<Old>(r#"{"reply":"allow"}"#);
    assert_eq!(allow.unwrap(), Old::Allow);
    assert_eq!(serde_json::from_str::<Reply>(&text).unwrap(), given);
    let plain: Reply = serde_json::from_str(r#"{"reply":"pass"}"#).unwrap();
    assert_eq!(plain, Reply::PASS);
}

/// The app writes what the hook prints. A hook from before that reads the
/// reply past it, and a new hook does without it.
#[test]
fn a_reply_carries_the_text_the_hook_prints() {
    let dir = scratch("print");
    let send = |id: &str, reply: &Reply, print: Option<&str>| {
        write_request(&dir, &request(id)).unwrap();
        assert_eq!(answer_with(&dir, id, reply, print), Sent::Taken);
        std::fs::read_to_string(reply_path(&dir, id)).unwrap()
    };
    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(tag = "reply", rename_all = "snake_case")]
    enum Old {
        Answers { answers: Vec<(String, String)> },
        Allow,
        Deny,
        Pass,
    }
    let one = || vec![("Go?".to_string(), "Yes".to_string())];
    let replies = [
        (
            Reply::Answers { answers: one() },
            Old::Answers { answers: one() },
        ),
        (Reply::Allow, Old::Allow),
        (Reply::Deny, Old::Deny),
        (Reply::Pass { given: one() }, Old::Pass),
    ];
    for (at, (reply, old)) in replies.into_iter().enumerate() {
        let id = format!("p{at}");
        let text = send(&id, &reply, Some(r#"{"a":1}"#));
        assert_eq!(serde_json::from_str::<Old>(&text).unwrap(), old);
        let print = Some(r#"{"a":1}"#.to_string());
        assert_eq!(take_reply(&dir, &id), Some(Taken { reply, print }));
    }
    let text = send("p9", &Reply::Allow, None);
    assert_eq!(text, r#"{"reply":"allow"}"#, "as before");
    assert_eq!(take_reply(&dir, "p9"), Some(taken(Reply::Allow)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_hook_says_that_it_prints_the_apps_text() {
    let dir = scratch("prints");
    let new = Request {
        prints: true,
        ..request("n1")
    };
    write_request(&dir, &new).unwrap();
    let text = std::fs::read_to_string(ask_path(&dir, "n1")).unwrap();
    assert!(text.ends_with(r#""at":1000,"prints":true}"#), "{text}");
    assert_eq!(read_request(&dir, "n1"), Some(new));
    let _ = std::fs::remove_dir_all(&dir);
}
