use super::*;
use crate::core::config::ThemeName;

fn dot(canvas: &mut Canvas, square: Area, tokens: &Tokens) {
    canvas.fill(square, square.w / 2.0, tokens.warning);
}

fn card(detail: Option<&str>, link: Option<&str>) -> Card {
    Card {
        app: "Fleet",
        mark: Some(dot),
        title: "WinCraft Rust asks you".to_string(),
        detail: detail.map(str::to_string),
        button: "Open",
        link: link.map(str::to_string),
        keys: Some("Win+Alt+Shift+Z".to_string()),
    }
}

const LONG: &str = "Where should the AI search rules live: in the global skills folder or in each project, and should the old copies be kept for a week before they go?";

#[test]
fn a_card_draws_in_every_theme_with_its_parts_inside() {
    for name in ThemeName::ALL {
        for dark in [false, true] {
            let tokens = Tokens::of(name, dark);
            for hover in [false, true] {
                let (canvas, parts) = render(
                    &card(Some(LONG), Some("1 more chat needs you")),
                    1.5,
                    &tokens,
                    hover,
                );
                let (w, h) = (canvas.width as f32, canvas.height as f32);
                assert!(w >= WIDTH * 1.5);
                for area in [parts.close, parts.button, parts.link.expect("a link")] {
                    assert!(area.x >= 0.0 && area.right() <= w && area.bottom() <= h);
                }
                assert!(parts.link.expect("a link").right() < parts.button.x);
            }
        }
    }
}

#[test]
fn a_click_names_the_part_it_was_on() {
    let tokens = Tokens::of(ThemeName::ALL[0], true);
    let (_, parts) = render(
        &card(Some("Bash: git push"), Some("2 more chats need you")),
        1.0,
        &tokens,
        false,
    );
    let middle = |area: Area| {
        (
            (area.x + area.w / 2.0) as i32,
            (area.y + area.h / 2.0) as i32,
        )
    };
    let (x, y) = middle(parts.close);
    assert_eq!(parts.hit(x, y), Part::Close);
    let (x, y) = middle(parts.button);
    assert_eq!(parts.hit(x, y), Part::Button);
    let (x, y) = middle(parts.link.expect("a link"));
    assert_eq!(parts.hit(x, y), Part::Link);
    assert_eq!(parts.hit(40, 60), Part::Body);
    let (_, plain) = render(&card(None, None), 1.0, &tokens, false);
    assert!(plain.link.is_none());
    let (x, y) = middle(parts.link.expect("a link"));
    assert_eq!(plain.hit(x, y), Part::Body, "no link: the body");
}

#[test]
fn the_detail_takes_at_most_two_lines_and_the_card_grows_for_them() {
    let fonts = Fonts::new(&[(Weight::Regular, 12)]);
    let lines = wrap(&fonts, LONG, 0, 200, 2);
    assert_eq!(lines.len(), 2);
    assert!(lines[1].ends_with('\u{2026}'), "{lines:?}");
    assert!(lines.iter().all(|line| fonts.measure(line, 0).0 <= 200));
    assert_eq!(wrap(&fonts, "Short", 0, 200, 2), vec!["Short".to_string()]);
    assert!(wrap(&fonts, "  ", 0, 200, 2).is_empty());
    let tokens = Tokens::of(ThemeName::ALL[0], false);
    let (none, _) = render(&card(None, None), 1.0, &tokens, false);
    let (one, _) = render(&card(Some("Short"), None), 1.0, &tokens, false);
    let (two, _) = render(&card(Some(LONG), None), 1.0, &tokens, false);
    assert!(none.height < one.height && one.height < two.height);
}

#[test]
fn the_card_sits_at_the_bottom_right_of_the_work_area() {
    let work = [0, 0, 1920, 1032];
    let at = place(work, (420, 200), 1.0);
    let shadow = look::SHADOW as i32;
    assert_eq!(at.x + 420 - shadow, 1920 - EDGE as i32);
    assert_eq!(at.y + 200 - shadow, 1032 - EDGE as i32);
}
