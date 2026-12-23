//! The text size of the list and of the page in the whole window: the
//! wheel and the keys, what stays in its place, and that every size fits.

use egui::{vec2, Event, Key, Modifiers, MouseWheelUnit, Pos2, Rect, TouchPhase, Vec2};
use serde_json::{json, Value};

use super::canvas::Canvas;
use super::deck::Deck;
use super::pictures::{as_mini, deck, paint, save, walked};
use super::screen::{Painted, Screen};
use super::servers_tab::with_server;
use crate::core::config::ThemeChoice;
use crate::core::theme;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::sizes::{Part, LIST_KEY, PAGE_KEY};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{scale, Settings};

const LIST: Pos2 = Pos2::new(150.0, 400.0);
const PAGE: Pos2 = Pos2::new(700.0, 400.0);
/// Ctrl, as Windows' events say it.
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn wheel(deck: &mut Deck, at: Pos2, notches: f32, modifiers: Modifiers) -> Painted {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::ModifiersChanged(modifiers)]);
    let painted = deck.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, notches),
        phase: TouchPhase::Move,
        modifiers,
    }]);
    deck.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
    painted
}

fn larger(deck: &mut Deck, at: Pos2, notches: f32) -> Painted {
    wheel(deck, at, notches, CTRL)
}

fn sizes(deck: &Deck) -> (f32, f32) {
    let sizes = &deck.state.sizes;
    (sizes.factor(Part::List), sizes.factor(Part::Page))
}

fn at(list: u32, page: u32, deck: &mut Deck) {
    deck.settings.list_text = list;
    deck.settings.page_text = page;
}

/// The window with the chat list and the page of a chat.
fn parts() -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, None);
    deck.settle();
    deck
}

/// A task step by step.
fn task(size: Option<[f32; 2]>) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, size);
    walked(&mut deck, "task");
    deck.screen.canvas = None;
    deck.settle();
    deck
}

fn place(painted: &Painted, words: &str, right: bool) -> Rect {
    let found = painted
        .rects
        .iter()
        .find(|(text, rect)| text.contains(words) && (rect.left() > 361.0) == right);
    found
        .unwrap_or_else(|| panic!("{words:?} is not there: {:?}", painted.texts))
        .1
}

fn saved(deck: &Deck) -> Vec<(String, Value)> {
    let of_size = |request| match request {
        HostRequest::SetSetting { key, value, .. } if key == LIST_KEY || key == PAGE_KEY => {
            Some((key, value))
        }
        _ => None,
    };
    deck.requests().into_iter().filter_map(of_size).collect()
}

#[test]
fn the_wheel_with_ctrl_changes_the_part_under_the_mouse_alone() {
    let mut deck = parts();
    assert_eq!(sizes(&deck), (1.0, 1.15), "the page starts larger");
    let before = deck.settle();
    let title = place(&before, "weather-api", false);
    let after = larger(&mut deck, PAGE, 1.0);
    assert_eq!(sizes(&deck), (1.0, 1.2));
    assert!(after.has("120%"));
    assert_eq!(place(&after, "weather-api", false), title, "the list stays");
    let after = larger(&mut deck, LIST, 2.0);
    assert_eq!(sizes(&deck), (1.15, 1.2), "two steps in one frame");
    assert!(after.has("115%"));
    larger(&mut deck, LIST, 0.4);
    assert_eq!(sizes(&deck).0, 1.15, "a touchpad moves in parts of a step");
    larger(&mut deck, LIST, 0.7);
    assert_eq!(sizes(&deck).0, 1.2);
}

#[test]
fn the_sizes_end_at_the_design_size_and_at_twice_that() {
    let mut deck = parts();
    larger(&mut deck, LIST, -3.0);
    larger(&mut deck, PAGE, -3.0);
    assert_eq!(sizes(&deck), (1.0, 1.0));
    larger(&mut deck, LIST, 30.0);
    let painted = larger(&mut deck, PAGE, 30.0);
    assert_eq!(sizes(&deck), (2.0, 2.0));
    assert!(painted.has("200%"));
}

#[test]
fn the_keys_change_the_part_that_has_the_keyboard() {
    let mut deck = parts();
    deck.key_with(Key::Plus, CTRL);
    assert_eq!(sizes(&deck), (1.1, 1.15));
    deck.key_with(Key::F6, Modifiers::NONE);
    assert!(deck.state.page.focused);
    deck.key_with(Key::Equals, CTRL);
    deck.key_with(Key::Plus, CTRL | Modifiers::SHIFT);
    assert_eq!(sizes(&deck), (1.1, 1.3));
    deck.key_with(Key::Minus, CTRL);
    assert_eq!(sizes(&deck), (1.1, 1.2));
    deck.key_with(Key::Num0, CTRL);
    assert_eq!(sizes(&deck), (1.1, 1.15), "back to its own start");
    deck.key(Key::F6);
    deck.key_with(Key::Num0, CTRL);
    assert_eq!(sizes(&deck), (1.0, 1.15));
    assert_eq!(deck.screen.ctx.zoom_factor(), 1.0, "egui's own zoom is off");
    deck.key(Key::Plus);
    assert_eq!(sizes(&deck), (1.0, 1.15), "the key alone does nothing");
}

#[test]
fn a_size_shows_for_a_second_and_is_saved_once() {
    let mut deck = parts();
    saved(&deck);
    larger(&mut deck, PAGE, 1.0);
    larger(&mut deck, PAGE, 1.0);
    let painted = larger(&mut deck, PAGE, 1.0);
    assert!(painted.has("140%") && saved(&deck).is_empty());
    let mut last = painted;
    for _ in 0..12 {
        last = deck.frame(Vec::new());
    }
    assert!(!last.has("140%"), "it is gone");
    assert_eq!(saved(&deck), [(PAGE_KEY.to_string(), json!(140))]);
    let quiet = deck.settle();
    assert!(
        quiet.next.as_secs_f64() > 0.5,
        "nothing draws: {:?}",
        quiet.next
    );
    assert!(saved(&deck).is_empty(), "once");
    let settings = Settings::read(&json!({ PAGE_KEY: 140 }));
    assert_eq!((settings.list_text, settings.page_text), (100, 140));
    let mut again = parts();
    again.settings = settings;
    again.settle();
    assert_eq!(sizes(&again), (1.0, 1.4), "after a restart");
}

#[test]
fn a_window_that_closes_saves_the_last_step() {
    let mut deck = parts();
    saved(&deck);
    larger(&mut deck, LIST, 1.0);
    crate::plugins::fleet::sizes::closing(&mut deck.state, &deck.bridge.to_host);
    assert_eq!(saved(&deck), [(LIST_KEY.to_string(), json!(110))]);
}

#[test]
fn the_wheel_alone_scrolls_at_every_size() {
    for size in [100, 115, 150, 200] {
        for (over, right) in [(LIST, false), (PAGE, true)] {
            let mut deck = parts();
            deck.screen.size.y = 500.0;
            at(size, size, &mut deck);
            let before = deck.settle();
            // The last text that is wholly in the middle of its part.
            let words = before.rects.iter().rev().find(|(text, rect)| {
                (rect.left() > 361.0) == right
                    && rect.left() < 900.0
                    && rect.top() > 250.0
                    && rect.bottom() < 480.0
                    && before.texts.iter().filter(|other| *other == text).count() == 1
            });
            let (words, was) = words.expect("a text").clone();
            wheel(&mut deck, over, -1.0, Modifiers::NONE);
            for _ in 0..5 {
                deck.frame(Vec::new());
            }
            let now = deck.frame(Vec::new());
            let now = now.rects.iter().find(|(text, _)| *text == words);
            let up = was.top() - now.map_or(0.0, |(_, rect)| rect.top());
            assert!(up > 10.0, "{words:?} at {size} %: {up}");
        }
    }
}

#[test]
fn what_is_under_the_mouse_stays_there() {
    // The list, scrolled down, over a row.
    let mut deck = parts();
    deck.screen.size.y = 500.0;
    deck.settle();
    wheel(&mut deck, LIST, -2.0, Modifiers::NONE);
    for _ in 0..5 {
        deck.frame(Vec::new());
    }
    let before = deck.settle();
    let row = before.rects.iter().find(|(text, rect)| {
        rect.left() < 200.0
            && rect.top() > 300.0
            && before.texts.iter().filter(|other| *other == text).count() == 1
    });
    let (words, was) = row.expect("a row").clone();
    for _ in 0..4 {
        let after = larger(&mut deck, was.center(), 1.0);
        let now = place(&after, &words, false);
        assert!(
            now.expand(2.0).y_range().contains(was.center().y),
            "{words:?} from {was:?} to {now:?} at {:?}",
            sizes(&deck)
        );
    }
}

/// The step the user is on in the invented task.
const STEP: &str = "Search for this town";

#[test]
fn a_step_under_the_mouse_stays_while_its_lines_wrap() {
    let mut deck = task(Some([900.0, 600.0]));
    // Its last line: more lines above it wrap at every step.
    let before = deck.settle();
    let over = place(&before, "the forecast of Kyiv", true).center();
    for notches in [1.0, 1.0, 1.0, 2.0, -1.0, -3.0] {
        let after = larger(&mut deck, over, notches);
        let now = place(&after, "the forecast of Kyiv", true);
        assert!(
            now.expand(3.0).y_range().contains(over.y),
            "{over:?}, {now:?} at {:?}",
            sizes(&deck)
        );
    }
}

#[test]
fn the_framed_step_stays_in_view() {
    let mut deck = task(Some([900.0, 500.0]));
    let seen = |painted: &Painted, deck: &Deck| {
        let rect = place(painted, STEP, true);
        assert!(
            rect.top() > 80.0 && rect.bottom() < 500.0,
            "{rect:?} at {:?}",
            sizes(deck)
        );
    };
    for _ in 0..12 {
        // The mouse is at the top of the page, far from the step.
        let painted = larger(&mut deck, Pos2::new(700.0, 150.0), 1.0);
        seen(&painted, &deck);
    }
    let painted = deck.key_with(Key::Num0, CTRL);
    seen(&painted, &deck);
    for _ in 0..12 {
        let painted = deck.key_with(Key::Plus, CTRL);
        seen(&painted, &deck);
    }
    assert_eq!(sizes(&deck).1, 2.0);
}

#[test]
fn a_click_and_a_menu_hit_the_right_row_at_every_size() {
    for size in [115, 150, 200] {
        let mut deck = parts();
        at(size, size, &mut deck);
        let painted = deck.settle();
        let (words, rect) = painted
            .rects
            .iter()
            .filter(|(text, rect)| {
                let lines = deck.lines();
                rect.left() < 300.0
                    && lines.iter().any(
                        |line| matches!(line, super::Line::Chat(row) if row.chat.title == *text),
                    )
            })
            .nth(3)
            .expect("a chat")
            .clone();
        deck.click(rect.center());
        let picked = deck.state.selected.clone();
        let Some(Pick::Chat(id)) = picked else {
            panic!("no chat is picked at {size} %");
        };
        let chat = deck
            .state
            .chats
            .iter()
            .find(|chat| *chat.id.to_string() == id);
        assert_eq!(chat.expect("the chat").title, words, "{size} %");
        deck.right_click(rect.center());
        let menu = deck.settle();
        let copy = menu.at("Copy");
        assert!(copy.x > rect.center().x && copy.x < 700.0, "{copy:?}");
        let tall = place(&menu, "Copy", copy.x > 361.0).height();
        assert!(tall > 14.0 * size as f32 / 100.0, "the menu is as large");
        deck.key(Key::Escape);
    }
}

#[test]
fn letters_are_made_for_the_pixels_they_cover() {
    let words = "Sharp letters, 0123456789";
    for pixels in [1.0, 1.25, 1.75] {
        for factor in [1.15, 1.5, 2.0] {
            let mesh = |own: bool| {
                let mut screen = Screen::new(ThemeChoice::Dark);
                screen.canvas = Some(Canvas::new(pixels));
                let mut drawn = Vec::new();
                for _ in 0..3 {
                    drawn.clear();
                    screen.frame(Vec::new(), |ui| {
                        let rect = Rect::from_min_size(Pos2::new(20.0, 30.0), vec2(300.0, 300.0));
                        let colour = egui::Color32::WHITE;
                        let lay = |ui: &egui::Ui, size: f32| {
                            let font = theme::regular(size);
                            ui.painter().layout_no_wrap(words.to_string(), font, colour)
                        };
                        let galley = if own {
                            scale::show(ui, "sharp", rect, factor, |ui| lay(ui, 14.0))
                        } else {
                            lay(ui, 14.0 * factor)
                        };
                        let points = if own { factor } else { 1.0 };
                        assert!((galley.pixels_per_point - pixels * points).abs() < 0.001);
                        drawn = galley.rows[0]
                            .visuals
                            .mesh
                            .vertices
                            .iter()
                            .map(|vertex| (vertex.pos.to_vec2() * points * pixels, vertex.uv))
                            .collect::<Vec<(Vec2, Pos2)>>();
                    });
                }
                drawn
            };
            let (own, native) = (mesh(true), mesh(false));
            assert_eq!(own.len(), native.len());
            let letters = |mesh: &[(Vec2, Pos2)]| -> Vec<(i32, i32, i32, i32)> {
                mesh.as_chunks::<4>()
                    .0
                    .iter()
                    .map(|quad| {
                        let size = quad[3].0 - quad[0].0;
                        let from = quad[3].1 - quad[0].1;
                        let whole = |value: f32| (value * 100.0).round() as i32;
                        (whole(size.x), whole(size.y), whole(from.x), whole(from.y))
                    })
                    .collect()
            };
            // A letter covers as many pixels as its picture has, the same
            // number as when it is laid out at that size without a part.
            for (letter, other) in letters(&own).iter().zip(letters(&native)) {
                assert!((letter.0 - letter.2).abs() <= 2, "{letter:?} {factor}");
                assert!((letter.1 - letter.3).abs() <= 2, "{letter:?} {factor}");
                assert!((letter.0 - other.0).abs() <= 2, "{letter:?} {other:?}");
            }
        }
    }
}

/// The scenes every size is looked at in.
fn scenes(percent: u32) -> Vec<(&'static str, Deck)> {
    let dark = ThemeChoice::Dark;
    let mut all = Vec::new();
    for (name, size) in [
        ("tall", None),
        ("half", Some([800.0, 900.0])),
        ("narrow", Some([300.0, 900.0])),
    ] {
        let tab = |tab: Tab| {
            let mut deck = deck("parts", dark, size);
            deck.state.news.tab = tab;
            deck
        };
        all.push((name, tab(Tab::Chats)));
        all.push((name, tab(Tab::News)));
        all.push((name, tab(Tab::Waits)));
        all.push((name, tab(Tab::Stats)));
        all.push((name, tab(Tab::Tasks)));
        // Its name is its own: the tests run side by side.
        let mut servers = with_server(&format!("rdesize{percent}{name}"));
        let wide = size.unwrap_or([1463.0, 1598.0]);
        servers.screen = Screen::sized(dark, vec2(wide[0], wide[1]));
        servers.state.news.tab = Tab::Servers;
        all.push((name, servers));
        for scene in ["list", "task", "note", "end", "decision"] {
            if size.is_none_or(|size| size[0] >= 800.0) {
                let mut deck = deck("parts", dark, size);
                walked(&mut deck, scene);
                deck.screen.canvas = None;
                all.push((name, deck));
            }
        }
    }
    all
}

#[test]
fn every_text_fits_at_100() {
    every_text_fits(100);
}

#[test]
fn every_text_fits_at_115() {
    every_text_fits(115);
}

#[test]
fn every_text_fits_at_150() {
    every_text_fits(150);
}

#[test]
fn every_text_fits_at_200() {
    every_text_fits(200);
}

/// Every text is large enough and inside its part, and covers no other.
fn every_text_fits(size: u32) {
    let mut wrong = Vec::new();
    for (name, mut deck) in scenes(size) {
        at(size, size, &mut deck);
        let mut painted = deck.settle();
        // The field of the note scrolls what is typed in it.
        painted
            .cut
            .retain(|text| !text.starts_with("Only five days"));
        let scene = (size, name, deck.state.news.tab, deck.state.page.focused);
        let clashes = painted.clashes();
        if !painted.cut.is_empty() || !clashes.is_empty() {
            wrong.push(format!("{scene:?} {:?} {:?}", painted.cut, clashes));
        }
        // The tabs may grow less than the rest, never under 12 px.
        let smallest = painted.smallest * size as f32 / 100.0;
        assert!(smallest >= 11.99, "{scene:?}: {smallest}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_mini_column_grows_with_the_list_and_stays_inside_its_window() {
    let mut first: Vec<Rect> = Vec::new();
    for size in [100, 115, 150, 200] {
        let factor = size as f32 / 100.0;
        let mut deck = deck("mini", ThemeChoice::Dark, None);
        as_mini(&mut deck);
        at(size, 100, &mut deck);
        deck.screen.size = crate::plugins::fleet::mini::window(deck.screen.size, factor);
        let painted = deck.settle();
        assert!(painted.cut.is_empty() && painted.clashes().is_empty());
        let window = Rect::from_min_size(Pos2::ZERO, deck.screen.size).expand(0.5);
        assert!(painted.images.iter().all(|one| window.contains_rect(*one)));
        if first.is_empty() {
            first = painted.images.clone();
            assert!(first.len() > 5, "the chats' own icons");
        }
        for (one, start) in painted.images.iter().zip(&first).skip(1) {
            // An icon covers whole pixels, also the one it is compared with.
            let off = one.width() - start.width() * factor;
            assert!(off.abs() <= 0.5 + factor, "{off} at {size} %");
        }
    }
}

/// The page at 150 % beside the same page in a window with 150 % scaling,
/// to compare their letters: `sharp-150` and `sharp-native`.
#[test]
#[ignore]
fn text_size_sharp_pictures() {
    let dark = ThemeChoice::Dark;
    for (name, size, scale) in [
        ("sharp-150", [1461.0, 900.0], 1.0),
        ("sharp-native", [1094.0, 700.0], 1.5),
    ] {
        let mut deck = deck("parts", dark, Some(size));
        walked(&mut deck, "task");
        // Pictures of `walked` have a canvas of one pixel for a point.
        deck.screen.canvas = Some(Canvas::new(scale));
        deck.screen.ctx = Screen::new(dark).ctx;
        at(100, if scale == 1.0 { 150 } else { 100 }, &mut deck);
        let file = format!("target/shots/text-size/{name}.png");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        paint(&root.join(file), scale, deck);
    }
}

#[test]
#[ignore]
fn text_size_pictures() {
    // Part of a picture's name, to paint only some of them.
    let only = std::env::var("SHOTS").unwrap_or_default();
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for size in [100, 115, 150, 200] {
        let modes = if size == 150 {
            vec![dark, light]
        } else {
            vec![dark]
        };
        for mode in modes {
            for (name, window) in [
                ("tall", None),
                ("half", Some([800.0, 900.0])),
                ("narrow", Some([300.0, 900.0])),
            ] {
                for tab in [Tab::Chats, Tab::News, Tab::Waits, Tab::Stats, Tab::Tasks] {
                    let scene = format!("{size}-{name}-{tab:?}").to_lowercase();
                    if !scene.contains(&only) {
                        continue;
                    }
                    let mut deck = deck("parts", mode, window);
                    deck.state.news.tab = tab;
                    at(size, size, &mut deck);
                    save("text-size", &scene, mode, deck);
                }
                for page in ["list", "task", "end"] {
                    if name == "narrow" {
                        continue;
                    }
                    let mut deck = deck("parts", mode, window);
                    walked(&mut deck, page);
                    at(size, size, &mut deck);
                    save(
                        "text-size",
                        &format!("{size}-{name}-walk-{page}"),
                        mode,
                        deck,
                    );
                }
            }
            let mut deck = deck("mini", mode, None);
            as_mini(&mut deck);
            at(size, size, &mut deck);
            deck.screen.size =
                crate::plugins::fleet::mini::window(deck.screen.size, size as f32 / 100.0);
            save("text-size", &format!("{size}-mini"), mode, deck);
        }
    }
}
