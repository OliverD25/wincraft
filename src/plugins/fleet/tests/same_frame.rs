//! A key or a click shows its effect in the very frame it came with
//! (`again`), and the measuring looks at the picture that was painted.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{Event, Key, Modifiers, Rect};

use super::deck::Deck;
use super::pictures;
use super::screen::Painted;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::again::Stands;
use crate::plugins::fleet::measure::meter::{Effect, Meter};
use crate::plugins::fleet::measure::script::{button, press, release, CTRL};
use crate::plugins::fleet::motion::Animate;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::window::{viewport_id, Pick};

type Picture = (Vec<(String, Rect)>, Vec<(Rect, egui::Color32)>);

fn picture(painted: &Painted) -> Picture {
    let texts = painted.rects.iter();
    let boxes = painted.boxes.iter().filter(|(_, fill)| fill.a() > 0);
    (texts.cloned().collect(), boxes.copied().collect())
}

/// The invented chats in a window with both parts, with nothing that moves
/// by itself.
fn parts() -> Deck {
    let size = Some([1100.0, 1200.0]);
    let mut deck = pictures::deck("parts", ThemeChoice::Dark, size);
    deck.settings.animate = Animate::Never;
    deck.settle();
    deck
}

/// These events change the picture in their own frame, and the next frame
/// has nothing to add.
fn at_once(deck: &mut Deck, events: Vec<Event>, what: &str) {
    let before = picture(&deck.frame(Vec::new()));
    let now = picture(&deck.frame(events));
    let next = picture(&deck.frame(Vec::new()));
    assert!(before != now, "{what}: the old picture");
    same(&now, &next, what);
}

/// At the same place. A bar that shows how much of a time has passed grows a
/// little between two frames; what is laid out anew moves by a pixel or more.
fn there(a: &Rect, b: &Rect) -> bool {
    let moved = (a.min - b.min).abs().max((a.max - b.max).abs());
    moved.max_elem() < 0.3
}

/// The next frame has nothing to add to this one.
fn same(now: &Picture, next: &Picture, what: &str) {
    let late = |a: &Picture, b: &Picture| -> Vec<String> {
        let texts = b.0.iter().filter(|(text, at)| {
            let mut known = a.0.iter();
            !known.any(|(other, place)| other == text && there(place, at))
        });
        let boxes = b.1.iter().filter(|(at, fill)| {
            let mut known = a.1.iter();
            !known.any(|(place, other)| other == fill && there(place, at))
        });
        let texts = texts.map(|text| format!("{text:?}"));
        texts.chain(boxes.map(|one| format!("{one:?}"))).collect()
    };
    let (came, went) = (late(now, next), late(next, now));
    let as_many = (now.0.len(), now.1.len()) == (next.0.len(), next.1.len());
    assert!(
        came.is_empty() && went.is_empty() && as_many,
        "{what}: a frame later came {came:?}, went {went:?}"
    );
}

fn key(deck: &mut Deck, key: Key, held: Modifiers, what: &str) {
    at_once(deck, press(key, held), what);
    deck.frame(release(key));
}

#[test]
fn a_key_gives_the_new_picture_in_its_own_frame() {
    let mut deck = parts();
    let first = deck.state.selected.clone();
    key(&mut deck, Key::ArrowDown, Modifiers::NONE, "Down");
    assert_ne!(deck.state.selected, first);
    key(&mut deck, Key::ArrowUp, Modifiers::NONE, "Up");
    assert_eq!(deck.state.selected, first, "one key is one step");
    for _ in 0..5 {
        key(&mut deck, Key::PageDown, Modifiers::ALT, "a tab");
    }
    deck.state.news.tab = Tab::Chats;
    deck.settle();
    for _ in 0..4 {
        key(&mut deck, Key::PageDown, CTRL, "a page");
    }
}

#[test]
fn a_typed_letter_filters_the_list_in_its_own_frame() {
    let mut deck = parts();
    deck.frame(press(Key::F, CTRL));
    deck.frame(release(Key::F));
    deck.settle();
    at_once(&mut deck, vec![Event::Text("e".into())], "a letter");
    at_once(&mut deck, vec![Event::Text("r".into())], "another one");
    assert_eq!(deck.state.find.text, "er");
    key(&mut deck, Key::Backspace, Modifiers::NONE, "Backspace");
    assert_eq!(deck.state.find.text, "e");
}

#[test]
fn a_click_and_a_fold_show_in_their_own_frame() {
    let mut deck = parts();
    let rows: Vec<String> = deck.state.chats.iter().map(|c| c.title.clone()).collect();
    let painted = deck.settle();
    let other = painted.rects.iter().find(|(text, rect)| {
        let picked = matches!(&deck.state.selected, Some(Pick::Chat(id))
            if deck.state.chats.iter().any(|c| c.id == id.as_str() && c.title == *text));
        rect.left() < 300.0 && rows.contains(text) && !picked
    });
    let at = other.expect("a row").1.center();
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(button(at, true));
    let before = deck.state.selected.clone();
    let now = picture(&deck.frame(button(at, false)));
    let next = picture(&deck.frame(Vec::new()));
    assert_ne!(deck.state.selected, before, "the click picks");
    same(&now, &next, "the click");
    deck.frame(vec![Event::PointerGone]);

    let group = deck.state.saved.groups[0].id.clone();
    deck.state.selected = Some(Pick::Group(group));
    deck.state.scroll_to_selected = true;
    for _ in 0..20 {
        deck.settle();
    }
    key(&mut deck, Key::ArrowLeft, Modifiers::NONE, "a fold");
}

/// Nothing changed, so the frame is laid out once.
#[test]
fn a_quiet_frame_is_laid_out_once() {
    let mut deck = parts();
    let ctx = deck.screen.ctx.clone();
    let mut passes = |events| {
        let before = ctx.cumulative_pass_nr();
        deck.frame(events);
        ctx.cumulative_pass_nr() - before
    };
    assert_eq!(passes(Vec::new()), 1);
    assert_eq!(passes(press(Key::ArrowDown, Modifiers::NONE)), 2);
    assert_eq!(passes(release(Key::ArrowDown)), 1);
}

/// One frame of a made-up window: it draws the page's name and reads the
/// key after it, as Fleet's does.
fn frame(ctx: &egui::Context, meter: &Meter, passes: &Mutex<usize>) {
    let input = egui::RawInput {
        viewport_id: viewport_id(),
        viewports: std::iter::once((viewport_id(), egui::ViewportInfo::default())).collect(),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        *passes.lock().expect("a count") += 1;
        let mut state = meter.state.lock().expect("the state");
        let stands = Stands::of(&state);
        ui.label(format!("{:?}", state.page.page));
        if ui.input(|i| i.key_pressed(Key::PageDown)) {
            state.page.page = Page::Roadmap;
        }
        stands.draw_again(ui.ctx(), &state);
    });
    output.textures_delta.clear();
}

#[test]
fn the_time_of_an_answer_ends_with_the_picture_that_was_painted() {
    let ctx = egui::Context::default();
    let meter = Arc::new(Meter::new(&Arc::default(), &Arc::default()));
    Arc::clone(&meter).join(&ctx);
    let passes = Mutex::new(0);
    let count = || *passes.lock().expect("a count");
    frame(&ctx, &meter, &passes);
    let before = count();
    meter.wish(press(Key::PageDown, CTRL), Effect::Page, false);
    frame(&ctx, &meter, &passes);
    assert_eq!(count(), before + 2, "laid out twice");
    let nothing = Duration::ZERO;
    assert!(meter.look().page == Page::Roadmap, "it saw the new picture");
    // The next frame begins once Windows has this one: that ends the time.
    frame(&ctx, &meter, &passes);
    let answer = meter.wait(nothing).expect("one frame was enough");
    assert!(answer.total >= answer.built, "both layouts count");
}

/// The user sees the picture of the first frame a new window draws in its
/// place (`reveal`), so nothing may move after it.
#[test]
fn the_first_picture_of_a_new_window_is_the_right_one() {
    // The page's text comes from a thread, whenever that is done.
    let waits = |picture: &Picture| {
        let mut texts = picture.0.iter();
        texts.any(|(text, _)| text == "Reading this chat\u{2026}")
    };
    for size in [[1100.0, 1200.0], [360.0, 640.0]] {
        let mut deck = pictures::deck("parts", ThemeChoice::Dark, Some(size));
        deck.settings.animate = Animate::Never;
        // The frame that shows the window covered draws nothing.
        deck.screen.frame(Vec::new(), &mut |_: &mut egui::Ui| {});
        let first = picture(&deck.frame(Vec::new()));
        let next = picture(&deck.frame(Vec::new()));
        if waits(&first) == waits(&next) {
            same(&first, &next, &format!("the first picture at {size:?}"));
        }
    }
}
