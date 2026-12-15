//! The Show window drawn without a real window. The card is made up.

use egui::{Event, Modifiers, PointerButton};

use super::*;
use crate::core::config::{ThemeChoice, ThemeName};

const SIZE: egui::Vec2 = egui::vec2(WIDTH, 600.0);

fn card() -> Vec<(Fetch, Secret)> {
    [
        (Fetch::CardNumber, "4111111111114242"),
        (Fetch::CardExpiry, "03/2029"),
        (Fetch::CardCode, "987"),
        (Fetch::CardName, "Ann Example"),
        (Fetch::Notes, "blocked abroad\nsecond line"),
    ]
    .into_iter()
    .map(|(what, text)| (what, Secret::new(text.to_string())))
    .collect()
}

/// Draws one frame per entry of `frames`, each with its events, then one
/// more in each theme, light and dark, with none.
fn frames(fields: &[(Fetch, Secret)], frames: Vec<Vec<Event>>) -> Vec<Outcome> {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let themes = ThemeName::ALL.into_iter().flat_map(|name| {
        [ThemeChoice::Light, ThemeChoice::Dark].map(|mode| (name, mode, Vec::new()))
    });
    let steps = frames
        .into_iter()
        .map(|events| (ThemeName::Classic, ThemeChoice::Dark, events))
        .chain(themes);
    let mut out = Vec::new();
    for (name, mode, events) in steps {
        theme::apply(&ctx, name, mode);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SIZE)),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            out.extend(contents(ui, "Travel card", fields, 42));
        });
        output.textures_delta.clear();
    }
    out
}

fn click_at(at: egui::Pos2) -> Vec<Vec<Event>> {
    let button = |pressed| Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![
        vec![Event::PointerMoved(at)],
        vec![button(true)],
        vec![button(false)],
    ]
}

#[test]
fn the_window_draws_every_field_in_every_theme() {
    assert!(frames(&card(), Vec::new()).is_empty());
    let notes = vec![(Fetch::Notes, Secret::new("just a note".to_string()))];
    assert!(frames(&notes, Vec::new()).is_empty());
}

#[test]
fn each_copy_button_copies_its_own_field() {
    let fields = card();
    let area = Rect::from_min_size(pos2(0.0, 0.0), SIZE);
    let rects = field_rects(area, &fields);
    for place in [0, 2, 4] {
        let at = copy_rect(rects[place]).center();
        let out = frames(&fields, click_at(at));
        assert_eq!(out, [Outcome::Copy(place)], "field {place}");
    }
}

#[test]
fn esc_closes_the_window() {
    let escape = Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let out = frames(&card(), vec![vec![escape]]);
    assert_eq!(out, [Outcome::Close]);
}

#[test]
fn the_window_counts_down_from_a_minute() {
    let opened = Instant::now();
    assert_eq!(seconds_left(opened, opened), 60);
    assert_eq!(seconds_left(opened, opened + Duration::from_secs(59)), 1);
    assert_eq!(seconds_left(opened, opened + Duration::from_secs(61)), 0);
    assert_eq!(closes_line(42), "Closes in 42 seconds");
    assert_eq!(closes_line(1), "Closes in 1 second");
    assert_eq!(title("Travel card"), "WinCraft \u{b7} Travel card");
    let fields = card();
    assert!(height(&fields) <= 600.0, "fits the test frame");
    assert!(height(&fields[..1]) < height(&fields));
}
