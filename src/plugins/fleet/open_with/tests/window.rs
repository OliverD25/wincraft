//! The menu in the window, with the mouse and the keys.

use egui::{Key, Modifiers, Pos2};

use super::super::Pick;
use super::*;
use crate::plugins::fleet::page::walk;
use crate::plugins::fleet::tests::screen::Painted;

fn scene(name: &str) -> (Deck, Folder) {
    let (mut deck, folder) = on_task(name, ThemeChoice::Dark, size(1463.0).into());
    deck.settle();
    walk::open(&mut deck.state, "C:\\code\\weather-api".as_ref(), 2);
    deck.settle();
    (deck, folder)
}

/// The middle of the last text that is just `words`.
pub(super) fn at(painted: &Painted, words: &str) -> Pos2 {
    let mut all = painted.rects.iter().rev();
    let found = all.find(|(text, _)| text == words);
    let Some((_, rect)) = found else {
        panic!("{words:?} does not show: {:?}", painted.texts);
    };
    rect.center()
}

/// The started things: what, and the name of the file.
fn started(deck: &Deck) -> Vec<(Pick, String)> {
    let name = |file: &PathBuf| file.file_name().unwrap().to_string_lossy().into_owned();
    let all = deck.state.open_with.started.iter();
    all.map(|(pick, file)| (pick.clone(), name(file))).collect()
}

pub(super) fn opened(deck: &Deck) -> Vec<String> {
    let all = deck.state.page.opened.iter();
    let name = |file: &PathBuf| file.file_name().unwrap().to_string_lossy().into_owned();
    all.map(|(file, _)| name(file)).collect()
}

pub(super) fn is_open(painted: &Painted) -> bool {
    painted.has(CONTAINING)
}

fn pick(deck: &mut Deck, words: &str) {
    let painted = deck.settle();
    deck.click(at(&painted, words));
    deck.settle();
}

#[test]
fn a_right_click_shows_the_menu_at_once_and_the_apps_when_they_are_known() {
    let (mut deck, _folder) = scene("mouse");
    let boxed = at(&deck.settle(), "clips/first.mp4");
    let painted = deck.right_click(boxed);
    assert!(is_open(&painted), "in the next frame: {:?}", painted.texts);
    assert!(painted.has(LOOKING) && painted.has(HEAD) && painted.has(OTHER));
    assert!(opened(&deck).is_empty(), "a right-click opens nothing");
    let before = painted.images.len();
    deck.state.open_with.put("mp4", film_apps());
    let painted = deck.settle();
    assert!(!painted.has(LOOKING));
    assert_eq!(painted.images.len(), before + 3, "one app has no icon");
    pick(&mut deck, "Night Player");
    let with = Pick::With(app("Night Player"));
    assert_eq!(started(&deck), [(with, "first.mp4".to_string())]);
    assert!(!is_open(&deck.settle()), "a pick closes it");

    // The picked app stands first now, and Windows is not asked again.
    deck.right_click(boxed);
    let painted = deck.settle();
    assert!(!painted.has(LOOKING));
    let y = |words: &str| at(&painted, words).y;
    assert!(y("Night Player") < y("Film Cutter"));
    assert!(y("Film Cutter") < y("Media Box"));
}

#[test]
fn each_row_does_what_it_says() {
    let (mut deck, folder) = scene("rows");
    deck.state.open_with.put("mp4", film_apps());
    let boxed = at(&deck.settle(), "clips/first.mp4");
    let mut choose = |words: &str| {
        deck.right_click(boxed);
        let painted = deck.settle();
        assert!(at(&painted, words).x < boxed.x + 200.0, "a row of the menu");
        pick(&mut deck, words);
    };
    choose("Open");
    choose(OTHER);
    choose(ADD);
    choose(CONTAINING);
    choose(COPY_PATH);
    assert_eq!(opened(&deck), ["first.mp4"], "as a click does");
    let picks: Vec<Pick> = started(&deck).into_iter().map(|(pick, _)| pick).collect();
    assert_eq!(picks, [Pick::Other, Pick::Add, Pick::Containing]);
    let whole = folder.0.join("clips").join("first.mp4");
    let clip = &deck.state.page.walk.clip;
    assert_eq!(clip[..], [whole.to_string_lossy().into_owned()]);
}

#[test]
fn the_name_the_box_and_the_button_have_the_menu_and_a_web_link_has_none() {
    let (mut deck, _folder) = scene("where");
    let painted = deck.settle();
    let button = at(&painted, "Open");
    let boxed = at(&painted, "clips/first.mp4");
    let step = painted.rects.iter();
    let mut step = step.filter(|(text, _)| text.starts_with("1. Cut"));
    let words = step.next().expect("the step").1.left_center() + vec2(70.0, 0.0);
    // At the right of the words, still in the box.
    for place in [button, boxed + vec2(120.0, 0.0), words] {
        deck.right_click(place);
        assert!(is_open(&deck.settle()), "{place:?}");
        deck.key(Key::Escape);
        assert!(!is_open(&deck.settle()), "Esc closes only the menu");
    }
    let see = painted.rects.iter();
    let mut see = see.filter(|(text, _)| text.contains("the page"));
    let page = see.next().expect("the link").1.right_center() - vec2(12.0, 0.0);
    deck.right_click(page);
    assert!(!is_open(&deck.settle()));
    assert!(deck.state.page.walk.links.is_empty());
    deck.click(page);
    assert_eq!(deck.state.page.walk.links, ["https://example.com/a"]);
}

#[test]
fn a_script_and_a_folder_offer_no_app() {
    let (mut deck, _folder) = scene("script");
    deck.key(Key::ArrowDown);
    let painted = deck.settle();
    // With a menu open, a right-click on another file opens that one's.
    deck.right_click(at(&painted, "tools/go.ps1"));
    let first = at(&deck.settle(), CONTAINING);
    deck.right_click(at(&painted, "clips/") + vec2(400.0, 0.0));
    let second = at(&deck.settle(), CONTAINING);
    assert!(second.x > first.x + 200.0, "{first:?}, {second:?}");
    pick(&mut deck, COPY_PATH);
    assert!(deck.state.page.walk.clip[0].ends_with("clips"));
    for file in ["tools/go.ps1", "clips/"] {
        deck.right_click(at(&painted, file));
        let shown = deck.settle();
        assert!(is_open(&shown), "{file}");
        assert!(!shown.has(HEAD) && !shown.has(OTHER) && !shown.has(ADD));
        deck.key(Key::Escape);
        deck.settle();
    }
}

#[test]
fn the_menu_opens_and_works_with_the_keys() {
    let (mut deck, _folder) = scene("keys");
    deck.state.open_with.put("mp4", film_apps());
    assert!(deck.state.page.focused);
    deck.key_with(Key::F10, Modifiers::SHIFT);
    assert!(is_open(&deck.settle()));
    // Its first row is picked: Open. Then the folder and two apps.
    for _ in 0..3 {
        deck.key(Key::ArrowDown);
    }
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(!is_open(&painted));
    let with = Pick::With(app("Night Player"));
    assert_eq!(started(&deck), [(with, "first.mp4".to_string())]);
    assert!(opened(&deck).is_empty());

    // After O the keys are on the next file, the plan.
    deck.key(Key::O);
    deck.key_with(Key::F10, Modifiers::SHIFT);
    deck.settle();
    deck.key(Key::Enter);
    deck.settle();
    assert_eq!(opened(&deck), ["first.mp4", "plan.md"]);
}

#[test]
fn the_folder_of_a_file_opens_from_every_step_and_with_the_keys() {
    let (mut deck, _folder) = scene("folder");
    let on_name = |painted: &Painted, step: &str, right: f32| {
        let mut all = painted.rects.iter();
        let found = all.find(|(text, _)| text.starts_with(step));
        found.expect("the step").1.left_center() + vec2(right, 0.0)
    };
    // Step 2 is still to come, and then step 1 is through.
    let later = on_name(&deck.settle(), "2. Run", 80.0);
    deck.right_click(later);
    pick(&mut deck, CONTAINING);
    deck.key(Key::Space);
    let through = on_name(&deck.settle(), "1. Cut", 80.0);
    deck.right_click(through);
    pick(&mut deck, CONTAINING);
    let words = on_name(&deck.settle(), "1. Cut", 20.0);
    deck.right_click(words);
    assert!(!is_open(&deck.settle()), "beside the name");

    // With the keys on step 2: the script, and after O the folder.
    for _ in 0..2 {
        deck.key_with(Key::F10, Modifiers::SHIFT);
        deck.settle();
        deck.key(Key::ArrowDown);
        deck.key(Key::Enter);
        deck.settle();
        deck.key(Key::O);
    }
    let names: Vec<String> = started(&deck)
        .into_iter()
        .map(|(pick, name)| {
            assert_eq!(pick, Pick::Containing);
            name
        })
        .collect();
    assert_eq!(names, ["go.ps1", "first.mp4", "go.ps1", "clips"]);
}

#[test]
fn with_tabs_over_the_page_the_key_is_for_the_file() {
    let (mut deck, _folder) = scene("tabs");
    crate::plugins::fleet::chat_tabs::stay_picked(&mut deck.state);
    deck.settle();
    assert!(crate::plugins::fleet::chat_tabs::shows(&deck.state));
    walk::open(&mut deck.state, "C:\\code\\weather-api".as_ref(), 2);
    deck.settle();
    deck.key_with(Key::F10, Modifiers::SHIFT);
    let painted = deck.settle();
    assert!(is_open(&painted) && !painted.has("Close all"));
    deck.key(Key::Escape);
    deck.key(Key::Escape);
    deck.settle();
    deck.key_with(Key::F10, Modifiers::SHIFT);
    let painted = deck.settle();
    assert!(painted.has("Close all"), "the list names no file");
}

#[test]
fn the_menu_with_many_apps_fits_the_window() {
    for (size, shown) in [([1463.0, 1598.0], 12), ([1100.0, 560.0], 4)] {
        let (mut deck, _folder) = on_task("many", ThemeChoice::Dark, size);
        deck.settle();
        walk::open(&mut deck.state, "C:\\code\\weather-api".as_ref(), 2);
        deck.state.open_with.put("mp4", many_apps());
        let boxed = at(&deck.settle(), "clips/first.mp4");
        deck.right_click(boxed);
        let painted = deck.settle();
        let apps = painted.texts.iter().filter(|t| t.starts_with("Player "));
        assert_eq!(apps.count(), shown, "in a window of {size:?}");
        let menu = [CONTAINING, OTHER, COPY_PATH].map(|words| at(&painted, words).y);
        assert!(
            menu.iter().all(|y| *y > 12.0 && *y < size[1] - 12.0),
            "{size:?}: {menu:?}"
        );
    }
}
