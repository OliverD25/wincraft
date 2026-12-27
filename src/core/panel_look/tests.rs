use super::*;
use crate::core::theme::Tokens;

#[test]
fn the_border_grows_with_the_scale_but_is_never_thinner_than_one_pixel() {
    let tokens = Tokens::dark();
    assert_eq!(border(&tokens, 1.0), 1.0);
    assert_eq!(border(&tokens, 2.0), 2.0);
    assert_eq!(border(&tokens, 0.2), 1.0);
}

#[test]
fn the_panel_leaves_room_for_its_shadow_on_every_side() {
    let tokens = Tokens::light();
    let mut canvas = Canvas::new(200, 100);
    let area = panel(&mut canvas, &tokens, 1.0);
    assert_eq!(
        area,
        Area::new(SHADOW, SHADOW, 200.0 - 2.0 * SHADOW, 100.0 - 2.0 * SHADOW)
    );
}

#[test]
fn the_shadow_margin_follows_the_scale() {
    let tokens = Tokens::dark();
    let mut canvas = Canvas::new(400, 300);
    let area = panel(&mut canvas, &tokens, 2.0);
    assert_eq!((area.x, area.y), (32.0, 32.0));
    assert_eq!((area.w, area.h), (336.0, 236.0));
}

/// There was a strip as clear as the page between the two.
#[test]
fn right_under_the_panel_is_its_shadow() {
    for (tokens, scale) in [(Tokens::light(), 1.0), (Tokens::dark(), 1.75)] {
        let mut canvas = Canvas::new(300, 200);
        let area = panel(&mut canvas, &tokens, scale);
        let bottom = area.bottom() as i32;
        let below = |down: i32| canvas.pixel(150, bottom + down);
        for down in 0..(3.0 * scale) as i32 {
            assert_eq!(below(down) & 0x00FF_FFFF, 0, "black, {down} below");
            assert!(below(down) >> 24 >= 45, "{down} below");
        }
        assert!(below(12) >> 24 < below(0) >> 24, "it fades");
        let inside = area.y as i32 + 3;
        assert_eq!(canvas.pixel(150, inside), canvas.pixel(150, 100));
    }
}

#[test]
fn a_keycap_takes_its_colours_from_the_theme() {
    let tokens = Tokens::dark();
    let cap = Cap::new(&tokens, 1, 22.0, 1.5);
    assert_eq!(cap.text, tokens.text_secondary);
    assert_eq!(cap.edge, tokens.border);
    assert_eq!(cap.face, tokens.panel_bg);
    assert_eq!((cap.font, cap.height, cap.scale), (1, 22.0, 1.5));
}
