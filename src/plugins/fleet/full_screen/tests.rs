use egui::{Event, Modifiers};

use super::*;

fn f11(modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key {
        key: Key::F11,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers,
    }
}

#[test]
fn only_f11_alone_and_pressed_once_counts() {
    assert!(asked(&[f11(Modifiers::NONE, false)]));
    assert!(!asked(&[f11(Modifiers::NONE, true)]), "held down");
    assert!(!asked(&[f11(Modifiers::SHIFT, false)]));
    assert!(!asked(&[f11(Modifiers::ALT, false)]));
    assert!(!asked(&[]));
}

#[test]
fn with_no_window_nothing_happens() {
    let mut state = DeckUi::default();
    enter(&mut state);
    assert!(state.full.is_none());
    leave(&mut state);
    frame(&mut state, false);
    assert!(state.full.is_none() && state.kept.is_none());
}

#[test]
fn the_kept_place_is_not_written_while_the_window_covers_its_monitor() {
    let back = Place {
        x: 100,
        y: 60,
        width: 900,
        height: 700,
        dpi: 96,
        maximized: false,
    };
    let mut state = DeckUi::default();
    state.full = Some(Full {
        back,
        maximized: false,
        raised: true,
    });
    state.kept = Some(back);
    keep_place(&mut state);
    assert_eq!(state.kept, Some(back));
}

#[test]
fn after_a_hide_it_is_shown_as_it_is_and_not_maximized() {
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW;
    let back = Place {
        x: 0,
        y: 0,
        width: 900,
        height: 700,
        dpi: 96,
        maximized: true,
    };
    let full = Full {
        back,
        maximized: true,
        raised: true,
    };
    assert_eq!(maximize::show_how(false, Some(back), Some(full)), SW_SHOW);
}

#[test]
fn it_is_over_the_taskbar_until_another_app_comes_forward_on_its_monitor() {
    use level::{step, Step};
    assert_eq!(step(false, false, false), Step::Raise);
    assert_eq!(step(true, false, false), Step::Nothing);
    assert_eq!(step(true, false, true), Step::Behind);
    assert_eq!(step(false, false, true), Step::Nothing, "it is behind");
    assert_eq!(step(false, false, false), Step::Raise, "in front again");
    // "Stay on top" holds it there, also over that app and after F11.
    assert_eq!(step(true, true, true), Step::Pinned);
    assert_eq!(step(false, true, true), Step::Nothing);
}
