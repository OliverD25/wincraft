use super::*;

#[test]
fn the_command_is_shown_and_a_risky_one_needs_a_second_click() {
    let input = serde_json::json!({"command": "rm -rf build", "description": "Clean"});
    let mut approval = Approval::new("Bash", &input, true);
    assert_eq!(approval.command, "rm -rf build");
    assert!(approval.risky);
    assert_eq!(approval.allow_label(), ALLOW);
    assert_eq!(
        approval.click_allow(),
        Done::Nothing,
        "the first click only asks"
    );
    assert_eq!(approval.allow_label(), ALLOW_ANYWAY);
    assert_eq!(approval.click_allow(), Done::Reply(Reply::Allow));

    let mut safe = Approval::new("Bash", &serde_json::json!({"command": "git status"}), true);
    assert!(!safe.risky);
    assert_eq!(safe.click_allow(), Done::Reply(Reply::Allow), "one click");
    assert_eq!(safe.click_deny(), Done::Reply(Reply::Deny));
}

#[test]
fn other_tools_show_their_file_or_input() {
    let write = Approval::new(
        "Write",
        &serde_json::json!({"file_path": r"E:\a\rm.txt"}),
        true,
    );
    assert_eq!(write.command, r"E:\a\rm.txt");
    assert!(!write.risky, "a file name is not a command");
    let other = Approval::new("WebFetch", &serde_json::json!({"prompt": "x"}), true);
    assert_eq!(other.command, r#"{"prompt":"x"}"#);
    assert_eq!(command_of("Tool", &Value::Null), "Tool");
}

#[test]
fn keys_allow_deny_and_move() {
    let mut approval = Approval::new("Bash", &serde_json::json!({"command": "del x"}), true);
    assert_eq!(
        approval.key(Key::Digit(1)),
        Done::Nothing,
        "risky: asks first"
    );
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::Allow));
    let mut approval = Approval::new("Bash", &serde_json::json!({"command": "ls"}), true);
    approval.key(Key::Tab);
    assert_eq!(approval.focus, Focus::Allow);
    approval.key(Key::Tab);
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::Deny));
    approval.key(Key::Tab);
    assert_eq!(approval.focus, Focus::InApp);
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::Pass));
    assert_eq!(approval.key(Key::Digit(2)), Done::Reply(Reply::Deny));
    let mut no_button = Approval::new("Bash", &serde_json::json!({"command": "ls"}), false);
    no_button.key(Key::BackTab);
    assert_eq!(no_button.focus, Focus::Allow);
    no_button.key(Key::BackTab);
    assert_eq!(
        no_button.focus,
        Focus::Deny,
        "no Answer in the app to land on"
    );
}
