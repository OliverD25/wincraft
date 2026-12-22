//! The gear's quick settings menu on a headless screen: its View submenu
//! opens in a window beside the menu and never covers it (0.20.187: it
//! opened under the row and hid "All settings…").

use egui::{pos2, vec2, Event, Key, Modifiers, Rangef, Rect};

use super::screen::{Painted, Screen};
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::quick::{self, Pick, ALL};
use crate::plugins::fleet::quick_view::VIEW;
use crate::plugins::fleet::side_menu;
use crate::plugins::fleet::window::DeckUi;
use crate::plugins::fleet::Settings;

/// A View item: the first of the status mark choices.
const ITEM: &str = "Status mark";

fn rect_of(painted: &Painted, words: &str) -> Rect {
    painted
        .rects
        .iter()
        .rfind(|(text, _)| text == words)
        .map(|(_, rect)| *rect)
        .unwrap_or_else(|| panic!("{words} not painted: {:?}", painted.texts))
}

/// A screen with the menu opened by its key, the gear at `gear`.
fn opened(size: egui::Vec2, gear: Option<Rect>) -> (Screen, DeckUi) {
    let mut screen = Screen::sized(ThemeChoice::Dark, size);
    let mut state = DeckUi::default();
    state.quick.by_key = true;
    let settings = Settings::default();
    let tokens = screen.tokens();
    screen.settle(&mut |ui: &mut egui::Ui| {
        state.quick.gear = gear;
        quick::show(ui, &mut state, &settings, &tokens);
    });
    (screen, state)
}

fn frame(screen: &mut Screen, state: &mut DeckUi, events: Vec<Event>) -> Painted {
    let settings = Settings::default();
    let tokens = screen.tokens();
    let gear = state.quick.gear;
    screen.frame(events, |ui: &mut egui::Ui| {
        state.quick.gear = gear;
        quick::show(ui, state, &settings, &tokens);
    })
}

fn rest(screen: &mut Screen, state: &mut DeckUi, at: egui::Pos2) -> Painted {
    frame(screen, state, vec![Event::PointerMoved(at)]);
    let mut last = frame(screen, state, Vec::new());
    for _ in 0..6 {
        last = frame(screen, state, Vec::new());
    }
    last
}

fn key(screen: &mut Screen, state: &mut DeckUi, key: Key) -> Painted {
    let event = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    frame(screen, state, vec![event(true), event(false)]);
    let mut last = frame(screen, state, Vec::new());
    for _ in 0..3 {
        last = frame(screen, state, Vec::new());
    }
    last
}

/// Where the View submenu's window goes for the menu as drawn: `side_menu`
/// picks the side and the place, on a work area `work` wide.
fn submenu_beside(menu: &Painted, origin_x: f32, work: f32) -> (side_menu::Side, Rect, Rect) {
    let view = rect_of(menu, VIEW);
    let all = rect_of(menu, ALL);
    // Only the menu is drawn: all its texts together span its width.
    let span = menu
        .rects
        .iter()
        .fold(view, |all, (_, rect)| all.union(*rect));
    let menu_x = Rangef::new(span.min.x + origin_x, span.max.x + origin_x);
    let size = vec2(260.0, 420.0);
    let side = side_menu::side(menu_x, Rangef::new(0.0, work), size.x);
    let work_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(work, 1000.0));
    let at = side_menu::place(side, menu_x, view.top(), size, work_rect);
    let menu_rect = Rect::from_x_y_ranges(menu_x, view.top()..=all.bottom());
    (side, Rect::from_min_size(at, size), menu_rect)
}

#[test]
fn enter_on_the_menus_first_row_updates_while_there_is_a_newer_version() {
    let (mut screen, mut state) = opened(vec2(900.0, 700.0), None);
    let menu = frame(&mut screen, &mut state, Vec::new());
    assert!(!menu.texts.iter().any(|text| text.contains("Update")));

    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(900.0, 700.0));
    let mut state = DeckUi::default();
    state.quick.by_key = true;
    state.quick.update = Some("0.6.0".to_string());
    let menu = rest(&mut screen, &mut state, pos2(880.0, 690.0));
    let row = rect_of(&menu, "Update to 0.6.0");
    assert!(row.top() < rect_of(&menu, "Only open windows").top());
    let tokens = screen.tokens();
    let mut picked = None;
    let enter = [true, false].map(|pressed| Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    let mut settings = Settings::default();
    screen.frame(enter.to_vec(), |ui: &mut egui::Ui| {
        picked = quick::show(ui, &mut state, &settings, &tokens).or(picked);
    });
    assert_eq!(picked, Some(Pick::Update));
    assert!(!state.quick.is_open(&screen.ctx), "the menu is done");
    let bridge = crate::core::ui_bridge::create();
    let click = quick::apply(&mut settings, Pick::Update, &bridge.to_host);
    assert_eq!(click, Some(Click::Update));
}

#[test]
fn the_view_submenu_opens_beside_the_menu_and_never_covers_it() {
    let (mut screen, mut state) = opened(vec2(900.0, 700.0), None);
    let menu = frame(&mut screen, &mut state, Vec::new());
    // Fleet at the left of a 1920 wide monitor: room on the right.
    let (side, sub, menu_rect) = submenu_beside(&menu, 100.0, 1920.0);
    assert_eq!(side, side_menu::Side::Right);
    assert!(sub.min.x > menu_rect.max.x, "{sub:?} vs {menu_rect:?}");
    // Fleet against the monitor's right edge: the left side.
    let (side, sub, menu_rect) = submenu_beside(&menu, 1920.0 - 360.0, 1920.0);
    assert_eq!(side, side_menu::Side::Left);
    assert!(sub.max.x < menu_rect.min.x, "{sub:?} vs {menu_rect:?}");
    assert!(!sub.intersects(menu_rect));
}

#[test]
fn a_rest_on_view_opens_its_window_and_all_settings_stays_in_the_menu() {
    let (mut screen, mut state) = opened(vec2(900.0, 700.0), None);
    let menu = frame(&mut screen, &mut state, Vec::new());
    let view = rect_of(&menu, VIEW);
    let all = rect_of(&menu, ALL);
    let before = side_menu::opens();
    let open = rest(&mut screen, &mut state, view.center());
    assert!(open.has(ITEM), "the View items show: {:?}", open.texts);
    assert!(side_menu::opens() > before, "they show in a submenu window");
    assert_eq!(rect_of(&open, ALL), all, "All settings… keeps its place");
}

#[test]
fn the_keys_open_the_view_submenu_and_left_closes_only_it() {
    let (mut screen, mut state) = opened(vec2(900.0, 700.0), None);
    // The first row has the keyboard; Down walks to View.
    let mut painted = frame(&mut screen, &mut state, Vec::new());
    for _ in 0..20 {
        if painted.has(ITEM) {
            break;
        }
        painted = key(&mut screen, &mut state, Key::ArrowDown);
        painted = if painted.has(ITEM) {
            painted
        } else {
            key(&mut screen, &mut state, Key::ArrowRight)
        };
    }
    assert!(
        painted.has(ITEM),
        "Right on View opens it: {:?}",
        painted.texts
    );
    // The headless screen gives the submenu window the menu's keys, so Esc
    // would close the menu too; the Left arrow closes only the submenu.
    let closed = key(&mut screen, &mut state, Key::ArrowLeft);
    assert!(!closed.has(ITEM), "Left closes the submenu");
    assert!(closed.has(ALL), "the menu stays open");
}
