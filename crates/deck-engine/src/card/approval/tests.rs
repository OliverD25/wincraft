use super::*;

fn shell(command: &str) -> Wants {
    Wants {
        text: command.into(),
        shell: true,
    }
}

#[test]
fn the_command_is_shown_and_a_risky_one_needs_a_second_click() {
    let mut approval = Approval::new("Bash", shell("rm -rf build"), true);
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

    let mut safe = Approval::new("Bash", shell("git status"), true);
    assert!(!safe.risky);
    assert_eq!(safe.click_allow(), Done::Reply(Reply::Allow), "one click");
    assert_eq!(safe.click_deny(), Done::Reply(Reply::Deny));
}

#[test]
fn a_file_name_is_not_a_command() {
    let wants = Wants {
        text: "/a/rm.txt".into(),
        shell: false,
    };
    assert!(!Approval::new("Write", wants, true).risky);
}

#[test]
fn keys_allow_deny_and_move() {
    let mut approval = Approval::new("Bash", shell("del x"), true);
    assert_eq!(
        approval.key(Key::Digit(1)),
        Done::Nothing,
        "risky: asks first"
    );
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::Allow));
    let mut approval = Approval::new("Bash", shell("ls"), true);
    approval.key(Key::Tab);
    assert_eq!(approval.focus, Focus::Allow);
    approval.key(Key::Tab);
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::Deny));
    approval.key(Key::Tab);
    assert_eq!(approval.focus, Focus::InApp);
    assert_eq!(approval.key(Key::Enter), Done::Reply(Reply::PASS));
    assert_eq!(approval.key(Key::Digit(2)), Done::Reply(Reply::Deny));
    let mut no_button = Approval::new("Bash", shell("ls"), false);
    no_button.key(Key::BackTab);
    assert_eq!(no_button.focus, Focus::Allow);
    no_button.key(Key::BackTab);
    assert_eq!(
        no_button.focus,
        Focus::Deny,
        "no Answer in the app to land on"
    );
}
