//! The three views of the sub-sessions, in the list and under the title at
//! the right: their heights, the mouse, the arrow keys between the buttons,
//! what switches a view, and that each side keeps its own.

use egui::{pos2, Color32, Event, Key, Modifiers, Rect};
use serde_json::{json, Value};

use deck_engine::list::subs::{choice, Choice};

use super::deck::Deck;
use super::screen::{Painted, Screen};
use super::subs::{deck_of, in_block, mark, on, picked, row_at};
use super::*;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::theme::{self, Tokens};
use crate::core::traits::WinCraftPlugin;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::subs::view::{Side, View};
use crate::plugins::fleet::subs::{self, buttons};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{marks, menu, rows, Fleet, Settings};

pub(super) const SIZE: [f32; 2] = [810.0, 1390.0];
/// How much larger the right part is drawn at first.
pub(super) const LARGER: f32 = 1.15;
const KEYS: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};

pub(super) fn with(list: View, right: View) -> Settings {
    Settings {
        list_width: 439,
        subs_list: list,
        subs_right: right,
        ..Settings::default()
    }
}

/// The shop with six sub-sessions, three of them in the list.
pub(super) fn deck(list: View, right: View) -> Deck {
    deck_of(SIZE, with(list, right))
}

const NAMES: [&str; 5] = ["Payment test", "Order model", "New texts", "Photos", "Mail"];

/// The shop with only these many, all invented.
pub(super) fn many(count: usize, list: View, right: View) -> Deck {
    let mut deck = deck(list, right);
    let mut chats = std::mem::take(&mut deck.state.chats);
    chats.retain(|chat| chat.parent.as_deref() != Some("shop"));
    let names = NAMES;
    chats.extend((0..count).map(|at| {
        let mut one = fork(&format!("s{at:02}"), "shop", 50 + at as u64);
        let name = names[at % names.len()];
        one.title = if at < names.len() {
            name.to_string()
        } else {
            format!("{name} {at}")
        };
        one.text = Some("Which card do we take?".into());
        one.full = one.text.clone();
        one.mark = [Mark::AsksYou, Mark::Working, Mark::DoneNotSeen][at % 3];
        one.created = 100 + at as u64;
        one
    }));
    deck.state.chats = chats;
    deck.state.cache.built = None;
    deck.settle();
    deck
}

/// The y of the names of the pages: where the block ends.
pub(super) fn pages(painted: &Painted) -> f32 {
    on(painted, "Stats", true).expect("the pages").top()
}

fn right_of(at: &Rect) -> bool {
    at.left() > 440.0
}

/// The name's place in the list, or in the block at the right.
pub(super) fn left(painted: &Painted, words: &str) -> Rect {
    let mut all = painted.rects.iter();
    let found = all.find(|(text, at)| text.contains(words) && !right_of(at));
    found
        .unwrap_or_else(|| panic!("{words}: {:?}", painted.texts))
        .1
}

pub(super) fn healthy(painted: &Painted, what: &str) {
    assert!(
        painted.clashes().is_empty(),
        "{what}: {:?}",
        painted.clashes()
    );
    assert!(painted.smallest >= 12.0, "{what}: {}", painted.smallest);
}

#[test]
fn each_side_has_its_own_view_also_after_a_restart_and_for_an_old_file() {
    let views = |settings: &Settings| (settings.subs_list, settings.subs_right);
    let first = (View::One, View::Buttons);
    assert_eq!(views(&Settings::default()), first);
    assert_eq!(views(&Settings::read(&json!({ "one_line": true }))), first);
    let odd = json!({ Side::List.key(): "tiles", Side::Right.key(): 7 });
    assert_eq!(views(&Settings::read(&odd)), first);
    let fleet = Fleet::new();
    assert_eq!(views(&Settings::read(&fleet.default_settings())), first);
    let labels: Vec<&str> = fleet.settings_fields().iter().map(|f| f.label).collect();
    for side in Side::ALL {
        assert!(labels.contains(&side.label()));
    }
    // What a change saves is what a start reads.
    let mut deck = deck(View::One, View::Buttons);
    let mut saved = json!({});
    for (side, view) in [(Side::List, View::Two), (Side::Right, View::One)] {
        subs::view::set(&mut deck.settings, (side, view), &deck.bridge.to_host);
    }
    for request in deck.requests() {
        if let HostRequest::SetSetting { key, value, .. } = request {
            saved[key.as_str()] = value;
        }
    }
    assert_eq!(views(&deck.settings), (View::Two, View::One));
    assert_eq!(views(&Settings::read(&saved)), (View::Two, View::One));
    // The saved list of a version that could fold the old one.
    let old = json!({ "version": 1, "subs_folded": true, "not_needed": ["a"] });
    let old: Saved = serde_json::from_value(old).expect("an old list");
    assert!(old.not_needed.contains("a"));
    let text = serde_json::to_value(&old).expect("a list");
    assert_eq!(text.get("subs_folded"), None::<&Value>);
}

#[test]
fn the_list_has_two_lines_one_line_or_buttons() {
    let mut ends = Vec::new();
    for view in View::ALL {
        let mut deck = deck(view, View::Buttons);
        let painted = deck.settle();
        healthy(&painted, view.label());
        let main = left(&painted, "Garden shop");
        let names = ["Fix the feed", "Try a new", "First draft"];
        let names = names.map(|name| left(&painted, name));
        assert!(names.iter().all(|at| at.top() > main.bottom()), "{view:?}");
        let tops: std::collections::BTreeSet<i32> =
            names.iter().map(|at| at.top().round() as i32).collect();
        let text = painted
            .rects
            .iter()
            .find(|(text, at)| text.contains("Running the import") && !right_of(at));
        let feed = names[0];
        match view {
            View::Two => {
                assert_eq!(tops.len(), 3);
                let text = text.expect("its text").1;
                assert!(text.top() >= feed.bottom() - 3.0, "under the name");
            }
            View::One => {
                assert_eq!(tops.len(), 3);
                let text = text.expect("its text").1;
                assert!((text.center().y - feed.center().y).abs() < 2.0);
            }
            View::Buttons => {
                assert!(tops.len() < 3, "beside one another: {tops:?}");
                assert_eq!(text, None);
            }
        }
        // The next chat of the list comes right after them.
        ends.push(left(&painted, "News desk").top() - main.top());
        for (name, id) in [("Fix the feed", "feed"), ("Try a new", "search")] {
            let painted = deck.settle();
            deck.click(left(&painted, name).center());
            assert_eq!(picked(&deck), id, "{view:?}");
            assert!(!subs::has_keys(&deck.state));
        }
    }
    assert!(ends[0] > ends[1] && ends[1] > ends[2], "{ends:?}");
    assert!((ends[0] - ends[1] - 3.0 * (rows::ROW_TWO - rows::ROW)).abs() < 1.0);
}

#[test]
fn the_right_side_has_the_three_views_on_every_page() {
    let mut highs = Vec::new();
    for view in View::ALL {
        let mut deck = many(5, View::One, view);
        for page in [Page::Stats, Page::Tasks, Page::Sessions, Page::Roadmap] {
            deck.state.page.page = page;
            let painted = deck.settle();
            healthy(&painted, view.label());
            for name in NAMES {
                let at = row_at(&deck, &painted, name);
                assert!(at.bottom() < pages(&painted), "{view:?} {page:?}");
            }
            let heading = in_block(&deck, &painted, "Sub-sessions 5");
            assert_eq!(heading.is_some(), view != View::Buttons);
            let text = in_block(&deck, &painted, "Which card");
            assert_eq!(text.is_some(), view != View::Buttons);
        }
        let painted = deck.settle();
        deck.click(row_at(&deck, &painted, "Photos").center());
        assert_eq!(picked(&deck), "s03");
        assert!(subs::has_keys(&deck.state) && !deck.state.page.focused);
        highs.push(pages(&deck.settle()));
    }
    let high = |at: usize| highs[at] - pages(&bare().settle());
    let more = 5.0 * (rows::ROW_TWO - rows::ROW) * LARGER;
    assert!((high(0) - high(1) - more).abs() < 2.0, "{highs:?}");
    assert!(high(2) < 75.0 && high(2) > 50.0, "two lines: {}", high(2));
}

/// The picked chat has no sub-session.
fn bare() -> Deck {
    let mut deck = many(0, View::One, View::Buttons);
    assert!(!deck.settle().has("Sub-sessions"));
    deck
}

#[test]
fn one_line_of_buttons_is_one_line_high_with_the_icons_at_its_end() {
    let mut deck = many(2, View::One, View::Buttons);
    let painted = deck.settle();
    let taken = pages(&painted) - pages(&bare().settle());
    let one = (buttons::HIGH + 6.0) * LARGER;
    assert!((taken - one).abs() < 0.1, "{taken}");
    // The first icon is on that line, and turns the view.
    let line = row_at(&deck, &painted, "Payment test").center().y;
    let icon = |at: f32| pos2(810.0 - (12.0 + 72.0 - 12.0 - at * 24.0) * LARGER, line);
    for (at, view) in [(1.0, View::One), (0.0, View::Two), (2.0, View::Buttons)] {
        let painted = deck.settle();
        let top = row_at(&deck, &painted, "Payment test");
        let y = if deck.settings.subs_right == View::Buttons {
            line
        } else {
            top.top() - 14.0 * LARGER
        };
        deck.click(pos2(icon(at).x, y));
        assert_eq!(deck.settings.subs_right, view);
        assert_eq!(deck.settings.subs_list, View::One, "the other side stays");
        assert!(!deck.state.page.focused, "a click on it takes no keyboard");
    }
}

#[test]
fn twenty_five_take_a_third_at_most_and_all_are_reached() {
    for view in View::ALL {
        let mut deck = many(25, view, view);
        let painted = deck.settle();
        healthy(&painted, view.label());
        let taken = pages(&painted) - pages(&bare().settle());
        assert!(taken <= 1390.0 / 3.0, "{view:?}: {taken}");
        deck.key(Key::ArrowRight);
        assert!(subs::has_keys(&deck.state), "{view:?}");
        let mut seen = std::collections::BTreeSet::new();
        deck.key(Key::Home);
        for _ in 0..25 {
            let id = picked(&deck).to_string();
            for _ in 0..8 {
                deck.settle();
            }
            let painted = deck.settle();
            healthy(&painted, view.label());
            let title = deck.state.chats.iter().find(|chat| chat.id == *id);
            let title = title.expect("a chat").title.clone();
            let at = row_at(&deck, &painted, &title);
            assert!(at.bottom() <= pages(&painted), "{view:?} {title}");
            seen.insert(id);
            deck.key(if view == View::Buttons {
                Key::ArrowRight
            } else {
                Key::ArrowDown
            });
        }
        assert_eq!(seen.len(), 25, "{view:?}");
    }
}

#[test]
fn the_arrows_go_between_the_buttons_at_the_right() {
    let mut deck = many(5, View::One, View::Buttons);
    deck.key(Key::ArrowRight);
    assert_eq!(picked(&deck), "s00", "the first one");
    deck.key(Key::ArrowUp);
    assert_eq!(picked(&deck), "s00", "nothing is above it");
    deck.key(Key::ArrowRight);
    assert_eq!(picked(&deck), "s01");
    let painted = deck.settle();
    let top = |deck: &Deck, name: &str| row_at(deck, &painted, name).top();
    assert_eq!(top(&deck, "Payment test"), top(&deck, "Order model"));
    deck.key(Key::ArrowDown);
    let below = picked(&deck).to_string();
    let title = deck.state.chats.iter().find(|chat| chat.id == *below);
    let title = title.expect("a chat").title.clone();
    assert!(top(&deck, &title) > top(&deck, "Order model"), "{title}");
    deck.key(Key::ArrowUp);
    assert!(["s00", "s01"].contains(&picked(&deck)));
    deck.key(Key::End);
    assert_eq!(picked(&deck), "s04");
    for wanted in ["s04", "s04"] {
        deck.key(Key::ArrowDown);
        assert_eq!(picked(&deck), wanted, "nothing is below it");
        deck.key(Key::ArrowRight);
        assert_eq!(picked(&deck), wanted);
    }
    for wanted in ["s03", "s02", "s01", "s00"] {
        deck.key(Key::ArrowLeft);
        assert_eq!(picked(&deck), wanted);
        assert!(subs::has_keys(&deck.state));
    }
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "s00"), Choice::Hide);
    assert!(subs::has_keys(&deck.state));
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "shop", "from the first one to the list");
    assert!(!subs::has_keys(&deck.state));
    deck.key(Key::ArrowRight);
    deck.key(Key::ArrowRight);
    deck.key(Key::Escape);
    assert_eq!(picked(&deck), "shop", "Esc goes back from any");
    deck.key(Key::ArrowRight);
    deck.key(Key::Enter);
    assert!(deck.state.page.focused);
    assert_eq!(picked(&deck), "s00");
}

#[test]
fn the_arrows_go_between_the_buttons_in_the_list() {
    let mut deck = many(5, View::Buttons, View::Buttons);
    let lines = deck.lines();
    let picks = crate::plugins::fleet::keys::picks(&lines);
    let main = picks
        .iter()
        .position(|pick| *pick == Pick::Chat("shop".into()));
    let main = main.expect("the main chat");
    let ids: Vec<Pick> = picks[main + 1..main + 6].to_vec();
    let now = |deck: &Deck| deck.state.selected.clone().expect("a pick");
    deck.key(Key::ArrowDown);
    assert_eq!(now(&deck), ids[0]);
    for next in &ids[1..] {
        deck.key(Key::ArrowRight);
        assert_eq!(now(&deck), *next);
        assert!(!subs::has_keys(&deck.state));
    }
    deck.key(Key::ArrowDown);
    assert_eq!(now(&deck), picks[main + 6], "the line after them");
    deck.key(Key::ArrowUp);
    assert_eq!(now(&deck), ids[4]);
    deck.key(Key::ArrowUp);
    let place = ids.iter().position(|id| *id == now(&deck));
    assert!(place.is_some_and(|at| at < 4), "a line of buttons higher");
    while now(&deck) != ids[0] {
        deck.key(Key::ArrowLeft);
    }
    deck.key(Key::ArrowUp);
    assert_eq!(picked(&deck), "shop");
    deck.key(Key::ArrowDown);
    deck.key(Key::ArrowLeft);
    assert_eq!(picked(&deck), "shop", "from the first one to its chat");
    // From the last one Right goes on to the same one at the right.
    deck.state.selected = Some(ids[4].clone());
    deck.settle();
    deck.key(Key::ArrowRight);
    assert!(subs::has_keys(&deck.state));
    assert_eq!(now(&deck), ids[4]);
    deck.key(Key::Escape);
    // H hides one from the list.
    deck.state.selected = Some(ids[1].clone());
    deck.settle();
    deck.key(Key::H);
    let Pick::Chat(id) = &ids[1] else {
        panic!("a chat")
    };
    assert_eq!(choice(&deck.state.saved, id), Choice::Hide);
}

#[test]
fn the_key_turns_the_view_of_the_side_with_the_keyboard() {
    let mut deck = deck(View::One, View::Buttons);
    let views = |deck: &Deck| (deck.settings.subs_list, deck.settings.subs_right);
    for wanted in [View::Buttons, View::Two, View::One] {
        deck.key_with(Key::L, KEYS);
        assert_eq!(views(&deck), (wanted, View::Buttons));
        deck.settle();
    }
    deck.key(Key::ArrowRight);
    assert!(subs::has_keys(&deck.state));
    let id = picked(&deck).to_string();
    for wanted in [View::Two, View::One, View::Buttons] {
        deck.key_with(Key::L, KEYS);
        assert_eq!(views(&deck), (View::One, wanted));
        deck.settle();
        assert_eq!(picked(&deck), id, "the same one stays picked");
        assert!(subs::has_keys(&deck.state));
    }
    // The page under them is the same side.
    deck.key(Key::Enter);
    assert!(deck.state.page.focused);
    deck.key_with(Key::L, KEYS);
    assert_eq!(views(&deck), (View::One, View::Two));
    assert!(deck.clicked.is_empty(), "not One line for each chat");
    assert!(!deck.settings.one_line);
}

#[test]
fn the_key_does_nothing_where_no_sub_session_shows() {
    let quiet = |change: &dyn Fn(&mut Deck)| {
        let mut deck = deck(View::One, View::Buttons);
        change(&mut deck);
        deck.settle();
        let before = deck.settings.clone();
        deck.key_with(Key::L, KEYS);
        deck.settings == before
    };
    assert!(!quiet(&|_| ()));
    assert!(
        quiet(&|deck| deck.state.news.tab = Tab::Tasks),
        "the tab Tasks"
    );
    assert!(quiet(&|deck| deck.settings.mini = true), "mini mode");
    assert!(quiet(&|deck| {
        deck.state.selected = Some(Pick::Chat("desk".into()));
        deck.settle();
        deck.key(Key::F6);
        assert!(deck.state.page.focused);
    }));
    assert!(quiet(&|deck| {
        deck.key(Key::N);
        assert!(deck.state.noting.is_some());
    }));
    let mut deck = deck(View::One, View::Buttons);
    for repeat in [false, true, true, true] {
        deck.frame(vec![Event::Key {
            key: Key::L,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers: KEYS,
        }]);
    }
    let once = View::Buttons;
    assert_eq!(deck.settings.subs_list, once, "a key held down");
}

#[test]
fn a_question_that_comes_moves_nothing_at_the_right() {
    for view in View::ALL {
        let mut deck = deck(View::One, view);
        mark(&mut deck, "design", Mark::Idle(Age::Fresh));
        let before = deck.settle();
        let place = |deck: &Deck, painted: &Painted| {
            ["The design", "Price check"].map(|name| in_block(deck, painted, name))
        };
        let was = place(&deck, &before);
        let chat = deck.state.chats.iter_mut().find(|chat| chat.id == "design");
        chat.expect("a chat").since = Some(NOW);
        mark(&mut deck, "design", Mark::AsksYou);
        deck.now += 1_000;
        let after = deck.settle();
        assert_eq!(pages(&before), pages(&after), "{view:?}");
        if view == View::Buttons {
            assert_eq!(was, place(&deck, &after), "each button stays");
        }
    }
}

#[test]
fn the_picked_line_stays_where_it_is_when_the_list_gets_another_view() {
    let mut deck = many(5, View::One, View::Buttons);
    deck.screen.size.y = 240.0;
    deck.state.selected = Some(Pick::Chat("desk".into()));
    deck.state.scroll_to_selected = true;
    deck.settle();
    let at = |painted: &Painted| left(painted, "News desk").center().y;
    let before = at(&deck.settle());
    for view in [View::Two, View::One, View::Two] {
        deck.settings.subs_list = view;
        let after = at(&deck.frame(Vec::new()));
        assert!((before - after).abs() < 14.0, "{view:?}: {before} {after}");
    }
}

#[test]
fn a_note_is_written_under_the_line_of_buttons() {
    for at_right in [false, true] {
        let mut deck = many(5, View::Buttons, View::Buttons);
        deck.key(if at_right {
            Key::ArrowRight
        } else {
            Key::ArrowDown
        });
        let id = picked(&deck).to_string();
        let before = deck.settle();
        deck.key(Key::N);
        for _ in 0..5 {
            deck.settle();
        }
        assert!(deck.state.noting.is_some(), "right: {at_right}");
        let painted = deck.frame(vec![Event::Text("Ask the bank".into())]);
        healthy(&painted, "a note");
        let after = deck.settle();
        let grew = pages(&after) - pages(&before);
        let wanted = if at_right { rows::NOTE * LARGER } else { 0.0 };
        assert!((grew - wanted).abs() < 0.1, "{grew}");
        deck.key(Key::Enter);
        let note = deck.state.saved.notes.get(&id).map(String::as_str);
        assert_eq!(note, Some("Ask the bank"), "right: {at_right}");
        assert_eq!(pages(&deck.settle()), pages(&before), "no room for it");
    }
}

#[test]
fn a_button_has_the_menu_and_a_tooltip_with_all_of_it() {
    for at_right in [false, true] {
        let mut deck = many(3, View::Buttons, View::Buttons);
        let painted = deck.settle();
        let at = if at_right {
            row_at(&deck, &painted, "Order model")
        } else {
            left(&painted, "Order model")
        };
        let shown = deck.rest(at.center(), 12);
        assert!(shown.has("Order model \u{b7} working"), "{:?}", shown.texts);
        assert!(shown.has("Which card do we take?"));
        let shown = deck.right_click(at.center());
        assert!(shown.has("Hide from the list") && shown.has(menu::ADD_NOTE));
        deck.click(shown.at("Hide from the list"));
        assert_eq!(choice(&deck.state.saved, "s01"), Choice::Hide);
    }
}

#[test]
fn those_not_in_fleet_are_a_button_that_opens() {
    let settings = Settings {
        only_open: true,
        ..with(View::One, View::Buttons)
    };
    let mut deck = deck_of(SIZE, settings);
    let painted = deck.settle();
    let more = "2 more, not in WinCraft Chats";
    let at = row_at(&deck, &painted, more);
    assert!(in_block(&deck, &painted, "Trial page").is_none());
    deck.click(at.center());
    let painted = deck.settle();
    healthy(&painted, "open");
    row_at(&deck, &painted, "Trial page");
    assert_eq!(deck.state.selected, Some(Pick::Outside("shop".into())));
    deck.key(Key::ArrowRight);
    assert_eq!(deck.state.page.chat.as_deref(), Some(picked(&deck)));
    deck.key(Key::ArrowLeft);
    assert_eq!(deck.state.selected, Some(Pick::Outside("shop".into())));
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(in_block(&deck, &painted, "Trial page").is_none());
    deck.key(Key::ArrowRight);
    let painted = deck.settle();
    row_at(&deck, &painted, "Trial page");
}

#[test]
fn buttons_wrap_and_the_first_line_leaves_room_for_the_icons() {
    let flow = buttons::flow(&[60.0, 60.0, 60.0], (130.0, 200.0), None);
    let tops: Vec<f32> = flow.places.iter().map(|at| at.top()).collect();
    assert_eq!(tops, [0.0, 0.0, 28.0]);
    assert_eq!(flow.high, 52.0);
    let noted = buttons::flow(&[60.0, 60.0, 60.0], (130.0, 200.0), Some(0));
    assert_eq!(noted.note.map(|at| at.top()), Some(24.0), "under its line");
    assert_eq!(noted.places[2].top(), 24.0 + rows::NOTE + 4.0);
    let wide = buttons::flow(&[900.0], (130.0, 200.0), None);
    assert_eq!(wide.places[0].width(), 130.0, "never past the edge");
    assert_eq!(buttons::flow(&[], (130.0, 200.0), None).high, 0.0);
}

/// How well two colours can be told apart, 1 to 21 (WCAG).
pub(super) fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |colour: Color32| {
        let [red, green, blue, _] = egui::Rgba::from(colour).to_array();
        0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

#[test]
fn a_button_that_asks_stands_out_in_light_and_dark() {
    let ctx = egui::Context::default();
    for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
        theme::apply(&ctx, ThemeName::Classic, mode);
        let tokens = Tokens::get(&ctx);
        for mark in [Mark::AsksYou, Mark::NeedsApproval] {
            let frame = marks::colour(mark, &tokens);
            for ground in [tokens.window_bg, tokens.elevated_bg] {
                assert!(contrast(frame, ground) >= 3.0, "{mode:?} {mark:?}");
            }
        }
        let words = contrast(tokens.text_primary, tokens.elevated_bg);
        assert!(words >= 4.5, "{mode:?}: {words}");
        let icon = contrast(tokens.accent, tokens.window_bg);
        assert!(icon >= 3.0, "{mode:?}: {icon}");
    }
}

/// The three views on both sides, for a look: `cargo test
/// sub_session_pictures -- --ignored`, in `.screenshots/q44`.
#[test]
#[ignore]
fn sub_session_pictures() {
    use super::canvas::Canvas;
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let paint = |name: &str, mode, make: &dyn Fn() -> Deck, keys: &[Key]| {
        crate::core::app::tests::as_app(&crate::FLEET, || {
            let mut deck = make();
            deck.screen = Screen::sized(mode, SIZE.into());
            deck.screen.canvas = Some(Canvas::new(1.5));
            deck.settle();
            for key in keys {
                deck.key(*key);
            }
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let file = folder.join(".screenshots/q44").join(name);
            super::pictures::paint(&file, 1.5, deck);
        });
    };
    let first = || deck(View::One, View::Buttons);
    paint("first-dark.png", dark, &first, &[]);
    paint("first-light.png", light, &first, &[]);
    let two = || deck(View::Two, View::Two);
    paint("two-lines-dark.png", dark, &two, &[]);
    paint("two-lines-light.png", light, &two, &[]);
    let one = || deck(View::One, View::One);
    paint("one-line-dark.png", dark, &one, &[Key::ArrowRight]);
    paint("one-line-light.png", light, &one, &[]);
    let buttons = || many(5, View::Buttons, View::Buttons);
    let walk = [Key::ArrowRight, Key::ArrowRight];
    paint("buttons-5-dark.png", dark, &buttons, &walk);
    paint("buttons-5-light.png", light, &buttons, &[Key::ArrowDown]);
    let much = || many(25, View::Buttons, View::Buttons);
    paint("buttons-25-dark.png", dark, &much, &[]);
    let note = [Key::ArrowRight, Key::N];
    paint("buttons-note-light.png", light, &buttons, &note);
    let outside = || {
        let settings = Settings {
            only_open: true,
            ..with(View::One, View::Buttons)
        };
        deck_of(SIZE, settings)
    };
    paint("buttons-outside-dark.png", dark, &outside, &[]);
    let reached = [Key::ArrowRight, Key::End];
    paint("buttons-outside-light.png", light, &outside, &reached);
}
