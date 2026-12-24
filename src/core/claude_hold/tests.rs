use super::*;

/// The hook and the running WinCraft can be of two versions while WinCraft
/// updates, so the code and the answer's form must stay.
#[test]
fn the_hold_message_keeps_its_code_and_its_answer() {
    assert_eq!(HOLD_CODE, 0x5743_0004);
    assert_eq!(reply_code(0), 1);
    assert_eq!(secs_from(reply_code(120) as usize), 120);
    assert_eq!(secs_from(0), 0, "an older WinCraft answers 0");
    assert_eq!(secs_from(1), 0);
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
    assert_eq!(
        refusal_words(Refusal::AgentAppInFront),
        "Claude in front",
        "the log names the app"
    );
}

/// A held request says whose it is: the card asks that agent what its tool
/// call means, and a request from before that field is Claude Code's.
#[test]
fn a_request_is_read_by_the_agent_that_asks() {
    let request = |asks: &str| Request {
        asks: asks.into(),
        approval: true,
        tool_name: "shell".into(),
        tool_input: serde_json::json!({ "command": ["git", "push"] }),
        ..Request::default()
    };
    let words = |request: &Request| match asked(request, true) {
        Some(Asked::Approval(approval)) => approval.command,
        other => panic!("{other:?}"),
    };
    assert_eq!(words(&request("codex")), "git push");
    assert!(
        words(&request("")).contains('['),
        "Claude Code has no lists"
    );
    assert_eq!(asked(&request("not connected"), true), None);
}

/// The Claude app never shows another agent's question, so it does not
/// count as that agent's app, whatever window is in front.
#[test]
fn the_claude_app_is_no_other_agents_app() {
    let now = front_now(&[], "codex");
    assert!(!matches!(now.front, Front::AgentApp | Front::OtherChat));
    assert_eq!(now.shows, None);
}

/// The hook can be the other app's and older, so the app writes the text.
#[test]
fn the_app_writes_what_the_hook_prints() {
    let question = Asks {
        approval: false,
        tool: "AskUserQuestion".into(),
        id: None,
        input: serde_json::from_str(r#"{"questions":[{"question":"A?"},{"question":"B?"}]}"#).ok(),
    };
    let given = vec![("A?".to_string(), "Yes".to_string())];
    let text = printed(AGENT, &question, &Reply::Pass { given }).unwrap();
    assert!(
        text.contains(r#""questions":[{"question":"Question 2 of 2: B?"}]"#),
        "{text}"
    );
    assert!(text.contains("additionalContext"), "{text}");
    let nothing = printed(AGENT, &question, &Reply::PASS);
    assert_eq!(nothing.as_deref(), Some(""));

    let approval = Asks {
        approval: true,
        ..question
    };
    for agent in [AGENT, "codex"] {
        let text = printed(agent, &approval, &Reply::Deny).unwrap();
        assert!(text.contains("from the WinCraft Chats card"), "{text}");
        crate::core::app::tests::as_app(&crate::FLEET, || {
            let text = printed(agent, &approval, &Reply::Deny).unwrap();
            assert!(text.contains("from Fleet's card"), "{text}");
        });
    }
    assert_eq!(printed("not known", &approval, &Reply::Allow), None);
}
