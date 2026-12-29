//! A file that a step names and that is not there.

use super::*;
use crate::plugins::fleet::page::walk;
use crate::plugins::fleet::tasks::walks::Say;
use crate::plugins::fleet::tests::screen::Painted;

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

/// The button Open of a file's box.
fn button(painted: &Painted) -> bool {
    painted.texts.iter().any(|text| text == "Open")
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
fn a_file_that_goes_and_comes_back_loses_and_gets_its_button() {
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
        std::fs::write(&film, "x").unwrap();
        let painted = look(&mut deck);
        let sign = painted.texts.iter().any(|text| text.contains(GONE));
        assert!(!sign, "{wrong}: {:?}", painted.texts);
        assert_eq!(button(&painted), !wrong, "a button in the frame");
    }
}
