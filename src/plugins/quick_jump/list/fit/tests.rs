use super::*;

/// A 1920 × 1080 screen at 100 %, the taskbar left out.
const TALL: Room = Room {
    width: 1920.0,
    height: 1032.0,
};
/// The same screen at 150 %.
const SHORT: Room = Room {
    width: 1280.0,
    height: 688.0,
};

fn fitted(room: Room, numbers: usize, letters: usize) -> Sections {
    Sections::new(numbers, letters).fitted(room)
}

/// The whole window, title bar and all.
fn outer_height(sections: Sections) -> f32 {
    cards_size(sections).y + TITLE_BAR
}

#[test]
fn a_tall_screen_gives_the_full_previews() {
    // The creator's 10 numbers and 6 letters.
    let sections = fitted(TALL, 10, 6);
    assert_eq!(sections.shape.picture_h, PICTURE_MAX);
    assert!(outer_height(sections) <= TALL.height * HEIGHT_SHARE);
}

#[test]
fn a_short_screen_shrinks_the_previews_then_gives_one_line_cards() {
    let full = fitted(SHORT, 10, 6);
    assert_eq!(
        full.shape.picture_h, PICTURE_MAX,
        "16 still fit as they are"
    );
    let smaller = fitted(SHORT, 10, 12);
    assert!(
        smaller.shape.picture_h > PICTURE_MIN && smaller.shape.picture_h < PICTURE_MAX,
        "{:?}",
        smaller.shape
    );
    let all = fitted(SHORT, 10, 26);
    assert!(all.shape.one_line(), "{:?}", all.shape);
    assert!(outer_height(all) <= SHORT.height * HEIGHT_SHARE);
    // Even the tall screen needs one line for all 36 places.
    assert!(fitted(TALL, 10, 26).shape.one_line());
}

#[test]
fn the_window_is_never_taller_than_ninety_percent_of_the_work_area() {
    for height in [600.0, 688.0, 768.0, 900.0, 1032.0, 1400.0, 2000.0] {
        let room = Room {
            width: 1600.0,
            height,
        };
        for numbers in 0..=10 {
            for letters in 0..=26 {
                if numbers + letters == 0 {
                    continue;
                }
                let sections = fitted(room, numbers, letters);
                assert!(
                    outer_height(sections) <= height * HEIGHT_SHARE,
                    "{numbers}+{letters} on {height}: {:?}",
                    sections.shape
                );
            }
        }
    }
}

#[test]
fn there_are_always_six_columns() {
    for room in [TALL, SHORT] {
        for (numbers, letters) in [(1, 0), (10, 6), (10, 26)] {
            let shape = fitted(room, numbers, letters).shape;
            let origin = pos2(0.0, 0.0);
            let first = shape.card_rect(origin, 0);
            let sixth = shape.card_rect(origin, 5);
            let seventh = shape.card_rect(origin, 6);
            assert_eq!(first.top(), sixth.top(), "one row of six");
            assert!(seventh.top() > first.bottom(), "the seventh starts a row");
            assert_eq!(seventh.left(), first.left());
            assert_eq!(
                shape.row_width(),
                6.0 * shape.card_w + 5.0 * COLUMN_GAP,
                "{room:?}"
            );
        }
    }
}

#[test]
fn a_wider_screen_gives_wider_cards_and_every_row_fits_its_screen() {
    let small = card_width(1280.0);
    let normal = card_width(1920.0);
    let wide = card_width(2560.0);
    assert!(small < normal && normal < wide, "{small} {normal} {wide}");
    assert_eq!(card_width(6000.0), CARD_MAX);
    for width in [800.0, 1024.0, 1280.0, 1920.0, 3440.0] {
        let shape = Shape {
            card_w: card_width(width),
            picture_h: PICTURE_MAX,
        };
        assert!(2.0 * PAD_X + shape.row_width() <= width, "{width}");
    }
}

#[test]
fn a_one_line_card_has_its_key_inside_and_a_preview_card_under_it() {
    let one = Shape {
        card_w: 200.0,
        picture_h: 0.0,
    };
    assert!(one.one_line());
    assert_eq!(one.row_height(), one.card_h());
    let preview = Shape::default();
    assert!(!preview.one_line());
    assert_eq!(preview.row_height(), preview.card_h() + CAP_GAP + CAP);
}

#[test]
fn a_cut_title_ends_with_an_ellipsis() {
    let fits = |max: usize| move |text: &str| text.chars().count() <= max;
    assert_eq!(cut("Notion", fits(10)), "Notion");
    assert_eq!(
        cut("VerdictAI - UA Legal AI", fits(10)),
        "VerdictAI\u{2026}"
    );
    // A space before the cut is not kept.
    assert_eq!(cut("Claude Code", fits(8)), "Claude\u{2026}");
    assert_eq!(cut("Notion", fits(0)), "\u{2026}");
}
