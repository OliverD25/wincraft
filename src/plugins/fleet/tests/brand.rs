//! Which app is this: the icon and the name at the start of the header, and
//! what goes first when the window gets narrow.

use egui::{pos2, vec2, Rect};

use super::deck::{sample, Deck};
use super::screen::{Painted, Screen};
use crate::core::app::tests::as_app;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::brand::ICON;
use crate::plugins::fleet::model::Mark;
use crate::plugins::fleet::quick::Quick;
use crate::plugins::fleet::{header, mini, Settings};
use crate::{FLEET, WINCRAFT};

const COUNTS: [(Mark, usize); 3] = [
    (Mark::NeedsApproval, 2),
    (Mark::AsksYou, 1),
    (Mark::Working, 3),
];

fn drawn(width: f32, update: Option<&str>, at: Option<egui::Pos2>) -> Painted {
    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(width, 200.0));
    let tokens = screen.tokens();
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, header::HEIGHT));
    let mut frame = |ui: &mut egui::Ui| {
        let mut quick = Quick::default();
        quick.update = update.map(str::to_string);
        let settings = Settings::default();
        let window = Default::default();
        header::show(ui, rect, &COUNTS, &settings, &tokens, &mut quick, window);
    };
    let mut painted = screen.settle(&mut frame);
    if let Some(at) = at {
        screen.frame(vec![egui::Event::PointerMoved(at)], &mut frame);
        for _ in 0..30 {
            painted = screen.frame(Vec::new(), &mut frame);
        }
    }
    painted
}

fn has_icon(painted: &Painted) -> bool {
    let icon = |image: &&Rect| image.left() < 12.0 && image.size() == vec2(ICON, ICON);
    painted.images.iter().filter(icon).count() == 1
}

fn has_counts(painted: &Painted) -> bool {
    ["2", "1", "3"]
        .iter()
        .all(|count| painted.texts.iter().any(|text| text == count))
}

#[test]
fn the_name_goes_first_and_the_icon_and_the_counts_stay() {
    for (app, narrowest_with_name) in [(&WINCRAFT, 430.0), (&FLEET, 370.0)] {
        as_app(app, || {
            for width in [1463.0, 800.0, narrowest_with_name, 300.0] {
                let painted = drawn(width, None, None);
                let named = painted.texts.iter().any(|text| text == app.list_name);
                assert_eq!(named, width > 300.0, "{} at {width}", app.name);
                assert!(has_icon(&painted), "{} at {width}", app.name);
                assert!(has_counts(&painted), "{} at {width}", app.name);
            }
        });
    }
}

#[test]
fn the_name_makes_room_for_the_update_button_and_its_words() {
    as_app(&FLEET, || {
        let width = 400.0;
        assert!(drawn(width, None, None).has("Fleet"));
        let painted = drawn(width, Some("0.6.0"), None);
        assert!(!painted.has("Fleet"), "{:?}", painted.texts);
        assert!(painted.has("Update"), "{:?}", painted.texts);
        assert!(has_icon(&painted) && has_counts(&painted));
    });
}

#[test]
fn the_icon_says_the_name() {
    for app in [&WINCRAFT, &FLEET] {
        as_app(app, || {
            let painted = drawn(300.0, None, Some(pos2(14.0, header::HEIGHT / 2.0)));
            assert!(painted.has(app.list_name), "{:?}", painted.texts);
        });
    }
}

#[test]
fn mini_mode_has_the_icon_over_its_button_and_no_name() {
    for app in [&WINCRAFT, &FLEET] {
        as_app(app, || {
            let settings = Settings {
                mini: true,
                ..Settings::default()
            };
            let mut deck = Deck::new(sample(), settings);
            deck.screen.size.x = mini::WIDTH;
            let painted = deck.settle();
            assert!(!painted.has(app.list_name), "{:?}", painted.texts);
            let icon = painted.images.first().expect("the icon");
            assert_eq!(icon.size(), vec2(ICON, ICON));
            assert!(
                icon.bottom() < mini::TOP - 20.0,
                "over the button: {icon:?}"
            );
            let painted = deck.rest(icon.center(), 30);
            assert!(painted.has(app.list_name), "{:?}", painted.texts);
        });
    }
}
