//! The answer card's picture: its parts, in every theme, for questions,
//! several questions, ticks and approvals.

use super::super::held::held;
use super::super::held::tests_support::{approval_held, question_held};
use super::*;
use crate::core::claude_hold::Request;
use crate::core::config::ThemeName;
use serde_json::json;

fn parts(view: &View) -> Parts {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    render(view, 1.0, base_look(), &tokens, None).1
}

/// The look the layout numbers were made for: 13 px text, zoom 1.
fn base_look() -> Look {
    Look {
        width: DEFAULT_WIDTH,
        text: 13,
    }
}

fn view(held: &Held) -> View<'_> {
    View {
        held,
        now: held.started + 20_000,
        keyboard: false,
        hover: None,
        scroll: 0.0,
        follow: false,
        keys: "",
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
                let (canvas, parts) = render(&view, 1.5, base_look(), &tokens, None);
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
    let plain = render(&view(&held), 1.0, base_look(), &tokens, None).0;
    let keyed = render(
        &View {
            keyboard: true,
            ..view(&held)
        },
        1.0,
        base_look(),
        &tokens,
        None,
    )
    .0;
    assert!(keyed.height > plain.height);
    assert!(keys_line(&held).starts_with("Keys: 1-3 pick, 4 your own words"));
}

#[test]
fn the_link_shows_its_key_only_with_the_keyboard() {
    let held = question_held(false, 1);
    let without = parts(&view(&held));
    assert!(!without.texts.iter().any(|text| text == IN_APP_KEY));
    let keyed = View {
        keyboard: true,
        ..view(&held)
    };
    assert!(parts(&keyed).texts.iter().any(|text| text == IN_APP_KEY));
}

#[test]
fn the_keys_line_is_one_row_at_the_normal_size() {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    for held in [
        question_held(false, 1),
        question_held(true, 1),
        approval_held("git status"),
    ] {
        let keyed = View {
            keyboard: true,
            ..view(&held)
        };
        let (_, parts) = render(&keyed, 1.0, Look::default(), &tokens, None);
        let line = keys_line(&held);
        assert!(parts.texts.contains(&line), "{:?}", parts.texts);
    }
}

#[test]
fn the_links_frame_ends_where_the_options_and_buttons_end() {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    for (held, under) in [
        (question_held(false, 1), Press::Option(0)),
        (approval_held("git status"), Press::Allow),
    ] {
        for keyboard in [false, true] {
            let view = View {
                keyboard,
                ..view(&held)
            };
            let (_, parts) = render(&view, 1.75, Look::default(), &tokens, None);
            let link = parts.area(Hit::Press(Press::InApp)).expect("the link");
            let under = parts.area(Hit::Press(under)).expect("a row or button");
            assert!(
                (link.right() - under.right()).abs() < 0.5,
                "{link:?} {under:?}"
            );
        }
    }
}

#[test]
fn the_keys_line_fits_two_lines_at_every_size() {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    for held in [question_held(false, 1), approval_held("git status")] {
        for width in [super::super::MIN_WIDTH, DEFAULT_WIDTH] {
            for text in super::super::MIN_TEXT..=super::super::MAX_TEXT {
                let look = Look { width, text };
                let keyed = View {
                    keyboard: true,
                    ..view(&held)
                };
                let (_, parts) = render(&keyed, 1.0, look, &tokens, None);
                let cut = parts
                    .texts
                    .iter()
                    .find(|line| line.ends_with('\u{2026}') && line.contains("Esc"));
                assert!(cut.is_none(), "{width} {text}: {cut:?}");
                let lines = parts.texts.iter();
                let ends = lines.filter(|line| line.contains("Esc") || line.ends_with("back"));
                assert!(ends.count() >= 1, "{width} {text}: {:?}", parts.texts);
                assert!(
                    parts.texts.iter().any(|line| line == IN_APP_KEY),
                    "{width} {text}"
                );
            }
        }
    }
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

/// One question with `count` options, each with a long meaning.
fn long_held(count: usize) -> Held {
    let options: Vec<serde_json::Value> = (0..count)
        .map(|at| {
            json!({
                "label": format!("Option {at} with a label long enough to need more than one line on the card, even at its new width"),
                "description": format!("Meaning {at}: what picking this option would do, told in enough words that it wraps onto a second and maybe a third line under the label")
            })
        })
        .collect();
    let request = Request {
        id: "toolu_long".into(),
        session: "cli-long".into(),
        tool_name: "AskUserQuestion".into(),
        tool_input: json!({ "questions": [{
            "question": "Which of these long options do you want? The question itself is long too, so it has to wrap over more than one line of the card.",
            "options": options
        }]}),
        ..Request::default()
    };
    held(&request, ("Long".into(), None), 1000, 120, true).expect("a question")
}

#[test]
fn the_card_is_as_wide_as_set_and_shows_every_options_meaning() {
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let held = question_held(false, 1);
    let (canvas, parts) = render(&view(&held), 1.0, base_look(), &tokens, None);
    let margin = (look::SHADOW).round() as i32;
    assert_eq!(canvas.width, DEFAULT_WIDTH as i32 + 2 * margin);
    assert_eq!(DEFAULT_WIDTH, 720);
    for words in ["Blue", "Calm", "Red", "Loud", "Green"] {
        assert!(
            parts.texts.iter().any(|text| text == words),
            "{words} in {:?}",
            parts.texts
        );
    }
}

#[test]
fn long_labels_and_meanings_wrap_and_their_rows_grow() {
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let held = long_held(2);
    let (_, parts) = render(&view(&held), 1.0, base_look(), &tokens, None);
    for at in 0..2 {
        let meaning = format!("Meaning {at}:");
        assert!(
            parts.texts.iter().any(|text| text.starts_with(&meaning)),
            "{:?}",
            parts.texts
        );
        let row = parts.area(Hit::Press(Press::Option(at))).unwrap();
        assert!(row.h > 2.0 * ROW_H, "label and meaning wrap: {row:?}");
    }
    assert!(
        parts.texts.iter().all(|text| !text.ends_with('\u{2026}')),
        "nothing is cut: {:?}",
        parts.texts
    );
    let other = parts.area(Hit::Press(Press::Other)).unwrap();
    assert_eq!(other.h, ROW_H, "the Other row stays one line");
}

#[test]
fn a_tall_card_scrolls_its_options_and_keeps_its_buttons() {
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let held = long_held(8);
    let most = 500.0;
    let (canvas, parts) = render(&view(&held), 1.0, base_look(), &tokens, Some(most));
    let margin = look::SHADOW.round();
    assert!(canvas.height as f32 <= most + 2.0 * margin + 1.0);
    assert!(parts.max_scroll > 0.0, "it scrolls");
    assert_eq!(parts.scroll, 0.0);
    assert!(parts.area(Hit::Press(Press::Option(0))).is_some());
    assert!(
        parts.area(Hit::Press(Press::Option(7))).is_none(),
        "the last option is out of view"
    );
    assert!(
        parts.area(Hit::Press(Press::InApp)).is_some(),
        "the bottom stays"
    );
    assert!(parts.area(Hit::Close).is_some(), "the header stays");
    for (area, hit) in &parts.areas {
        assert!(area.bottom() <= canvas.height as f32, "{hit:?} {area:?}");
    }

    let scrolled = View {
        scroll: 10_000.0,
        ..view(&held)
    };
    let (_, end) = render(&scrolled, 1.0, base_look(), &tokens, Some(most));
    assert_eq!(end.scroll, end.max_scroll, "scrolling stops at the end");
    assert!(end.area(Hit::Press(Press::Other)).is_some());
    assert!(end.area(Hit::Press(Press::Option(0))).is_none());

    let mut keyed = held.clone();
    let Asked::Question(form) = &mut keyed.asked else {
        panic!()
    };
    form.focus = Focus::Option(7);
    let follow = View {
        keyboard: true,
        follow: true,
        ..view(&keyed)
    };
    let (_, followed) = render(&follow, 1.0, base_look(), &tokens, Some(most));
    assert!(followed.scroll > 0.0, "the keys' option scrolls into view");
    assert!(followed.area(Hit::Press(Press::Option(7))).is_some());
}

#[test]
fn the_width_and_text_size_set_the_card_and_every_part_still_hits() {
    let held = question_held(false, 1);
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let margin = look::SHADOW.round() as i32;
    let mut last_height = 0;
    for text in [12, 15, 24] {
        for width in [480, 720, 1400] {
            let set = Look { width, text };
            let (canvas, parts) = render(&view(&held), 1.0, set, &tokens, None);
            let drawn_margin = (look::SHADOW * set.zoom()).round() as i32;
            assert_eq!(canvas.width, width as i32 + 2 * drawn_margin, "{set:?}");
            assert!(set.small() >= 12.0 && set.text >= 12, "{set:?}");
            for at in 0..3 {
                let area = parts.area(Hit::Press(Press::Option(at))).expect("option");
                let (x, y) = middle(area);
                assert_eq!(parts.hit(x, y), Hit::Press(Press::Option(at)), "{set:?}");
            }
            let next = parts.area(Hit::Press(Press::Other)).expect("other");
            let (x, y) = middle(next);
            assert_eq!(parts.hit(x, y), Hit::Press(Press::Other), "{set:?}");
            assert!(canvas.width > 2 * margin);
            if width == 720 {
                assert!(canvas.height >= last_height, "a bigger text is taller");
                last_height = canvas.height;
            }
        }
    }
}

#[test]
fn a_scrolling_card_keeps_its_scroll_in_display_pixels_at_any_text_size() {
    let held = long_held(8);
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    for text in [12, 24] {
        let set = Look { width: 720, text };
        let scrolled = View {
            scroll: 40.0,
            ..view(&held)
        };
        let (canvas, parts) = render(&scrolled, 1.5, set, &tokens, Some(700.0));
        assert!(parts.max_scroll > 0.0, "{set:?}");
        assert!(
            (parts.scroll - 40.0).abs() <= 1.0,
            "{set:?} {}",
            parts.scroll
        );
        assert!(canvas.height as f32 <= 700.0 + 2.0 * look::SHADOW * set.zoom() * 1.5 + 2.0);
    }
}

#[test]
fn the_width_is_cut_to_the_work_area() {
    let wide = Look {
        width: 1400,
        text: 15,
    };
    let cut = wide.within(1000, 1.0);
    assert!(cut.width < 1000 && cut.width > 700, "{cut:?}");
    assert_eq!(Look::default().within(3840, 1.0), Look::default());
}

#[test]
fn the_card_names_the_keys_until_it_has_the_keyboard() {
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let held = question_held(false, 1);
    let height = |keys: &str, keyboard: bool| {
        let view = View {
            keys,
            keyboard,
            ..view(&held)
        };
        render(&view, 1.0, base_look(), &tokens, None).0.height
    };
    let bare = height("", false);
    assert!(height("Win+Alt+Z", false) > bare, "a line names the keys");
    assert_eq!(height("Win+Alt+Z", true), height("", true));
    assert_eq!(
        take_line("Win+Alt+Z"),
        "Win+Alt+Z: answer with the keyboard"
    );
}

/// Both cards to look at: `cargo test card_pictures -- --ignored`, into
/// `target/shots/card`.
#[test]
#[ignore]
fn card_pictures() {
    use crate::core::notice::card as plain;
    use crate::plugins::fleet::tests::canvas::save_card;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots/card");
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        let tokens = Tokens::of(ThemeName::Classic, dark);
        let held = question_held(false, 1);
        let look = Look {
            width: DEFAULT_WIDTH,
            text: DEFAULT_TEXT,
        };
        for keyboard in [false, true] {
            let view = View {
                keys: "Win+Alt+Z",
                keyboard,
                ..view(&held)
            };
            let image = render(&view, 1.75, look, &tokens, None).0.into_image();
            let name = format!("answer-{keyboard}-{mode}.png");
            save_card(&folder.join(name), &image, tokens.window_bg);
        }
        let narrow = Look {
            width: super::super::MIN_WIDTH,
            text: super::super::MAX_TEXT,
        };
        for (name, held, focus, look) in [
            (
                "keys-option",
                question_held(false, 1),
                Focus::Option(1),
                look,
            ),
            ("keys-link", question_held(false, 1), Focus::InApp, look),
            (
                "keys-approval",
                approval_held("git status"),
                Focus::Allow,
                look,
            ),
            (
                "keys-approval-link",
                approval_held("git status"),
                Focus::InApp,
                look,
            ),
            ("keys-narrow", question_held(false, 1), Focus::InApp, narrow),
        ] {
            let mut held = held;
            match &mut held.asked {
                Asked::Question(form) => form.focus = focus,
                Asked::Approval(approval) => approval.focus = focus,
            }
            let view = View {
                keyboard: true,
                ..view(&held)
            };
            let image = render(&view, 1.75, look, &tokens, None).0.into_image();
            let name = format!("{name}-{mode}.png");
            save_card(&folder.join(name), &image, tokens.window_bg);
        }
        for more in [None, Some("2 more chats need you".to_string())] {
            let card = plain::Card {
                app: "Fleet",
                mark: None,
                title: "Shop website asks you".to_string(),
                detail: Some("Which colour should the button have?".to_string()),
                button: "Open",
                keys: Some("Win+Alt+Z".to_string()),
                link: more,
            };
            let name = format!("plain-{}-{mode}.png", card.link.is_some());
            let image = plain::render(&card, 1.75, &tokens, false).0.into_image();
            save_card(&folder.join(name), &image, tokens.window_bg);
        }
    }
}
