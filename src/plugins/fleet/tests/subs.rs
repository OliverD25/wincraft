//! The sub-sessions of a chat (design section 39): the thin lines in the
//! list, the list at the right, the eye, the keys and the menu, on the
//! invented chats of the page Sessions. Which chat has a line is tested in
//! `deck_engine::list::subs`.

use egui::{pos2, vec2, Event, Key, Modifiers, Rect};

use deck_engine::list::subs::{choice, Choice};

use super::deck::Deck;
use super::family::garden;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::icons::cli::Known;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::subs::{self, cli};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, menu, rows, Settings};

/// Where the right part starts.
const RIGHT: f32 = 361.0;

/// What the sub-session that works does now, and what the other asks.
const STEP: &str = "Running the import tests";
const QUESTION: &str = "Which of the two ways do you want?";

/// The shop with six sub-sessions: one works, one asks, one has a reply
/// nobody saw, and three are quiet. The law chat has one.
pub(super) fn deck_of(size: [f32; 2], settings: Settings) -> Deck {
    let mut chats = garden();
    for chat in &mut chats {
        match chat.id.key() {
            "feed" => {
                chat.mark = Mark::Working;
                chat.text = Some(STEP.into());
                chat.full = Some("Two of the three imports work again.".into());
            }
            "search" => {
                chat.mark = Mark::AsksYou;
                chat.text = Some(QUESTION.into());
                chat.full = chat.text.clone();
            }
            "draft" => (chat.mark, chat.news) = (Mark::DoneNotSeen, true),
            "design" => chat.title = "Garden shop: the design (fork)".into(),
            _ => {}
        }
        if chat.parent.as_deref() == Some("shop") {
            chat.created = 10 + chat.since.unwrap_or_default() % 97;
        }
    }
    let mut deck = Deck::new(chats, settings);
    deck.state.saved.shown_subs.clear();
    deck.state.selected = None;
    deck.state.subs = Default::default();
    let (_, engine, _) = demo::picture("parts", NOW);
    deck.state.page.engine = Some(engine);
    deck.screen = Screen::sized(ThemeChoice::Dark, size.into());
    deck.state.selected = Some(Pick::Chat("shop".into()));
    deck.settle();
    deck
}

pub(super) fn deck() -> Deck {
    deck_of([1000.0, 1390.0], Settings::default())
}

fn thin(deck: &Deck) -> Vec<String> {
    let lines = deck.lines();
    let subs = lines.iter().filter_map(|line| match line {
        Line::Chat(row) if row.depth > 0 => Some(row.chat.id.to_string()),
        _ => None,
    });
    let mut subs: Vec<String> = subs.collect();
    subs.sort();
    subs
}

pub(super) fn picked(deck: &Deck) -> &str {
    match &deck.state.selected {
        Some(Pick::Chat(id)) => id,
        other => panic!("no chat is picked: {other:?}"),
    }
}

/// The text's place at the left or at the right.
pub(super) fn on(painted: &Painted, words: &str, right: bool) -> Option<Rect> {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, at)| text.contains(words) && (at.left() > RIGHT) == right);
    found.map(|(_, at)| *at)
}

fn block_top(painted: &Painted) -> f32 {
    on(painted, "Sub-sessions of", true)
        .expect("the list")
        .top()
}

/// The row of this name in the list at the right.
fn row_at(painted: &Painted, words: &str) -> Rect {
    let top = block_top(painted);
    let mut all = painted.rects.iter();
    let found = all.find(|(text, at)| text.contains(words) && at.left() > RIGHT && at.top() > top);
    found
        .unwrap_or_else(|| panic!("{words}: {:?}", painted.texts))
        .1
}

fn eye_of(deck: &Deck, painted: &Painted, words: &str) -> egui::Pos2 {
    let name = row_at(painted, words);
    let right = deck.screen.size.x;
    let row = Rect::from_min_max(pos2(RIGHT, name.top() - 3.0), pos2(right, name.bottom()));
    rows::eye_rect(row, &deck.settings).center()
}

fn made_again(deck: &mut Deck) {
    deck.state.cache.built = None;
    deck.settle();
}

fn mark(deck: &mut Deck, id: &str, mark: Mark) {
    let mut chats = deck.state.chats.iter_mut();
    let chat = chats.find(|chat| chat.id == id).expect("a chat");
    (chat.mark, chat.news) = (mark, false);
    made_again(deck);
}

#[test]
fn the_ones_that_work_ask_or_have_a_reply_have_a_thin_line() {
    let mut deck = deck();
    assert_eq!(thin(&deck), ["draft", "feed", "search"]);
    let lines = deck.lines();
    let feed = lines
        .iter()
        .find(|line| matches!(line, Line::Chat(row) if row.chat.id == "feed"));
    let two = deck.settings.two_lines();
    assert!(two);
    assert_eq!(rows::height(feed.expect("a line"), false, two), 22.0);
    let painted = deck.settle();
    let name = on(&painted, "Fix the feed import", false).expect("the name");
    let main = on(&painted, "Garden shop", false).expect("the main chat");
    assert!(name.left() > main.left() + 20.0, "further in");
    let text = on(&painted, STEP, false).expect("its text");
    assert!((text.center().y - name.center().y).abs() < 2.0, "one line");
    let count = |(text, at): &(String, Rect)| {
        text == "6" && at.left() > main.right() && (at.center().y - main.center().y).abs() < 3.0
    };
    assert!(painted.rects.iter().any(count), "{:?}", painted.texts);
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
}

#[test]
fn no_text_lies_on_another_at_any_width() {
    for size in [
        [810.0, 1390.0],
        [800.0, 500.0],
        [420.0, 700.0],
        [1463.0, 900.0],
    ] {
        for one_line in [false, true] {
            let settings = Settings {
                list_width: 439,
                one_line,
                ..Settings::default()
            };
            let mut deck = deck_of(size, settings);
            deck.key(Key::ArrowRight);
            let painted = deck.settle();
            assert_eq!(subs::has_keys(&deck.state), size[0] >= 800.0, "{size:?}");
            let clashes = painted.clashes();
            assert!(clashes.is_empty(), "{size:?} {one_line}: {clashes:?}");
        }
    }
}

#[test]
fn a_line_stays_a_moment_and_while_it_is_picked_or_rows_rest() {
    let mut deck = deck();
    mark(&mut deck, "feed", Mark::Idle(Age::Fresh));
    deck.now += 3_000;
    deck.settle();
    assert_eq!(thin(&deck), ["draft", "feed", "search"], "for a moment");
    deck.state.selected = Some(Pick::Chat("feed".into()));
    deck.settle();
    deck.now += 60_000;
    deck.settle();
    assert_eq!(thin(&deck).len(), 3, "it is picked");
    // A menu is open when the pick goes on.
    let at = deck.settle().at("News desk");
    deck.right_click(at);
    deck.now += 60_000;
    deck.settle();
    assert_eq!(picked(&deck), "desk");
    assert_eq!(thin(&deck).len(), 3, "a menu is open");
    deck.key(Key::Escape);
    deck.now += 6_000;
    deck.settle();
    assert_eq!(thin(&deck), ["draft", "search"]);
    // A reply that was seen: the same.
    mark(&mut deck, "draft", Mark::Idle(Age::Fresh));
    deck.now += 6_000;
    deck.settle();
    assert_eq!(thin(&deck), ["search"]);
}

#[test]
fn the_list_at_the_right_has_the_whole_family_and_no_other() {
    let mut deck = deck();
    let painted = deck.settle();
    assert!(on(&painted, "Sub-sessions of Garden shop", true).is_some());
    for name in ["The design", "Fix the feed", "Price check", "Trial page"] {
        row_at(&painted, name);
    }
    let top = block_top(&painted);
    assert!(!painted
        .rects
        .iter()
        .any(|(text, at)| at.top() > top && at.left() > RIGHT && text.contains("Old court")));
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    // The same one for a picked sub-session, with the names in the title.
    deck.state.selected = Some(Pick::Chat("price".into()));
    let painted = deck.settle();
    assert_eq!(block_top(&painted), top);
    assert!(on(&painted, "\u{203a} Price check", true).is_some());
    deck.state.selected = Some(Pick::Chat("codes".into()));
    let painted = deck.settle();
    assert!(on(&painted, "Sub-sessions of Law library", true).is_some());
    for alone in ["desk", "nobody"] {
        deck.state.selected = Some(Pick::Chat(alone.into()));
        assert!(!deck.settle().has("Sub-sessions of"), "{alone}");
    }
}

#[test]
fn it_stands_under_every_page_and_takes_no_more_than_its_part() {
    let mut deck = deck_of([1000.0, 700.0], Settings::default());
    let mut tops = Vec::new();
    for page in [Page::Stats, Page::Tasks, Page::Sessions] {
        deck.state.page.page = page;
        tops.push(block_top(&deck.settle()));
    }
    assert!(tops.iter().all(|top| *top == tops[0]), "{tops:?}");
    let high = 700.0 - tops[0];
    assert!((200.0..=700.0 * 0.4).contains(&high), "{high}");
    // The wheel over it moves its rows, not the page.
    let painted = deck.settle();
    let first = row_at(&painted, "Fix the feed").top();
    let at = pos2(700.0, 690.0);
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -60.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }]);
    for _ in 0..10 {
        deck.settle();
    }
    let painted = deck.settle();
    let now = painted.rects.iter().find(|(text, at)| {
        text.contains("Fix the feed") && at.left() > RIGHT && at.top() != tops[0]
    });
    assert!(now.is_none_or(|(_, at)| at.top() < first), "{now:?}");
}

#[test]
fn a_click_on_the_title_folds_it_and_the_page_stays_where_it_is() {
    let mut deck = deck_of([1000.0, 900.0], Settings::default());
    deck.key_with(Key::Num3, Modifiers::COMMAND);
    let painted = deck.settle();
    let words = "Not in WinCraft Chats";
    let before = on(&painted, "In WinCraft Chats", true).or(on(&painted, words, true));
    let title = on(&painted, "Sub-sessions of", true).expect("the title");
    deck.click(title.center());
    assert!(deck.state.saved.subs_folded);
    let painted = deck.settle();
    assert!(block_top(&painted) > title.top() + 100.0);
    let after = on(&painted, "In WinCraft Chats", true).or(on(&painted, words, true));
    assert_eq!(before, after, "the page did not move");
    deck.state.selected = Some(Pick::Chat("law".into()));
    deck.settle();
    assert!(deck.state.saved.subs_folded, "for every chat");
}

#[test]
fn the_eye_shows_and_hides_and_the_menu_gives_the_choice_back() {
    let mut deck = deck();
    let painted = deck.settle();
    let of = |deck: &Deck, id: &str| choice(&deck.state.saved, id);
    deck.click(eye_of(&deck, &painted, "Price check"));
    assert_eq!(of(&deck, "price"), Choice::Show);
    assert_eq!(picked(&deck), "shop", "the eye picks nothing");
    assert!(thin(&deck).contains(&"price".to_string()));
    deck.click(eye_of(&deck, &painted, "Fix the feed"));
    assert_eq!(of(&deck, "feed"), Choice::Hide);
    deck.settle();
    assert!(
        !thin(&deck).contains(&"feed".to_string()),
        "though it works"
    );

    let row = row_at(&painted, "Fix the feed").center();
    let shown = deck.right_click(row);
    for words in [
        "Show in the list",
        "\u{2713} Hide from the list",
        "Automatic",
    ] {
        assert!(shown.has(words), "{words}: {:?}", shown.texts);
    }
    assert!(!shown.has(menu::HIDE), "{:?}", shown.texts);
    deck.click(shown.at("Automatic"));
    assert_eq!(of(&deck, "feed"), Choice::Auto);
    deck.settle();
    assert!(thin(&deck).contains(&"feed".to_string()), "the rule again");
    // The same menu on its thin line.
    let at = on(&deck.settle(), "Fix the feed", false).expect("a line");
    let shown = deck.right_click(at.center());
    assert!(shown.has("\u{2713} Automatic"), "{:?}", shown.texts);
    deck.click(shown.at("Hide from the list"));
    assert_eq!(of(&deck, "feed"), Choice::Hide);
}

#[test]
fn the_arrows_go_to_the_right_and_back() {
    let mut deck = deck();
    deck.key(Key::ArrowRight);
    assert!(subs::has_keys(&deck.state) && !deck.state.page.focused);
    let first = picked(&deck).to_string();
    deck.key(Key::ArrowDown);
    let second = picked(&deck).to_string();
    assert_ne!(first, second);
    deck.key(Key::ArrowUp);
    assert_eq!(picked(&deck), first);
    for back in [Key::ArrowLeft, Key::Escape] {
        deck.key(back);
        assert_eq!(picked(&deck), "shop");
        assert!(!subs::has_keys(&deck.state) && !deck.state.page.focused);
        assert!(deck.asked.is_empty(), "Esc does not leave the window");
        deck.key(Key::ArrowRight);
    }
    deck.key(Key::End);
    let last = picked(&deck).to_string();
    deck.key(Key::Enter);
    assert!(deck.state.page.focused, "Enter goes to its page");
    assert!(!subs::has_keys(&deck.state));
    assert_eq!(picked(&deck), last);
}

#[test]
fn from_a_thin_line_right_goes_to_the_same_one_and_left_to_its_chat() {
    let mut deck = deck();
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    assert_eq!(picked(&deck), "search");
    assert!(subs::has_keys(&deck.state));
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "shop");
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "shop");
    // A chat with none: nothing happens.
    deck.state.selected = Some(Pick::Chat("desk".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    assert_eq!(picked(&deck), "desk");
    assert!(!subs::has_keys(&deck.state));
}

#[test]
fn right_unfolds_the_list_and_brings_a_hidden_right_part() {
    let mut deck = deck();
    deck.state.saved.subs_folded = true;
    deck.settings.right_part = false;
    deck.settle();
    deck.key(Key::ArrowRight);
    assert!(matches!(deck.clicked[..], [Click::RightPart]));
    assert_eq!(picked(&deck), "shop", "nothing moves before it shows");
    deck.settings.right_part = true;
    deck.settle();
    assert!(subs::has_keys(&deck.state) && !deck.state.saved.subs_folded);
    assert_ne!(picked(&deck), "shop");
}

#[test]
fn h_hides_a_line_and_shows_it_again_from_the_same_place() {
    let mut deck = deck();
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "search"), Choice::Hide);
    let painted = deck.settle();
    assert!(!deck.state.find.open, "h opens no search on a sub-session");
    assert!(on(&painted, "Try a new", false).is_none());
    assert_eq!(picked(&deck), "search", "its page still shows");
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "search"), Choice::Show);
    deck.key(Key::H);
    deck.settle();
    // Its chat is marked for it, and the arrows go on from there.
    deck.key(Key::ArrowUp);
    let lines = deck.lines();
    let picks = crate::plugins::fleet::keys::picks(&lines);
    let main = picks
        .iter()
        .position(|pick| *pick == Pick::Chat("shop".into()));
    let above = &picks[main.expect("the main chat") - 1];
    assert_eq!(deck.state.selected.as_ref(), Some(above));
    // And at the right.
    deck.state.selected = Some(Pick::Chat("shop".into()));
    deck.settle();
    deck.key(Key::ArrowRight);
    let id = picked(&deck).to_string();
    let before = choice(&deck.state.saved, &id);
    deck.key(Key::H);
    assert_ne!(choice(&deck.state.saved, &id), before);
    assert!(subs::has_keys(&deck.state), "the keyboard stays there");
}

#[test]
fn h_on_a_main_chat_still_opens_the_search() {
    let mut deck = deck();
    let typed = |deck: &mut Deck| {
        deck.frame(vec![Event::Text("h".into())]);
        deck.settle();
    };
    typed(&mut deck);
    assert!(deck.state.find.open);
    assert_eq!(deck.state.find.text, "h");
    let mut deck = self::deck();
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    typed(&mut deck);
    assert!(!deck.state.find.open);
}

#[test]
fn a_note_box_keeps_its_letters_and_arrows() {
    let mut deck = deck();
    deck.key(Key::ArrowRight);
    let id = picked(&deck).to_string();
    deck.key(Key::N);
    deck.settle();
    assert!(deck.state.noting.is_some());
    let before = deck.state.saved.clone();
    for key in [Key::H, Key::ArrowLeft, Key::ArrowDown] {
        deck.key(key);
    }
    deck.frame(vec![Event::Text("hello".into())]);
    assert_eq!(picked(&deck), id);
    assert_eq!(deck.state.saved, before);
    deck.key(Key::Escape);
    deck.settle();
    assert!(deck.state.noting.is_none());
    assert!(subs::has_keys(&deck.state), "that Esc closed the box only");
}

#[test]
fn ctrl_arrows_and_f6_leave_it_too() {
    let mut deck = deck();
    deck.key(Key::ArrowRight);
    deck.key_with(Key::ArrowRight, Modifiers::COMMAND);
    assert!(deck.state.page.focused && !subs::has_keys(&deck.state));
    deck.key_with(Key::ArrowLeft, Modifiers::COMMAND);
    assert!(!deck.state.page.focused);
    deck.key(Key::ArrowRight);
    assert!(subs::has_keys(&deck.state), "{:?}", deck.state.selected);
    deck.key_with(Key::ArrowLeft, Modifiers::COMMAND);
    assert!(!subs::has_keys(&deck.state) && !deck.state.page.focused);
    deck.key(Key::ArrowRight);
    deck.key(Key::F6);
    assert!(!subs::has_keys(&deck.state) && !deck.state.page.focused);
}

#[test]
fn a_click_on_a_row_gives_it_the_keyboard() {
    let mut deck = deck();
    deck.state.page.page = Page::Tasks;
    let painted = deck.settle();
    deck.click(row_at(&painted, "Trial page").center());
    assert_eq!(picked(&deck), "trial");
    assert!(subs::has_keys(&deck.state) && !deck.state.page.focused);
    let left = deck.settle().at("News desk");
    deck.click(left);
    assert!(!subs::has_keys(&deck.state));
    assert_eq!(picked(&deck), "desk");
}

#[test]
fn one_that_asks_is_counted_and_reached_though_it_is_hidden() {
    let mut deck = deck();
    let counts = deck.state.cache.counts.clone();
    deck.state.saved.not_needed = ["search".to_string()].into();
    made_again(&mut deck);
    assert_eq!(deck.state.cache.counts, counts);
    assert!(!thin(&deck).contains(&"search".to_string()));
    deck.key(Key::F8);
    assert_eq!(picked(&deck), "search");
    let painted = deck.settle();
    assert!(on(&painted, "\u{203a} Try a new search", true).is_some());
}

#[test]
fn those_not_in_fleet_come_last_under_a_line_that_opens() {
    let settings = Settings {
        only_open: true,
        ..Settings::default()
    };
    let mut deck = deck_of([1000.0, 1390.0], settings);
    let painted = deck.settle();
    let more = "2 more, not in WinCraft Chats";
    let line = row_at(&painted, more);
    let hidden = |painted: &Painted| !painted.has("Trial page");
    assert!(hidden(&painted));
    deck.click(line.center());
    let painted = deck.settle();
    assert!(row_at(&painted, "Trial page").top() > row_at(&painted, more).top());
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "shop", "from that line too");
    deck.key(Key::ArrowRight);
    deck.key(Key::End);
    deck.key(Key::H);
    let painted = deck.settle();
    row_at(&painted, "1 more, not in WinCraft Chats");
    assert_eq!(thin(&deck).len(), 4);
}

/// With 200 chats a frame asks for the family only again when the list was
/// built again, and Fleet reads no file for it.
#[test]
fn the_family_is_made_once_for_the_list_it_was_made_from() {
    let mut chats: Vec<Chat> = (0..200)
        .map(|at| chat(&format!("m{at}"), Some(r"E:\a\Alpha"), at))
        .collect();
    for sub in &mut chats[20..60] {
        sub.parent = Some("m0".into());
    }
    let mut deck = Deck::new(chats, Settings::default());
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(1000.0, 1390.0));
    deck.state.selected = Some(Pick::Chat("m0".into()));
    deck.settle();
    let first = subs::drawn(&deck.state).expect("a family");
    assert_eq!(first.count, 40);
    deck.state.built = Some(std::time::Instant::now());
    deck.settle();
    let first = subs::drawn(&deck.state).expect("a family");
    deck.settle();
    let then = subs::drawn(&deck.state).expect("a family");
    assert!(std::sync::Arc::ptr_eq(&first, &then));
}

#[test]
fn the_command_names_a_sub_session_and_what_is_wanted() {
    let known = |id: &str, title: &str, is_sub| Known {
        id: id.into(),
        title: title.into(),
        is_sub,
    };
    // A chat of another agent is named the same way.
    let all = [
        known("local_a", "Shop", false),
        known("codex/b", "Shop lab", true),
    ];
    let words = |line: &str| cli::words(&line.split(' ').map(str::to_string).collect::<Vec<_>>());
    assert_eq!(
        words("Shop lab HIDE"),
        Ok(("Shop lab".into(), "hide".into()))
    );
    assert!(words("Shop lab").is_err() && words("hide").is_err());
    let mut saved = Saved::default();
    let plan = cli::plan(&saved, &all, "shop LAB", "hide").expect("a plan");
    assert_eq!((plan.id.as_str(), plan.from), ("codex/b", Choice::Auto));
    assert_eq!(plan.to, Choice::Hide);
    saved.not_needed.insert("codex/b".into());
    let plan = cli::plan(&saved, &all, "codex/b", "auto").expect("a plan");
    assert_eq!((plan.from, plan.to), (Choice::Hide, Choice::Auto));
    let wrong = cli::plan(&saved, &all, "Shop", "hide").expect_err("a main chat");
    assert!(wrong.0.contains("not a sub-session"), "{wrong:?}");
}

#[test]
fn a_kept_one_has_its_mark_after_h_twice_and_after_undo() {
    let mut deck = deck();
    let name = "Compare prices".to_string();
    deck.state.saved.kept.insert("price".into(), name.clone());
    made_again(&mut deck);
    deck.state.selected = Some(Pick::Chat("price".into()));
    deck.settle();
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "price"), Choice::Hide);
    made_again(&mut deck);
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "price"), Choice::Show);
    assert_eq!(deck.state.saved.kept.get("price"), Some(&name));

    let known = [Known {
        id: "price".into(),
        title: name.clone(),
        is_sub: true,
    }];
    let saved = &mut deck.state.saved;
    for wanted in ["hide", "auto"] {
        let plan = cli::plan(saved, &known, "price", wanted).expect("a plan");
        cli::put(saved, &plan.id, plan.to, None);
        cli::put(saved, &plan.id, plan.from, plan.kept.as_deref());
        assert_eq!(choice(saved, "price"), Choice::Show, "{wanted}");
        assert_eq!(saved.kept.get("price"), Some(&name), "{wanted}");
        assert!(!saved.shown_subs.contains("price"), "{wanted}");
    }
}

#[test]
fn a_note_opens_at_the_right_also_when_the_menu_lies_over_the_list() {
    let settings = Settings {
        list_width: 439,
        page_text: 160,
        ..Settings::default()
    };
    let mut deck = deck_of([810.0, 1390.0], settings);
    deck.state.sizes.agree(&deck.settings);
    let painted = deck.settle();
    let row = row_at(&painted, "Price check");
    deck.right_click(row.center());
    let item = deck.settle().at(menu::ADD_NOTE);
    assert!(item.x < 430.0, "over the list: {item:?}");
    deck.click(item);
    for _ in 0..10 {
        deck.frame(Vec::new());
    }
    assert!(subs::has_keys(&deck.state));
    deck.frame(vec![Event::Text("Ask the shop".into())]);
    deck.key(Key::Enter);
    let note = deck.state.saved.notes.get("price");
    assert_eq!(note.map(String::as_str), Some("Ask the shop"));
}

#[test]
fn a_question_and_a_step_show_at_all_three_places_and_a_thin_line_never_says_last() {
    let mut deck = deck();
    for (id, words) in [("search", QUESTION), ("feed", STEP)] {
        deck.state.selected = Some(Pick::Chat(id.into()));
        let painted = deck.settle();
        let there = |right: bool| {
            let all = painted.rects.iter();
            all.filter(|(text, at)| text.starts_with(&words[..8]) && (at.left() > RIGHT) == right)
                .count()
        };
        let texts = &painted.texts;
        assert_eq!((there(false), there(true)), (1, 2), "{id}: {texts:?}");
    }
    for kind in [Mark::Idle(Age::Fresh), Mark::Background] {
        deck_engine::list::subs::choose(&mut deck.state.saved, "price", Choice::Show);
        mark(&mut deck, "price", kind);
        let painted = deck.settle();
        assert!(on(&painted, "It asked which shop", false).is_some());
        let last =
            |(text, at): &&(String, Rect)| text.contains("Last: It asked") && at.left() < RIGHT;
        assert_eq!(painted.rects.iter().find(last), None, "{kind:?}");
    }
}

/// The list and the sub-sessions at the right, to look at next to section 39
/// of the design: `cargo test sub_session_pictures -- --ignored`, in
/// `target/shots/subs`.
#[test]
#[ignore]
fn sub_session_pictures() {
    use super::canvas::Canvas;
    let size = [810.0, 1390.0];
    let settings = |one_line| Settings {
        list_width: 439,
        one_line,
        ..Settings::default()
    };
    let paint = |name: &str, mode, size: [f32; 2], one_line, keys: &[Key]| {
        crate::core::app::tests::as_app(&crate::FLEET, || {
            let mut deck = deck_of(size, settings(one_line));
            deck.screen = Screen::sized(mode, size.into());
            deck.screen.canvas = Some(Canvas::new(1.5));
            choose_two(&mut deck);
            deck.settle();
            for key in keys {
                deck.key(*key);
            }
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots/subs");
            super::pictures::paint(&folder.join(name), 1.5, deck);
        });
    };
    let choose = [Key::ArrowRight, Key::ArrowDown, Key::ArrowDown];
    paint("list-dark.png", ThemeChoice::Dark, size, false, &[]);
    paint("list-light.png", ThemeChoice::Light, size, false, &[]);
    paint("one-line-dark.png", ThemeChoice::Dark, size, true, &[]);
    paint("picked-dark.png", ThemeChoice::Dark, size, false, &choose);
    paint(
        "wide-light.png",
        ThemeChoice::Light,
        [1463.0, 900.0],
        false,
        &choose,
    );
}

/// One shown and one hidden by the user.
fn choose_two(deck: &mut Deck) {
    deck_engine::list::subs::choose(&mut deck.state.saved, "price", Choice::Show);
    deck_engine::list::subs::choose(&mut deck.state.saved, "design", Choice::Hide);
}
