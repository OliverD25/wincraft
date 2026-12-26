//! The card's rules without a screen: which statuses show, once per
//! question, quiet, the newest wins, the "more" words, closing, and the
//! palette command's choice.

use std::collections::BTreeSet;

use super::*;
use crate::core::claude_hold;
use crate::core::claude_sessions::Age;
use crate::core::config::ThemeName;
use crate::plugins::fleet::model::{stand_in, Archived};

const START: u64 = 1_000_000;
const LATER: u64 = START + 20_000;

fn chat(id: &str, mark: Mark, since: u64, window: Option<isize>) -> Chat {
    Chat {
        title: format!("Chat {id}"),
        mark,
        since: Some(since),
        window: window.map(Into::into),
        text: Some(format!("line of {id}")),
        full: Some(format!("full question of {id}")),
        ..stand_in(&Archived::new(), id, None, 1)
    }
}

fn waiting(chats: &[Chat]) -> Vec<Waiting> {
    collect(chats, &[], &BTreeSet::new())
}

fn look(now: u64) -> Look<'static> {
    Look {
        on: true,
        now,
        front: 0,
        home: None,
        hover: false,
        hushed: &[],
    }
}

/// Rules that started watching at `START`.
fn rules() -> Rules {
    let mut rules = Rules::default();
    assert_eq!(rules.step(&[], &look(START), || false), Step::Nothing);
    rules
}

fn loud() -> bool {
    false
}

#[test]
fn only_asks_you_and_needs_approval_wait() {
    let marks = [
        Mark::AsksYou,
        Mark::NeedsApproval,
        Mark::Working,
        Mark::DoneNotSeen,
        Mark::Idle(Age::Fresh),
        Mark::Stopped,
        Mark::Failed,
        Mark::Unknown,
        Mark::WaitsOnServer,
        Mark::Background,
    ];
    let chats: Vec<Chat> = marks
        .iter()
        .enumerate()
        .map(|(at, mark)| chat(&format!("c{at}"), *mark, LATER, None))
        .collect();
    let found = waiting(&chats);
    assert_eq!(found.len(), 2);
    assert!(!found[0].approval && found[1].approval);
    assert_eq!(found[0].headline(), "Chat c0 asks you");
    assert_eq!(found[1].headline(), "Chat c1 needs your approval");
    assert_eq!(
        found[0].text.as_deref(),
        Some("full question of c0"),
        "the whole question"
    );
    assert_eq!(
        found[1].text.as_deref(),
        Some("line of c1"),
        "the command to approve"
    );
}

#[test]
fn server_chats_count_and_hidden_ones_do_not() {
    let mut first = chat("s1", Mark::AsksYou, LATER, None);
    first.folder = Some("/home/me/app".into());
    let view = HostView {
        chats: vec![
            first,
            chat("s2", Mark::AsksYou, LATER, None),
            chat("s3", Mark::Working, LATER, None),
        ],
        ..HostView::default()
    };
    let hidden: BTreeSet<String> = ["s2".to_string()].into();
    let found = collect(&[], &[("home2".to_string(), view)], &hidden);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].way,
        Way::Server {
            server: "home2".into(),
            folder: Some("/home/me/app".into())
        }
    );
}

#[test]
fn a_new_wait_shows_once_per_question() {
    let mut rules = rules();
    let asks = waiting(&[chat("a", Mark::AsksYou, LATER, None)]);
    let shown = rules.step(&asks, &look(LATER), loud);
    assert!(matches!(&shown, Step::Show(wait, 0) if wait.id == "a"));
    rules.closed();
    assert_eq!(rules.step(&asks, &look(LATER + 1000), loud), Step::Nothing);
    // A new question in the same chat starts a new wait.
    let again = waiting(&[chat("a", Mark::AsksYou, LATER + 5000, None)]);
    assert!(matches!(
        rules.step(&again, &look(LATER + 6000), loud),
        Step::Show(..)
    ));
}

#[test]
fn no_card_while_the_chat_is_in_front_quiet_off_or_settling() {
    let mut rules = rules();
    let asks = waiting(&[chat("a", Mark::AsksYou, LATER, Some(77))]);
    let mut front = look(LATER);
    front.front = 77;
    assert_eq!(rules.step(&asks, &front, loud), Step::Nothing);
    assert_eq!(
        rules.step(&asks, &look(LATER + 1000), loud),
        Step::Nothing,
        "handled"
    );

    let mut rules = self::rules();
    let main = waiting(&[chat("b", Mark::NeedsApproval, LATER, None)]);
    let mut home = look(LATER);
    home.front = 5;
    home.home = Some((5, "b"));
    assert_eq!(
        rules.step(&main, &home, loud),
        Step::Nothing,
        "the main window shows it"
    );

    let mut rules = self::rules();
    assert_eq!(
        rules.step(&asks, &look(LATER), || true),
        Step::Nothing,
        "Do not disturb"
    );
    assert_eq!(rules.step(&asks, &look(LATER + 1000), loud), Step::Nothing);

    let mut rules = self::rules();
    let mut off = look(LATER);
    off.on = false;
    assert_eq!(
        rules.step(&asks, &off, loud),
        Step::Nothing,
        "the setting is off"
    );

    let mut rules = self::rules();
    let soon = waiting(&[chat("c", Mark::AsksYou, START + 2000, None)]);
    assert_eq!(
        rules.step(&soon, &look(START + 3000), loud),
        Step::Nothing,
        "settling"
    );
    let old = waiting(&[chat("d", Mark::AsksYou, START - 60_000, None)]);
    assert_eq!(
        rules.step(&old, &look(LATER), loud),
        Step::Nothing,
        "began before the watch"
    );
}

#[test]
fn the_quiet_check_runs_only_when_a_card_could_show() {
    let mut rules = rules();
    let asked = std::cell::Cell::new(0);
    let quiet = || {
        asked.set(asked.get() + 1);
        false
    };
    rules.step(&[], &look(LATER), quiet);
    assert_eq!(asked.get(), 0);
}

#[test]
fn the_newest_wait_wins_and_the_others_are_counted() {
    let mut rules = rules();
    let two = waiting(&[
        chat("old", Mark::AsksYou, LATER, None),
        chat("new", Mark::NeedsApproval, LATER + 100, None),
    ]);
    let step = rules.step(&two, &look(LATER + 200), loud);
    assert!(matches!(&step, Step::Show(wait, 1) if wait.id == "new"));
    assert_eq!(rules.first_other(&two).map(|w| w.id.as_str()), Some("old"));
    let three = waiting(&[
        chat("old", Mark::AsksYou, LATER, None),
        chat("new", Mark::NeedsApproval, LATER + 100, None),
        chat("x", Mark::Idle(Age::Fresh), LATER, None),
    ]);
    assert_eq!(rules.step(&three, &look(LATER + 300), loud), Step::Nothing);
    let one = waiting(&[chat("new", Mark::NeedsApproval, LATER + 100, None)]);
    assert_eq!(rules.step(&one, &look(LATER + 400), loud), Step::More(0));
    assert_eq!(more_text(0), None);
    assert_eq!(more_text(1).as_deref(), Some("1 more chat needs you"));
    assert_eq!(more_text(3).as_deref(), Some("3 more chats need you"));
    assert_eq!(newest(&two).map(|w| w.id.as_str()), Some("new"));
    assert_eq!(newest(&[]), None);
}

#[test]
fn the_card_closes_when_the_chat_no_longer_waits_or_comes_to_the_front() {
    let mut rules = rules();
    let asks = waiting(&[chat("a", Mark::AsksYou, LATER, Some(9))]);
    assert!(matches!(
        rules.step(&asks, &look(LATER), loud),
        Step::Show(..)
    ));
    let mut hover = look(LATER + 500);
    hover.hover = true;
    assert_eq!(
        rules.step(&[], &hover, loud),
        Step::Nothing,
        "not under the mouse"
    );
    assert_eq!(rules.step(&[], &look(LATER + 1000), loud), Step::Close);
    assert!(rules.shown().is_none());

    let mut rules = self::rules();
    assert!(matches!(
        rules.step(&asks, &look(LATER), loud),
        Step::Show(..)
    ));
    let mut front = look(LATER + 1000);
    front.front = 9;
    assert_eq!(rules.step(&asks, &front, loud), Step::Close);

    let mut rules = self::rules();
    assert!(matches!(
        rules.step(&asks, &look(LATER), loud),
        Step::Show(..)
    ));
    let mut off = look(LATER + 1000);
    off.on = false;
    assert_eq!(
        rules.step(&asks, &off, loud),
        Step::Close,
        "the setting went off"
    );
}

#[test]
fn the_command_opens_the_newest_wait_which_then_shows_no_card() {
    let mut rules = rules();
    let asks = waiting(&[
        chat("a", Mark::AsksYou, LATER, None),
        chat("b", Mark::AsksYou, LATER + 10, None),
    ]);
    let mut opened = None;
    let mut said = None;
    run_command(
        &mut rules,
        &asks,
        |w| opened = Some(w.id.clone()),
        |t| said = Some(t.to_string()),
    );
    assert_eq!((opened.as_deref(), said), (Some("b"), None));
    let only_a = rules.step(&asks, &look(LATER + 20), loud);
    assert!(
        matches!(&only_a, Step::Show(wait, 1) if wait.id == "a"),
        "{only_a:?}"
    );

    let mut opened = None;
    let mut said = None;
    run_command(
        &mut rules,
        &[],
        |w| opened = Some(w.id.clone()),
        |t| said = Some(t.to_string()),
    );
    assert_eq!(opened, None);
    assert_eq!(said.as_deref(), Some("Fleet: no chat needs you now."));
}

#[test]
fn the_card_has_the_design_words_and_draws_its_marks() {
    let asks = &waiting(&[chat("a", Mark::AsksYou, LATER, None)])[0];
    let made = card(asks, 2, "Win+Alt+Z");
    assert_eq!(made.keys.as_deref(), Some("Win+Alt+Z"));
    assert_eq!(made.app, "WinCraft Chats");
    assert_eq!(made.button, "Open");
    assert_eq!(made.title, "Chat a asks you");
    assert_eq!(made.link.as_deref(), Some("2 more chats need you"));
    assert_eq!(card(asks, 0, "").link, None);
    assert_eq!(card(asks, 0, "").keys, None, "no hotkey set");
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    for paint in [asks_mark as MarkFn, approval_mark as MarkFn] {
        let mut canvas = Canvas::new(28, 28);
        paint(&mut canvas, Area::new(0.0, 0.0, 28.0, 28.0), &tokens);
        let painted = (0..28).any(|x| (0..28).any(|y| canvas.pixel(x, y) != 0));
        assert!(painted);
    }
    assert_eq!(command().label, COMMAND);
    assert_eq!(hotkey().label, COMMAND);
    assert_eq!(hotkey().default, Hotkey::NONE);
}

type MarkFn = fn(&mut Canvas, Area, &Tokens);

#[test]
fn a_closed_card_stays_closed_when_the_wait_comes_from_a_hook() {
    // The wait's time once moved by 1 ms between looks, so each look
    // showed the card again.
    let mut attention = crate::core::attention::Attention::default();
    attention.session_wait("a", crate::core::claude_waits::Ask::Question);
    let now = crate::core::claude_sessions::now_ms();
    let look = |at: u64| look(now + at);
    let mut rules = Rules::default();
    rules.step(&[], &self::look(now - 60_000), loud);
    let read = || {
        let (since, _) = attention.session_waiting("a").expect("waits");
        waiting(&[chat("a", Mark::AsksYou, since, None)])
    };
    assert!(matches!(
        rules.step(&read(), &look(0), loud),
        Step::Show(..)
    ));
    rules.closed();
    for at in 1..200 {
        std::thread::sleep(std::time::Duration::from_micros(700));
        assert_eq!(rules.step(&read(), &look(at), loud), Step::Nothing, "{at}");
    }
}

#[test]
fn a_question_sent_to_the_app_gets_no_card_after_the_hush() {
    let mut rules = rules();
    let hushed = ["a".to_string()];
    let asks = waiting(&[chat("a", Mark::AsksYou, LATER, None)]);
    rules.passed("a", LATER + 15_000);
    let mut quiet = look(LATER + 1_000);
    quiet.hushed = &hushed;
    assert_eq!(rules.step(&asks, &quiet, loud), Step::Nothing);
    let after = look(LATER + 16_000);
    assert_eq!(rules.step(&asks, &after, loud), Step::Nothing);

    let next = waiting(&[chat("a", Mark::AsksYou, LATER + 20_000, None)]);
    assert!(
        matches!(
            rules.step(&next, &look(LATER + 20_000), loud),
            Step::Show(..)
        ),
        "a new question in the same chat"
    );
}

#[test]
fn an_answered_chat_is_hushed_and_not_counted() {
    let mut rules = rules();
    let hushed = ["a".to_string()];
    let asks = waiting(&[
        chat("a", Mark::AsksYou, LATER, None),
        chat("b", Mark::AsksYou, LATER, None),
    ]);
    let mut quiet = look(LATER + 1_000);
    quiet.hushed = &hushed;
    let step = rules.step(&asks, &quiet, loud);
    assert!(
        matches!(&step, Step::Show(wait, 0) if wait.id == "b"),
        "{step:?}"
    );
}

/// The list is read every few seconds: it shows a chat as waiting for a
/// while after the answer.
#[test]
fn an_old_list_brings_no_card_for_an_answered_question() {
    let session = "0a1b-old-list";
    let asked = crate::core::clock::now_ms();
    let mut state = crate::plugins::fleet::window::DeckUi::default();
    state.chats = vec![
        chat(session, Mark::AsksYou, asked, None),
        chat("b", Mark::AsksYou, asked, None),
    ];
    let ids = || -> Vec<String> {
        let waiting = side::waiting_now(&state);
        waiting.into_iter().map(|wait| wait.id).collect()
    };
    assert_eq!(ids(), [session, "b"]);
    claude_hold::desk().note_answered(session, asked - 1);
    assert_eq!(ids(), [session, "b"], "the answer to the question before");
    claude_hold::desk().note_answered(session, asked + 1);
    assert_eq!(ids(), ["b"]);
}

/// Off, or stepped back for the list that is off in WinCraft: the hook that
/// asks hears 0 seconds, so the question goes to its chat at once.
#[test]
fn a_deck_that_stopped_holds_no_question() {
    let mut fleet = crate::plugins::fleet::Fleet::new();
    fleet.answer_policy(true);
    assert!(claude_hold::desk().hold() > 0);
    fleet.notice_stop();
    assert_eq!(claude_hold::desk().hold(), 0);
    let asked = claude_hold::agree(0, claude_hold::Front::Other, false, true, false);
    assert_eq!((asked, claude_hold::reply_code(asked)), (0, 1), "no hold");
}

#[test]
fn the_user_hears_which_app_to_update_for_lost_answers() {
    let words = held_side::lost_words(2, "WinCraft");
    assert_eq!(words, "The chat may ask again for the 2 answers you gave on the card. WinCraft passes them on, and it is an older version. Update WinCraft.");
    assert!(held_side::lost_words(1, "Fleet").contains("for the answer you gave"));
}
