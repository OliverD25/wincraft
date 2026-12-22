use super::*;

fn range(min: f32, max: f32) -> Rangef {
    Rangef::new(min, max)
}

/// Whether the submenu at `sub` lies over the menu at `menu`.
fn covers(menu: Rangef, sub: Rangef) -> bool {
    sub.min < menu.max - 1.0 && sub.max > menu.min + 1.0
}

const WORK: Rect = Rect {
    min: Pos2 { x: 0.0, y: 0.0 },
    max: Pos2 {
        x: 1920.0,
        y: 1040.0,
    },
};

#[test]
fn the_users_case_opens_right_with_room_and_left_without_never_under() {
    // 0.20.176: ClaudeDeck 910 wide, its menu at 325 to 695 inside it, a
    // Quick access number submenu 410 wide.
    let work = WORK.x_range();
    let window_at = |left: f32| range(left + 325.0, left + 695.0);
    // ClaudeDeck at the left of the monitor: the screen has room on the
    // right, though ClaudeDeck has not.
    assert_eq!(side(window_at(0.0), work, 410.0), Side::Right);
    // ClaudeDeck at the right edge: no room on the right of the screen.
    assert_eq!(side(window_at(1010.0), work, 410.0), Side::Left);
    for left in [0.0, 200.0, 500.0, 800.0, 1010.0] {
        assert_ne!(side(window_at(left), work, 410.0), Side::Under, "at {left}");
    }
}

#[test]
fn the_right_is_the_default_and_the_left_needs_room_too() {
    let work = range(0.0, 1920.0);
    assert_eq!(side(range(260.0, 630.0), work, 300.0), Side::Right);
    // Exactly enough room on the right still opens there.
    assert_eq!(side(range(1000.0, 1508.0), work, 410.0), Side::Right);
    assert_eq!(side(range(1000.0, 1509.0), work, 410.0), Side::Left);
    // A second monitor left of the first one: its coordinates are negative.
    assert_eq!(
        side(range(-1700.0, -1300.0), range(-1920.0, 0.0), 410.0),
        Side::Right
    );
    assert_eq!(
        side(range(-500.0, -100.0), range(-1920.0, 0.0), 410.0),
        Side::Left
    );
}

#[test]
fn only_a_monitor_too_narrow_for_both_shows_the_items_under_the_row() {
    let narrow = range(0.0, 800.0);
    assert_eq!(side(range(200.0, 600.0), narrow, 410.0), Side::Under);
}

#[test]
fn the_submenu_never_covers_its_menu() {
    let size = vec2(410.0, 300.0);
    for menu_left in [0.0_f32, 300.0, 700.0, 1100.0, 1500.0] {
        let menu = range(menu_left, menu_left + 370.0);
        let at_side = side(menu, WORK.x_range(), size.x);
        if at_side == Side::Under {
            continue;
        }
        let at = place(at_side, menu, 100.0, size, WORK);
        let sub = range(at.x, at.x + size.x);
        assert!(!covers(menu, sub), "menu at {menu_left}: {at_side:?}");
        assert!(sub.min >= 0.0 && sub.max <= 1920.0, "off the screen");
    }
}

#[test]
fn the_submenu_lines_up_with_its_row_and_stays_on_the_screen() {
    let size = vec2(410.0, 300.0);
    let menu = range(325.0, 695.0);
    assert_eq!(
        place(Side::Right, menu, 200.0, size, WORK),
        pos2(697.0, 200.0)
    );
    assert_eq!(
        place(Side::Left, menu, 200.0, size, WORK),
        pos2(-87.0, 200.0)
    );
    // A row near the bottom: the submenu moves up to stay above the taskbar.
    assert_eq!(place(Side::Right, menu, 900.0, size, WORK).y, 740.0);
    assert_eq!(place(Side::Right, menu, -20.0, size, WORK).y, 0.0);
}

#[test]
fn the_items_under_the_row_fold_when_the_menu_closes() {
    let shown = Memory {
        open: true,
        pass: Some(10),
    };
    let next = for_pass(shown, 11);
    assert!(next.open, "the menu stays open from pass to pass");
    assert_eq!(next.pass, Some(11));
    assert!(
        !for_pass(shown, 40).open,
        "a menu opened again starts folded"
    );
    assert!(!for_pass(Memory::default(), 5).open);
}

#[test]
fn a_submenu_over_the_menu_covers_it() {
    let menu = range(260.0, 630.0);
    assert!(covers(menu, range(274.0, 686.0)));
    assert!(!covers(menu, range(632.0, 900.0)));
    assert!(!covers(menu, range(0.0, 258.0)));
}
