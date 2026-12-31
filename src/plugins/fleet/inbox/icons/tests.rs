use super::*;
use crate::core::app::tests::as_app;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme::{self, Tokens};

fn of(asks: usize, replies: usize) -> Counts {
    Counts { asks, replies }
}

#[test]
fn the_chats_that_ask_come_before_the_replies() {
    let shown = |asks, replies| badge(of(asks, replies)).map(|b| (b.number, b.colour));
    assert_eq!(shown(2, 11), Some((2, ASKS)));
    assert_eq!(shown(1, 0), Some((1, ASKS)));
    assert_eq!(shown(0, 11), Some((11, REPLIES)));
    assert_eq!(shown(0, 0), None);
}

#[test]
fn the_tooltip_says_both_halves_and_leaves_out_an_empty_one() {
    let tip = |asks, replies| {
        let tip = as_app(&crate::FLEET, || tray_tip(true, of(asks, replies)));
        tip.unwrap_or_default().replace("Fleet \u{2014} ", "")
    };
    assert_eq!(tip(2, 11), "2 chats ask you, 11 with new replies");
    assert_eq!(tip(1, 1), "1 chat asks you, 1 with a new reply");
    assert_eq!(tip(1, 0), "1 chat asks you");
    assert_eq!(tip(0, 1), "1 chat with a new reply");
    assert_eq!(tip(0, 11), "11 chats with new replies");
    assert_eq!(tray_tip(true, of(0, 0)), None, "the plain tooltip");
    assert_eq!(tray_tip(false, of(2, 3)), None, "the setting is off");
    let whole = tray_tip(true, of(2, 11)).unwrap();
    assert_eq!(
        whole,
        "WinCraft \u{2014} 2 chats ask you, 11 with new replies"
    );
    let long = tray_tip(true, of(99_999, 99_999)).unwrap();
    assert!(long.encode_utf16().count() < 100, "Windows cuts it at 127");
}

#[test]
fn the_words_of_the_badge_say_only_its_number() {
    assert_eq!(badge_words(of(2, 11)), "2 chats ask you");
    assert_eq!(badge_words(of(0, 11)), "11 chats with new replies");
}

/// How well white reads on a colour, 1 to 21 (WCAG).
fn contrast_with_white([red, green, blue]: [u8; 3]) -> f32 {
    let [red, green, blue, _] =
        egui::Rgba::from(egui::Color32::from_rgb(red, green, blue)).to_array();
    1.05 / (0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05)
}

#[test]
fn white_digits_are_easy_to_read_on_both_colours() {
    for colour in [ASKS, REPLIES] {
        let contrast = contrast_with_white(colour);
        assert!(contrast >= 4.5, "{colour:?}: {contrast}");
    }
}

#[test]
fn the_orange_is_the_one_of_the_asks_mark() {
    let ctx = egui::Context::default();
    theme::apply(&ctx, ThemeName::default(), ThemeChoice::Light);
    let mark = super::super::marks::colour(super::super::Mark::AsksYou, &Tokens::get(&ctx));
    assert_eq!(mark.to_array()[..3], ASKS);
}
