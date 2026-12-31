use super::*;

const SIZES: [u32; 9] = [16, 20, 24, 28, 32, 36, 40, 48, 64];
const COLOUR: [u8; 3] = [24, 95, 165];

fn drawn(number: usize, size: u32, place: Place) -> Vec<u8> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let colour = COLOUR;
    draw(&mut pixels, size, Badge { number, colour }, place);
    pixels
}

#[test]
fn the_exact_number_up_to_99_then_99_plus() {
    let said = |number| text(number).unwrap_or_default();
    assert_eq!(text(0), None, "no badge for nothing");
    let all = [1, 9, 10, 99, 100, 2500].map(said);
    assert_eq!(all, ["1", "9", "10", "99", "99+", "99+"]);
}

#[test]
fn every_digit_is_drawn_whole_inside_its_pill_at_every_size() {
    for size in SIZES {
        for place in [Place::Corner, Place::Whole] {
            for number in [1, 8, 10, 88, 99, 100] {
                let words = text(number).unwrap();
                let (laid, width, height) = laid_out(&words, size, place);
                let what = format!("{words} at {size} px, {place:?}");
                assert!(width <= size && height <= size, "{what}");
                assert!(laid.width() <= width && laid.height() <= height, "{what}");
                let mut wanted = 0;
                for glyph in &laid.glyphs {
                    let ones: u32 = glyph.iter().map(|row| row.count_ones()).sum();
                    wanted += ones * laid.scale * laid.scale;
                }
                let pixels = drawn(number, size, place);
                let white = pixels.chunks(4).filter(|p| p[..3] == DIGITS && p[3] == 255);
                assert_eq!(white.count() as u32, wanted, "{what}");
            }
        }
    }
}

#[test]
fn two_digits_are_at_least_seven_pixels_high() {
    for size in SIZES {
        for place in [Place::Corner, Place::Whole] {
            let (laid, ..) = laid_out("88", size, place);
            assert!(laid.height() >= 7, "{size} px, {place:?}");
        }
    }
}

#[test]
fn nothing_is_drawn_for_0_or_on_too_few_pixels() {
    assert!(drawn(0, 16, Place::Whole).iter().all(|byte| *byte == 0));
    let mut few = vec![0u8; 8];
    let badge = Badge {
        number: 3,
        colour: COLOUR,
    };
    draw(&mut few, 16, badge, Place::Corner);
    assert_eq!(few, [0; 8]);
}
