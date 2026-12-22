//! The waits WinCraft's own hook keeps by chat (`session:<id>`).

use super::*;

#[test]
fn a_chat_waits_until_it_is_answered() {
    let mut attention = Attention::default();
    assert_eq!(attention.session_waiting("abc"), None);
    attention.session_wait("abc", Ask::Approval);
    let (first, ask) = attention.session_waiting("abc").expect("waits");
    assert_eq!(ask, Ask::Approval);
    // A second word keeps the first time and takes the new kind.
    attention.session_wait("abc", Ask::Question);
    assert_eq!(
        attention.session_waiting("abc"),
        Some((first, Ask::Question))
    );
    assert!(attention.session_answered("abc"));
    assert!(!attention.session_answered("abc"));
    assert_eq!(attention.session_waiting("abc"), None);
}

#[test]
fn a_waits_time_is_unix_ms_and_the_same_at_every_look() {
    let mut attention = Attention::default();
    let before = now_ms();
    attention.session_wait("abc", Ask::Question);
    attention.wait(&[10], "Chat");
    let looks = |attention: &Attention| {
        let (by_chat, _) = attention.session_waiting("abc").expect("waits");
        (by_chat, attention.waiting_since(10).expect("marked"))
    };
    let first = looks(&attention);
    assert!(before <= first.0 && first.1 <= now_ms());
    for _ in 0..100 {
        std::thread::sleep(Duration::from_micros(700));
        attention.session_wait("abc", Ask::Question);
        attention.wait(&[10], "Chat");
        assert_eq!(looks(&attention), first);
    }
}

#[test]
fn mark_all_as_seen_forgets_the_chats_too() {
    let mut attention = Attention::default();
    attention.session_wait("abc", Ask::Question);
    attention.clear_all();
    assert_eq!(attention.session_waiting("abc"), None);
}
