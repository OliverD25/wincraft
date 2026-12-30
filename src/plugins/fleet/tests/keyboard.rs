//! The keyboard (stage 4): the row the hotkey selects, the digit keys, and the
//! tray count's words.

use super::*;
use crate::core::quick_pins;
use crate::plugins::fleet::keys::quick_chat;
use crate::plugins::fleet::select::*;
use crate::plugins::fleet::window::Pick;

fn waiting(id: &str, mark: Mark, since_min: u64) -> Chat {
    Chat {
        mark,
        since: Some(NOW - since_min * MIN),
        ..chat(id, Some(r"E:\code\WinCraft"), since_min)
    }
}

#[test]
fn the_hotkey_selects_the_chat_that_waits_longest() {
    let chats = vec![
        chat("idle", Some(r"E:\code\WinCraft"), 1),
        waiting("asks", Mark::AsksYou, 9),
        waiting("approve", Mark::NeedsApproval, 4),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        open_pick(&got, None),
        Some(Pick::Chat("asks".into())),
        "the one waiting 9 minutes beats the one waiting 4"
    );

    let same = vec![
        waiting("asks", Mark::AsksYou, 5),
        waiting("approve", Mark::NeedsApproval, 5),
    ];
    let got = lines(&same, &Archived::new(), &View::default(), NOW);
    assert_eq!(
        open_pick(&got, None),
        Some(Pick::Chat("approve".into())),
        "at the same time, approval comes first"
    );
}

#[test]
fn with_nothing_waiting_the_row_used_last_stays_selected() {
    let chats = vec![
        chat("a", Some(r"E:\code\WinCraft"), 1),
        chat("b", Some(r"E:\code\WinCraft"), 2),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    let last = Pick::Chat("b".into());
    assert_eq!(open_pick(&got, Some(&last)), Some(last));
    let gone = Pick::Chat("gone".into());
    assert_eq!(
        open_pick(&got, Some(&gone)),
        Some(Pick::Chat("a".into())),
        "a row no longer shown gives way to the first chat"
    );
    assert_eq!(open_pick(&[], None), None);
}

fn pin(slot: usize, session: &str) -> quick_pins::Held {
    quick_pins::Held {
        slot,
        name: session.into(),
        session: Some(session.into()),
        window: None,
    }
}

#[test]
fn a_digit_picks_the_chat_that_holds_that_quick_access_number() {
    let shown = [
        Pick::Chat("fav".into()),
        Pick::Chat("hand".into()),
        Pick::Chat("tenth".into()),
        Pick::Group("g".into()),
    ];
    // Slot 0 is number 1 (a favorite), slot 4 is 5 (given by hand), slot 9
    // is 0; slot 10 is the letter A, which no digit reaches.
    let held = [
        pin(0, "fav"),
        pin(4, "hand"),
        pin(9, "tenth"),
        pin(10, "fav"),
        pin(6, "hidden"),
    ];
    assert_eq!(quick_chat(1, &held, &shown), Some(Pick::Chat("fav".into())));
    assert_eq!(
        quick_chat(5, &held, &shown),
        Some(Pick::Chat("hand".into()))
    );
    assert_eq!(
        quick_chat(0, &held, &shown),
        Some(Pick::Chat("tenth".into()))
    );
    assert_eq!(quick_chat(2, &held, &shown), None, "no chat holds 2");
    assert_eq!(
        quick_chat(7, &held, &shown),
        None,
        "its chat is not shown (hidden or in a folded group)"
    );
    assert_eq!(quick_chat(3, &[], &shown), None, "QuickJump holds nothing");
    let pin = quick_pins::Held {
        session: None,
        ..pin(1, "a window pin")
    };
    assert_eq!(quick_chat(2, &[pin], &shown), None, "a pin that is no chat");
}

#[test]
fn the_tray_count_names_wincraft_and_counts_the_inbox() {
    let mut open = waiting("approve", Mark::NeedsApproval, 3);
    open.window = Some(7.into());
    let chats = vec![
        open,
        waiting("asks", Mark::AsksYou, 2),
        waiting("works", Mark::Working, 1),
        waiting("done", Mark::DoneNotSeen, 1),
    ];
    assert_eq!(waiting_ids(&chats), ["approve", "asks"]);
    let count = |only_open| {
        let settings = crate::plugins::fleet::Settings {
            only_open,
            ..Default::default()
        };
        let deck = super::deck::Deck::new(chats.clone(), settings);
        crate::plugins::fleet::inbox::count(&deck.state)
    };
    assert_eq!(count(false), 3, "a finished chat has a new reply");
    assert_eq!(
        count(true),
        3,
        "a waiting chat is listed with Only open windows too, window or not"
    );
    assert_eq!(
        super::super::inbox::tray_tip(true, 3).as_deref(),
        Some("WinCraft \u{2014} 3 chats in the Inbox")
    );
    assert_eq!(
        super::super::inbox::tray_tip(true, 1).as_deref(),
        Some("WinCraft \u{2014} 1 chat in the Inbox")
    );
    assert_eq!(
        super::super::inbox::tray_tip(true, 0),
        None,
        "no count, the plain tooltip"
    );
    assert_eq!(
        super::super::inbox::tray_tip(false, 3),
        None,
        "the setting is off"
    );
}

#[test]
fn a_chat_that_starts_waiting_is_new_once() {
    let before = vec!["a".to_string()];
    assert!(!new_wait(&before, &before));
    assert!(
        !new_wait(&before, &[]),
        "a chat that stopped waiting is not new"
    );
    assert!(new_wait(&before, &["a".to_string(), "b".to_string()]));
}

#[test]
fn a_waiting_chat_out_of_sight_is_picked_by_the_line_that_holds_it() {
    let mut chats = vec![
        chat("rust", Some(r"E:\code\WinCraft"), 1),
        fork("design", "rust", 20),
        waiting("seen", Mark::AsksYou, 2),
    ];
    chats[1].mark = Mark::NeedsApproval;
    chats[1].since = Some(NOW - 9 * MIN);
    let view = View {
        saved: folded_chat("rust"),
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        open_pick(&got, None),
        Some(Pick::Chat("rust".into())),
        "the folded chat holds the fork that waits longest"
    );

    let mut gone_waits = vec![fork("deck", "gone", 30), waiting("seen", Mark::AsksYou, 2)];
    gone_waits[0].mark = Mark::AsksYou;
    gone_waits[0].since = Some(NOW - 9 * MIN);
    let view = View {
        saved: folded_chat("gone"),
        ..View::default()
    };
    let got = lines(&gone_waits, &Archived::new(), &view, NOW);
    assert_eq!(open_pick(&got, None), Some(Pick::Chat("gone".into())));

    let mut chats = vec![
        waiting("far", Mark::NeedsApproval, 9),
        waiting("near", Mark::AsksYou, 2),
    ];
    chats[0].folder = Some(r"E:\NewsHQ".into());
    let mut saved = grouped(&chats);
    for group in &mut saved.groups {
        group.folded = group.name == "NewsHQ";
    }
    let view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    let Some(Pick::Group(key)) = open_pick(&got, None) else {
        panic!("the folded group that holds the longest wait");
    };
    assert!(got
        .iter()
        .any(|line| matches!(line, Line::Group(g) if g.key == key && g.name == "NewsHQ")));
}

#[test]
fn the_chat_whose_window_is_in_front_is_the_marked_row() {
    let chats = vec![
        Chat {
            window: Some(0x10.into()),
            ..chat("one", Some(r"E:\code\WinCraft"), 1)
        },
        Chat {
            window: Some(0x20.into()),
            ..chat("two", Some(r"E:\code\WinCraft"), 2)
        },
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    assert_eq!(front_pick(&got, 0x20, None), Some(Pick::Chat("two".into())));
    assert_eq!(
        front_pick(&got, 0x99, None),
        None,
        "another app in front changes nothing"
    );
}

/// The bug of 0.20.135: QuickJump opened a chat by its link in the Claude
/// app's main window, and the cursor stayed where it was. That window is
/// titled "Claude Home" whatever chat it shows, so no chat claims it.
#[test]
fn the_main_window_marks_the_chat_a_link_showed_there() {
    let chats = vec![
        Chat {
            window: Some(0x10.into()),
            ..chat("popped", Some(r"E:\code\WinCraft"), 1)
        },
        chat("local_a", Some(r"E:\code\WinCraft"), 2),
        chat("local_b", Some(r"E:\code\WinCraft"), 3),
    ];
    let got = lines(&chats, &Archived::new(), &View::default(), NOW);
    let home = 0x50;
    assert_eq!(
        front_pick(&got, home, Some((home, "local_b"))),
        Some(Pick::Chat("local_b".into()))
    );
    assert_eq!(
        front_pick(&got, home, Some((home, "local_a"))),
        Some(Pick::Chat("local_a".into())),
        "the same window in front with another chat moves the cursor"
    );
    assert_eq!(
        front_pick(&got, 0x10, Some((home, "local_a"))),
        Some(Pick::Chat("popped".into())),
        "a chat's own window still wins when it is in front"
    );
    assert_eq!(
        front_pick(&got, 0x99, Some((home, "local_a"))),
        None,
        "QuickJump's list in front for a moment changes nothing"
    );
    assert_eq!(
        front_pick(&got, 0, Some((0, "local_a"))),
        None,
        "the main window not found yet matches nothing"
    );
}

#[test]
fn ctrl_w_alone_hides_the_window() {
    use crate::plugins::fleet::keys::hide_pressed;
    use egui::{Event, Key, Modifiers};
    let press = |key, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    assert!(hide_pressed(&[press(Key::W, Modifiers::COMMAND)]));
    assert!(!hide_pressed(&[press(Key::W, Modifiers::NONE)]));
    assert!(!hide_pressed(&[press(
        Key::W,
        Modifiers::COMMAND | Modifiers::SHIFT
    )]));
    assert!(!hide_pressed(&[press(Key::Q, Modifiers::COMMAND)]));
    let released = Event::Key {
        key: Key::W,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    assert!(!hide_pressed(&[released]));
}

#[test]
fn the_digits_wait_for_the_keyboard_to_reach_a_window_the_hotkey_opened() {
    use std::time::Duration;

    use crate::plugins::fleet::window::keeps_keyboard;

    // Opened by the hotkey: the keyboard comes a frame later.
    assert!(keeps_keyboard(
        false,
        false,
        Some(Duration::from_millis(30))
    ));
    assert!(keeps_keyboard(false, true, None));
    // It never came, or the window lost it, or the user clicked.
    assert!(!keeps_keyboard(false, false, Some(Duration::from_secs(2))));
    assert!(!keeps_keyboard(false, false, None));
    assert!(!keeps_keyboard(true, true, None));
}
