//! The hold channel on scratch folders; the user's real folder is never
//! touched.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wincraft-hold-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn request(id: &str) -> Request {
    Request {
        id: id.to_string(),
        session: "s-1".to_string(),
        approval: false,
        tool_name: "AskUserQuestion".to_string(),
        tool_input: serde_json::json!({"questions": []}),
        cwd: r"E:\a".to_string(),
        pid: 7,
        at: 1000,
    }
}

#[test]
fn ids_are_safe_file_names() {
    assert_eq!(safe_id("toolu_01AB-c"), "toolu_01AB-c");
    assert_eq!(safe_id(r"..\..\x y"), "xy");
    let dir = Path::new(r"C:\d");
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
    assert_eq!(answer(&dir, "t1", &Reply::Pass), Sent::Already);
    assert_eq!(take_reply(&dir, "t1"), Some(answers));
    assert_eq!(take_reply(&dir, "t1"), None, "taken once");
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
    );
    assert_eq!(got, None);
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
    );
    assert_eq!(got, Some(Reply::Deny));
    assert_eq!(writer.join().unwrap(), Sent::Taken);
    assert!(!waiting(&dir, "t3"));
    assert!(!reply_path(&dir, "t3").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn replies_keep_their_shape_on_disk() {
    let text = serde_json::to_string(&Reply::Answers {
        answers: vec![("Q".into(), "A, B".into())],
    })
    .unwrap();
    assert_eq!(text, r#"{"reply":"answers","answers":[["Q","A, B"]]}"#);
    assert_eq!(
        serde_json::to_string(&Reply::Pass).unwrap(),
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

#[test]
fn wincraft_holds_only_when_on_away_from_the_chat_and_with_room() {
    assert_eq!(agree(120, Front::Other, false, true, false), 120);
    assert_eq!(agree(120, Front::Own, false, true, false), 120);
    assert_eq!(agree(0, Front::Other, false, true, false), 0, "setting off");
    assert_eq!(
        agree(120, Front::Chat, false, true, false),
        0,
        "the chat is in front"
    );
    assert_eq!(
        agree(120, Front::ClaudeApp, false, true, false),
        0,
        "the Claude app is in front"
    );
    assert_eq!(
        refusal(120, Front::ClaudeApp, false, true, false),
        Some("Claude in front")
    );
    assert_eq!(
        agree(120, Front::Other, true, true, false),
        0,
        "Windows asks for quiet"
    );
    assert_eq!(
        agree(120, Front::Other, false, false, false),
        0,
        "the hook would be stopped first"
    );
    assert_eq!(reply_code(0), 1);
    assert_eq!(secs_from(reply_code(120) as usize), 120);
    assert_eq!(secs_from(0), 0, "an older WinCraft answers 0");
    assert_eq!(secs_from(1), 0);
}

#[test]
fn answered_chats_and_new_requests_are_remembered() {
    note_answered("chat-a", 5000);
    assert!(answered_since("chat-a", 5000));
    assert!(!answered_since("chat-a", 5001));
    assert!(!answered_since("chat-b", 0));
    push_new("x1");
    push_new("x2");
    let taken = take_new();
    assert!(taken.contains(&"x1".to_string()) && taken.contains(&"x2".to_string()));
}

#[test]
fn the_window_in_front_is_sorted_and_only_the_claude_app_releases() {
    let claude = r"C:\Program Files\WindowsApps\Claude_1.2.3_x64__abc\app\claude.exe";
    assert_eq!(front_kind(true, false, 7, 1, claude), Front::Chat);
    assert_eq!(front_kind(true, true, 7, 1, claude), Front::Chat);
    assert_eq!(front_kind(false, false, 7, 1, claude), Front::ClaudeApp);
    assert_eq!(front_kind(false, true, 7, 1, claude), Front::OtherChat);
    assert_eq!(
        front_kind(false, false, 1, 1, r"C:\Tools\wincraft.exe"),
        Front::Own
    );
    assert_eq!(
        front_kind(false, false, 9, 1, r"C:\Windows\notepad.exe"),
        Front::Other
    );
    assert_eq!(
        front_kind(false, false, 0, 0, ""),
        Front::Other,
        "no window"
    );
    assert_eq!(releases(Front::ClaudeApp, None, true), Release::All);
    assert_eq!(
        releases(Front::OtherChat, Some("b".into()), true),
        Release::Chat("b".into())
    );
    assert_eq!(releases(Front::OtherChat, None, true), Release::All);
    assert_eq!(
        releases(Front::Own, None, true),
        Release::Nothing,
        "the card taking the keyboard"
    );
    assert_eq!(releases(Front::Other, None, true), Release::Nothing);
    assert_eq!(
        releases(Front::Chat, None, true),
        Release::Nothing,
        "a terminal chat's own window"
    );
}

/// 2026-12-16: chat A asked with AskUserQuestion while the user had chat B
/// in front in the Claude app. WinCraft refused the hold ("Claude in
/// front"), so only "needs you" showed and no answer card came up.
#[test]
fn a_question_waits_on_the_card_while_the_claude_app_shows_another_chat() {
    let claude = r"C:\Program Files\WindowsApps\Claude_1.2.3_x64__abc\app\claude.exe";
    let other_chat = front_kind(false, true, 7, 1, claude);
    assert_eq!(agree(120, other_chat, false, true, false), 120);
    assert_eq!(refusal(120, other_chat, false, true, false), None);
    let unknown = front_kind(false, false, 7, 1, claude);
    assert_eq!(
        agree(120, unknown, false, true, false),
        0,
        "a Claude window whose chat WinCraft cannot tell may show the asking chat"
    );
}

#[test]
fn a_refusal_for_the_chat_in_front_names_the_window_and_how_it_matched() {
    assert_eq!(
        chat_front_detail(0x209ae, "Fix the tray", "title", false, Some(12_400)),
        "window 0x209ae \"Fix the tray\" matched by title, mouse over another window, answered 12 s ago"
    );
    assert_eq!(
        chat_front_detail(7, "A", "size", true, None),
        "window 0x7 \"A\" matched by size, mouse over it, not answered lately"
    );
    note_answered("chat-detail", 9000);
    assert_eq!(answered_at("chat-detail"), Some(9000));
    assert_eq!(answered_at("chat-none"), None);
}

/// 2026-12-16: the user answered in chat A, which kept the keyboard, and
/// read another chat with the mouse. A's next question was refused ("the
/// chat in front") and the card never came. The keyboard alone is no
/// longer enough; the mouse pointer must be on the chat's window too.
#[test]
fn a_chat_with_the_keyboard_but_not_the_mouse_gets_its_question_held() {
    let claude = r"C:\Program Files\WindowsApps\Claude_1.2.3_x64__abc\app\claude.exe";
    // The keyboard is on chat A's window, the mouse over another window.
    let away = front_kind(at_chat(true, false), true, 7, 1, claude);
    assert_eq!(away, Front::OtherChat);
    assert_eq!(
        agree(120, away, false, true, false),
        120,
        "held on the card"
    );
    assert_eq!(
        releases(away, Some("a".into()), false),
        Release::Nothing,
        "the card does not close within a second"
    );
    // Keyboard and mouse both on chat A: the user is there.
    let there = front_kind(at_chat(true, true), true, 7, 1, claude);
    assert_eq!(there, Front::Chat);
    assert_eq!(agree(120, there, false, true, false), 0);
    assert_eq!(
        releases(Front::OtherChat, Some("a".into()), true),
        Release::Chat("a".into()),
        "a held question goes to the app once the user is at its chat"
    );
    assert!(!at_chat(false, true), "the mouse alone is not enough");
}

/// 2026-12-17: 15 of 19 early card ends came when a Claude app window came
/// to the front by Alt+Tab; a window WinCraft cannot name needs the mouse too.
#[test]
fn a_claude_window_in_front_without_the_mouse_keeps_the_questions_held() {
    assert_eq!(releases(Front::ClaudeApp, None, false), Release::Nothing);
    assert_eq!(releases(Front::OtherChat, None, false), Release::Nothing);
    assert_eq!(with_mouse(Front::ClaudeApp, false), Front::Other);
    assert_eq!(with_mouse(Front::ClaudeApp, true), Front::ClaudeApp);
    assert_eq!(with_mouse(Front::OtherChat, false), Front::OtherChat);
    assert_eq!(
        agree(120, with_mouse(Front::ClaudeApp, false), false, true, false),
        120,
        "a new question is held too"
    );
}

/// 2026-12-18: a question held while the user was away on the phone never
/// reached the Claude app, and the chat looked stuck.
#[test]
fn nothing_is_held_while_the_user_is_away_and_held_questions_go() {
    assert_eq!(agree(120, Front::Other, false, true, true), 0);
    assert_eq!(
        refusal(120, Front::Other, false, true, true),
        Some("you are away from the PC")
    );
    assert_eq!(agree(120, Front::Other, false, true, false), 120);
    assert_eq!(away_releases(true), Release::All);
    assert_eq!(away_releases(false), Release::Nothing);
}
