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
