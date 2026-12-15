//! The answer card's picture: its parts, in every theme, for questions,
//! several questions, ticks and approvals.

use super::super::held::tests_support::{approval_held, question_held};
use super::*;
use crate::core::config::ThemeName;

fn parts(view: &View) -> Parts {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    render(view, 1.0, &tokens).1
}

fn view(held: &Held) -> View<'_> {
    View {
        held,
        now: held.started + 20_000,
        keyboard: false,
        hover: None,
    }
}

fn middle(area: Area) -> (i32, i32) {
    (
        (area.x + area.w / 2.0) as i32,
        (area.y + area.h / 2.0) as i32,
    )
}

#[test]
fn a_question_card_draws_in_every_theme_with_its_parts_inside() {
    let held = question_held(false, 1);
    for name in ThemeName::ALL {
        for dark in [false, true] {
            let tokens = Tokens::of(name, dark);
            for keyboard in [false, true] {
                let view = View {
                    keyboard,
                    ..view(&held)
                };
                let (canvas, parts) = render(&view, 1.5, &tokens);
                let (w, h) = (canvas.width as f32, canvas.height as f32);
                for (area, hit) in &parts.areas {
                    assert!(
                        area.x >= 0.0 && area.right() <= w && area.y >= 0.0 && area.bottom() <= h,
                        "{hit:?} {area:?} in {w}x{h}"
                    );
                }
            }
        }
    }
}

#[test]
fn every_option_other_and_answer_in_the_app_can_be_clicked() {
    let held = question_held(false, 1);
    let parts = parts(&view(&held));
    for at in 0..3 {
        let area = parts
            .area(Hit::Press(Press::Option(at)))
            .expect("an option");
        let (x, y) = middle(area);
        assert_eq!(parts.hit(x, y), Hit::Press(Press::Option(at)));
    }
    assert!(parts.area(Hit::Press(Press::Other)).is_some());
    assert_eq!(
        parts.area(Hit::Press(Press::InApp)).is_some(),
        IN_APP_BUTTON
    );
    assert!(parts.area(Hit::Close).is_some());
    assert!(
        parts.area(Hit::Press(Press::Next)).is_none(),
        "one question, one choice: no Send button"
    );
    assert_eq!(parts.hit(1, 1), Hit::Body);
}

#[test]
fn ticks_have_send_once_something_is_ticked_and_steps_have_back() {
    let mut held = question_held(true, 1);
    assert!(
        parts(&view(&held)).area(Hit::Press(Press::Next)).is_none(),
        "Send is off"
    );
    held.press(Press::Option(0));
    assert!(parts(&view(&held)).area(Hit::Press(Press::Next)).is_some());

    let mut several = question_held(false, 3);
    let first = parts(&view(&several));
    assert!(first.area(Hit::Press(Press::Back)).is_none());
    several.press(Press::Option(0));
    let second = parts(&view(&several));
    assert!(second.area(Hit::Press(Press::Back)).is_some());
}

#[test]
fn the_card_grows_with_the_keys_line_and_the_options() {
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let held = question_held(false, 1);
    let plain = render(&view(&held), 1.0, &tokens).0;
    let keyed = render(
        &View {
            keyboard: true,
            ..view(&held)
        },
        1.0,
        &tokens,
    )
    .0;
    assert!(keyed.height > plain.height);
    assert!(keys_line(&held).starts_with("Keys: 1-3 pick, 4 your own words"));
}

#[test]
fn an_approval_has_allow_once_and_deny() {
    let held = approval_held("git status");
    let parts = parts(&view(&held));
    assert!(parts.area(Hit::Press(Press::Allow)).is_some());
    assert!(parts.area(Hit::Press(Press::Deny)).is_some());
    assert!(
        parts.area(Hit::Press(Press::Allow)).unwrap().x
            > parts.area(Hit::Press(Press::Deny)).unwrap().x,
        "Allow once is the right one"
    );
    assert!(keys_line(&held).starts_with("Keys: 1 Allow once, 2 Deny"));
}

#[test]
fn other_says_what_to_do_until_words_are_typed() {
    let held = question_held(false, 1);
    let Asked::Question(mut form) = held.asked.clone() else {
        panic!()
    };
    assert_eq!(other_words(&form, false), OTHER_EMPTY);
    form.click_other();
    assert_eq!(other_words(&form, true), "Other: |");
    form.type_char('h');
    assert_eq!(other_words(&form, false), "Other: h");
}
