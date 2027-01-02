//! The sub-sessions of a chat (design section 39): the thin lines in the
//! list, the rows under the title at the right, the eye, the keys and the
//! menu, on the invented chats of the page Sessions. The three views are in
//! `subs_views`. Which chat has a line is tested in
//! `deck_engine::list::subs`.

use egui::{pos2, vec2, Event, Key, Modifiers, Rect};

use deck_engine::list::subs::{choice, Choice, Marks};

use super::deck::Deck;
use super::family::garden;
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::icons::cli::Known;
use crate::plugins::fleet::page::Page;
use crate::plugins::fleet::subs::view::View;
use crate::plugins::fleet::subs::{self, cli};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, hover, menu, mini, rows, Settings};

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

/// Two lines for each at the right: a row with its text and its eye.
fn as_rows() -> Settings {
    Settings {
        subs_right: View::Two,
        ..Settings::default()
    }
}

pub(super) fn deck() -> Deck {
    deck_of([1000.0, 1390.0], as_rows())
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

/// All of the shop's and the one of the law chat, as `thin` gives them.
const ALL: [&str; 7] = [
    "codes", "design", "draft", "feed", "price", "search", "trial",
];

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

/// The text of this kind in the block under the title at the right.
pub(super) fn in_block(deck: &Deck, painted: &Painted, words: &str) -> Option<Rect> {
    let mut all = painted.rects.iter();
    let found =
        all.find(|(text, at)| text.contains(words) && subs::is_at(&deck.state, at.center()));
    found.map(|(_, at)| *at)
}

pub(super) fn row_at(deck: &Deck, painted: &Painted, words: &str) -> Rect {
    in_block(deck, painted, words).unwrap_or_else(|| panic!("{words}: {:?}", painted.texts))
}

fn eye_of(deck: &Deck, painted: &Painted, words: &str) -> egui::Pos2 {
    let name = row_at(deck, painted, words);
    let right = deck.screen.size.x;
    let row = Rect::from_min_max(pos2(RIGHT, name.top() - 3.0), pos2(right, name.bottom()));
    rows::eye_rect(row, &deck.settings).center()
}

fn made_again(deck: &mut Deck) {
    deck.state.cache.built = None;
    deck.settle();
}

pub(super) fn mark(deck: &mut Deck, id: &str, mark: Mark) {
    let mut chats = deck.state.chats.iter_mut();
    let chat = chats.find(|chat| chat.id == id).expect("a chat");
    (chat.mark, chat.news) = (mark, false);
    made_again(deck);
}

#[test]
fn every_one_has_a_thin_line() {
    let mut deck = deck();
    assert_eq!(thin(&deck), ALL);
    let lines = deck.lines();
    let feed = lines
        .iter()
        .find(|line| matches!(line, Line::Chat(row) if row.chat.id == "feed"));
    assert!(deck.settings.two_lines());
    let feed = feed.expect("a line");
    assert_eq!(rows::height(feed, false, &deck.settings), 22.0);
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
                ..as_rows()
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

/// Mini mode follows the rule of the full list, and the hover panel of the
/// main chat tells about the hidden ones, which have no mark there.
#[test]
fn mini_mode_has_a_mark_for_each_but_the_hidden_ones() {
    for only_open in [true, false] {
        let settings = Settings {
            only_open,
            mini: true,
            ..as_rows()
        };
        let mut deck = deck_of([1000.0, 1390.0], settings);
        let marks = |deck: &Deck| mini::items(&deck.lines()).len();
        assert_eq!(thin(&deck), ALL, "only open: {only_open}");
        let all = marks(&deck);
        assert!(!panel_of(&mut deck, "shop").has("hidden by you"));
        for id in ["feed", "search"] {
            mark(&mut deck, id, Mark::Idle(Age::Cold));
        }
        deck.now += 60_000;
        deck.settle();
        assert_eq!(thin(&deck), ALL, "all are quiet now");
        assert_eq!(marks(&deck), all);
        deck.state.saved.not_needed = ["draft".to_string(), "feed".to_string()].into();
        deck.settle();
        assert_eq!(marks(&deck), all - 2);
        let lines = deck.lines();
        assert!(!lines.iter().any(|line| matches!(line, Line::HiddenSubs(_))));
        assert!(panel_of(&mut deck, "shop").has("2 sub-sessions hidden by you"));
        deck.settings.mini = false;
        deck.settle();
        let lines = deck.lines();
        assert!(lines.iter().any(|line| matches!(line, Line::HiddenSubs(_))));
    }
}

/// What the hover panel beside mini mode's column says about a chat.
pub(super) fn panel_of(deck: &mut Deck, id: &str) -> Painted {
    let lines = deck.lines();
    let row = lines.iter().find_map(|line| match line {
        Line::Chat(row) if row.chat.id == *id => Some(row),
        _ => None,
    });
    let row = row.expect("the chat");
    let (settings, now) = (deck.settings.clone(), deck.now);
    let mut screen = Screen::sized(ThemeChoice::Dark, vec2(360.0, 260.0));
    let tokens = screen.tokens();
    let mut draw = |ui: &mut egui::Ui| {
        let look = rows::Look {
            tokens: &tokens,
            settings: &settings,
            now,
            clock: Some(0.0),
            shares: &Default::default(),
            find: "",
            agents: &Default::default(),
        };
        let painter = ui.painter().clone();
        let laid = mini::laid(&painter, row, &look);
        let area = Rect::from_min_size(pos2(0.0, 0.0), laid.size);
        hover::paint(&painter, area, 0, laid, &row.chat, &look);
    };
    screen.settle(&mut draw)
}

/// What goes on in one changes its words and its mark, never whether it is
/// there.
#[test]
fn no_line_goes_when_the_work_ends_or_the_reply_is_seen() {
    for only_open in [true, false] {
        let settings = Settings {
            only_open,
            ..as_rows()
        };
        let mut deck = deck_of([1000.0, 1390.0], settings);
        for id in ["feed", "draft", "search"] {
            mark(&mut deck, id, Mark::Idle(Age::Cold));
            deck.now += 60_000;
            deck.settle();
            assert_eq!(thin(&deck), ALL, "{id}, only open: {only_open}");
        }
    }
}

#[test]
fn the_block_has_the_whole_family_and_no_other_and_no_room_for_none() {
    let mut deck = deck();
    let painted = deck.settle();
    let heading = row_at(&deck, &painted, "Sub-sessions 6");
    for name in ["The design", "Fix the feed", "Price check", "Trial page"] {
        row_at(&deck, &painted, name);
    }
    assert!(in_block(&deck, &painted, "Old court").is_none());
    assert!(!painted.has("Sub-sessions of"));
    assert!(painted.clashes().is_empty(), "{:?}", painted.clashes());
    let pages = |painted: &Painted| on(painted, "Stats", true).expect("the pages").top();
    let with = pages(&painted);
    // The same one for a picked sub-session, with the names in the title.
    deck.state.selected = Some(Pick::Chat("price".into()));
    let painted = deck.settle();
    assert_eq!(row_at(&deck, &painted, "Sub-sessions 6"), heading);
    assert!(on(&painted, "\u{203a} Price check", true).is_some());
    deck.state.selected = Some(Pick::Chat("codes".into()));
    let painted = deck.settle();
    row_at(&deck, &painted, "Sub-sessions 1");
    deck.state.selected = Some(Pick::Chat("nobody".into()));
    assert!(!deck.settle().has("Sub-sessions"));
    deck.state.selected = Some(Pick::Chat("desk".into()));
    let painted = deck.settle();
    assert!(!painted.has("Sub-sessions"));
    let without = pages(&painted);
    assert!(with > without + 6.0 * rows::ROW_TWO, "{with} {without}");
}

#[test]
fn it_stands_over_every_page_and_takes_a_third_at_most() {
    let size = [1000.0, 700.0];
    let mut deck = deck_of(size, as_rows());
    let mut tops = Vec::new();
    for page in [Page::Stats, Page::Tasks, Page::Sessions, Page::Roadmap] {
        deck.state.page.page = page;
        let painted = deck.settle();
        let pages = on(&painted, "Stats", true).expect("the pages").top();
        let heading = row_at(&deck, &painted, "Sub-sessions 6").top();
        assert!(heading < pages, "{page:?}");
        tops.push((heading, pages));
    }
    assert!(tops.iter().all(|top| *top == tops[0]), "{tops:?}");
    let high = tops[0].1 - tops[0].0;
    assert!((180.0..=700.0 / 3.0 + 10.0).contains(&high), "{high}");
    // The wheel over it moves its rows, not the page.
    let painted = deck.settle();
    let words = "Trial page";
    assert!(in_block(&deck, &painted, words).is_none_or(|at| at.bottom() > tops[0].1 - 40.0));
    let at = pos2(700.0, tops[0].0 + 60.0);
    deck.frame(vec![Event::PointerMoved(at)]);
    for _ in 0..4 {
        deck.frame(vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -90.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }]);
    }
    for _ in 0..10 {
        deck.settle();
    }
    let painted = deck.settle();
    let first = in_block(&deck, &painted, "The design");
    let last = in_block(&deck, &painted, words);
    assert!(first.is_none() || last.is_some(), "{first:?} {last:?}");
    assert_eq!(
        on(&painted, "Stats", true).map(|at| at.top()),
        Some(tops[0].1)
    );
}

#[test]
fn the_eye_hides_and_shows_and_the_menu_has_what_changes_something() {
    let mut deck = deck();
    let painted = deck.settle();
    let of = |deck: &Deck, id: &str| choice(&deck.state.saved, id);
    deck.click(eye_of(&deck, &painted, "Price check"));
    assert_eq!(of(&deck, "price"), Choice::Hide);
    assert_eq!(picked(&deck), "shop", "the eye picks nothing");
    deck.settle();
    assert!(!thin(&deck).contains(&"price".to_string()));
    deck.click(eye_of(&deck, &painted, "Price check"));
    assert_eq!(of(&deck, "price"), Choice::Show);
    assert!(deck.state.saved.shown_subs.is_empty(), "no mark is left");
    deck.click(eye_of(&deck, &painted, "Fix the feed"));
    deck.settle();
    assert!(
        !thin(&deck).contains(&"feed".to_string()),
        "though it works"
    );

    let row = row_at(&deck, &painted, "Fix the feed").center();
    let shown = deck.right_click(row);
    assert!(shown.has("Show in the list"), "{:?}", shown.texts);
    for words in ["Hide from the list", "Automatic", "\u{2713}", menu::HIDE] {
        assert!(!shown.has(words), "{words}: {:?}", shown.texts);
    }
    deck.click(shown.at("Show in the list"));
    assert_eq!(of(&deck, "feed"), Choice::Show);
    deck.settle();
    assert_eq!(thin(&deck), ALL);
    // The same menu on its thin line.
    let at = on(&deck.settle(), "Fix the feed", false).expect("a line");
    let shown = deck.right_click(at.center());
    assert!(!shown.has("Show in the list"), "{:?}", shown.texts);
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
fn right_brings_a_hidden_right_part() {
    let mut deck = deck();
    deck.settings.right_part = false;
    deck.settle();
    deck.key(Key::ArrowRight);
    assert!(matches!(deck.clicked[..], [Click::RightPart]));
    assert_eq!(picked(&deck), "shop", "nothing moves before it shows");
    deck.settings.right_part = true;
    deck.settle();
    assert!(subs::has_keys(&deck.state));
    assert_ne!(picked(&deck), "shop");
}

#[test]
fn h_hides_the_picked_line_and_the_pick_goes_to_the_one_beside_it() {
    let mut deck = deck();
    let order: Vec<String> = deck
        .lines()
        .iter()
        .filter_map(|line| match line {
            Line::Chat(row) if row.depth > 0 => Some(row.chat.id.to_string()),
            _ => None,
        })
        .filter(|id| id != "codes")
        .collect();
    deck.state.selected = Some(Pick::Chat(order[0].clone()));
    deck.settle();
    // From the top down, then the one before, then the main chat.
    for next in &order[1..] {
        deck.key(Key::H);
        assert!(!deck.state.find.open, "h opens no search on a sub-session");
        assert_eq!(picked(&deck), next);
        deck.settle();
        assert!(thin(&deck).contains(next), "its line is there");
    }
    deck.key(Key::H);
    assert_eq!(picked(&deck), "shop");
    deck.settle();
    assert_eq!(thin(&deck), ["codes"]);
    deck.state.saved.not_needed.clear();
    deck.state.selected = Some(Pick::Chat(order[5].clone()));
    deck.settle();
    deck.key(Key::H);
    assert_eq!(picked(&deck), order[4], "the last one: the one before it");
}

#[test]
fn h_at_the_right_hides_and_shows_the_same_one() {
    let mut deck = deck();
    deck.key(Key::ArrowRight);
    let id = picked(&deck).to_string();
    for wanted in [Choice::Hide, Choice::Show] {
        deck.key(Key::H);
        assert_eq!(choice(&deck.state.saved, &id), wanted);
        assert!(subs::has_keys(&deck.state), "the keyboard stays there");
        assert_eq!(picked(&deck), id);
    }
    assert!(deck.state.saved.shown_subs.is_empty());
}

/// Its chat is marked for a picked one with no line, and the arrows go on
/// from there.
#[test]
fn a_picked_one_with_no_line_has_its_chat_marked() {
    let mut deck = deck();
    deck.state.saved.not_needed = ["search".to_string()].into();
    deck.state.selected = Some(Pick::Chat("search".into()));
    deck.settle();
    deck.key(Key::ArrowUp);
    let lines = deck.lines();
    let picks = crate::plugins::fleet::keys::picks(&lines);
    let shop = Pick::Chat("shop".into());
    let main = picks.iter().position(|pick| *pick == shop);
    let above = &picks[main.expect("the main chat") - 1];
    assert_eq!(deck.state.selected.as_ref(), Some(above));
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
    deck.click(row_at(&deck, &painted, "Trial page").center());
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
    assert_eq!(first.rows.len(), 40);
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
        under_a_row: is_sub,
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
    assert_eq!((plan.id.as_str(), plan.was()), ("codex/b", "show"));
    assert_eq!(plan.to.choice(), Choice::Hide);
    saved.not_needed.insert("codex/b".into());
    // "auto" is the word of old scripts.
    for word in ["show", "auto"] {
        let plan = cli::plan(&saved, &all, "codex/b", word).expect("a plan");
        assert_eq!((plan.was(), plan.to), ("hide", Marks::default()));
    }
    // With its chat not in the list, "show" puts both there.
    let mut apart = all.clone();
    apart[1].under_a_row = false;
    let plan = cli::plan(&Saved::default(), &apart, "codex/b", "show").expect("a plan");
    assert_eq!(plan.was(), "not listed");
    assert!(plan.to.shown && plan.from != plan.to);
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
    deck.state.selected = Some(Pick::Chat("price".into()));
    deck.settle();
    deck.key(Key::H);
    assert_eq!(choice(&deck.state.saved, "price"), Choice::Show);
    assert_eq!(deck.state.saved.kept.get("price"), Some(&name));

    let known = [Known {
        id: "price".into(),
        title: name.clone(),
        is_sub: true,
        under_a_row: true,
    }];
    let saved = &mut deck.state.saved;
    let before = saved.clone();
    for wanted in ["hide", "auto"] {
        let plan = cli::plan(saved, &known, "price", wanted).expect("a plan");
        plan.to.save(saved, &plan.id);
        plan.from.save(saved, &plan.id);
        assert_eq!(*saved, before, "{wanted}");
    }
}

#[test]
fn a_note_opens_at_the_right_also_when_the_menu_lies_over_the_list() {
    let settings = Settings {
        list_width: 439,
        page_text: 160,
        ..as_rows()
    };
    let mut deck = deck_of([810.0, 1390.0], settings);
    deck.state.sizes.agree(&deck.settings);
    let painted = deck.settle();
    let row = row_at(&deck, &painted, "Price check");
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
        mark(&mut deck, "price", kind);
        let painted = deck.settle();
        assert!(on(&painted, "It asked which shop", false).is_some());
        let last =
            |(text, at): &&(String, Rect)| text.contains("Last: It asked") && at.left() < RIGHT;
        assert_eq!(painted.rects.iter().find(last), None, "{kind:?}");
    }
}
