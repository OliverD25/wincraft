use super::*;

const LEFT: u32 = VK_LEFT as u32;
const RIGHT: u32 = VK_RIGHT as u32;
const WIN_SHIFT: u32 = MOD_WIN | MOD_SHIFT;

#[test]
fn win_shift_arrows_move_only_while_claudedeck_is_in_front() {
    assert_eq!(decide(LEFT, true, WIN_SHIFT, true, 0), Decision::Left);
    assert_eq!(decide(RIGHT, true, WIN_SHIFT, true, 0), Decision::Right);
    assert_eq!(
        decide(RIGHT, true, WIN_SHIFT, false, 0),
        Decision::Pass,
        "another window"
    );
}

#[test]
fn win_up_maximizes_and_win_down_gives_the_old_size_back() {
    let (up, down) = (u32::from(VK_UP), u32::from(VK_DOWN));
    assert_eq!(size_asked(up, true, MOD_WIN, false), Some(true));
    assert_eq!(size_asked(up, true, MOD_WIN, true), Some(true), "stays");
    assert_eq!(size_asked(down, true, MOD_WIN, true), Some(false));
    assert_eq!(
        size_asked(down, true, MOD_WIN, false),
        None,
        "nothing to do"
    );
    assert_eq!(
        size_asked(up, false, MOD_WIN, false),
        None,
        "the key goes up"
    );
    assert_eq!(size_asked(up, true, 0, false), None, "the list's own arrow");
    assert_eq!(size_asked(up, true, WIN_SHIFT, false), None);
    assert_eq!(size_asked(LEFT, true, MOD_WIN, false), None);
}

#[test]
fn every_other_key_goes_on() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, VK_UP};
    assert_eq!(
        decide(RIGHT, true, MOD_WIN, true, 0),
        Decision::Pass,
        "Win+Right snaps"
    );
    assert_eq!(
        decide(RIGHT, true, MOD_SHIFT, true, 0),
        Decision::Pass,
        "Shift+Right"
    );
    assert_eq!(decide(RIGHT, true, 0, true, 0), Decision::Pass);
    assert_eq!(
        decide(RIGHT, true, WIN_SHIFT | MOD_CONTROL, true, 0),
        Decision::Pass
    );
    assert_eq!(
        decide(RIGHT, true, WIN_SHIFT | MOD_ALT, true, 0),
        Decision::Pass
    );
    assert_eq!(
        decide(u32::from(VK_UP), true, WIN_SHIFT, true, 0),
        Decision::Pass
    );
    assert_eq!(
        decide(0x41, true, WIN_SHIFT, true, 0),
        Decision::Pass,
        "a letter"
    );
    assert_eq!(
        decide(RIGHT, false, WIN_SHIFT, true, 0),
        Decision::Pass,
        "an up never taken"
    );
}

#[test]
fn a_taken_arrow_repeats_and_goes_up_unseen_and_moves_once() {
    assert_eq!(
        decide(RIGHT, true, WIN_SHIFT, true, RIGHT),
        Decision::Keep,
        "repeat"
    );
    assert_eq!(
        decide(RIGHT, false, WIN_SHIFT, true, RIGHT),
        Decision::Keep,
        "release"
    );
    assert_eq!(
        decide(RIGHT, false, 0, false, RIGHT),
        Decision::Keep,
        "released later"
    );
    assert_eq!(
        decide(LEFT, true, WIN_SHIFT, true, RIGHT),
        Decision::Left,
        "the other arrow"
    );
}

#[test]
fn the_hook_is_in_only_while_claudedeck_is_shown_with_the_keyboard() {
    assert!(wanted(true, true, false));
    assert!(!wanted(false, true, false), "lost the keyboard");
    assert!(!wanted(true, false, false), "hidden");
    assert!(!wanted(true, true, true), "a read-only test copy");
}
