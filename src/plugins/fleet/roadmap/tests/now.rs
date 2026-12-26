//! The goal card, the strip with the stage of now, the card "No goal now"
//! and the flag at the page's name, as they are drawn and pressed.

use egui::{Event, Key, Modifiers, Rect};

use super::super::view::build;
use super::super::{words, Stop};
use super::page::{Sheet, HOME};
use super::{PLAIN, TRACKS};
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::demo;
use crate::plugins::fleet::page::{walk, Page};
use crate::plugins::fleet::tests::deck::Deck;
use crate::plugins::fleet::tests::pictures::deck;
use crate::plugins::fleet::tests::screen::Painted;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

const FINISHED: &str =
    "# Goal plan G2 'Every tour has a price'\n> **\u{2705} Finished** \u{b7} **7 of 7 tasks done**\n";

/// A roadmap with these stages of now, three points each, one of them met.
pub fn stages(names: &[&str]) -> String {
    let mut text = "# Roadmap\n\n## Goal plans\n\nNone.\n\n".to_string();
    for (at, name) in names.iter().enumerate() {
        text.push_str(&format!(
            "## Stage {at}: {name}\nStatus: current\nGoal: The sentence of {name}, which is long enough to be cut on every page that is not very wide, whatever size its letters have, and then it still goes on.\nDone when:\n- [x] {name} one\n- [ ] {name} two\n- [ ] {name} three\n\n"
        ));
    }
    text.push_str("## Stage 9: Later on\nStatus: draft\nDone when:\n- [ ] The last thing\n");
    text
}

const THREE: [&str; 3] = ["Phone orders", "Supplier prices", "Search pages"];

fn sheet(roadmap: &str, goal: Option<&str>) -> Sheet {
    Sheet::new(950.0, 100, ThemeChoice::Dark).goal(roadmap, goal)
}

fn at(painted: &Painted, words: &str) -> Rect {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, _)| text == words);
    found
        .unwrap_or_else(|| panic!("{words:?}: {:?}", painted.texts))
        .1
}

/// The name in the strip, which stands beside "Stage now".
fn told(painted: &Painted) -> String {
    let label = at(painted, words::STAGE_NOW);
    let mut all = painted.rects.iter();
    let name = all
        .find(|(_, rect)| rect.left() > label.right() && rect.y_range().contains(label.center().y));
    name.expect("a name").0.clone()
}

#[test]
fn the_stage_of_now_stands_under_the_goal() {
    let goal = "# Goal plan G1 'Ten bookings'\n> **\u{1f7e1} Active** \u{b7} 1 of 4 tasks done\n";
    let mut sheet = sheet(&stages(&THREE[..1]), Some(goal));
    let painted = sheet.paint();
    let (goal, stage) = (at(&painted, "Ten bookings"), at(&painted, words::STAGE_NOW));
    assert!(goal.bottom() < stage.top());
    assert_eq!(told(&painted), "Phone orders");
    let points = painted.texts.iter().filter(|text| *text == "1 of 3 points");
    assert_eq!(points.count(), 2, "in the strip and on the card");
    assert!(!painted.has("Also now") && !painted.has(words::NO_GOAL_NOW));
}

#[test]
fn a_click_on_another_stage_of_now_puts_it_into_the_strip() {
    let mut sheet = sheet(&stages(&THREE), None);
    let painted = sheet.paint();
    assert_eq!(told(&painted), "Phone orders");
    let place = sheet.place(&Stop::Also(1)).center();
    let painted = sheet.click(place);
    assert_eq!(told(&painted), "Search pages");
    assert!(painted.has("Stage 2: Search pages") && painted.has("Search pages two"));
    let names = [Stop::Also(0), Stop::Also(1)].map(|stop| sheet.place(&stop));
    assert!(names[0].contains(at(&painted, "Phone orders").center()));
    assert!(names[1].contains(at(&painted, "Supplier prices").center()));
    // A stage that is not of now leaves the first one there.
    let place = sheet.place(&Stop::Stage(0, "9".into())).center();
    let painted = sheet.click(place);
    assert!(painted.has("The last thing"));
    assert_eq!(told(&painted), "Phone orders");
    let place = sheet.place(&Stop::Stage(0, "1".into())).center();
    assert_eq!(
        told(&sheet.click(place)),
        "Supplier prices",
        "a card does it too"
    );
}

#[test]
fn no_stage_of_now_no_strip() {
    let text = stages(&THREE).replace("Status: current", "Status: planned");
    let painted = sheet(&text, None).paint();
    assert!(!painted.has(words::STAGE_NOW) && painted.has(words::NO_GOAL_NOW));
    let named = format!("Current stages: 1 \"Supplier prices\", 2\n{text}");
    let painted = sheet(&named, None).paint();
    assert_eq!(told(&painted), "Supplier prices");
    assert!(painted.has("Also now:"));
}

#[test]
fn many_points_none_and_no_met_one_are_told() {
    let points = |count: usize, met: usize| {
        let mut text = "## Stage 1: Seeds\nStatus: current\nDone when:\n".to_string();
        for at in 0..count {
            text.push_str(if at < met { "- [x] a\n" } else { "- [ ] b\n" });
        }
        sheet(&text, None).paint()
    };
    let count =
        |painted: &Painted, words: &str| painted.texts.iter().filter(|text| *text == words).count();
    assert_eq!(count(&points(4, 0), "0 of 4 points"), 2);
    assert_eq!(count(&points(20, 5), "5 of 20 points"), 2);
    let none = points(0, 0);
    assert_eq!(told(&none), "Seeds");
    assert!(!none.texts.iter().any(|text| text.ends_with(" points")));
}

#[test]
fn an_unread_plan_keeps_its_sentence() {
    let mut sheet = sheet(TRACKS, Some("# Goal plan G2 'A'\n> **Sleeps**\n"));
    let painted = sheet.paint();
    let sentence = crate::core::app::app().list_words(words::NO_GOAL);
    assert!(painted.has(&sentence) && !painted.has(words::NO_GOAL_NOW));
    assert!(painted.has(words::STAGE_NOW));
    let page = &sheet.state.page.roadmap;
    assert!(page.goals.is_empty(), "no flag either");
    let painted = Sheet::new(950.0, 100, ThemeChoice::Dark)
        .goal(PLAIN, None)
        .paint();
    assert!(painted.has("First bookings"), "the roadmap's own line");
    assert!(!painted.has(words::NO_GOAL_NOW));
}

#[test]
fn no_text_runs_into_another_at_any_width_and_text_size() {
    let long = [
        "Donaudampfschifffahrtsgesellschaftskapit\u{e4}n",
        "A name that goes on for much longer than any strip is wide, and then some more of it",
        "Maps",
        "\u{41f}\u{430}\u{43d}\u{435}\u{43b}\u{44c} \u{441}\u{43f}\u{43e}\u{441}\u{442}\u{435}\u{440}\u{435}\u{436}\u{435}\u{43d}\u{43d}\u{44f}",
    ];
    let mut many = stages(&long);
    many.push_str("\n## Stage 10: Points\nStatus: current\nDone when:\n");
    many.push_str(&"- [ ] a point\n".repeat(12));
    let name = "Every single tour in the shop has a price that anybody can find in a moment";
    let last = FINISHED.replace("Every tour has a price", name);
    for width in [420.0, 700.0, 950.0, 1400.0] {
        for percent in [100, 115, 150, 200] {
            for first in [0, 1, 2, 10] {
                let what = format!("{width} at {percent}%, stage {first}");
                let mut sheet =
                    Sheet::new(width, percent, ThemeChoice::Dark).goal(&many, Some(&last));
                let of = crate::plugins::fleet::tasks::read::key(std::path::Path::new(HOME));
                sheet.state.page.roadmap.picked = Some((of, 0, first.to_string()));
                let painted = sheet.paint();
                assert!(painted.has(words::NO_GOAL_NOW), "{what}");
                assert_eq!(painted.clashes(), [], "{what}");
                assert!(painted.cut.is_empty(), "{what}: {:?}", painted.cut);
                assert!(painted.smallest >= 12.0, "{what}");
                let button = sheet.place(&Stop::Plan);
                assert!(button.right() < width, "{what}");
                let below = sheet.place(&Stop::Stage(0, "0".into())).top();
                for (text, rect) in painted.rects.iter().filter(|(_, at)| at.top() < below) {
                    assert!(rect.right() <= width - 12.0, "{what}: {text:?} {rect:?}");
                }
            }
        }
    }
}

/// The whole window on the page Roadmap, its chats with a window of their
/// own.
fn scene(roadmap: &str, goal: Option<&str>) -> Deck {
    let mut deck = deck("parts", ThemeChoice::Dark, Some([1300.0, 1200.0]));
    for chat in &mut deck.state.chats {
        chat.window = Some(1234.into());
    }
    let loaded = super::page::loaded(roadmap, goal, deck.now);
    deck.state.page.roadmap.set(HOME, Some(loaded));
    deck.settle();
    deck.key_with(Key::Num4, CTRL);
    deck.settle();
    deck.requests();
    deck
}

fn opened(deck: &Deck) -> usize {
    let forward = ArrangeAction::Activate(1234);
    let is = |request: &HostRequest| matches!(request, HostRequest::Arrange { action, .. } if *action == forward);
    deck.requests().iter().filter(|request| is(request)).count()
}

#[test]
fn the_button_copies_the_command_and_opens_the_chat() {
    let mut deck = scene(TRACKS, Some(FINISHED));
    let painted = deck.settle();
    assert!(painted.has("Last goal: Every tour has a price, finished"));
    let place = painted.at(words::PLAN);
    let painted = deck.click(place);
    assert_eq!(deck.state.page.walk.clip, ["/roadmap-plan-next-goal"]);
    assert_eq!(opened(&deck), 1);
    assert!(painted.has("Copied. Press Ctrl+V in the chat."));
    for _ in 0..20 {
        deck.frame(Vec::new());
    }
    assert!(!deck.settle().has("Copied"), "only for a moment");
    // By the keys: the first one after the buttons of the head.
    deck.key(Key::Home);
    assert_eq!(deck.state.page.roadmap.at, Some(Stop::File), "no board");
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.page.roadmap.at, Some(Stop::Plan));
    deck.key(Key::Enter);
    assert_eq!(deck.state.page.walk.clip.len(), 2);
    assert_eq!(opened(&deck), 1);
}

#[test]
fn with_no_chat_to_open_the_button_only_copies() {
    let mut deck = scene(TRACKS, None);
    walk::open_from_tab(&mut deck.state, std::path::Path::new(HOME), 2);
    deck.state.page.page = Page::Roadmap;
    let place = deck.settle().at(words::PLAN);
    deck.requests();
    let painted = deck.click(place);
    assert_eq!(deck.state.page.walk.clip.len(), 1);
    assert_eq!(opened(&deck), 0);
    assert!(painted.has(words::PLAN_COPIED));
}

#[test]
fn the_keys_change_the_stage_in_the_strip_and_back() {
    let mut deck = scene(&stages(&THREE), None);
    deck.key(Key::Home);
    for _ in 0..3 {
        deck.key(Key::ArrowDown);
    }
    assert_eq!(deck.state.page.roadmap.at, Some(Stop::Also(1)));
    deck.key(Key::Enter);
    assert_eq!(told(&deck.settle()), "Search pages");
    assert_eq!(deck.state.page.roadmap.at, Some(Stop::Also(1)), "it stays");
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    assert_eq!(told(&deck.settle()), "Phone orders", "and back");
}

#[test]
fn a_project_with_no_goal_has_a_flag_at_the_pages_name() {
    // On the page Stats the flag's two lines are all that is different.
    let look = |deck: &mut Deck| {
        deck.state.page.page = Page::Stats;
        let painted = deck.settle();
        let mut names = painted.rects.iter();
        let name = names.find(|(text, rect)| text == "Roadmap" && rect.top() < 150.0);
        let place = name.expect("the name").1.center();
        let tip = deck.rest(place, 12);
        (painted.shapes, tip)
    };
    let mut deck = scene(TRACKS, None);
    let (with, tip) = look(&mut deck);
    assert!(tip.has("Roadmap (Ctrl+4) \u{b7} no goal now"));
    deck.frame(vec![Event::PointerMoved(egui::pos2(5.0, 5.0))]);
    let known = std::mem::take(&mut deck.state.page.roadmap.goals);
    assert_eq!(known.into_values().collect::<Vec<_>>(), [false]);
    let (unknown, tip) = look(&mut deck);
    assert_eq!(with, unknown + 2, "nobody knows yet: no flag");
    assert!(tip.has(words::ROADMAP_TIP) && !tip.has("no goal now"));
    deck.frame(vec![Event::PointerMoved(egui::pos2(5.0, 5.0))]);
    let (folder, loaded) = demo::roadmap::loaded(deck.now);
    deck.state.page.roadmap.set(&folder, Some(loaded));
    let (active, tip) = look(&mut deck);
    assert_eq!(active, unknown);
    assert!(!tip.has("no goal now"));
}

#[test]
fn the_flag_goes_with_the_counts_on_a_page_too_narrow_for_it() {
    let shapes = |known: bool| {
        let mut deck = scene(TRACKS, None);
        deck.screen.size.x = 800.0;
        deck.settings.page_text = 200;
        deck.state.page.page = Page::Stats;
        if !known {
            deck.state.page.roadmap.goals.clear();
        }
        deck.settle().shapes
    };
    assert_eq!(shapes(true), shapes(false));
}

#[test]
fn the_digit_of_the_page_stands_before_its_name_and_the_flag_after_it() {
    let mut deck = scene(TRACKS, None);
    let event = Event::Key {
        key: Key::ControlLeft,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: CTRL,
    };
    let before = deck.settle();
    let mut painted = deck.frame(vec![Event::ModifiersChanged(CTRL), event]);
    for _ in 0..8 {
        painted = deck.frame(Vec::new());
    }
    let digits = |painted: &Painted| -> Vec<Rect> {
        let all = painted.rects.iter();
        let own = all.filter(|(text, rect)| text == "4" && rect.left() > 361.0);
        own.map(|(_, rect)| *rect).collect()
    };
    let new = digits(&painted);
    let new = new.iter().find(|rect| !digits(&before).contains(rect));
    let name = at(&painted, "Roadmap");
    assert!(new.expect("the digit").right() <= name.left() + 0.5);
}

#[test]
fn the_view_puts_the_picked_stage_of_now_first() {
    let (_, loaded) = demo::roadmap::loaded(crate::core::clock::now_ms());
    let view = build(&loaded, &None, crate::core::clock::now_ms());
    let ids = |picked| -> Vec<String> {
        let now = view.now(picked).into_iter();
        now.map(|(_, card)| card.id.clone()).collect()
    };
    assert_eq!(ids(None), ["W4", "A2"]);
    assert_eq!(ids(Some((1, "A2"))), ["A2", "W4"]);
    assert_eq!(ids(Some((1, "A3"))), ["W4", "A2"]);
    assert_eq!(view.idle, None);
}
