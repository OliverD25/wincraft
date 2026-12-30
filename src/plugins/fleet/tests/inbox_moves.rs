//! Rows of the Inbox that move: not under the mouse, not while the user types
//! or picks an answer, and never away from a half-written one. And the rows of
//! sub-sessions and of server chats.

use std::path::PathBuf;

use egui::{pos2, Event, Key};

use super::deck::{sample, Deck};
use super::*;
use crate::core::claude_hold::{self, Reply, Request};
use crate::core::clock;
use crate::plugins::fleet::answer::held::{held, Board, Handle};
use crate::plugins::fleet::inbox::{self, Part};
use crate::plugins::fleet::news::collect::{Item, News};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::servers;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

const OTHER: &str = "Other: type your own answer";

fn reply(chat: &str, ago: u64, unseen: bool) -> Item {
    Item {
        key: format!("{chat}@{ago}"),
        chat: chat.to_string(),
        title: format!("Chat {chat}"),
        project: None,
        server: None,
        folder: None,
        window: None,
        at: NOW - ago,
        text: format!("{chat} said it {ago} ago."),
        unseen,
        mark: None,
        status: Mark::Idle(Age::Fresh),
    }
}

fn news(deck: &mut Deck, recent: Vec<Item>) {
    deck.state.news.take(News {
        recent,
        ..News::default()
    });
}

pub(super) fn mark(deck: &mut Deck, id: &str, mark: Mark) {
    let chat = deck.state.chats.iter_mut().find(|chat| chat.id == id);
    chat.expect("a chat of the deck").mark = mark;
    deck.state.built = Some(std::time::Instant::now());
}

/// The Inbox with a question of several answers held for chat a2.
pub(super) fn held_deck(name: &str) -> (Deck, PathBuf) {
    let dir = crate::core::test_folder::make(&format!("wincraft-inbox-{name}"));
    let request = Request {
        id: name.into(),
        session: "cli-a2".into(),
        tool_name: "AskUserQuestion".into(),
        tool_input: serde_json::json!({"questions": [{
            "question": "Which colours?",
            "multiSelect": true,
            "options": [{"label": "Blue"}, {"label": "Red"}]
        }]}),
        ..Request::default()
    };
    claude_hold::write_request(&dir, &request).unwrap();
    let chat = ("Chat a2".to_string(), Some("a2".to_string()));
    let mut board = Board::new(dir.clone());
    board.add(held(&request, chat, clock::now_ms(), 120, true).expect("held"));
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.answers = Handle::new(board);
    deck.state.news.tab = Tab::Inbox;
    deck.state.in_front = true;
    deck.settle();
    (deck, dir)
}

#[test]
fn a_half_written_answer_stays_whole_when_replies_come_and_the_chat_changes() {
    let (mut deck, dir) = held_deck("written");
    let painted = deck.settle();
    deck.click(painted.at("Blue"));
    let painted = deck.settle();
    deck.click(painted.at(OTHER));
    deck.frame(vec![Event::Text("te".into())]);
    let before = deck.settle().at("Which colours?");
    assert!(deck.state.answer_typing);

    // Another chat asks and one replies: both go above or beside this row.
    mark(&mut deck, "h", Mark::NeedsApproval);
    news(
        &mut deck,
        vec![reply("a2", MIN, true), reply("n", MIN, true)],
    );
    for _ in 0..20 {
        deck.frame(Vec::new());
    }
    let painted = deck.settle();
    assert_eq!(painted.at("Which colours?"), before, "rows rest");
    assert!(!painted.has("Chat h"), "it waits its turn");
    assert_eq!(inbox::count(&deck.state), 3, "but it counts at once");
    assert!(deck.state.inbox.late);

    // The chat says it is done, and later that it works: it still is held.
    for now in [Mark::DoneNotSeen, Mark::Working, Mark::Idle(Age::Fresh)] {
        mark(&mut deck, "a2", now);
        deck.frame(vec![Event::Text("a".into())]);
        assert!(deck.settle().has("Which colours?"), "{now:?}");
        assert!(deck.state.answer_typing, "the field keeps the keyboard");
    }

    // The user leaves the field: now the rows move, the answer with its row.
    deck.state.in_front = false;
    let painted = deck.settle();
    assert!(painted.has("Chat h"));
    assert!(painted.at("Which colours?").y > before.y, "it moved down");
    deck.click(painted.at("Send"));
    let sent = claude_hold::take_reply(&dir, "written").map(|taken| taken.reply);
    assert_eq!(
        sent,
        Some(Reply::Answers {
            answers: vec![("Which colours?".into(), "Blue, teaaa".into())]
        })
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The same, with the keyboard in the field for an own answer.
pub(super) fn typing_deck(name: &str) -> (Deck, PathBuf) {
    let (mut deck, dir) = held_deck(name);
    let painted = deck.settle();
    deck.click(painted.at(OTHER));
    deck.settle();
    assert!(deck.state.answer_typing);
    (deck, dir)
}

/// Holds one more question, for this chat.
fn ask_too(deck: &Deck, id: &str, chat: Option<&str>) {
    let request = Request {
        id: id.into(),
        session: format!("cli-{id}"),
        tool_name: "AskUserQuestion".into(),
        tool_input: serde_json::json!({"questions": [{
            "question": "Which way?",
            "options": [{"label": "Left"}, {"label": "Right"}]
        }]}),
        ..Request::default()
    };
    let chat = (format!("Asker {id}"), chat.map(str::to_string));
    let held = held(&request, chat, clock::now_ms(), 120, true).expect("held");
    deck.state.answers.lock().unwrap().add(held);
}

#[test]
fn a_second_question_does_not_push_the_one_in_use_down() {
    // Of a chat that has no row yet, of one whose row is above, and of one
    // Fleet does not list.
    for (at, chat) in [Some("h"), Some("n"), None].into_iter().enumerate() {
        let (mut deck, dir) = held_deck(&format!("second{at}"));
        if chat == Some("n") {
            mark(&mut deck, "n", Mark::NeedsApproval);
        }
        for _ in 0..8 {
            deck.frame(Vec::new());
        }
        let painted = deck.settle();
        deck.click(painted.at(OTHER));
        deck.frame(vec![Event::Text("te".into())]);
        let before = deck.settle().at("Which colours?");
        assert!(deck.state.answer_typing);
        ask_too(&deck, "two", chat);
        for _ in 0..20 {
            deck.frame(Vec::new());
        }
        let painted = deck.settle();
        assert_eq!(painted.at("Which colours?"), before, "{chat:?}");
        assert!(!painted.has("Which way?"), "{chat:?}: it waits");
        assert!(deck.state.inbox.late);
        deck.state.in_front = false;
        let painted = deck.settle();
        let ways = painted.texts.iter().filter(|text| *text == "Which way?");
        assert_eq!(ways.count(), 1, "{chat:?}: then it shows once");
        assert!(!deck.state.inbox.late);
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn a_tick_is_kept_when_the_row_moves() {
    let (mut deck, dir) = held_deck("tick");
    let painted = deck.settle();
    deck.click(painted.at("Red"));
    deck.state.in_front = false;
    mark(&mut deck, "h", Mark::NeedsApproval);
    mark(&mut deck, "n", Mark::DoneNotSeen);
    for _ in 0..8 {
        deck.frame(Vec::new());
    }
    let painted = deck.settle();
    assert!(painted.has("Chat h") && painted.has("Chat n"));
    deck.click(painted.at("Send"));
    let sent = claude_hold::take_reply(&dir, "tick").map(|taken| taken.reply);
    assert_eq!(
        sent,
        Some(Reply::Answers {
            answers: vec![("Which colours?".into(), "Red".into())]
        })
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_held_question_shows_with_its_part_folded_no_more_than_the_part() {
    let (mut deck, dir) = held_deck("folded");
    let painted = deck.settle();
    deck.click(painted.at(Part::Asks.name()));
    assert!(!deck.settle().has("Which colours?"));
    deck.key(Key::Enter);
    assert!(deck.settle().has("Which colours?"), "and it comes back");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn no_row_moves_right_after_a_click() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.news.tab = Tab::Inbox;
    news(&mut deck, vec![reply("n", MIN, true)]);
    let painted = deck.settle();
    deck.click(painted.at("Chat n"));
    news(&mut deck, vec![reply("b1", 1, true), reply("n", MIN, true)]);
    let still = deck.frame(Vec::new());
    assert!(!still.has("Chat b1") && still.at("Chat n") == painted.at("Chat n"));
    for _ in 0..8 {
        deck.frame(Vec::new());
    }
    let painted = deck.settle();
    assert!(
        painted.at("Chat b1").y < painted.at("Chat n").y,
        "then it does"
    );
}

#[test]
fn a_chat_taken_out_comes_back_with_a_newer_reply() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.news.tab = Tab::Inbox;
    let turned = &mut deck.state.saved.inbox_turned;
    turned.insert(Part::Older.key().to_string());
    let read = |deck: &mut Deck, ago| {
        news(
            deck,
            vec![reply("n", ago, false), reply("h", 9 * MIN, false)],
        )
    };
    read(&mut deck, 5 * MIN);
    deck.settle();
    deck.state.selected = Some(Pick::Chat("n".into()));
    deck.settle();
    deck.key(Key::Delete);
    let painted = deck.settle();
    assert!(!painted.has("Chat n") && painted.has("Chat h"));
    assert_eq!(deck.state.selected, Some(Pick::Chat("h".into())));
    read(&mut deck, 5 * MIN);
    assert!(!deck.settle().has("Chat n"), "the same replies read again");
    read(&mut deck, 4 * MIN);
    assert!(deck.settle().has("Chat n"));
}

#[test]
fn a_sub_session_is_named_after_its_main_chat() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.news.tab = Tab::Inbox;
    mark(&mut deck, "f", Mark::AsksYou);
    let painted = deck.settle();
    let main = painted.at("Chat a1");
    let own = painted.at("\u{203a} Side work");
    assert!((main.y - own.y).abs() < 1.0 && main.x < own.x);
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
}

#[test]
fn a_server_chat_stands_among_the_others_and_its_replies_unfold() {
    let mut deck = Deck::new(sample(), Settings::default());
    let mut far = chat("far", Some("/home/me/shop"), 1);
    far.mark = Mark::AsksYou;
    let mut old = chat("far2", Some("/home/me/shop"), 1);
    old.since = Some(NOW - 9 * MIN);
    deck.state.servers = servers::Deck::answered("rdeinbox", vec![far, old]);
    deck.state.news.tab = Tab::Inbox;
    let on_server = |item: Item| Item {
        server: Some("rdeinbox".into()),
        ..item
    };
    news(
        &mut deck,
        vec![
            on_server(reply("far2", MIN, true)),
            reply("n", 2 * MIN, true),
        ],
    );
    let painted = deck.settle();
    assert_eq!(inbox::count(&deck.state), 4);
    let order = ["Chat a2", "Chat far", "Chat far2", "Chat n"].map(|name| painted.at(name).y);
    assert!(order.is_sorted(), "{order:?}");
    deck.state.selected = Some(Pick::Chat("far2".into()));
    deck.settle();
    deck.key(Key::Space);
    assert_eq!(inbox::count(&deck.state), 3);
    let painted = deck.settle();
    assert!(painted.has("Open the chat"));
    assert!(painted.at("Chat n").y > painted.at("Open the chat").y);
    deck.rest(pos2(5.0, 5.0), 1);
}

#[test]
fn a_chat_of_codex_stands_in_the_same_parts_with_the_same_keys() {
    let run = |agent: &str| {
        let id = |id: &str| deck_engine::chats::ChatId::new(agent, id);
        let mut chats = sample();
        chats.retain(|chat| chat.id == "b1" || chat.id == "a2");
        for chat in &mut chats {
            chat.id = id(chat.id.key());
        }
        let mut deck = Deck::new(chats, Settings::default());
        deck.state.news.tab = Tab::Inbox;
        news(&mut deck, vec![reply(id("b1").as_ref(), MIN, true)]);
        let mut texts = deck.settle().texts;
        let mut seen = vec![inbox::count(&deck.state)];
        deck.key(Key::End);
        deck.key(Key::ArrowUp);
        deck.key(Key::ArrowDown);
        deck.key(Key::Space);
        seen.push(inbox::count(&deck.state));
        texts.extend(deck.settle().texts);
        texts
            .retain(|text| text.starts_with("Chat ") || Part::ALL.iter().any(|p| p.name() == text));
        (seen, texts)
    };
    let claude = run("claude");
    assert_eq!(claude.0, [2, 1]);
    assert_eq!(claude, run("codex"));
}

#[test]
fn a_list_file_from_before_the_inbox_loads_with_the_parts_as_drawn() {
    let kept = serde_json::to_value(Saved::default()).unwrap();
    assert!(
        kept.get("inbox_turned").is_none(),
        "nothing new in the file"
    );
    let mut saved: Saved = serde_json::from_value(kept).unwrap();
    let folded = |saved: &Saved| Part::ALL.map(|part| part.is_folded(&saved.inbox_turned));
    assert_eq!(folded(&saved), [false, false, true]);
    saved.inbox_turned.insert(Part::Asks.key().to_string());
    let again = serde_json::to_string(&saved).unwrap();
    assert_eq!(
        folded(&serde_json::from_str(&again).unwrap()),
        [true, false, true]
    );
}
