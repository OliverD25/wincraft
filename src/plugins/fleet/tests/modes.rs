//! Mini mode's column and the fade (stage 4).

use std::time::{Duration, Instant};

use super::*;
use crate::plugins::fleet::fade::{self, Fade};
use crate::plugins::fleet::mini::{self, Item};
use crate::plugins::fleet::tests::deck::{sample, Deck};
use crate::plugins::fleet::Settings;

#[test]
fn the_column_has_one_mark_per_chat_and_a_line_between_groups() {
    let chats = vec![
        chat("n", None, 1),
        chat("a1", Some(r"E:\a\Alpha"), 2),
        chat("a2", Some(r"E:\a\Alpha"), 3),
        fork("f", "a1", 4),
        cold("old", Some(r"E:\a\Alpha"), 5),
    ];
    let mut chats = chats;
    chats[3].folder = Some(r"E:\a\Alpha".into());
    let view = View {
        saved: grouped(&chats),
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    let items = mini::items(&got);
    let names: Vec<String> = items
        .iter()
        .map(|item| match item {
            Item::Chat(at) => match &got[*at] {
                Line::Chat(c) => c.chat.id.to_string(),
                _ => "?".into(),
            },
            Item::Group(_) => "G".into(),
            Item::Gap => "|".into(),
        })
        .collect();
    assert_eq!(
        names,
        ["a1", "f", "a2", "old", "|", "n"],
        "a fork keeps its place"
    );

    let tops = mini::tops(&items);
    assert_eq!(tops[0], 6.0);
    let line = 6.0 + (14.0 + 6.0) * 4.0;
    assert_eq!(tops[4], line, "the line sits one gap below a mark");
    assert_eq!(tops[5], tops[4] + 1.0 + 6.0);
    let size = mini::size(&items, false);
    assert_eq!(size.x, 30.0, "as wide as the design's column");
    assert_eq!(size.y, mini::TOP + 6.0 * 2.0 + 14.0 * 5.0 + 1.0 + 6.0 * 5.0);
}

#[test]
fn a_folded_group_shows_one_mark_in_the_column() {
    let chats = vec![
        chat("a1", Some(r"E:\a\Alpha"), 1),
        chat("b1", Some(r"E:\b\Beta"), 2),
    ];
    let mut saved = grouped(&chats);
    let open = View {
        saved: saved.clone(),
        ..View::default()
    };
    let first = lines(&chats, &Archived::new(), &open, NOW);
    saved.groups[0].folded = true;
    let view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    let items = mini::items(&got);
    assert!(matches!(items[0], Item::Group(_)));
    assert_eq!(items[1], Item::Gap);
    assert!(matches!(items[2], Item::Chat(_)));
    assert_eq!(mini::items(&first).len(), 3);
    assert!(mini::items(&[]).is_empty());
}

fn seen(mouse_in: bool) -> fade::Seen {
    fade::Seen {
        on: true,
        mouse_in,
        focused: false,
        new_wait: false,
        menu_open: false,
    }
}

#[test]
fn the_window_fades_after_the_mouse_is_away_and_then_stops_painting() {
    let start = Instant::now();
    let mut fade = Fade::default();
    assert_eq!(
        fade.step(seen(true), start),
        None,
        "solid with the mouse in"
    );
    let wait = fade.step(seen(false), start).expect("waits for the delay");
    assert_eq!(wait, fade::AWAY);
    let later = start + fade::AWAY;
    assert!(fade.step(seen(false), later).is_some(), "the step starts");
    let mut at = later;
    for _ in 0..30 {
        at += Duration::from_millis(16);
        if fade.step(seen(false), at).is_none() {
            break;
        }
    }
    assert_eq!(fade.alpha, fade::FADED, "faded to the design's opacity");
    assert_eq!(
        fade.step(seen(false), at + Duration::from_secs(60)),
        None,
        "faded and still: no frames"
    );
    assert!(fade
        .step(seen(true), at + Duration::from_secs(61))
        .is_some());
    let mut at = at + Duration::from_secs(61);
    while fade.step(seen(true), at).is_some() {
        at += Duration::from_millis(16);
    }
    assert_eq!(fade.alpha, 1.0, "solid again when the mouse is back");
}

#[test]
fn focus_a_new_wait_or_the_setting_off_keep_it_solid() {
    let start = Instant::now();
    let long = start + Duration::from_secs(30);
    let mut fade = Fade::default();
    fade.step(seen(false), start);
    let focused = fade::Seen {
        focused: true,
        ..seen(false)
    };
    assert_eq!(fade.step(focused, long), None);
    assert_eq!(fade.alpha, 1.0, "the keyboard keeps it solid");

    let mut fade = Fade::default();
    let off = fade::Seen {
        on: false,
        ..seen(false)
    };
    fade.step(off, start);
    assert_eq!(fade.step(off, long), None);
    assert_eq!(fade.alpha, 1.0, "the setting is off");

    let mut fade = Fade::default();
    let menu = fade::Seen {
        menu_open: true,
        ..seen(false)
    };
    fade.step(menu, start);
    assert_eq!(fade.step(menu, long), None);
    assert_eq!(
        fade.alpha, 1.0,
        "an open menu (quick settings) keeps it solid"
    );

    let mut fade = Fade::default();
    fade.step(seen(false), start);
    let mut at = long;
    while fade.step(seen(false), at).is_some() {
        at += Duration::from_millis(16);
    }
    assert_eq!(fade.alpha, fade::FADED);
    let wait = fade::Seen {
        new_wait: true,
        ..seen(false)
    };
    fade.step(wait, at);
    while fade.step(seen(false), at).is_some() {
        at += Duration::from_millis(16);
    }
    assert_eq!(fade.alpha, 1.0, "a chat started to wait: solid until seen");
    fade.step(seen(true), at);
    fade.step(seen(false), at);
    let mut at = at + fade::AWAY;
    while fade.step(seen(false), at).is_some() {
        at += Duration::from_millis(16);
    }
    assert_eq!(fade.alpha, fade::FADED, "seen once, it fades again later");
}

/// Both parts are drawn on layers of their own: the line once lay under
/// them and showed at the left and the top only.
#[test]
fn the_line_of_a_window_on_top_goes_round_everything_in_it() {
    for mini in [false, true] {
        let mut deck = Deck::new(
            sample(),
            Settings {
                stay_on_top: true,
                mini,
                ..Settings::default()
            },
        );
        deck.screen.size = egui::vec2(if mini { 60.0 } else { 1200.0 }, 700.0);
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, deck.screen.size);
        let blue = deck.screen.tokens().on_top();
        assert_eq!(deck.settle().top_line, (window, blue), "mini {mini}");
        deck.state.in_front = true;
        let accent = deck.screen.tokens().accent;
        let inside = (window.shrink(1.0), accent);
        assert_eq!(deck.settle().top_line, inside, "the keyboard, mini {mini}");
        deck.settings.stay_on_top = false;
        let (rect, _) = deck.settle().top_line;
        assert!(rect != window && rect != window.shrink(1.0), "mini {mini}");
    }
}
