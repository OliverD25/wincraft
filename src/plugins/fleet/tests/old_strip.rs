//! The red strip of an old copy in Fleet's window: where it stands, what a
//! narrow window says, and what its button and mini mode do.

use egui::vec2;

use super::pictures::{as_mini, deck, save};
use super::*;
use crate::core::app::tests::as_app;
use crate::core::config::ThemeChoice;
use crate::core::old_copy::tests::as_old;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::{mini, old_mark};
use crate::ui::old_strip::{HEIGHT, RED};
use crate::FLEET;

const LINE: &str = "This is an old Fleet: 0.24.2. You used 0.25.0 before.";

#[test]
fn it_stands_under_the_header_over_the_whole_width() {
    as_app(&FLEET, || {
        for width in [220.0, 300.0, 420.0, 900.0, 1463.0] {
            let size = Some([width, 1000.0]);
            let first = |deck: &mut deck::Deck| deck.settle().at("Favorites").y;
            let plain = first(&mut self::deck("parts", ThemeChoice::Dark, size));
            as_old(false, || {
                let mut deck = self::deck("parts", ThemeChoice::Dark, size);
                let below = first(&mut deck);
                assert!((below - plain - HEIGHT).abs() < 1.0, "{width}");
                let painted = deck.settle();
                let (strip, _) = painted
                    .boxes
                    .iter()
                    .find(|(_, colour)| *colour == RED)
                    .expect("the strip");
                assert_eq!((strip.width(), strip.height()), (width, HEIGHT));
                assert!(strip.top() >= 26.0 && strip.top() < 40.0, "{width}");
                assert!(painted.has("0.24.2") && painted.has("Install"), "{width}");
                assert_eq!(painted.has(LINE), width >= 900.0, "{width}");
                assert_eq!(painted.clashes(), [], "{width}");
            });
        }
    });
}

#[test]
fn its_button_asks_for_the_newest_and_nothing_closes_it() {
    as_app(&FLEET, || {
        as_old(false, || {
            let mut deck = deck("parts", ThemeChoice::Light, Some([900.0, 700.0]));
            let at = deck.settle().at("Install the newest");
            let painted = deck.click(at);
            assert_eq!(deck.clicked, [Click::RenewOld]);
            assert!(painted.has(LINE));
        });
        as_old(true, || {
            let mut deck = deck("parts", ThemeChoice::Light, Some([900.0, 700.0]));
            assert!(deck.settle().has("Open the installed one"));
        });
    });
}

#[test]
fn mini_mode_says_old_and_a_click_gives_the_full_list() {
    as_app(&FLEET, || {
        assert_eq!(old_mark::mini_room(), 0.0);
        as_old(false, || {
            let mut deck = deck("mini", ThemeChoice::Dark, None);
            as_mini(&mut deck);
            let painted = deck.settle();
            let at = painted.at("Old");
            assert!(at.y > mini::TOP && at.y < mini::TOP + old_mark::mini_room());
            deck.click(at);
            assert_eq!(deck.clicked, [Click::Mini]);
        });
    });
}

/// The strip over the Settings window of WinCraft.
fn settings(screen: &mut screen::Screen) -> screen::Painted {
    use crate::core::host::tests::list_off::snapshot_for_pictures;
    let snapshot = snapshot_for_pictures(false, false, true);
    let mut draw = crate::ui::settings::plugin_page("fleet", &snapshot);
    screen.settle(&mut draw);
    screen.settle(&mut draw);
    screen.canvas.iter_mut().for_each(|canvas| canvas.on = true);
    screen.frame(Vec::new(), &mut draw)
}

#[test]
fn the_settings_window_has_it_over_the_menu_and_the_page() {
    let mut screen = screen::Screen::sized(ThemeChoice::Dark, vec2(1024.0, 640.0));
    let plain = settings(&mut screen).at("General").y;
    as_old(false, || {
        let painted = settings(&mut screen);
        assert!(painted.has("This is an old WinCraft: 0.24.2. You used 0.25.0 before."));
        assert!((painted.at("General").y - plain - HEIGHT).abs() < 1.0);
    });
}

/// Run by hand: `cargo test old_strip_pictures -- --ignored`; they go to
/// `target/shots/old-copy`.
#[test]
#[ignore]
fn old_strip_pictures() {
    as_app(&FLEET, || {
        as_old(false, || {
            for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
                let full = deck("parts", mode, Some([1463.0, 1598.0]));
                save("old-copy", "full", mode, full);
                let mut small = deck("mini", mode, None);
                as_mini(&mut small);
                small.screen.size.y += old_mark::mini_room();
                save("old-copy", "mini", mode, small);
            }
        });
    });
    as_old(false, || {
        let mut screen = screen::Screen::sized(ThemeChoice::Light, vec2(1024.0, 640.0));
        screen.canvas = Some(canvas::Canvas::new(1.0));
        settings(&mut screen);
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/target/shots/old-copy/settings-light.png"
        );
        let painted = screen.canvas.as_ref().expect("a canvas");
        painted.save(std::path::Path::new(file));
    });
}
