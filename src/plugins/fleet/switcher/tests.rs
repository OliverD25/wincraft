//! The switcher without a window: the keys, the mark, the end, the rows and
//! the picture. How the list looks: `pictures`.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

use deck_engine::list::visits::{Turn, Visits};

use super::draw::{empty_panel, fits, keys_line, Painter};
use super::walk::WAIT_MS;
use super::*;
use crate::core::canvas::Canvas;
use crate::core::config::ThemeName;
use crate::core::hotkeys;
use crate::core::panel_look as look;
use crate::core::theme::Tokens;
use crate::plugins::fleet::demo;
use crate::plugins::fleet::model::Mark;

mod pictures;

const NOW: u64 = 1_700_000_000_000;
const HOUR: u64 = 3_600_000;

fn hold(keys: &str) -> Hold {
    Hold::of(keys).expect(keys)
}

fn has(hold: &Hold, modifiers: u32, vk: u16) -> bool {
    let key = Hotkey {
        modifiers,
        vk: vk.into(),
    };
    let others = hold.others();
    others.iter().any(|one| hotkeys::same(*one, key))
}

/// Presses the key once more `taps` times, then lets go after `after` ms.
fn opened(count: usize, in_front: bool, taps: usize, after: u64) -> (usize, bool) {
    let mut walk = Walk::new(count, in_front, 12, NOW);
    for _ in 0..taps {
        assert_eq!(walk.step(Step::Next), None);
    }
    walk.look(true, NOW + after);
    assert_eq!(walk.look(false, NOW + after), Look::End(End::Open));
    (walk.marked, walk.is_shown())
}

#[test]
fn one_tap_is_the_session_before_and_two_the_one_before_that() {
    assert_eq!(opened(5, true, 0, 90), (1, false), "and no list flashes");
    assert_eq!(opened(5, true, 1, 90), (2, false));
    // Another program is in front: the last session is what one wants.
    assert_eq!(opened(5, false, 0, 90), (0, false));
    assert_eq!(opened(1, true, 0, 90), (0, false), "the only one");
}

#[test]
fn the_list_shows_once_after_the_wait() {
    let mut walk = Walk::new(5, true, 12, NOW);
    assert_eq!(walk.look(true, NOW + WAIT_MS - 1), Look::Nothing);
    assert_eq!(walk.look(true, NOW + WAIT_MS), Look::Show);
    assert_eq!(walk.look(true, NOW + WAIT_MS + 10), Look::Nothing);
    assert!(walk.is_shown());
}

#[test]
fn the_mark_goes_round_and_the_rows_follow_it() {
    let mut walk = Walk::new(20, true, 12, NOW);
    for _ in 0..12 {
        walk.step(Step::Next);
    }
    assert_eq!((walk.marked, walk.first), (13, 2));
    walk.step(Step::Last);
    assert_eq!((walk.marked, walk.first), (19, 8));
    walk.step(Step::Next);
    assert_eq!((walk.marked, walk.first), (0, 0), "round to the top");
    walk.step(Step::Back);
    assert_eq!((walk.marked, walk.first), (19, 8), "and back");
    walk.step(Step::PageBack);
    assert_eq!((walk.marked, walk.first), (8, 8));
    walk.step(Step::PageNext);
    assert_eq!(walk.marked, 19);
    walk.step(Step::First);
    assert_eq!((walk.marked, walk.first), (0, 0));
    assert!(walk.scroll(3));
    assert_eq!((walk.marked, walk.first), (0, 3), "the wheel moves no mark");
    assert!(walk.scroll(50) && !walk.scroll(1));
    assert_eq!(walk.first, 8);
}

#[test]
fn enter_opens_and_esc_does_nothing() {
    let mut walk = Walk::new(3, true, 12, NOW);
    assert_eq!(walk.step(Step::Open), Some(End::Open));
    assert_eq!(walk.step(Step::Leave), Some(End::Nothing));
}

/// VK_OEM_3 is the key above Tab, in the English and the Ukrainian layout.
#[test]
fn alt_and_the_key_above_tab_have_shift_the_arrows_and_esc_beside_them() {
    let hold = hold("Alt+`");
    assert_eq!(hold.held, MOD_ALT);
    assert!(hold.is_held(MOD_ALT) && hold.is_held(MOD_ALT | MOD_SHIFT));
    assert!(!hold.is_held(0) && !hold.is_held(MOD_SHIFT));
    for vk in [
        VK_UP, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_HOME, VK_END, VK_PRIOR, VK_NEXT,
    ] {
        assert!(has(&hold, MOD_ALT, vk) && has(&hold, MOD_ALT | MOD_SHIFT, vk));
    }
    assert!(has(&hold, MOD_ALT | MOD_SHIFT, VK_OEM_3));
    assert!(!has(&hold, MOD_ALT, VK_OEM_3), "that is the hotkey itself");
    let oem = u32::from(VK_OEM_3);
    assert_eq!(hold.step(oem, true), Some(Step::Back));
    assert_eq!(hold.step(oem, false), Some(Step::Next));
    assert_eq!(hold.step(VK_UP.into(), false), Some(Step::Back));
    assert_eq!(hold.step(VK_DOWN.into(), true), Some(Step::Next));
    assert_eq!(hold.step(VK_ESCAPE.into(), false), Some(Step::Leave));
    assert_eq!(hold.step(VK_RETURN.into(), false), Some(Step::Open));
    assert_eq!(hold.step(0x41, false), None);
}

#[test]
fn any_keys_work_and_what_is_held_is_what_the_user_holds() {
    assert_eq!(hold("Win+Alt+Q").held, MOD_WIN | MOD_ALT);
    assert_eq!(hold("Ctrl+Alt+Shift+Q").held, MOD_CONTROL | MOD_ALT);
    assert_eq!(hold("Shift+F8").held, MOD_SHIFT, "nothing else is held");
    let shift = hold("Shift+F8");
    assert_eq!(shift.step(VK_F8.into(), true), Some(Step::Next));
    let alone = hold("F9");
    assert_eq!(alone.held, 0);
    assert!(!alone.is_held(0), "a key alone is a tap each time");
    // A shortcut of two steps: the first one's keys stay held.
    let two = hold("Win+Alt+K, S");
    assert_eq!(two.held, MOD_WIN | MOD_ALT);
    assert!(has(&two, MOD_WIN | MOD_ALT, b'S'.into()), "a further tap");
    assert_eq!(Hold::of(""), None);
    // No key twice: Windows would refuse the second.
    for hold in [hold("Alt+Up"), shift, two] {
        let others = hold.others();
        for (at, one) in others.iter().enumerate() {
            assert!(!others[..at].iter().any(|two| hotkeys::same(*one, *two)));
        }
    }
}

/// Rows from the invented chats, the first of which stands in front.
fn demo_rows() -> Vec<Row> {
    let (chats, saved, _) = demo::scene(NOW, 48 * HOUR);
    let mut state = DeckUi::default();
    state.chats = chats;
    state.saved = saved;
    let mut visits = Visits::default();
    for (at, chat) in state.chats.iter_mut().enumerate() {
        chat.window = Some((at as isize + 10).into());
        chat.focused_at = Some(NOW - at as u64 * 23 * 60_000);
    }
    visits.turn(Turn {
        window: 10.into(),
        home: false,
        shows: None,
        at: NOW - 60_000,
    });
    let (list, current) = visits.now(&state.chats, &state.saved, NOW);
    assert!(current.is_some());
    rows(&state, &list, current.as_deref())
}

#[test]
fn a_row_says_the_name_the_project_the_status_and_when() {
    let rows = demo_rows();
    assert!(rows.len() > 4);
    assert_eq!(rows[0].at, None, "the user is there now");
    assert_eq!(rows[0].title, "Add Stripe checkout to the cart");
    assert_eq!(rows[0].project, "acme-shop");
    assert_eq!(rows[0].mark, Mark::NeedsApproval);
    assert_eq!(rows[0].window, Some(10));
    assert_eq!(rows[1].at, Some(NOW - 23 * 60_000));
}

#[test]
fn the_picture_finds_its_rows_again_and_shows_the_mark() {
    let rows = demo_rows();
    let tokens = Tokens::of(ThemeName::Classic, true);
    let mut painter = Painter::new(4, (1463, 1.0), tokens, "Alt", "Fleet");
    let mut walk = Walk::new(rows.len(), true, 4, NOW);
    let canvas = painter.draw(&rows, &walk, NOW);
    let middle = canvas.width / 2;
    let hits = |walk: &Walk| -> Vec<Option<usize>> {
        let mut seen = Vec::new();
        for y in 0..canvas.height {
            let hit = painter.hit((middle, y), walk);
            if seen.last() != Some(&hit) {
                seen.push(hit);
            }
        }
        seen
    };
    let all = [None, Some(0), Some(1), Some(2), Some(3), None];
    assert_eq!(hits(&walk), all);
    walk.scroll(1);
    assert_eq!(hits(&walk)[1], Some(1), "after the wheel");
    let other = painter.draw(&rows, &walk, NOW);
    assert!(other.into_image().pixels != canvas.into_image().pixels);
    assert_eq!(painter.hit((0, 40), &walk), None, "beside the rows");
}

/// It is stretched from a small one.
#[test]
fn the_empty_panel_is_the_one_the_cards_have() {
    for (scale, dark) in [(1.0, true), (1.75, false), (1.25, true)] {
        let tokens = Tokens::of(ThemeName::Classic, dark);
        let size = (400, 330);
        let mut whole = Canvas::new(size.0, size.1);
        let same = look::panel(&mut whole, &tokens, scale);
        let (panel, area) = empty_panel(size, &tokens, scale);
        assert_eq!(area, same);
        assert!(panel.into_image().pixels == whole.into_image().pixels);
    }
}

#[test]
fn an_icon_is_drawn_once_and_the_picture_does_not_wait_for_it() {
    let rows = demo_rows();
    let tokens = Tokens::of(ThemeName::Classic, true);
    // A size no other test has.
    let mut painter = Painter::new(4, (1463, 1.3), tokens, "Alt", "Fleet");
    let walk = Walk::new(rows.len(), true, 4, NOW);
    let without = painter.draw(&rows, &walk, NOW);
    assert!(!painter.missing.is_empty());
    emoji::make_now(std::mem::take(&mut painter.missing));
    assert!(emoji::came());
    let with = painter.draw(&rows, &walk, NOW);
    assert!(painter.missing.is_empty());
    assert!(without.into_image().pixels != with.into_image().pixels);
}

#[test]
fn a_low_monitor_has_fewer_rows() {
    assert_eq!(fits(1598, 1.0, 12), 12);
    assert_eq!(fits(300, 1.0, 12), 7);
    assert_eq!(fits(10, 1.0, 12), 1);
}

#[test]
fn the_line_with_the_keys_names_what_is_held() {
    let line = keys_line("Alt");
    assert_eq!(
        line,
        "Let go of Alt to open \u{b7} Shift goes back up \u{b7} Esc closes"
    );
}
