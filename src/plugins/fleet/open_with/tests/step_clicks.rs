//! A right-click anywhere on a step, a step that is through, and a file that
//! is not there.

use egui::{vec2, Key, Pos2};

use super::window::{at, is_open};
use super::*;
use crate::plugins::fleet::page::walk;
use crate::plugins::fleet::tasks::walks::Say;
use crate::plugins::fleet::tests::screen::Painted;

/// One step with one file, one with two, one with a web link too.
const STEPS: &str = "- [ ] 1. Cut the film in `clips/first.mp4` today.\n\
    - [ ] 2. Run `tools/go.ps1`, then read [the plan](plan.md) today.\n\
    - [ ] 3. Cut `clips/first.mp4` and read [the page](https://example.com/a).\n";

const GONE: &str = " (file not found)";

fn scene(name: &str, steps: &str) -> (Deck, Folder) {
    let (mut deck, folder) = on_steps(name, ThemeChoice::Dark, [1463.0, 900.0], steps);
    deck.settle();
    walk::open(&mut deck.state, "C:\\code\\weather-api".as_ref(), 2);
    deck.settle();
    (deck, folder)
}

fn say(deck: &mut Deck, step: usize, what: Say) {
    let project = deck.state.tasks.listed()[0].clone();
    let body = deck.state.tasks.body(&project, 2).expect("the task");
    let key = body.steps().nth(step).expect("the step").key.clone();
    deck.state.tasks.say(&project, 2, &key, what, 5);
    deck.settle();
}

/// The right end of the line that starts with `words`, beside every name.
fn beside(painted: &Painted, words: &str) -> Pos2 {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, _)| text.starts_with(words));
    let (_, rect) = found.unwrap_or_else(|| panic!("{words:?}: {:?}", painted.texts));
    rect.right_center() - vec2(2.0, 0.0)
}

/// The button Open of a file's box.
fn button(painted: &Painted) -> bool {
    painted.texts.iter().any(|text| text == "Open")
}

fn menu_at(deck: &mut Deck, place: Pos2) -> bool {
    deck.right_click(place);
    let open = is_open(&deck.settle());
    // With no menu, Esc would leave the task.
    if open {
        deck.key(Key::Escape);
        deck.settle();
    }
    open
}

#[test]
fn a_right_click_anywhere_on_a_step_with_one_file_opens_its_menu() {
    let (mut deck, _folder) = scene("anywhere", STEPS);
    let painted = deck.settle();
    // In the frame, open with a web link too.
    assert!(menu_at(&mut deck, beside(&painted, "1. Cut")), "the frame");
    assert!(menu_at(&mut deck, beside(&painted, "3. Cut")), "open");
    assert!(!menu_at(&mut deck, beside(&painted, "2. Run")), "two files");
    let button = at(&painted, "Looks wrong");
    assert!(!menu_at(&mut deck, button), "a button");
    for what in [Say::Wrong(String::new()), Say::Done] {
        say(&mut deck, 0, what.clone());
        let painted = deck.settle();
        assert!(menu_at(&mut deck, beside(&painted, "1. Cut")), "{what:?}");
    }
    assert!(deck.state.page.opened.is_empty(), "nothing was opened");
}

#[test]
fn a_right_click_on_a_web_link_of_a_step_that_is_through_opens_no_menu() {
    let (mut deck, _folder) = scene("web", STEPS);
    say(&mut deck, 2, Say::Wrong(String::new()));
    let painted = deck.settle();
    let link = beside(&painted, "3. Cut") - vec2(10.0, 0.0);
    assert!(!menu_at(&mut deck, link), "{:?}", painted.texts);
}

#[test]
fn a_larger_page_and_a_step_that_looks_wrong_have_the_menu_too() {
    for size in [100_u32, 115, 150] {
        let (mut deck, _folder) = scene(&format!("larger-{size}"), STEPS);
        deck.settings.page_text = size;
        deck.settle();
        say(&mut deck, 0, Say::Wrong(String::new()));
        let painted = deck.settle();
        assert!(menu_at(&mut deck, beside(&painted, "1. Cut")), "{size}");
    }
}

#[test]
fn a_file_that_is_not_there_says_so_in_steps_that_are_not_ticked() {
    let steps = "- [ ] 1. Cut `clips/gone.mp4` now.\n\
        - [ ] 2. Run `tools/none.ps1` and [the sheet](sheet.xlsx), not `origin/main`.\n";
    let (mut deck, _folder) = scene("gone", steps);
    let painted = deck.settle();
    let says =
        |painted: &Painted, words: &str| painted.texts.iter().any(|text| text.contains(words));
    // The frame shows the name in its box.
    assert!(
        says(&painted, &format!("clips/gone.mp4{GONE}")),
        "{:?}",
        painted.texts
    );
    let open = format!("tools/none.ps1{GONE} and the sheet{GONE}, not origin/main.");
    assert!(says(&painted, &open), "{:?}", painted.texts);
    say(&mut deck, 0, Say::Wrong(String::new()));
    assert!(says(&deck.settle(), &format!("clips/gone.mp4{GONE} now.")));
    say(&mut deck, 0, Say::Done);
    let painted = deck.settle();
    assert!(
        !says(&painted, &format!("clips/gone.mp4{GONE}")),
        "{:?}",
        painted.texts
    );
}

#[test]
fn a_file_that_goes_and_comes_back_loses_and_gets_its_button_and_menu() {
    let steps = "- [ ] 1. Cut `clips/first.mp4` now.\n";
    let (mut deck, folder) = scene("back", steps);
    let film = folder.0.join("clips").join("first.mp4");
    // Looked for again as when the window comes to the front.
    let look = |deck: &mut Deck| {
        deck.state.page.walk.look_again();
        deck.settle();
        deck.settle()
    };
    for wrong in [false, true] {
        if wrong {
            say(&mut deck, 0, Say::Wrong(String::new()));
        }
        std::fs::remove_file(&film).unwrap();
        let painted = look(&mut deck);
        let sign = painted.texts.iter().any(|text| text.contains(GONE));
        assert!(sign, "{wrong}: {:?}", painted.texts);
        assert!(!button(&painted), "{wrong}: {:?}", painted.texts);
        assert!(!menu_at(&mut deck, beside(&painted, "1. Cut")));
        std::fs::write(&film, "x").unwrap();
        let painted = look(&mut deck);
        let sign = painted.texts.iter().any(|text| text.contains(GONE));
        assert!(!sign, "{wrong}: {:?}", painted.texts);
        assert_eq!(button(&painted), !wrong, "a button in the frame");
        assert!(menu_at(&mut deck, beside(&painted, "1. Cut")), "{wrong}");
    }
}
