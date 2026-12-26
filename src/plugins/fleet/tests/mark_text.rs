//! Marking text on the Tasks page with the mouse, and copying it.

use std::sync::Arc;

use egui::{pos2, vec2, Color32, CursorIcon, Event, Key, Modifiers, PointerButton, Pos2, Rect};

use super::deck::Deck;
use super::pictures::{deck, walked};
use super::screen::Painted;
use crate::core::config::ThemeChoice;
use crate::core::theme;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::tasks::progress::Walk;

pub(super) const FIFTH: &str = "5. Search for this town and tap the first result.";
const SEE_FIFTH: &str = "You see: the forecast of Kyiv, with seven days.";
pub(super) const SIXTH: &str = "6. Turn the phone to the side.";
pub(super) const SEE_SIXTH: &str = "You see: the week as a chart.";
pub(super) const PHONE: &str = "2. Test the forecast on the phone";
pub(super) const COLOURS: &str = "3. Look at the new map colours";

fn scene(name: &str, percent: u32) -> Deck {
    sized(name, percent, [1100.0, 1300.0])
}

fn sized(name: &str, percent: u32, size: [f32; 2]) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some(size));
    walked(&mut deck, name);
    deck.screen.canvas = None;
    deck.settings.page_text = percent;
    deck.settle();
    deck
}

/// The Tasks page with this text in the task that is open.
fn with_text(raw: &str, percent: u32) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([1100.0, 1200.0]));
    let projects = deck.state.tasks.projects.as_mut();
    let projects = Arc::make_mut(projects.expect("the projects"));
    let weather = projects.iter_mut().find(|one| one.name == "weather-api");
    let weather = weather.expect("the project");
    let tasks = Arc::make_mut(&mut weather.tasks);
    let task = tasks.iter_mut().find(|task| task.number == 2);
    task.expect("the task").raw = raw.to_string();
    weather.modified += std::time::Duration::from_secs(1);
    walked(&mut deck, "task");
    deck.screen.canvas = None;
    deck.settings.page_text = percent;
    deck.settle();
    deck
}

/// The Tasks page with a task of `steps` steps.
pub(super) fn long_task(steps: usize, percent: u32) -> Deck {
    let step = |step| {
        format!(
            "- [ ] {step}. Open page {step} and press **Save**, then run `save {step}` in the window.\n  \
             You see: the words \"Saved {step}\" at the top of the page, for a moment.\n"
        )
    };
    with_text(&(1..=steps).map(step).collect::<String>(), percent)
}

pub(super) fn at_right(painted: &Painted, words: &str) -> Rect {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, rect)| text.contains(words) && rect.left() > 361.0);
    let found = found.unwrap_or_else(|| panic!("{words:?}: {:?}", painted.texts));
    found.1
}

/// How many corners the shapes of a text have; a marked one has more.
fn corners(painted: &Painted, words: &str) -> usize {
    let mut all = painted.rects.iter().zip(&painted.corners);
    let found = all.find(|((text, rect), _)| text.contains(words) && rect.left() > 361.0);
    *found.expect("the text").1
}

fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn press(deck: &mut Deck, at: Pos2) {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(Vec::new());
    deck.frame(vec![button(at, true)]);
}

/// The mouse goes down at `from`, moves to `to` and lets go there.
fn drag(deck: &mut Deck, from: Pos2, to: Pos2) -> Painted {
    press(deck, from);
    for part in [0.3, 0.7, 1.0] {
        deck.frame(vec![Event::PointerMoved(from + (to - from) * part)]);
    }
    deck.frame(vec![button(to, false)]);
    deck.frame(Vec::new())
}

/// The first place in the text with `from` and the last one in the text
/// with `to`.
fn between(deck: &mut Deck, from: &str, to: &str) -> (Pos2, Pos2) {
    let painted = deck.settle();
    let (from, to) = (at_right(&painted, from), at_right(&painted, to));
    let (first, last) = (from.left_top() + vec2(0.5, 6.0), to.right_bottom());
    (first, last - vec2(0.5, 6.0))
}

pub(super) fn mark(deck: &mut Deck, from: &str, to: &str) -> Painted {
    let (from, to) = between(deck, from, to);
    drag(deck, from, to)
}

/// Marks from the first step to the end of the page.
pub(super) fn mark_all(deck: &mut Deck) {
    let from = at_right(&deck.settle(), "1. Open page 1").left_top();
    press(deck, from + vec2(0.5, 6.0));
    let edge = pos2(from.x, 1400.0);
    for _ in 0..1500 {
        deck.frame(vec![Event::PointerMoved(edge)]);
    }
    deck.frame(vec![button(edge, false)]);
    assert!(copied(deck).lines().count() > 390);
}

/// The place of a word in a text of one line.
pub(super) fn on_word(deck: &mut Deck, text: &str, word: &str, size: f32) -> Pos2 {
    let painted = deck.settle();
    let rect = at_right(&painted, text);
    let before = &text[..text.find(word).expect("the word")];
    let wide = |words: &str| {
        let font = theme::regular(size);
        let laid = |fonts: &mut egui::epaint::text::FontsView<'_>| {
            fonts.layout_no_wrap(words.to_string(), font, Color32::WHITE)
        };
        deck.screen.ctx.fonts_mut(laid).size().x
    };
    let factor = deck.settings.page_text as f32 / 100.0;
    let x = wide(before) + wide(word) / 2.0;
    pos2(rect.left() + x * factor, rect.center().y)
}

pub(super) fn clicks(deck: &mut Deck, at: Pos2, times: usize) -> Painted {
    deck.frame(vec![Event::PointerMoved(at)]);
    // Long enough after the last click.
    deck.settle();
    for _ in 0..times {
        deck.frame(vec![button(at, true)]);
        deck.frame(vec![button(at, false)]);
    }
    deck.frame(Vec::new())
}

fn clip(deck: &Deck) -> Vec<&str> {
    let clip = deck.state.page.walk.clip.iter();
    clip.map(String::as_str).collect()
}

/// What Ctrl+C copies now; empty for nothing.
fn copied(deck: &mut Deck) -> String {
    let before = clip(deck).len();
    deck.frame(vec![Event::Copy]);
    clip(deck)[before..].join("|")
}

fn walk(deck: &Deck) -> Walk {
    let project = std::path::Path::new("C:\\code\\weather-api");
    let walk = deck.state.tasks.walk(project, 2);
    walk.cloned().unwrap_or_default()
}

/// The number of the task that is open, by its large title.
fn open_task(deck: &mut Deck) -> Option<String> {
    let painted = deck.settle();
    let factor = deck.settings.page_text as f32 / 100.0;
    let all = painted.rects.iter().filter(|(_, rect)| rect.left() > 361.0);
    let large = |rect: &Rect| (rect.height() - 26.0 * factor).abs() < 1.0;
    let title = all.clone().find(|(_, rect)| large(rect))?;
    let open = painted.has("\u{2039} All tasks");
    open.then(|| title.0.split('.').next().unwrap_or_default().to_string())
}

#[test]
fn a_drag_marks_a_part_of_a_text() {
    for percent in [100, 115, 200] {
        let mut deck = scene("task", percent);
        let before = corners(&deck.settle(), SEE_SIXTH);
        let from = on_word(&mut deck, SEE_SIXTH, "the week", 14.0);
        let rect = at_right(&deck.settle(), SEE_SIXTH);
        let painted = drag(&mut deck, from, pos2(rect.right() - 0.5, from.y));
        assert!(corners(&painted, SEE_SIXTH) > before, "it shows");
        let words = copied(&mut deck);
        assert!(SEE_SIXTH.ends_with(&words), "{words:?}");
        assert!(
            words.ends_with(" as a chart.") && words.len() < 24,
            "{words:?}"
        );
        assert_eq!(walk(&deck).on, walk(&scene("task", percent)).on);
    }
}

#[test]
fn a_drag_over_several_steps_copies_their_lines_without_the_buttons() {
    let whole = [FIFTH, "Kyiv, Ukraine", SEE_FIFTH, SIXTH, SEE_SIXTH].join("\n");
    for percent in [100, 115, 200] {
        let mut deck = scene("task", percent);
        mark(&mut deck, FIFTH, SEE_SIXTH);
        assert_eq!(copied(&mut deck), whole, "{percent}%");
        let (from, to) = between(&mut deck, FIFTH, SEE_SIXTH);
        drag(&mut deck, to, from);
        assert_eq!(copied(&mut deck), whole, "upwards, {percent}%");
    }
}

#[test]
fn all_text_of_a_task_can_be_marked() {
    let mut deck = sized("task", 115, [1100.0, 1500.0]);
    let fold = at_right(&deck.settle(), "Why and history").center();
    deck.click(fold);
    mark(&mut deck, PHONE, "The old forecast had");
    let copied = copied(&mut deck);
    let lines: Vec<&str> = copied.lines().collect();
    let first = [
        "2. Test the forecast on the phone",
        "Ready to test, on version 1.4 \u{b7} you do: open the app and look at three screens",
        "4 of 9 done \u{b7} about 3 min left",
        "Part A. The first screen",
        "1-3. The app is installed and opens.  by an agent, 21 Dec",
    ];
    assert_eq!(lines[..5], first);
    assert!(lines[5].starts_with("4. Pull the list down.  you, "));
    assert_eq!(lines[6..8], ["Part B. Another town", FIFTH]);
    assert!(lines.contains(&"Done when: steps 4 to 9 work."));
    let last = lines.last().expect("a line");
    assert!(last.starts_with("The old forecast had five days"));
    for word in [
        "Copy",
        "Done  ",
        "Looks wrong",
        "Why and history",
        "Esc",
        "All tasks",
    ] {
        assert!(!copied.contains(word), "{word} in {copied:?}");
    }
}

#[test]
fn the_report_can_be_marked() {
    let mut deck = scene("end", 115);
    mark(
        &mut deck,
        "You went through every step.",
        "After it the list shows",
    );
    let copied = copied(&mut deck);
    assert!(copied.starts_with("You went through every step.\n"));
    assert!(copied.contains("\n2 done"), "{copied:?}");
    assert!(!copied.contains("Next task"), "{copied:?}");
}

#[test]
fn a_click_stays_a_click() {
    let mut deck = scene("task", 115);
    let at = at_right(&deck.settle(), SIXTH).center();
    // A hand is never quite still.
    press(&mut deck, at);
    deck.frame(vec![Event::PointerMoved(at + vec2(4.0, 1.0))]);
    deck.frame(vec![button(at + vec2(4.0, 1.0), false)]);
    let painted = deck.settle();
    assert_eq!(copied(&mut deck), "");
    let frame = at_right(&painted, "Done").top();
    assert!(
        frame > at_right(&painted, SEE_SIXTH).top(),
        "step 6 has the frame"
    );
}

#[test]
fn a_drag_from_a_box_or_a_button_does_nothing() {
    let mut deck = scene("task", 115);
    let painted = deck.settle();
    let step = at_right(&painted, "7. Tap");
    let end = at_right(&painted, "8. Tap").center();
    let places = [
        step.left_center() - vec2(20.0, 0.0),
        at_right(&painted, "Looks wrong").center(),
        at_right(&painted, "Copy").center(),
        at_right(&painted, "Open the file").center(),
    ];
    let before = format!("{:?}", walk(&deck));
    for from in places {
        drag(&mut deck, from, end);
        assert_eq!(copied(&mut deck), "", "{from:?}");
        assert_eq!(format!("{:?}", walk(&deck)), before);
        assert!(!deck.settle().has("What did you see"), "{from:?}");
    }
    assert!(deck.state.page.opened.is_empty());
    // The same box, clicked, is ticked.
    deck.click(places[0]);
    assert_ne!(format!("{:?}", walk(&deck)), before);
}

#[test]
fn a_link_opens_with_a_click_and_is_marked_with_a_drag() {
    let raw = "- [ ] 1. One\n- [ ] 2. [The manual](https://example.com/a) says more.\n";
    let mut deck = with_text(raw, 115);
    let rect = at_right(&deck.settle(), "The manual");
    let from = on_word(&mut deck, "2. The manual says more.", "manual", 15.0);
    drag(&mut deck, from, pos2(rect.right() + 4.0, from.y));
    let words = copied(&mut deck);
    assert!(words.ends_with(" says more."), "{words:?}");
    assert!(
        deck.state.page.walk.links.is_empty(),
        "a drag opens nothing"
    );
    // Unfinished drags and marks leave the click as it was.
    deck.click(from);
    assert_eq!(deck.state.page.walk.links, ["https://example.com/a"]);
    assert_eq!(copied(&mut deck), "", "the click takes the mark away");
}

#[test]
fn two_clicks_mark_the_word_and_three_the_paragraph() {
    for percent in [100, 200] {
        let mut deck = scene("task", percent);
        let at = on_word(&mut deck, FIFTH, "town", 15.0);
        clicks(&mut deck, at, 2);
        assert_eq!(copied(&mut deck), "town");
        clicks(&mut deck, at, 3);
        assert_eq!(copied(&mut deck), FIFTH);
        clicks(&mut deck, at, 1);
        assert_eq!(copied(&mut deck), "");
    }
}

/// The first click frames step 7, and the text under the mouse is another
/// one then. The word is the one the user clicked, and the second click
/// presses nothing.
#[test]
fn two_clicks_on_another_step_mark_the_word_under_the_first() {
    let mut deck = scene("task", 115);
    let words = "You see: the share sheet of the phone, with a picture of the chart.";
    let at = on_word(&mut deck, words, "sheet", 14.0);
    let said = walk(&deck).said.len();
    let painted = clicks(&mut deck, at, 2);
    assert_eq!(copied(&mut deck), "sheet");
    assert_eq!(walk(&deck).said.len(), said, "no step was ticked");
    let done = at_right(&painted, "Done");
    assert!(done.top() > at_right(&painted, "7. Tap").top());
    assert!(done.top() < at_right(&painted, "8. Tap").top(), "7 has it");
}

#[test]
fn keys_do_what_they_did() {
    let mut deck = scene("task", 115);
    assert_eq!(copied(&mut deck), "", "nothing is marked");
    mark(&mut deck, SIXTH, SEE_SIXTH);
    deck.key(Key::C);
    assert_eq!(clip(&deck), ["Kyiv, Ukraine"], "C copies the step's text");
    assert_eq!(copied(&mut deck), [SIXTH, SEE_SIXTH].join("\n"));
    // Space goes on to step 6, and the mark is at its words there.
    deck.key(Key::Space);
    assert_eq!(copied(&mut deck), [SIXTH, SEE_SIXTH].join("\n"));
}

#[test]
fn esc_first_takes_the_mark_away() {
    let mut deck = scene("task", 115);
    let before = corners(&deck.settle(), SIXTH);
    let painted = mark(&mut deck, SIXTH, SEE_SIXTH);
    assert!(corners(&painted, SIXTH) > before);
    deck.key(Key::Escape);
    assert_eq!(
        open_task(&mut deck),
        Some("2".into()),
        "the task is still open"
    );
    assert_eq!(corners(&deck.settle(), SIXTH), before);
    assert_eq!(copied(&mut deck), "");
    deck.key(Key::Escape);
    assert_eq!(open_task(&mut deck), None);
    // The note too: its first Esc is the mark's.
    let mut deck = scene("note", 115);
    mark(&mut deck, SIXTH, SEE_SIXTH);
    deck.key(Key::Escape);
    assert!(deck.settle().has("Esc cancels"));
    deck.key(Key::Escape);
    assert!(!deck.settle().has("Esc cancels"));
}

#[test]
fn a_click_another_task_and_another_page_take_the_mark_away() {
    let mut deck = scene("task", 115);
    mark(&mut deck, SIXTH, SEE_SIXTH);
    // The empty side of the page.
    let under = at_right(&deck.settle(), "Hide this task").center() + vec2(300.0, 60.0);
    deck.click(under);
    assert_eq!(copied(&mut deck), "");
    mark(&mut deck, SIXTH, SEE_SIXTH);
    deck.click(pos2(150.0, 900.0));
    assert_eq!(copied(&mut deck), "", "a click in the list");
    mark(&mut deck, SIXTH, SEE_SIXTH);
    deck.key(Key::N);
    deck.key(Key::P);
    assert_eq!(open_task(&mut deck), Some("2".into()));
    assert_eq!(copied(&mut deck), "", "the task was left");
    mark(&mut deck, SIXTH, SEE_SIXTH);
    deck.key(Key::ArrowLeft);
    assert!(deck.state.page.page == Page::Stats);
    deck.frame(vec![Event::Copy]);
    deck.key(Key::ArrowRight);
    let copied = copied(&mut deck);
    assert!(!copied.contains("6."), "{copied:?}");
}

#[test]
fn a_right_click_on_the_mark_offers_copy() {
    for percent in [100, 200] {
        let mut deck = sized("task", percent, [1100.0, 1900.0]);
        mark(&mut deck, SIXTH, SEE_SIXTH);
        let painted = deck.settle();
        let away = at_right(&painted, "Done when").center();
        deck.right_click(away);
        assert!(!deck.settle().has("Ctrl+C"), "only on the mark");
        let at = at_right(&painted, SIXTH).center();
        deck.right_click(at);
        let menu = deck.settle();
        assert!(menu.has("Ctrl+C"));
        let copy = menu.at("Ctrl+C");
        assert!((copy - at).length() < 200.0, "at the mouse");
        deck.click(copy);
        assert_eq!(clip(&deck), [[SIXTH, SEE_SIXTH].join("\n")]);
        assert!(!deck.settle().has("Ctrl+C"), "the menu is closed");
        // Esc closes an open menu and leaves the mark.
        deck.right_click(at);
        deck.key(Key::Escape);
        assert!(!deck.settle().has("Ctrl+C"));
        assert_eq!(copied(&mut deck), [SIXTH, SEE_SIXTH].join("\n"));
    }
}

#[test]
fn a_drag_at_the_edge_scrolls_on() {
    let mut deck = long_task(60, 115);
    let painted = deck.settle();
    let from = at_right(&painted, "3. Open page 3").left_top() + vec2(0.5, 6.0);
    press(&mut deck, from);
    let edge = pos2(from.x + 30.0, 1198.0);
    deck.frame(vec![Event::PointerMoved(edge)]);
    let first = at_right(&deck.frame(Vec::new()), "3. Open page 3").top();
    let mut painted = deck.frame(Vec::new());
    for _ in 0..200 {
        painted = deck.frame(Vec::new());
    }
    assert!(at_right(&painted, "3. Open page 3").top() < first - 500.0);
    deck.frame(vec![button(edge, false)]);
    let words = copied(&mut deck);
    assert!(words.starts_with("3. Open page 3 and press Save"));
    let lines = words.lines().count();
    assert!(lines > 40, "{lines} lines");
    assert!(words.contains("\n20. Open page 20 and"));
    // Let go, it stands still, and the way back goes up again.
    let still = at_right(&deck.settle(), "3. Open page 3").top();
    assert_eq!(at_right(&deck.settle(), "3. Open page 3").top(), still);
    press(&mut deck, pos2(from.x, 900.0));
    deck.frame(vec![Event::PointerMoved(pos2(from.x, 20.0))]);
    for _ in 0..20 {
        painted = deck.frame(Vec::new());
    }
    assert!(at_right(&painted, "3. Open page 3").top() > still + 100.0);
}

#[test]
fn the_scroll_bar_and_the_wheel_leave_the_mark() {
    let mut deck = long_task(60, 115);
    mark(&mut deck, "3. Open page 3", "3. Open page 3");
    let words = copied(&mut deck);
    assert!(words.starts_with("3. Open page 3"));
    let top = |deck: &mut Deck| at_right(&deck.settle(), "3. Open page 3").top();
    let before = top(&mut deck);
    drag(&mut deck, pos2(1097.0, 160.0), pos2(1097.0, 340.0));
    let after = top(&mut deck);
    assert!(after < before - 100.0, "it scrolls: {before} {after}");
    assert_eq!(copied(&mut deck), words);
    deck.frame(vec![Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, 2.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }]);
    for _ in 0..10 {
        deck.frame(Vec::new());
    }
    assert!(top(&mut deck) > after);
    assert_eq!(copied(&mut deck), words);
}

#[test]
fn a_title_of_the_list_is_marked_and_a_click_opens_it() {
    let mut deck = scene("list", 115);
    mark(&mut deck, COLOURS, "4. Try the alerts with the sound off");
    let both = [COLOURS, "4. Try the alerts with the sound off"].join("\n");
    assert_eq!(copied(&mut deck), both);
    assert_eq!(open_task(&mut deck), None, "a drag opens nothing");
    let at = at_right(&deck.settle(), COLOURS).center();
    // The second click of a double-click falls on the opened task.
    let before = format!("{:?}", walk(&deck));
    clicks(&mut deck, at, 2);
    assert_eq!(open_task(&mut deck), Some("3".into()));
    assert_eq!(copied(&mut deck), "");
    assert_eq!(format!("{:?}", walk(&deck)), before);
}

#[test]
fn the_stats_page_can_be_marked_too() {
    let mut deck = scene("stats", 115);
    assert!(deck.state.page.page == Page::Stats);
    mark(&mut deck, "Your tasks in weather-api", PHONE);
    let words = copied(&mut deck);
    assert!(words.starts_with("Your tasks in weather-api"), "{words:?}");
    assert!(words.ends_with(PHONE), "{words:?}");
    assert!(deck.state.page.page == Page::Stats, "a drag opens nothing");
    deck.key(Key::Escape);
    assert_eq!(copied(&mut deck), "");
}

#[test]
fn a_task_over_the_list_of_the_tab_is_marked_as_well() {
    let mut deck = sized("over", 115, [500.0, 1500.0]);
    let painted = deck.settle();
    assert!(painted.has("All tasks"));
    let place = |words: &str| {
        let mut all = painted.rects.iter();
        all.find(|(text, _)| text == words).expect(words).1
    };
    let (from, to) = (place(SIXTH), place(SEE_SIXTH));
    let inside = vec2(0.5, 6.0);
    drag(
        &mut deck,
        from.left_top() + inside,
        to.right_bottom() - inside,
    );
    assert_eq!(copied(&mut deck), [SIXTH, SEE_SIXTH].join("\n"));
    deck.key(Key::Escape);
    assert!(
        deck.settle().has("All tasks"),
        "Esc took only the mark away"
    );
}

#[test]
fn a_drag_in_the_field_of_a_note_is_the_fields() {
    let mut deck = scene("note", 115);
    let painted = deck.settle();
    let field = at_right(&painted, "Only five days show").center();
    drag(&mut deck, field, at_right(&painted, "8. Tap").center());
    assert_eq!(copied(&mut deck), "");
    assert!(deck.settle().has("Esc cancels"));
}

#[test]
fn the_mouse_says_what_it_can_do() {
    let mut deck = scene("task", 115);
    let painted = deck.settle();
    let step = at_right(&painted, "7. Tap");
    let places = [
        (step.center(), CursorIcon::Text),
        (at_right(&painted, PHONE).center(), CursorIcon::Text),
        (
            at_right(&painted, "Kyiv, Ukraine").center(),
            CursorIcon::Text,
        ),
        (
            step.left_center() - vec2(20.0, 0.0),
            CursorIcon::PointingHand,
        ),
        (
            at_right(&painted, "Open the file").center(),
            CursorIcon::PointingHand,
        ),
        (
            at_right(&painted, "Looks wrong").center(),
            CursorIcon::PointingHand,
        ),
        (step.right_center() + vec2(200.0, 0.0), CursorIcon::Default),
    ];
    for (at, cursor) in places {
        assert_eq!(deck.rest(at, 1).cursor, cursor, "{at:?}");
    }
    press(&mut deck, step.center());
    // Over a button too, as long as the drag goes on.
    let over = at_right(&painted, "Looks wrong").center();
    deck.frame(vec![Event::PointerMoved(over)]);
    assert_eq!(deck.frame(Vec::new()).cursor, CursorIcon::Text);
    deck.frame(vec![button(over, false)]);
    let mut deck = scene("list", 115);
    let title = at_right(&deck.settle(), COLOURS).center();
    assert_eq!(deck.rest(title, 1).cursor, CursorIcon::PointingHand);
}

#[test]
fn the_words_of_the_page_roadmap_are_marked_and_no_stage_is_picked() {
    let mut deck = scene("task", 100);
    deck.state.page.page = Page::Roadmap;
    let (from, to) = ("Risky steps ask you", "They wait for your yes.");
    mark(&mut deck, from, to);
    assert_eq!(copied(&mut deck), format!("{from}\n{to}"));
    let painted = deck.settle();
    assert!(painted.has("the stage you are at"), "a drag is no click");
    let at = at_right(&painted, from).center();
    deck.click(at);
    assert!(deck.settle().has("the stage you picked"));
}
