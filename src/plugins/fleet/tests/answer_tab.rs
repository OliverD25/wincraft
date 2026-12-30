//! The Inbox with a held question or approval: the chat's row unfolds
//! to the answer controls, and an answer there goes to the hook.

use std::path::PathBuf;

use egui::{Event, Key, Modifiers};

use super::deck::{sample, Deck};
use super::pictures::paint;
use super::screen::Screen;
use crate::core::claude_hold::{self, Reply, Request};
use crate::core::clock;
use crate::core::config::ThemeChoice;
use crate::core::traits::PluginWindow;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::answer::held::{held, Board, End, Handle};
use crate::plugins::fleet::answer::IN_APP_BUTTON;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::window::{DeckWindow, Pick};
use crate::plugins::fleet::Settings;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("wincraft-answer-tab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The deck on the Inbox, with `request` held for chat a2 (which asks).
fn held_deck(dir: &std::path::Path, request: Request) -> Deck {
    claude_hold::write_request(dir, &request).unwrap();
    let shown = held(
        &request,
        ("Chat a2".into(), Some("a2".into())),
        clock::now_ms(),
        120,
        true,
    )
    .expect("held");
    let mut board = Board::new(dir.to_path_buf());
    board.add(shown);
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.answers = Handle::new(board);
    deck.state.news.tab = Tab::Inbox;
    deck
}

fn question(id: &str, multi: bool) -> Request {
    Request {
        id: id.into(),
        session: "cli-a2".into(),
        tool_name: "AskUserQuestion".into(),
        tool_input: serde_json::json!({"questions": [{
            "question": "Which colour?",
            "multiSelect": multi,
            "options": [
                {"label": "Blue", "description": "Calm"},
                {"label": "Red", "description": "Loud"}
            ]
        }]}),
        ..Request::default()
    }
}

fn end(deck: &Deck, id: &str) -> Option<End> {
    deck.state
        .answers
        .lock()
        .unwrap()
        .get(id)
        .and_then(|held| held.end.map(|e| e.0))
}

#[test]
fn the_row_unfolds_to_the_question_and_a_click_answers_it() {
    let dir = scratch("click");
    let mut deck = held_deck(&dir, question("t1", false));
    let painted = deck.settle();
    assert!(painted.has("Chat a2"), "the row stays: {:?}", painted.texts);
    assert!(painted.has("Which colour?"));
    assert!(painted.has("Blue") && painted.has("Red"));
    assert!(
        painted.has("Calm") && painted.has("Loud"),
        "each option's meaning shows under it: {:?}",
        painted.texts
    );
    assert!(painted.at("Calm").y > painted.at("Blue").y);
    assert!(painted.at("Calm").y < painted.at("Red").y);
    assert!(
        painted.has("Goes to the app in 2:00") || painted.has("Goes to the app in 1:5"),
        "{:?}",
        painted.texts
    );
    assert_eq!(painted.has("Answer in the app"), IN_APP_BUTTON);
    assert!(
        painted.at("Which colour?").y > painted.at("Chat a2").y,
        "the controls are under the chat's row"
    );
    deck.click(painted.at("Red"));
    assert_eq!(end(&deck, "t1"), Some(End::Sent));
    assert_eq!(
        claude_hold::take_reply(&dir, "t1").map(|taken| taken.reply),
        Some(Reply::Answers {
            answers: vec![("Which colour?".into(), "Red".into())]
        })
    );
    let painted = deck.settle();
    assert!(!painted.has("Which colour?"), "the row folds again");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ticks_need_send_and_typing_other_keeps_the_list_keys_off() {
    let dir = scratch("ticks");
    let mut deck = held_deck(&dir, question("t2", true));
    let painted = deck.settle();
    deck.click(painted.at("Blue"));
    assert_eq!(end(&deck, "t2"), None, "a tick only ticks");
    let painted = deck.settle();
    deck.click(painted.at("Other: type your own answer"));
    deck.frame(vec![Event::Text("k".into())]);
    deck.settle();
    assert!(deck.state.answer_typing);
    assert!(
        !deck.state.saved.kept.contains_key("a2"),
        "K typed is a word, not Keep"
    );
    let painted = deck.settle();
    deck.click(painted.at("Send"));
    assert_eq!(end(&deck, "t2"), Some(End::Sent));
    assert_eq!(
        claude_hold::take_reply(&dir, "t2").map(|taken| taken.reply),
        Some(Reply::Answers {
            answers: vec![("Which colour?".into(), "Blue, k".into())]
        })
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_risky_approval_asks_allow_anyway_and_answer_in_the_app_passes() {
    let dir = scratch("approve");
    let request = Request {
        id: "p1".into(),
        session: "cli-a2".into(),
        approval: true,
        tool_name: "Bash".into(),
        tool_input: serde_json::json!({"command": "git reset --hard HEAD~3"}),
        ..Request::default()
    };
    let mut deck = held_deck(&dir, request);
    let painted = deck.settle();
    assert!(painted.has("git reset --hard HEAD~3"));
    assert!(painted.has("This command can delete or overwrite things."));
    deck.click(painted.at("Allow once"));
    assert_eq!(end(&deck, "p1"), None, "the first click only asks");
    let painted = deck.settle();
    assert!(painted.has("Allow anyway?"));
    deck.click(painted.at("Allow anyway?"));
    assert_eq!(end(&deck, "p1"), Some(End::Sent));
    assert_eq!(
        claude_hold::take_reply(&dir, "p1").map(|taken| taken.reply),
        Some(Reply::Allow)
    );

    if IN_APP_BUTTON {
        let mut deck = held_deck(&dir, question("t3", false));
        let painted = deck.settle();
        deck.click(painted.at("Answer in the app"));
        assert_eq!(end(&deck, "t3"), Some(End::InApp));
        assert_eq!(
            claude_hold::take_reply(&dir, "t3").map(|taken| taken.reply),
            Some(Reply::PASS)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

/// How many times the host was asked to bring the chat's window forward.
fn brought(deck: &Deck) -> usize {
    std::iter::from_fn(|| deck.bridge.host_rx.try_recv().ok())
        .filter(|request| {
            matches!(
                request,
                HostRequest::Arrange {
                    action: ArrangeAction::Activate(4321),
                    ..
                }
            )
        })
        .count()
}

/// `held_deck` where chat a2 has a window of its own.
fn windowed(dir: &std::path::Path, request: Request) -> Deck {
    let mut deck = held_deck(dir, request);
    let chat = deck.state.chats.iter_mut().find(|chat| chat.id == "a2");
    chat.expect("a2").window = Some(4321.into());
    deck
}

#[test]
fn ctrl_shift_enter_leaves_the_answer_card_alone() {
    if !IN_APP_BUTTON {
        return;
    }
    let dir = scratch("shift-chord");
    let mut deck = windowed(&dir, question("k4", false));
    deck.state.selected = Some(Pick::Chat("a2".into()));
    deck.settle();
    let ctrl_shift = Modifiers {
        shift: true,
        ..CTRL
    };
    deck.key_with(Key::Enter, ctrl_shift);
    assert_eq!(end(&deck, "k4"), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ctrl_enter_on_the_picked_row_answers_in_the_app_once_and_opens_the_chat() {
    if !IN_APP_BUTTON {
        return;
    }
    let dir = scratch("chord");
    let mut deck = windowed(&dir, question("k1", false));
    deck.state.selected = Some(Pick::Chat("a2".into()));
    let painted = deck.settle();
    assert!(painted.has("Ctrl+Enter"), "{:?}", painted.texts);
    brought(&deck);
    deck.key_with(Key::Enter, CTRL);
    assert_eq!(end(&deck, "k1"), Some(End::InApp));
    assert_eq!(
        claude_hold::take_reply(&dir, "k1").map(|taken| taken.reply),
        Some(Reply::PASS)
    );
    assert_eq!(brought(&deck), 1, "opened once, not by the row too");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ctrl_enter_in_the_panel_never_sends_or_picks() {
    if !IN_APP_BUTTON {
        return;
    }
    let dir = scratch("chord-field");
    let mut deck = windowed(&dir, question("k2", true));
    let painted = deck.settle();
    deck.click(painted.at("Blue"));
    let painted = deck.settle();
    deck.click(painted.at("Other: type your own answer"));
    deck.frame(vec![Event::Text("k".into())]);
    deck.settle();
    assert!(deck.state.answer_typing);
    brought(&deck);
    deck.key_with(Key::Enter, CTRL);
    assert_eq!(end(&deck, "k2"), Some(End::InApp), "not sent");
    assert_eq!(
        claude_hold::take_reply(&dir, "k2").map(|taken| taken.reply),
        Some(Reply::PASS)
    );
    assert_eq!(brought(&deck), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_click_on_the_link_opens_the_chat_too_and_another_row_keeps_its_key() {
    if !IN_APP_BUTTON {
        return;
    }
    let dir = scratch("link-opens");
    let mut deck = windowed(&dir, question("k3", false));
    deck.state.selected = Some(Pick::Chat("b1".into()));
    let painted = deck.settle();
    assert!(!painted.has("Ctrl+Enter"), "the key is not for this panel");
    deck.key_with(Key::Enter, CTRL);
    assert_eq!(end(&deck, "k3"), None);
    let painted = deck.settle();
    brought(&deck);
    deck.click(painted.at("Answer in the app"));
    assert_eq!(end(&deck, "k3"), Some(End::InApp));
    assert_eq!(brought(&deck), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The panel with its key: `cargo test panel_pictures -- --ignored`, into
/// `target/shots/card`.
#[test]
#[ignore]
fn panel_pictures() {
    for (mode, name) in [(ThemeChoice::Dark, "dark"), (ThemeChoice::Light, "light")] {
        let dir = scratch(&format!("picture-{name}"));
        let mut deck = held_deck(&dir, question("p9", false));
        deck.screen = Screen::sized(mode, egui::vec2(560.0, 700.0));
        deck.state.selected = Some(Pick::Chat("a2".into()));
        let file = format!("target/shots/card/inbox-panel-{name}.png");
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        paint(&file, 1.0, deck);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_card_names_the_place_the_chat_runs_in() {
    use crate::plugins::fleet::answer::{in_app, place};
    let request = question("place", false);
    let mut held = held(&request, ("Chat a2".into(), None), 1000, 120, true).expect("held");
    assert_eq!(in_app(place(&held)), "Answer in the app");
    held.chat = Some("terminal/abc".into());
    assert_eq!(in_app(place(&held)), "Answer in the terminal");
}

#[test]
fn the_cards_hotkey_shows_what_waits_with_its_first_chat_picked() {
    let shared = std::sync::Arc::new(std::sync::Mutex::new(crate::plugins::fleet::Shared {
        open: true,
        by_hotkey: Some(5),
        waits_wanted: true,
        keep_open: true,
        ..Default::default()
    }));
    let mut at_right = crate::plugins::fleet::window::DeckUi::default();
    at_right.subs.focused = true;
    let state = std::sync::Arc::new(std::sync::Mutex::new(at_right));
    let mut window = DeckWindow::new(shared.clone(), std::sync::Arc::clone(&state));
    window.open();
    {
        let state = state.lock().unwrap();
        assert_eq!(state.news.tab, Tab::Inbox);
        assert!(state.first_wait && state.keyboard);
        assert!(!state.subs.focused, "the list at the right lets go");
    }
    assert!(!shared.lock().unwrap().waits_wanted, "asked for once");

    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.news.tab = Tab::Inbox;
    deck.state.selected = None;
    deck.state.first_wait = true;
    deck.settle();
    let first = deck
        .state
        .waits
        .lines
        .first()
        .expect("a chat waits")
        .clone();
    let picks = crate::plugins::fleet::keys::picks(&[first]);
    assert_eq!(deck.state.selected.as_ref(), picks.first());
    assert!(!deck.state.first_wait, "later the user moves freely");
}
