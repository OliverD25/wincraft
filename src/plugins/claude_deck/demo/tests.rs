use super::*;
use crate::core::claude_sessions::Age;
use crate::plugins::claude_deck::answer::held::{held, Asked};
use crate::plugins::claude_deck::model::Mark;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| arg.to_string()).collect()
}

#[test]
fn a_normal_start_never_uses_the_demo() {
    let two_parts = ["parts", "half", "empty", "counting", "nothing"];
    let views = ["chats", "mini", "tasks", "answer", "menu"];
    for view in views.into_iter().chain(two_parts) {
        let flag = format!("--claude-deck-demo={view}");
        assert_eq!(parse(&args(&[&flag]), false), None);
        assert!(parse(&args(&[&flag]), true).is_some());
    }
    assert_eq!(parse(&args(&["--open-claude-deck"]), true), None);
    assert_eq!(parse(&args(&["--claude-deck-demo=nope"]), true), None);
    assert!(!on(), "the unit tests are no test instance with the flag");
}

#[test]
fn the_chats_show_every_status_in_five_projects() {
    let chats = scene(1_800_000_000_000, 2 * 24 * chats::HOUR).0;
    let has = |want: fn(&Mark) -> bool| chats.iter().any(|chat| want(&chat.mark));
    assert!(has(|m| *m == Mark::NeedsApproval));
    assert!(has(|m| *m == Mark::AsksYou));
    assert!(has(|m| *m == Mark::Working));
    assert!(has(|m| *m == Mark::DoneNotSeen));
    assert!(has(|m| matches!(m, Mark::Idle(Age::Fresh))));
    assert!(has(|m| matches!(m, Mark::Idle(Age::Frozen))));
    let mut folders: Vec<_> = chats.iter().filter_map(|c| c.folder.clone()).collect();
    folders.sort();
    folders.dedup();
    assert_eq!(folders.len(), 5);
}

#[test]
fn the_favorites_and_the_letter_hold_quick_access_places() {
    let held = chats::quick_places();
    assert_eq!(held.iter().filter(|h| h.slot < 3).count(), 3);
    assert_eq!(
        held.iter()
            .filter(|h| quick_pins::is_letter(h.slot))
            .count(),
        1
    );
    let ids: Vec<_> = chats::ROWS.iter().map(|row| row.id).collect();
    assert!(chats::favorites()
        .iter()
        .all(|id| ids.iter().any(|known| known == id)));
}

#[test]
fn the_question_has_three_options() {
    let (title, chat) = chats::question_chat();
    let shown = held(
        &chats::question(),
        (title.to_string(), Some(chat.to_string())),
        0,
        60,
        true,
    )
    .expect("a question the card can show");
    let Asked::Question(form) = shown.asked else {
        panic!("a question, not an approval");
    };
    assert_eq!(form.questions[0].options.len(), 3);
}

#[test]
fn the_rows_show_the_model_without_the_makers_word() {
    use deck_engine::agent::Agent;
    let demo = agent::Demo;
    let chats = demo.chats(1_800_000_000_000);
    assert!(!chats.is_empty());
    for chat in chats {
        let model = chat.record.model.expect("every demo chat has a model");
        assert!(!demo.short_model(&model).contains("claude"), "{model}");
    }
}
