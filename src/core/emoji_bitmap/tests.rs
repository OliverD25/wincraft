use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

static MADE: AtomicUsize = AtomicUsize::new(0);

pub(super) fn note_made() {
    MADE.fetch_add(1, Ordering::Relaxed);
}

#[test]
fn every_thread_draws_with_the_same_factories() {
    for emoji in ["\u{1f680}", "\u{1f980}", "\u{1f469}"] {
        let drawn = std::thread::spawn(move || render(emoji, 24)).join();
        assert_eq!(drawn.expect("no panic").is_ok(), font_installed());
    }
    assert_eq!(MADE.load(Ordering::Relaxed), 1);
}

/// Whether some pixel has a colour that is not grey: the emoji came out in
/// colour, not as a one-colour glyph.
fn has_colour(bitmap: &Bitmap) -> bool {
    bitmap.rgba.as_chunks::<4>().0.iter().any(|px| {
        let (r, g, b, a) = (px[0] as i32, px[1] as i32, px[2] as i32, px[3]);
        a > 0 && ((r - g).abs() > 24 || (g - b).abs() > 24 || (r - b).abs() > 24)
    })
}

#[test]
fn windows_draws_a_rocket_in_colour_at_the_size_asked() {
    if !font_installed() {
        eprintln!("skipped: this PC has no {FONT_FILE}");
        return;
    }
    let bitmap = render("\u{1f680}", 32).expect("the rocket draws");
    assert!(bitmap.width > 8 && bitmap.height > 8, "{bitmap:?}");
    assert!(
        bitmap.width <= 52 && bitmap.height <= 52,
        "about 32 px, not more than the canvas: {}x{}",
        bitmap.width,
        bitmap.height
    );
    assert_eq!(bitmap.rgba.len(), bitmap.width * bitmap.height * 4);
    assert!(has_colour(&bitmap), "the rocket came out in one colour");
}

#[test]
fn a_larger_size_draws_a_larger_bitmap_for_sharp_high_dpi_rows() {
    if !font_installed() {
        return;
    }
    let small = render("\u{1f980}", 18).expect("the crab at 18 px");
    let large = render("\u{1f980}", 36).expect("the crab at 36 px");
    assert!(
        large.width > small.width + 8,
        "{} vs {}",
        large.width,
        small.width
    );
}

#[test]
fn a_sequence_draws_as_one_emoji() {
    if !font_installed() {
        return;
    }
    // Woman technologist: woman, zero width joiner, laptop.
    let joined = render("\u{1f469}\u{200d}\u{1f4bb}", 32).expect("draws");
    let woman = render("\u{1f469}", 32).expect("draws");
    // Two glyphs side by side would be about twice as wide.
    assert!(
        joined.width < woman.width * 3 / 2,
        "{} vs {}",
        joined.width,
        woman.width
    );
}

#[test]
fn nothing_or_a_silly_size_is_an_error_not_a_crash() {
    assert!(render("", 32).is_err());
    assert!(render("\u{1f680}", 0).is_err());
    assert!(render("\u{1f680}", 100_000).is_err());
}

#[test]
fn cut_keeps_only_the_covered_pixels_and_turns_bgra_into_rgba() {
    let side = 4;
    let mut bgra = vec![0u8; side * side * 4];
    // One blue pixel (B=200) at (1, 2) and one at (2, 2).
    for x in [1, 2] {
        let at = (2 * side + x) * 4;
        bgra[at..at + 4].copy_from_slice(&[200, 10, 20, 255]);
    }
    let cut = cut(&bgra, side).unwrap();
    assert_eq!((cut.width, cut.height), (2, 1));
    assert_eq!(&cut.rgba[..4], &[20, 10, 200, 255]);
    assert!(has_colour(&cut));
    assert_eq!(super::cut(&vec![0u8; side * side * 4], side), None);
}

#[test]
fn grey_pixels_are_not_colour() {
    let grey = Bitmap {
        width: 1,
        height: 1,
        rgba: vec![90, 90, 95, 255],
    };
    assert!(!has_colour(&grey));
}
