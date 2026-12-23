//! The remark icon on the Tasks page: one click, or R, copies a line that
//! names the task or the step, and opens the project's chat.

use egui::{vec2, Event, Key, Pos2, Rect};

use super::deck::Deck;
use super::pictures::{deck, save, walked};
use super::screen::Painted;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::walk;

const TASK: &str = "weather-api, task 2 \"Test the forecast on the phone\"";
const PHONE: &str = "2. Test the forecast on the phone";
const FIFTH: &str = "step 5 \"Search for this town and tap the first result. Kyiv, Ukraine\"";

/// A scene of the Tasks page, its chats with a window of their own.
fn scene(name: &str, percent: u32) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([1100.0, 1200.0]));
    for chat in &mut deck.state.chats {
        chat.window = Some(1234.into());
    }
    walked(&mut deck, name);
    deck.screen.canvas = None;
    deck.settings.page_text = percent;
    deck.settle();
    deck.requests();
    deck
}

fn clip(deck: &Deck) -> Vec<&str> {
    let clip = deck.state.page.walk.clip.iter();
    clip.map(String::as_str).collect()
}

fn opened(deck: &Deck) -> usize {
    let forward = ArrangeAction::Activate(1234);
    let is = |request: &HostRequest| matches!(request, HostRequest::Arrange { action, .. } if *action == forward);
    deck.requests().iter().filter(|request| is(request)).count()
}

fn at_right(painted: &Painted, words: &str) -> Rect {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, rect)| text.contains(words) && rect.left() > 361.0);
    found
        .unwrap_or_else(|| panic!("{words:?}: {:?}", painted.texts))
        .1
}

/// The mouse goes to the row, and then to the small square button that is
/// on its first line now.
fn click_icon(deck: &mut Deck, row: Rect, percent: u32) -> bool {
    let factor = percent as f32 / 100.0;
    let line = row.top() + 9.0 * factor;
    deck.rest(Pos2::new(row.left() + 5.0, line), 1);
    let ctx = deck.screen.ctx.clone();
    // egui waits for ever when one of its locks is asked for in another.
    let widgets: Vec<_> = ctx.viewport(|viewport| {
        let layers = viewport.prev_pass.widgets.layers();
        layers
            .flat_map(|(layer, all)| all.iter().map(|widget| (*layer, widget.rect)))
            .collect()
    });
    let side = 22.0 * factor;
    let mut places = widgets.into_iter().map(|(layer, rect)| {
        let to = ctx.layer_transform_to_global(layer).unwrap_or_default();
        to * rect
    });
    let place = places.find(|rect| {
        (rect.width() - side).abs() < 0.1
            && (rect.height() - side).abs() < 0.1
            && rect.y_range().contains(line)
    });
    let Some(at) = place.map(|rect| rect.center()) else {
        return false;
    };
    let tip = deck.rest(at, 8);
    deck.click(at);
    tip.has("for a remark (R)")
}

#[test]
fn r_copies_the_framed_step_and_opens_the_chat() {
    let mut deck = scene("task", 115);
    deck.key(Key::R);
    assert_eq!(clip(&deck), [format!("{TASK}, {FIFTH}: ")]);
    assert_eq!(opened(&deck), 1);
    let painted = deck.frame(Vec::new());
    assert!(painted.has("Copied") && painted.has("4 of 9 done"));
    for _ in 0..20 {
        deck.frame(Vec::new());
    }
    assert!(!deck.settle().has("Copied"), "only for a moment");
    // From a link too: the step in the frame is meant.
    deck.key(Key::End);
    deck.key(Key::ArrowDown);
    deck.key(Key::R);
    assert_eq!(clip(&deck).len(), 2);
}

#[test]
fn r_in_the_list_copies_the_task_the_keys_are_on() {
    let mut deck = scene("list", 115);
    deck.key(Key::R);
    assert_eq!(clip(&deck), [format!("{TASK}: ")]);
    deck.key(Key::ArrowDown);
    deck.key(Key::R);
    assert_eq!(
        clip(&deck)[1],
        "weather-api, task 3 \"Look at the new map colours\": "
    );
    assert_eq!(opened(&deck), 2);
}

#[test]
fn with_every_step_done_r_is_about_the_task() {
    let mut deck = scene("end", 115);
    deck.key(Key::R);
    assert_eq!(clip(&deck), [format!("{TASK}: ")]);
    let project = std::path::Path::new("C:\\code\\weather-api");
    let walk = deck.state.tasks.walk(project, 2).expect("what was done");
    assert_eq!(walk.reported, None, "a remark is no report");
}

#[test]
fn r_is_a_letter_while_the_note_is_typed() {
    let mut deck = scene("note", 115);
    deck.frame(vec![Event::Text("r".to_string())]);
    deck.key(Key::R);
    assert!(clip(&deck).is_empty());
    let painted = deck.settle();
    assert!(painted.has("the last one is emptyr"), "{:?}", painted.texts);
}

#[test]
fn with_no_chat_it_only_copies() {
    let mut deck = scene("over", 115);
    let project = std::path::Path::new("C:\\code\\weather-api");
    walk::open_from_tab(&mut deck.state, project, 2);
    deck.settle();
    deck.requests();
    deck.key(Key::R);
    assert_eq!(clip(&deck).len(), 1);
    assert_eq!(opened(&deck), 0);
    assert!(deck.frame(Vec::new()).has("Copied"));
}

#[test]
fn the_icon_is_in_reach_on_the_title_the_steps_and_the_list() {
    for percent in [100, 200] {
        for (words, line) in [
            (PHONE, format!("{TASK}: ")),
            ("Search for this", format!("{TASK}, {FIFTH}: ")),
            (
                "1-3. The app is",
                format!("{TASK}, steps 1-3 \"The app is installed and opens\": "),
            ),
            ("8. Tap Cancel", format!("{TASK}, step 8 \"Tap Cancel\": ")),
        ] {
            let mut deck = scene("task", percent);
            deck.screen.size = vec2(1100.0, 1900.0);
            let row = at_right(&deck.settle(), words);
            assert!(
                click_icon(&mut deck, row, percent),
                "{words:?} at {percent} %"
            );
            assert_eq!(clip(&deck), [line]);
            assert_eq!(opened(&deck), 1);
        }
        let mut deck = scene("list", percent);
        let row = at_right(&deck.settle(), "1. Approve");
        assert!(
            click_icon(&mut deck, row, percent),
            "the list at {percent} %"
        );
        assert_eq!(
            clip(&deck),
            ["weather-api, task 1 \"Approve the new rate limit\": "]
        );
        assert!(deck.settle().has("Continue"), "the task stays closed");
    }
}

#[test]
fn the_words_at_the_right_stay_where_they_are() {
    let mut deck = scene("task", 115);
    deck.frame(vec![Event::PointerMoved(Pos2::new(5.0, 5.0))]);
    let before = deck.settle();
    let (step, who) = (at_right(&before, "4. Pull the"), at_right(&before, "you, "));
    deck.frame(vec![Event::PointerMoved(step.center())]);
    let after = deck.settle();
    assert_eq!(at_right(&after, "you, "), who);
    assert_eq!(at_right(&after, "4. Pull the"), step);
}

#[test]
#[ignore]
fn remark_pictures() {
    for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
        for (name, words) in [
            ("task", "8. Tap Cancel"),
            ("done", "1-3. "),
            ("list", "4. Try"),
        ] {
            let mut deck = deck("parts", mode, Some([1100.0, 900.0]));
            walked(&mut deck, if name == "list" { "list" } else { "task" });
            let row = at_right(&deck.settle(), words);
            deck.frame(vec![Event::PointerMoved(row.center())]);
            save("remark", name, mode, deck);
        }
        let mut deck = deck("parts", mode, Some([800.0, 900.0]));
        walked(&mut deck, "task");
        deck.state.news.tab = Tab::Chats;
        deck.settings.page_text = 200;
        deck.settle();
        deck.key(Key::R);
        save("remark", "copied-200", mode, deck);
    }
}
