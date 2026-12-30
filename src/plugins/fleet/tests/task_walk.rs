//! The Tasks page in the window: the two ways to a task, its steps with
//! the mouse and the keys, the note, the report, and who has the keyboard.

use std::path::PathBuf;

use egui::{vec2, Event, Key, Modifiers, Pos2};

use super::deck::Deck;
use super::screen::{Painted, Screen};
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::fleet::measure::script::button;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::tasks::files;
use crate::plugins::fleet::tasks::order;
use crate::plugins::fleet::tasks::parse;
use crate::plugins::fleet::tasks::progress::Walk;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, Settings};

const PHONE: &str = "2. Test the forecast on the phone";
const ALL: &str = "\u{2039} All tasks";
const BESIDE: f32 = 1463.0;
const NARROW: f32 = 500.0;

/// The invented chats and tasks; a chat of weather-api is picked.
fn scene(width: f32) -> Deck {
    let now = crate::core::clock::now_ms();
    let (state, engine, _) = demo::picture("parts", now);
    let mut deck = Deck::new(Vec::new(), Settings::default());
    deck.now = now;
    deck.state = state;
    deck.state.page.engine = Some(engine);
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(width, 1500.0));
    deck.settle();
    deck
}

/// The middle of the words in the right part.
fn right(painted: &Painted, words: &str) -> Pos2 {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, rect)| text.contains(words) && rect.left() > 361.0);
    let Some((_, rect)) = found else {
        panic!("{words:?} is not at the right: {:?}", painted.texts);
    };
    rect.center()
}

fn shows_right(painted: &Painted, words: &str) -> bool {
    let mut all = painted.rects.iter();
    all.any(|(text, rect)| text.contains(words) && rect.left() > 361.0)
}

fn click(deck: &mut Deck, words: &str) -> Painted {
    let painted = deck.settle();
    deck.click(right(&painted, words));
    deck.settle()
}

/// The page Tasks with the project's list.
fn on_tasks() -> Deck {
    let mut deck = scene(BESIDE);
    click(&mut deck, "Tasks");
    deck
}

/// The task with steps, opened from the picked chat.
fn on_phone() -> Deck {
    let mut deck = on_tasks();
    click(&mut deck, PHONE);
    deck
}

fn path() -> PathBuf {
    PathBuf::from("C:\\code\\weather-api")
}

fn walk(deck: &Deck, number: u32) -> Walk {
    let walk = deck.state.tasks.walk(&path(), number);
    walk.cloned().unwrap_or_default()
}

/// The labels of the steps the user said something about.
fn said(deck: &mut Deck) -> Vec<String> {
    let project = deck.state.tasks.project_of("C:\\code\\weather-api");
    let project = project.cloned().expect("the project");
    let body = deck.state.tasks.body(&project, 2).expect("the task");
    let walk = walk(deck, 2);
    let steps = body.steps();
    let said = steps.filter(|step| walk.said.contains_key(&step.key));
    said.map(|step| step.label.clone()).collect()
}

fn type_words(deck: &mut Deck, words: &str) {
    for letter in words.chars() {
        deck.frame(vec![Event::Text(letter.to_string())]);
    }
}

fn clip(deck: &Deck) -> Vec<&str> {
    let clip = deck.state.page.walk.clip.iter();
    clip.map(String::as_str).collect()
}

#[test]
fn the_tasks_turn_round_with_a_click_or_a_key_and_next_follows() {
    /// The numbers of the tasks at the right, top to bottom.
    fn numbers(painted: &Painted) -> Vec<u32> {
        let rows = painted.rects.iter().filter(|(_, rect)| rect.left() > 361.0);
        let mut rows: Vec<_> = rows
            .filter_map(|(text, rect)| Some((text.split_once(". ")?.0.parse().ok()?, rect.top())))
            .collect();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));
        rows.into_iter().map(|(number, _)| number).collect()
    }
    let mut deck = on_tasks();
    let painted = deck.settle();
    let file = numbers(&painted);
    assert_eq!(file.len(), 8, "{:?}", painted.texts);
    let ready = deck.state.tasks.listed();
    let ready = ready.iter().find(|p| p.path == path()).expect("it").ready();
    let by_age = |down: bool| {
        let mut parts = [file[..ready].to_vec(), file[ready..].to_vec()];
        for part in &mut parts {
            part.sort_unstable();
            if down {
                part.reverse();
            }
        }
        parts.concat()
    };
    let painted = click(&mut deck, order::AS_FILE);
    assert!(shows_right(&painted, order::OLDEST));
    assert_eq!(numbers(&painted), by_age(false));
    deck.key(Key::S);
    let painted = deck.settle();
    assert!(shows_right(&painted, order::NEWEST));
    assert_eq!(numbers(&painted), by_age(true));
    let sent = deck.requests();
    let saved = sent.iter().filter_map(|request| match request {
        HostRequest::SetSetting { key, value, .. } if key == order::KEY => value.as_str(),
        _ => None,
    });
    assert_eq!(saved.collect::<Vec<_>>(), [order::OLDEST, order::NEWEST]);

    let [first, second] = [by_age(true)[0], by_age(true)[1]];
    click(&mut deck, &format!("{first}. "));
    assert_eq!(deck.state.page.walk.open.get(&path()), Some(&first));
    deck.key(Key::N);
    assert_eq!(deck.state.page.walk.open.get(&path()), Some(&second));
}

#[test]
fn the_page_shows_the_tasks_of_the_picked_chats_project() {
    let mut deck = scene(BESIDE);
    let list = deck.settle().at("Choose the forecast storage");
    let painted = click(&mut deck, "Tasks");
    assert!(painted.has("Your tasks in weather-api \u{b7} 8 tasks, about 1 h"));
    assert!(painted.has("Changed 12 min ago \u{b7} checked by an agent today 21:23"));
    assert!(shows_right(&painted, "Check with the agent"));
    assert!(shows_right(&painted, "3 of 9"), "an agent did three steps");
    assert!(!painted.has("Continue"), "the user began nothing");
    assert_eq!(
        painted.at("Choose the forecast storage"),
        list,
        "the chat list stays as it is"
    );
    assert!(deck.state.page.focused, "the page has the keyboard");
    let painted = click(&mut deck, PHONE);
    for words in [
        ALL,
        "Ready to test, on version 1.4 \u{b7} you do: open the app and look at three screens",
        "3 of 9 done \u{b7} about 3 min left",
        "Part A. The first screen",
        "1-3. The app is installed and opens.",
        "by an agent, 21 Dec",
        "4. Pull the list down.",
        "Done",
        "Looks wrong",
        "Done when: steps 4 to 9 work.",
        "Hide this task",
    ] {
        assert!(shows_right(&painted, words), "{words}: {:?}", painted.texts);
    }
    assert!(!painted.has("The old forecast"), "the fold is closed");
    let painted = click(&mut deck, "Why and history");
    assert!(painted.has("The old forecast had five days"));
}

#[test]
fn the_page_and_the_place_stay_while_other_chats_are_picked() {
    let mut deck = on_phone();
    deck.key(Key::Space);
    deck.settle();
    let mut other = None;
    for chat in deck.state.chats.clone() {
        if chat.folder.as_deref() == Some("C:\\code\\acme-shop") {
            other = Some(chat.id.to_string());
        }
    }
    let first = deck.state.page.chat.clone().expect("a chat");
    deck.state.selected = Some(Pick::Chat(other.expect("a chat of acme-shop")));
    let painted = deck.settle();
    assert!(shows_right(&painted, "Your tasks in acme-shop"));
    assert!(!shows_right(&painted, ALL));
    deck.state.selected = Some(Pick::Chat(first));
    let painted = deck.settle();
    assert!(shows_right(&painted, "5. Search for this town"));
    assert!(shows_right(&painted, "Kyiv, Ukraine"), "still in its frame");
    assert!(shows_right(&painted, "4 of 9 done"));
}

#[test]
fn a_task_of_the_tab_opens_at_the_right_under_its_projects_name() {
    let mut deck = scene(BESIDE);
    deck.state.news.tab = Tab::Tasks;
    deck.state.tasks.unfolded.insert(path());
    let painted = deck.settle();
    let row = painted.at("2. Test the forecast on the phone (about 5 minutes)");
    assert!(row.x < 360.0);
    let painted = deck.click(row);
    assert!(shows_right(&painted, ALL) && shows_right(&painted, "weather-api"));
    // The chat of the list keeps its tab, and the page is not about it.
    let titled = |painted: &Painted| {
        let words = "Choose the forecast storage";
        let mut all = painted.rects.iter();
        all.any(|(text, rect)| text == words && rect.left() > 361.0 && rect.top() > 80.0)
    };
    assert!(!titled(&painted));
    assert!(deck.state.page.focused);
    // The next task is picked in the list too.
    deck.key(Key::N);
    let painted = deck.settle();
    assert!(shows_right(&painted, "3. Look at the new map colours"));
    assert_eq!(
        deck.state.tasks.selected,
        Some(crate::plugins::fleet::tasks::Pick::Task(path(), 3))
    );
    // A chat picked again: the page is about it, also when it is the same.
    deck.state.news.tab = Tab::Chats;
    let painted = deck.settle();
    assert!(!titled(&painted));
    deck.click(painted.at("Choose the forecast storage"));
    let painted = deck.settle();
    assert!(titled(&painted));
}

#[test]
fn enter_on_the_tab_opens_the_task_and_esc_comes_back_step_by_step() {
    let mut deck = scene(BESIDE);
    deck.state.news.tab = Tab::Tasks;
    deck.state.tasks.unfolded.insert(path());
    deck.settle();
    deck.key(Key::End);
    for _ in 0..40 {
        if deck.state.tasks.selected == Some(crate::plugins::fleet::tasks::Pick::Task(path(), 2)) {
            break;
        }
        deck.key(Key::ArrowUp);
    }
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, "4. Pull the list down."));
    deck.key(Key::W);
    assert!(deck.settle().has("Save and go on"));
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(!painted.has("Save and go on") && painted.has(ALL));
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(!painted.has(ALL) && painted.has("Check with the agent"));
    assert!(deck.state.page.focused);
    deck.key(Key::Enter);
    assert!(deck.settle().has(ALL), "the keys were on the task again");
    deck.key(Key::Escape);
    deck.key(Key::Escape);
    assert!(!deck.state.page.focused, "back at the left");
    assert!(deck.asked.is_empty(), "no Esc was the window's");
}

#[test]
fn enter_and_space_tick_and_go_on_and_take_a_tick_back() {
    for key in [Key::Enter, Key::Space] {
        ticks_and_takes_back(key);
    }
}

fn ticks_and_takes_back(key: Key) {
    let mut deck = on_phone();
    deck.key(key);
    assert_eq!(said(&mut deck), ["4"]);
    let painted = deck.settle();
    assert!(shows_right(&painted, "4 of 9 done"));
    assert!(shows_right(&painted, "you, "), "{:?}", painted.texts);
    assert!(shows_right(&painted, "Copy"), "step 5 is in the frame");
    deck.key(key);
    assert_eq!(said(&mut deck), ["4", "5"]);
    deck.key(Key::ArrowUp);
    let painted = deck.settle();
    assert!(shows_right(&painted, "Take the tick back"));
    deck.key(key);
    assert_eq!(said(&mut deck), ["4"]);
    let painted = deck.settle();
    assert!(shows_right(&painted, "Copy"), "it stays on step 5");
    let held = Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    for _ in 0..3 {
        deck.frame(vec![held.clone()]);
    }
    assert_eq!(said(&mut deck), ["4", "5"], "a key held down ticks once");
}

#[test]
fn enter_that_opens_a_task_or_ticks_its_last_step_does_nothing_more() {
    let mut deck = on_phone();
    deck.key(Key::Escape);
    assert!(!deck.settle().has(ALL), "the list of tasks");
    deck.key(Key::Enter);
    assert!(deck.settle().has(ALL), "the task is open");
    assert!(said(&mut deck).is_empty(), "and nothing is ticked");
    let mut presses = 0;
    while !shows_right(&deck.settle(), "9 of 9 done") {
        deck.key(Key::Enter);
        presses += 1;
        assert!(presses < 10, "{:?}", said(&mut deck));
    }
    assert!(
        deck.asked.is_empty(),
        "no report was sent: {}",
        deck.asked.len()
    );
}

#[test]
fn the_mouse_ticks_a_box_and_picks_a_step() {
    let mut deck = on_phone();
    let painted = deck.settle();
    let words = |painted: &Painted, step: &str| {
        let mut all = painted.rects.iter();
        let found = all.find(|(text, _)| text.starts_with(step));
        found.expect("the step").1
    };
    let seventh = words(&painted, "7. Tap");
    deck.click(seventh.left_top() + vec2(-18.0, 10.0));
    assert_eq!(said(&mut deck), ["7"]);
    let painted = deck.settle();
    assert!(shows_right(&painted, "8. Tap Cancel."));
    let seventh = words(&painted, "7. Tap");
    deck.click(seventh.left_center() + vec2(-18.0, 0.0));
    assert!(said(&mut deck).is_empty(), "the box again takes it back");
    let painted = deck.settle();
    deck.click(words(&painted, "6. Turn").center());
    deck.key(Key::Space);
    assert_eq!(said(&mut deck), ["6"], "a click on a step picks it");
    click(&mut deck, "Done");
    assert_eq!(
        said(&mut deck).len(),
        2,
        "the button does what the key does"
    );
}

#[test]
fn no_key_leaks_out_of_the_page_or_the_note() {
    let mut deck = on_phone();
    let picked = deck.state.selected.clone();
    for key in [Key::K, Key::W, Key::ArrowDown, Key::Num1] {
        deck.key(key);
    }
    assert!(deck.settle().has("Save and go on"));
    let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    deck.clicked.clear();
    for key in [Key::E, Key::T, Key::M, Key::W] {
        deck.key_with(key, ctrl);
    }
    deck.key(Key::Space);
    deck.key(Key::N);
    deck.key(Key::F6);
    assert!(deck.clicked.is_empty() && deck.asked.is_empty());
    assert!(
        deck.settle().has("Save and go on"),
        "the note is still open"
    );
    assert!(said(&mut deck).is_empty(), "Space is a letter in the note");
    assert_eq!(deck.state.selected, picked);
    assert!(!deck.state.find.open && deck.state.noting.is_none());
    deck.key(Key::Escape);
    deck.key_with(Key::E, ctrl);
    assert_eq!(deck.clicked.len(), 1, "after it the window's keys work");
}

#[test]
fn a_wrong_step_keeps_what_the_user_saw() {
    let mut deck = on_phone();
    deck.key(Key::W);
    deck.settle();
    type_words(&mut deck, "The spinner stays");
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, "You wrote: The spinner stays"));
    assert!(shows_right(&painted, "looks wrong, "));
    assert!(shows_right(&painted, "3 of 9 done \u{b7} 1 looks wrong"));
    assert!(shows_right(&painted, "Copy"), "it went on to step 5");
    assert!(clip(&deck).is_empty(), "nothing is sent by itself");
    // The note goes on where it was, and Ctrl+Enter sends the report.
    deck.key(Key::ArrowUp);
    deck.key(Key::W);
    deck.settle();
    type_words(&mut deck, " a minute");
    deck.key_with(Key::Enter, Modifiers::CTRL | Modifiers::COMMAND);
    let sent = clip(&deck).last().map(ToString::to_string);
    let sent = sent.expect("a report");
    assert!(sent.starts_with("2: "), "{sent}");
    assert!(sent.contains("The spinner stays a minute"), "{sent}");
    assert!(walk(&deck, 2).reported.is_some());
}

#[test]
fn the_end_shows_the_report_and_sends_it() {
    let mut deck = on_phone();
    for _ in 0..6 {
        deck.key(Key::Space);
    }
    let painted = deck.settle();
    assert!(shows_right(&painted, "You went through every step."));
    assert!(shows_right(&painted, "9 of 9 done"));
    assert!(shows_right(&painted, "Copy the report and open the chat"));
    assert!(clip(&deck).is_empty());
    deck.key(Key::Enter);
    let report = clip(&deck);
    assert_eq!(report.len(), 1);
    assert!(painted.has(report[0]), "the card said what was copied");
    assert!(walk(&deck, 2).reported.is_some());
    let painted = deck.settle();
    assert!(shows_right(&painted, "Reported "));
    deck.key(Key::ArrowUp);
    assert!(
        deck.settle().has("Take the tick back"),
        "a tick can still go"
    );
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(shows_right(&painted, "9 of 9") && shows_right(&painted, "Reported "));
    assert!(!painted.has("Continue 2."), "nothing is left in it");
}

#[test]
fn the_list_offers_to_continue() {
    let mut deck = on_phone();
    deck.key(Key::Space);
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(shows_right(
        &painted,
        "Continue 2. Test the forecast on the phone"
    ));
    assert!(shows_right(
        &painted,
        "You are at step 5 of 9 \u{b7} last tick just now"
    ));
    deck.key(Key::Home);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, "Kyiv, Ukraine"));
    deck.key(Key::C);
    assert_eq!(clip(&deck), ["Kyiv, Ukraine"]);
    assert!(deck.frame(Vec::new()).has("Copied"));
    for _ in 0..20 {
        deck.frame(Vec::new());
    }
    assert!(!deck.settle().has("Copied"), "only for a moment");
}

#[test]
fn a_decision_is_picked_and_reported() {
    let mut deck = on_tasks();
    let painted = click(&mut deck, "1. Approve the new rate limit");
    assert!(shows_right(&painted, "Sixty a minute"));
    assert!(shows_right(&painted, "recommended"));
    assert!(!painted.has("Your answer is ready."));
    deck.key(Key::ArrowDown);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, "Your answer is ready."));
    assert!(shows_right(&painted, "1: Two hundred a minute"));
    deck.key(Key::Enter);
    assert_eq!(clip(&deck), ["1: Two hundred a minute"]);
}

#[test]
fn a_picked_option_is_cleared_by_a_click_or_a_key() {
    const READY: &str = "Your answer is ready.";
    let picked = |deck: &Deck| walk(deck, 1).choice;
    let mut deck = on_tasks();
    click(&mut deck, "1. Approve the new rate limit");
    let before = walk(&deck, 1);
    click(&mut deck, "Two hundred a minute");
    assert_eq!(picked(&deck).as_deref(), Some("Two hundred a minute"));
    let painted = click(&mut deck, "No limit");
    assert_eq!(picked(&deck).as_deref(), Some("No limit"), "it moves");
    assert!(shows_right(&painted, READY));
    let tip = |deck: &mut Deck, words: &str| {
        let at = right(&deck.settle(), words);
        deck.frame(vec![Event::PointerMoved(at)]);
        (0..20).for_each(|_| drop(deck.frame(Vec::new())));
        deck.frame(Vec::new()).has("Click again to clear")
    };
    assert!(tip(&mut deck, "No limit"));
    assert!(!tip(&mut deck, "Two hundred a minute"), "it is not picked");
    let painted = click(&mut deck, "No limit");
    assert_eq!(walk(&deck, 1), before, "as before the pick");
    assert!(!painted.has(READY));

    // The keys stay on the option, so the same key picks and clears.
    deck.key(Key::Enter);
    assert!(deck.settle().has(READY));
    deck.key(Key::ArrowUp);
    deck.key(Key::Space);
    assert_eq!(picked(&deck), None);
    assert!(!deck.settle().has(READY));
}

/// The page of a finished task whose steps come before its options.
#[test]
fn a_task_with_steps_and_options_can_be_reported_with_nothing_picked() {
    let mut deck = on_lines("- [x] 1. Read the lines.\n\n**Options**\n\n- **A. The first.**\n");
    let through = "You went through every step.";
    assert!(shows_right(&deck.settle(), through));
    let painted = click(&mut deck, "A. The first.");
    assert!(shows_right(&painted, "done. Picked: A. The first."));
    assert!(!painted.has("The first.."));
    deck.key(Key::ArrowUp);
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, through) && !painted.has("Picked:"));
}

/// On the words, where it marks one of them too, and on the round button.
#[test]
fn a_double_click_on_an_option_picks_it() {
    let words = |painted: &Painted| right(painted, "No limit");
    let round = |painted: &Painted| {
        let mut all = painted.rects.iter();
        let found = all.find(|(text, _)| text.contains("No limit"));
        found.expect("the option").1.left_center() - vec2(16.0, 0.0)
    };
    for place in [&words as &dyn Fn(&Painted) -> Pos2, &round] {
        let mut deck = on_tasks();
        let painted = click(&mut deck, "1. Approve the new rate limit");
        let at = place(&painted);
        deck.click(at);
        // Two frames are 0.2 seconds here, so this is its second click.
        deck.frame(button(at, true));
        deck.frame(button(at, false));
        deck.settle();
        assert_eq!(walk(&deck, 1).choice.as_deref(), Some("No limit"));
    }
}

#[test]
fn a_task_that_is_only_a_text_is_marked_as_done() {
    let mut deck = on_tasks();
    let painted = click(&mut deck, "3. Look at the new map colours");
    assert!(shows_right(
        &painted,
        "Say which of the two maps reads better."
    ));
    assert!(!shows_right(&painted, "State:"), "it is in the line above");
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(shows_right(&painted, "You marked this task as done."));
    assert!(shows_right(&painted, "3 done"));
    deck.key(Key::Enter);
    assert_eq!(clip(&deck), ["3 done"]);
    deck.key(Key::N);
    assert!(shows_right(&deck.settle(), "4. Try the alerts"));
    deck.key(Key::P);
    assert!(shows_right(&deck.settle(), "Reported "));
}

#[test]
fn in_a_narrow_window_the_task_lies_over_the_list() {
    let mut deck = scene(NARROW);
    deck.state.news.tab = Tab::Tasks;
    deck.state.tasks.unfolded.insert(path());
    let painted = deck.settle();
    let painted = deck.click(painted.at("2. Test the forecast on the phone (about"));
    assert!(painted.has(ALL) && painted.has("4. Pull the list down."));
    assert!(!painted.has("acme-shop"), "the list is covered");
    assert!(painted.has("Inbox"), "the tabs are not");
    deck.key(Key::Space);
    assert_eq!(said(&mut deck), ["4"]);
    deck.key(Key::W);
    deck.settle();
    deck.key(Key::K);
    deck.key(Key::Escape);
    assert!(deck.settle().has(ALL), "the first Esc closed the note");
    deck.key(Key::Escape);
    let painted = deck.settle();
    assert!(!painted.has(ALL) && painted.has("acme-shop"));
    assert!(deck.asked.is_empty());
    deck.key(Key::Escape);
    assert!(deck.asked.pop().is_some_and(|asked| asked.give_back));
}

#[test]
fn the_check_button_and_the_file_link_do_what_they_say() {
    let mut deck = on_tasks();
    click(&mut deck, "Check with the agent");
    assert_eq!(clip(&deck), ["/my-tasks"]);
    click(&mut deck, PHONE);
    click(&mut deck, "Open the file");
    let (file, line) = deck.state.page.opened.pop().expect("the file");
    assert!(file.ends_with(r"weather-api\docs\my-tasks.md") && line > 1);
}

#[test]
fn left_and_right_turn_the_page() {
    let mut deck = scene(BESIDE);
    deck.key(Key::F6);
    deck.key(Key::ArrowRight);
    assert!(deck.settle().has("Check with the agent"));
    deck.key(Key::ArrowLeft);
    let painted = deck.settle();
    assert!(painted.has("The session works on") && deck.state.page.focused);
}

#[test]
fn the_stats_page_shows_the_age_and_opens_a_task_on_the_page() {
    let mut deck = scene(BESIDE);
    let painted = deck.settle();
    assert!(shows_right(&painted, "12 min ago"));
    assert!(shows_right(&painted, "3 of 9"));
    let painted = click(&mut deck, PHONE);
    assert!(shows_right(&painted, ALL));
    assert!(deck.state.page.opened.is_empty(), "not in VS Code");
}

#[test]
fn the_way_back_is_a_large_button_that_stays_while_the_task_scrolls() {
    let mut deck = on_phone();
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(BESIDE, 420.0));
    let before = deck.settle();
    let back = right(&before, ALL);
    let step = "4. Pull the list down.";
    let stood = right(&before, step);
    deck.key(Key::PageDown);
    let painted = deck.settle();
    assert_eq!(right(&painted, ALL), back, "it stays where it was");
    let moved = |painted: &Painted| {
        let mut all = painted.rects.iter();
        all.all(|(text, rect)| !text.contains(step) || rect.center().y < stood.y - 100.0)
    };
    assert!(moved(&painted), "the task went up");
    // Above the words, and still on the button.
    deck.click(back - vec2(0.0, 15.0));
    let painted = deck.settle();
    assert!(!painted.has(ALL) && painted.has("Check with the agent"));
}

#[test]
fn the_row_over_a_task_has_room_in_a_narrow_page() {
    for width in [BESIDE, 1100.0, 760.0, NARROW] {
        let mut deck = scene(width);
        deck.state.news.tab = Tab::Tasks;
        crate::plugins::fleet::page::walk::open_from_tab(&mut deck.state, &path(), 2);
        let painted = deck.settle();
        let place = |words: &str| {
            let mut all = painted.rects.iter().rev();
            let found = all.find(|(text, _)| text.contains(words));
            found.unwrap_or_else(|| panic!("{words:?} at {width}")).1
        };
        let parts = [ALL, "Next task", "Open the file"].map(place);
        for (at, one) in parts.iter().enumerate() {
            assert!(one.right() < width, "part {at} at {width}: {one:?}");
            let over = |other: &&egui::Rect| other.expand(4.0).intersects(*one);
            let others = parts[at + 1..].iter().filter(over).count();
            assert_eq!(others, 0, "part {at} at {width}: {parts:?}");
        }
    }
}

/// The page on a task 2 with these lines under its heading.
fn on_lines(lines: &str) -> Deck {
    let mut deck = on_tasks();
    let project = deck.state.tasks.project_of("C:\\code\\weather-api");
    let mut project = project.cloned().expect("the project");
    let text = format!("### 2. Try it\n\n- **State:** Ready\n\n{lines}\n");
    project.tasks = parse::tasks(&text).into();
    project.modified += std::time::Duration::from_secs(1);
    deck.state.tasks.set_projects(vec![project]);
    click(&mut deck, "2. Try it");
    deck
}

#[test]
fn a_list_without_boxes_says_where_the_tick_is() {
    let mut deck = on_lines("1. Open the app.\n2. Close it.");
    let kept = "This list has no boxes, so the tick is kept in WinCraft Chats only.";
    assert!(!deck.settle().has(kept));
    deck.key(Key::Space);
    let painted = deck.settle();
    assert!(shows_right(&painted, kept), "{:?}", painted.texts);
    assert!(shows_right(&painted, "1 of 2 done"));
}

#[test]
fn a_link_in_a_step_opens_and_does_not_tick() {
    let mut deck = on_lines(
        "- [ ] 1. [The page](https://example.com/a) is first.\n\
         - [ ] 2. [A program](C:/Windows/notepad.exe) is no page.",
    );
    let painted = deck.settle();
    let at = |painted: &Painted, step: &str| {
        let mut all = painted.rects.iter();
        let found = all.find(|(text, _)| text.starts_with(step));
        found.expect("the step").1.left_center() + vec2(40.0, 0.0)
    };
    deck.click(at(&painted, "1. The page"));
    assert_eq!(deck.state.page.walk.links, ["https://example.com/a"]);
    let painted = deck.settle();
    deck.click(at(&painted, "2. A program"));
    assert_eq!(deck.state.page.walk.links.len(), 1, "only web pages");
    assert!(deck.state.page.opened.is_empty());
    assert_eq!(walk(&deck, 2).said.len(), 0);
}

#[test]
fn the_page_does_not_draw_again_while_nothing_changes() {
    let mut deck = on_phone();
    deck.key(Key::Space);
    deck.key(Key::C);
    let soon = std::time::Duration::from_secs(2);
    let next = deck.frame(Vec::new()).next;
    assert!(next < soon, "\"Copied\" goes by itself: {next:?}");
    for key in [None, Some(Key::Escape)] {
        if let Some(key) = key {
            deck.key(key);
        }
        for _ in 0..30 {
            deck.frame(Vec::new());
        }
        let next = deck.frame(Vec::new()).next;
        assert!(next > soon, "{key:?}: {next:?}");
    }
}

#[test]
fn a_command_between_the_steps_has_its_own_copy_button() {
    let mut deck =
        on_lines("- [x] 1. Codex is there.\n\nPaste this:\n\n```\nmkdir x\n```\n\n- [ ] 2. Look.");
    let painted = click(&mut deck, "Copy");
    assert_eq!(clip(&deck), ["mkdir x"]);
    assert!(shows_right(&painted, "Copied"));
    assert_eq!(walk(&deck, 2).last, 0, "a copy ticks nothing");
}

/// A file of the project is opened by a click on its name and by O, both in
/// the text and in its box; a command beside it is only copied.
#[test]
fn a_file_named_in_a_step_opens() {
    let root = std::env::temp_dir().join(format!("fleet-step-files-{}", std::process::id()));
    for file in ["docs/my-tasks.md", "clips/first.mp4", "clips/second.mp4"] {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x").unwrap();
    }
    let mut deck = on_lines("- [ ] 1. `clips/first.mp4` or `clips/second.mp4`, then `cargo test`.");
    let project = deck.state.tasks.project_of("C:\\code\\weather-api");
    let mut project = project.cloned().expect("the project");
    assert!(!shows_right(&deck.settle(), "Open O"));
    project.file = root.join("docs").join("my-tasks.md");
    project.files =
        files::there(&files::named(&project.tasks), &project.file, &project.path).into();
    project.gone = files::gone(&files::surely(&project.tasks), &project.file, &project.path).into();
    deck.state.tasks.set_projects(vec![project]);
    let opened = |deck: &Deck| -> Vec<String> {
        let opened = deck.state.page.opened.iter();
        let name = |file: &PathBuf| file.file_name().unwrap().to_string_lossy().into_owned();
        opened.map(|(file, _)| name(file)).collect()
    };
    let painted = deck.settle();
    let buttons = |painted: &Painted, words: &str| {
        let all = painted.rects.iter();
        all.filter(|(text, _)| text == words).count()
    };
    assert_eq!(buttons(&painted, "Open"), 2, "{:?}", painted.texts);
    let line = painted
        .rects
        .iter()
        .find(|(text, _)| text.starts_with("1. clips/first"));
    deck.click(line.expect("the step").1.left_center() + vec2(60.0, 0.0));
    assert_eq!(opened(&deck), ["first.mp4"]);
    for _ in 0..3 {
        deck.key(Key::O);
        deck.settle();
    }
    assert_eq!(opened(&deck)[1..], ["first.mp4", "second.mp4", "first.mp4"]);
    let painted = deck.settle();
    let boxed = painted
        .rects
        .iter()
        .find(|(text, _)| text == "clips/second.mp4");
    deck.click(boxed.expect("the box").1.center());
    let painted = deck.settle();
    let button = painted.rects.iter().find(|(text, _)| text == "Open");
    deck.click(button.expect("the button").1.center());
    assert_eq!(opened(&deck)[4..], ["second.mp4", "first.mp4"]);
    assert_eq!(walk(&deck, 2).said.len(), 0, "nothing is ticked");
    let _ = std::fs::remove_dir_all(&root);
}
