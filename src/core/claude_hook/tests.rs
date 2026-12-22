use super::*;

/// The hook names a chat by its session id; the running WinCraft, which can
/// be another version, reads the same form back.
#[test]
fn a_session_target_names_a_chat_by_its_id() {
    assert_eq!(target("abc-1"), "session:abc-1");
    assert_eq!(
        claude_waits::session_target(&target("abc-1")),
        Some("abc-1")
    );
    assert_eq!(claude_waits::session_target(" session: abc "), Some("abc"));
    assert_eq!(claude_waits::session_target("session:"), None);
    assert_eq!(claude_waits::session_target("Fix the build"), None);
    assert_eq!(claude_waits::session_target("hwnd:12"), None);
}

/// A hook of one version talks to a WinCraft of another while WinCraft
/// updates: the flag, the folder and the message codes must stay.
#[test]
fn what_an_older_and_a_newer_wincraft_share_stays_the_same() {
    assert_eq!(FLAG, "--claude-hook");
    assert!(state_dir().ends_with("claude-hook"));
    assert_eq!(claude_hold::dir_in(&state_dir()), state_dir().join("holds"));
    assert_eq!(
        claude_waits::code_for(Kind::Waiting, Ask::Question),
        0x5743_0001
    );
    assert_eq!(
        claude_waits::code_for(Kind::Answered, Ask::Question),
        0x5743_0002
    );
    assert_eq!(
        claude_waits::code_for(Kind::Waiting, Ask::Approval),
        0x5743_0003
    );
    assert_eq!(claude_hold::HOLD_CODE, 0x5743_0004);
    let sent = claude_waits::encode(&target("abc-1"));
    let bytes: Vec<u8> = sent.iter().flat_map(|unit| unit.to_le_bytes()).collect();
    assert_eq!(
        claude_waits::decode_ask(0x5743_0003, &bytes),
        Some((Kind::Waiting, Ask::Approval, "session:abc-1".to_string()))
    );
}
