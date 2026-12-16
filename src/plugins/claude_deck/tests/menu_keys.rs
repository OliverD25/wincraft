//! The keys of a chat's right-click menu, on the headless screen.

use egui::{pos2, Event, Key, Modifiers, PointerButton, Sense};

use super::screen::Screen;
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::menu::{self, Choice, Context, Item};
use crate::plugins::claude_deck::menu_keys;

fn key(key: Key) -> Vec<Event> {
    let event = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    vec![event(true), event(false)]
}

#[test]
fn after_a_right_click_the_arrows_and_enter_pick_a_quick_access_number() {
    // 0.20.182: no key did anything in the menu, as none of its rows had
    // the keyboard and egui only moves it from a row that has it.
    // Room for the submenu beside the menu, as on a monitor.
    let mut screen = Screen::sized(ThemeChoice::Dark, egui::vec2(1200.0, 700.0));
    let items = [Item::Open, Item::Quick(None), Item::Copy];
    let colour = |_| egui::Color32::WHITE;
    let context = Context {
        groups: &[],
        can_open: true,
        colour: &colour,
    };
    let mut picks = Vec::new();
    let mut frame = |screen: &mut Screen, events: Vec<Event>| {
        screen.frame(events, |ui| {
            // A row of the list that takes the keyboard on a click, as the
            // chat rows do.
            let row = ui.add(egui::Button::new("Chat a").sense(Sense::click()));
            let open = row.secondary_clicked();
            let at = pos2(40.0, row.rect.bottom());
            if let Some(pick) = menu_keys::popup(&row, open, false, at, &items, &context) {
                picks.push(pick);
            }
        })
    };
    let row = pos2(30.0, 15.0);
    let press = |pressed| Event::PointerButton {
        pos: row,
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(&mut screen, vec![Event::PointerMoved(row)]);
    frame(&mut screen, vec![press(true)]);
    frame(&mut screen, vec![press(false)]);
    // The mouse rests on the list, away from the menu.
    frame(&mut screen, vec![Event::PointerMoved(pos2(300.0, 500.0))]);
    let open = frame(&mut screen, Vec::new());
    assert!(
        open.has(menu::GIVE_NUMBER),
        "the menu is open: {:?}",
        open.texts
    );
    for pressed in [Key::ArrowDown, Key::ArrowDown, Key::ArrowRight] {
        frame(&mut screen, key(pressed));
        frame(&mut screen, Vec::new());
    }
    frame(&mut screen, key(Key::Enter));
    frame(&mut screen, Vec::new());
    assert!(
        matches!(picks.as_slice(), [Choice::QuickAt(_)]),
        "Enter picked a number: {picks:?}"
    );
}
