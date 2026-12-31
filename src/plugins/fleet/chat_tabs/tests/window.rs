//! The tabs in the window: the preview, what keeps it, the mouse on the row,
//! what each tab remembers, and chats that go.

use std::path::Path;

use egui::{pos2, Key};

use super::super::rules::MOST;
use super::super::{draw, menu};
use super::*;
use crate::core::ui_bridge::HostRequest;
use crate::plugins::fleet::demo;
use crate::plugins::fleet::news::Tab as TopTab;
use crate::plugins::fleet::page::{on, walk, Page};
use crate::plugins::fleet::tests::pictures;

/// The row of the chat in the list.
fn in_list(painted: &Painted, name: &str) -> Pos2 {
    let mut there = painted.rects.iter();
    let found = there.find(|(text, rect)| text == name && rect.left() < LIST);
    found.expect("the row").1.center()
}

fn click_tab(deck: &mut Deck, name: &str) -> Painted {
    let at = on_tab(&deck.settle(), name);
    deck.click(at);
    deck.settle()
}

fn double_click(deck: &mut Deck, at: Pos2) {
    deck.frame(vec![Event::PointerMoved(at)]);
    deck.frame(vec![Event::PointerMoved(at)]);
    let press = |pressed| button(at, PointerButton::Primary, pressed);
    deck.frame(vec![press(true), press(false)]);
    deck.frame(vec![press(true), press(false)]);
    deck.settle();
}

pub fn page(deck: &mut Deck, page: Page) {
    deck.state.page.page = page;
    deck.settle();
}

/// The demo's chats, one of them picked: its project has tasks.
pub fn demo_scene() -> Deck {
    let mut deck = pictures::deck("parts", ThemeChoice::Dark, None);
    deck.settle();
    deck
}

pub const WEATHER: &str = "C:\\code\\weather-api";

pub fn chats_of(deck: &Deck, folder: &str) -> Vec<String> {
    let all = deck.state.chats.iter();
    let own = all.filter(|chat| chat.folder.as_deref() == Some(folder));
    own.map(|chat| chat.id.to_string()).collect()
}

#[test]
fn a_pick_shows_in_the_preview_and_the_next_one_replaces_it() {
    let mut deck = scene();
    assert_eq!(row(&deck), "");
    let painted = deck.settle();
    deck.click(in_list(&painted, "Chat b1"));
    deck.settle();
    assert_eq!(row(&deck), ">b1?");
    deck.key(Key::ArrowUp);
    deck.settle();
    assert_eq!(row(&deck), ">b1?", "a group is picked: the page stays");
    deck.key(Key::ArrowUp);
    deck.settle();
    let next = row(&deck);
    assert!(next.ends_with('?') && next != ">b1?", "{next}");
    agree(&deck);
    pick(&mut deck, "h");
    assert_eq!(row(&deck), ">h?");
    agree(&deck);
}

#[test]
fn a_click_in_the_list_opens_the_chat_and_a_click_on_its_tab_does_not() {
    let mut deck = scene();
    let painted = deck.settle();
    let opens = |deck: &Deck| {
        let asked = deck.requests();
        asked
            .iter()
            .any(|one| matches!(one, HostRequest::Arrange { .. }))
    };
    deck.click(in_list(&painted, "Chat b1"));
    assert!(opens(&deck));
    pick(&mut deck, "a1");
    deck.key(Key::T);
    pick(&mut deck, "b1");
    click_tab(&mut deck, "Chat a1");
    click_tab(&mut deck, "Chat b1");
    assert_eq!(row(&deck), "a1 >b1?");
    assert!(!opens(&deck), "it only shows its page");
    deck.key_with(Key::Enter, CTRL);
    assert!(opens(&deck), "Ctrl+Enter opens it");
}

#[test]
fn a_double_click_the_menu_and_t_keep_the_preview() {
    let mut deck = scene();
    pick(&mut deck, "a1");
    let at = on_tab(&deck.settle(), "Chat a1");
    double_click(&mut deck, at);
    assert_eq!(row(&deck), ">a1");

    pick(&mut deck, "a2");
    let at = on_tab(&deck.settle(), "Chat a2");
    deck.right_click(at);
    let painted = deck.settle();
    for label in [
        menu::CLOSE,
        menu::CLOSE_OTHERS,
        menu::CLOSE_RIGHT,
        menu::PIN,
        menu::REOPEN,
    ] {
        assert!(painted.has(label), "{label}");
    }
    deck.click(painted.at(menu::KEEP));
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2");

    pick(&mut deck, "h");
    deck.key(Key::T);
    pick(&mut deck, "b1");
    assert_eq!(row(&deck), "a1 a2 h >b1?");
    assert!(!deck.state.chat_tabs.row.kept().iter().any(|tab| tab.pinned));
    pick(&mut deck, "a1");
    assert_eq!(row(&deck), ">a1 a2 h b1?", "its own tab is picked");
}

#[test]
fn another_page_chosen_in_the_preview_keeps_no_tab() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    assert!(row(&deck).ends_with('?'));
    let painted = deck.settle();
    let mut names = painted.rects.iter();
    let tasks = names.find(|(text, rect)| text.starts_with("Tasks") && rect.left() > LIST);
    deck.click(tasks.expect("the page's name").1.center());
    deck.settle();
    assert_eq!(on(&deck.state), Page::Tasks);
    assert!(row(&deck).ends_with(&format!(">{}?", own[0])));

    // The next preview starts on the page shown before it.
    pick(&mut deck, &own[1]);
    assert_eq!(on(&deck.state), Page::Tasks);
    assert!(
        row(&deck).ends_with(&format!(">{}?", own[1])),
        "that keeps nothing"
    );
}

#[test]
fn a_ticked_step_and_a_note_keep_no_tab() {
    for note in [false, true] {
        let mut deck = demo_scene();
        page(&mut deck, Page::Tasks);
        let own = chats_of(&deck, WEATHER);
        pick(&mut deck, &own[1]);
        walk::open(&mut deck.state, Path::new(WEATHER), 2);
        deck.settle();
        assert!(row(&deck).ends_with('?'), "a look keeps none");
        if note {
            deck.key(Key::W);
            deck.settle();
            deck.frame(vec![Event::Text("It is empty".into())]);
            assert!(deck.state.page.walk.typing());
            deck.key_with(Key::W, CTRL);
            deck.key_with(Key::Tab, CTRL);
            assert!(row(&deck).ends_with('?'), "none acts while a note is typed");
            deck.key(Key::Enter);
        } else {
            deck.key(Key::Space);
        }
        deck.settle();
        assert!(
            row(&deck).ends_with(&format!(">{}?", own[1])),
            "note: {note}: {}",
            row(&deck)
        );
    }
}

#[test]
fn a_middle_click_opens_a_tab_from_the_list_and_closes_one_in_the_row() {
    let mut deck = scene();
    let painted = deck.settle();
    let at = in_list(&painted, "Chat b1");
    middle_click(&mut deck, at);
    assert_eq!(row(&deck), ">b1");
    agree(&deck);
    assert!(deck.requests().is_empty(), "the Claude app stays as it is");
    pick(&mut deck, "a1");
    let at = on_tab(&deck.settle(), "Chat b1");
    middle_click(&mut deck, at);
    assert_eq!(row(&deck), ">a1?");
    let at = on_tab(&deck.settle(), "Chat a1");
    middle_click(&mut deck, at);
    assert_eq!(row(&deck), "");
    agree(&deck);
}

#[test]
fn a_drag_moves_a_tab_and_keeps_the_preview() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    pick(&mut deck, "h");
    let painted = deck.settle();
    let (from, to) = (on_tab(&painted, "Chat h"), on_tab(&painted, "Chat a1"));
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(vec![button(from, PointerButton::Primary, true)]);
    for part in 1..=5 {
        let x = from.x + (to.x - 40.0 - from.x) * part as f32 / 5.0;
        deck.frame(vec![Event::PointerMoved(pos2(x, from.y))]);
    }
    assert_eq!(row(&deck), ">h a1 a2 b1");
    deck.key_with(Key::W, CTRL);
    assert_eq!(row(&deck), ">h a1 a2 b1", "no key acts in a drag");
    deck.frame(vec![button(
        pos2(to.x - 40.0, to.y),
        PointerButton::Primary,
        false,
    )]);
    deck.settle();
    assert_eq!(row(&deck), ">h a1 a2 b1");
    agree(&deck);
    deck.key_with(Key::W, CTRL);
    deck.settle();
    assert_eq!(row(&deck), "a1 a2 >b1", "the tab used before it");
}

#[test]
fn a_tab_that_goes_while_it_is_dragged_gives_the_keys_back() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    let from = on_tab(&deck.settle(), "Chat b1");
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(vec![button(from, PointerButton::Primary, true)]);
    let to = from - vec2(60.0, 0.0);
    deck.frame(vec![Event::PointerMoved(to)]);
    deck.frame(Vec::new());
    assert!(deck.state.chat_tabs.holds_keys());
    deck.state.chats.retain(|chat| chat.id != *"b1");
    deck.frame(Vec::new());
    deck.frame(vec![button(to, PointerButton::Primary, false)]);
    deck.settle();
    assert!(!deck.state.chat_tabs.holds_keys());
    deck.key_with(Key::W, CTRL);
    deck.settle();
    assert_eq!(row(&deck), ">a1");
}

#[test]
fn the_cross_and_the_menu_close_tabs() {
    let mut deck = with_tabs(&["a1", "a2", "b1", "h"]);
    let at = on_tab(&deck.settle(), "Chat a2");
    deck.right_click(at);
    let painted = deck.settle();
    deck.click(painted.at(menu::CLOSE_RIGHT));
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2", "the picked one was closed");
    agree(&deck);

    // The cross is under the mouse at the right end of the tab.
    let tab = deck.state.chat_tabs.row.all().next().unwrap().slot;
    let id = egui::Id::new(("fleet-chat-tab", tab)).with("close");
    let ctx = &deck.screen.ctx;
    let cross = ctx.read_response(id).expect("the cross");
    let part = ctx.layer_transform_to_global(cross.layer_id);
    let cross = part.unwrap_or_default() * cross.rect;
    let tip = deck.rest(cross.center(), 12);
    assert!(tip.has(draw::CLOSE_TIP));
    deck.click(cross.center());
    deck.settle();
    assert_eq!(row(&deck), ">a2");

    let at = on_tab(&deck.settle(), "Chat a2");
    deck.right_click(at);
    let painted = deck.settle();
    deck.click(painted.at(menu::REOPEN));
    deck.settle();
    assert_eq!(row(&deck), ">a1 a2");
    let at = on_tab(&deck.settle(), "Chat a1");
    deck.right_click(at);
    let painted = deck.settle();
    deck.click(painted.at(menu::CLOSE_ALL));
    deck.settle();
    assert_eq!(row(&deck), "");
    assert!(deck.state.selected.is_none());
}

#[test]
fn each_tab_keeps_its_page_its_task_its_step_and_its_scroll() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    pick(&mut deck, &own[0]);
    page(&mut deck, Page::Tasks);
    walk::open(&mut deck.state, Path::new(WEATHER), 2);
    deck.settle();
    super::super::stay_picked(&mut deck.state);
    assert!(deck.state.page.focused);
    for _ in 0..4 {
        deck.key(Key::ArrowDown);
    }
    let texts = |painted: &Painted| {
        let on_page = |(_, rect): &&(String, egui::Rect)| rect.left() > LIST && rect.top() > 80.0;
        painted
            .rects
            .iter()
            .filter(on_page)
            .cloned()
            .collect::<Vec<_>>()
    };
    let title = "Search for this town";
    let before = deck.settle();

    // Another chat of the same project, on the list of its tasks.
    pick(&mut deck, &own[1]);
    super::super::stay_picked(&mut deck.state);
    walk::open_list(&mut deck.state, Path::new(WEATHER));
    deck.settle();
    assert!(!deck.settle().has(title));
    page(&mut deck, Page::Stats);

    pick(&mut deck, &own[0]);
    let back = deck.settle();
    assert_eq!(on(&deck.state), Page::Tasks);
    assert!(back.has(title));
    assert_eq!(texts(&back), texts(&before), "the step and the scroll too");
    pick(&mut deck, &own[1]);
    assert_eq!(on(&deck.state), Page::Stats);
    page(&mut deck, Page::Tasks);
    assert!(!deck.settle().has(title), "its list of tasks");
}

#[test]
fn a_note_that_was_begun_waits_in_its_tab() {
    let mut deck = demo_scene();
    let own = chats_of(&deck, WEATHER);
    page(&mut deck, Page::Tasks);
    pick(&mut deck, &own[0]);
    walk::open(&mut deck.state, Path::new(WEATHER), 2);
    super::super::stay_picked(&mut deck.state);
    deck.settle();
    deck.key(Key::W);
    deck.settle();
    deck.frame(vec![Event::Text("Half a note".into())]);
    let mut others = deck.state.chats.iter();
    let other = others.find(|chat| chat.folder.as_deref() != Some(WEATHER));
    let other = other.unwrap().id.to_string();
    let painted = pick(&mut deck, &other);
    assert!(!deck.state.page.walk.typing() && !painted.has("Half a note"));
    let painted = pick(&mut deck, &own[0]);
    assert!(painted.has("Half a note"));
}

#[test]
fn an_archived_chat_closes_its_tab_and_no_other_way_brings_it_back() {
    let mut deck = with_tabs(&["a1", "a2", "b1"]);
    deck.state.chats.retain(|chat| chat.id != *"b1");
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2");
    agree(&deck);
    deck.key_with(Key::T, CTRL_SHIFT);
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2");
    deck.state.chats.retain(|chat| chat.id == *"h");
    deck.settle();
    assert_eq!(row(&deck), "");
}

#[test]
fn the_twenty_first_tab_closes_the_one_not_used_for_longest() {
    let mut chats = sample();
    let one = chats[0].clone();
    chats.extend((0..25).map(|at| Chat {
        id: format!("c{at}").as_str().into(),
        title: format!("Chat c{at}"),
        ..one.clone()
    }));
    let mut deck = wide(chats, 1463.0);
    for at in 0..25 {
        pick(&mut deck, &format!("c{at}"));
        deck.key(Key::T);
    }
    let painted = deck.settle();
    let tabs = &deck.state.chat_tabs;
    assert_eq!(tabs.row.count(), MOST);
    assert!(row(&deck).starts_with("c5 ") && row(&deck).ends_with(">c24"));
    // The picked one is in view, and the first one scrolled out.
    assert!(on_tab(&painted, "Chat c24").x < 1463.0 - 46.0);
    assert!(tabs.scrolled > 0.0);
    // The wheel scrolls it.
    let at = on_tab(&painted, "Chat c24");
    deck.frame(vec![Event::PointerMoved(at)]);
    for _ in 0..200 {
        deck.frame(vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: vec2(0.0, 3.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }]);
    }
    assert_eq!(deck.state.chat_tabs.scrolled, 0.0);
    // The button at the end has them all.
    let painted = deck.settle();
    let count = on_tab(&painted, "20");
    deck.click(count);
    let painted = deck.settle();
    deck.click(painted.at("Chat c6"));
    deck.settle();
    assert!(row(&deck).contains(">c6 "));
    agree(&deck);
}

#[test]
fn a_narrow_row_shows_the_picked_tab_and_cuts_no_text() {
    for percent in [100, 150, 200] {
        let mut deck = wide(sample(), 800.0);
        for id in ["a1", "a2", "b1", "h", "n"] {
            pick(&mut deck, id);
            deck.key(Key::T);
        }
        deck.settings.page_text = percent;
        let painted = deck.settle();
        assert!(painted.smallest >= 12.0);
        assert!(painted.at("Chat n").x < 800.0);
        assert!(painted.has("Open") || percent > 100);
        agree(&deck);
    }
}

#[test]
fn mini_mode_and_a_narrow_window_have_no_tabs() {
    let mut deck = with_tabs(&["a1", "a2"]);
    deck.settings.mini = true;
    deck.settle();
    deck.key_with(Key::Tab, CTRL);
    deck.settle();
    deck.settings.mini = false;
    deck.settle();
    assert_eq!(row(&deck), "a1 >a2", "they are there again");

    deck.screen.size.x = 700.0;
    let painted = deck.settle();
    assert!(!painted.has(draw::ALL_TIP) && !deck.state.page.shown);
    let before = deck.state.news.tab;
    deck.key_with(Key::Tab, CTRL);
    assert_ne!(
        deck.state.news.tab, before,
        "Ctrl+Tab goes round the top tabs"
    );
    deck.key_with(Key::W, CTRL);
    assert_eq!(row(&deck), "a1 >a2", "Ctrl+W hides the window");
    assert!(hides(&deck));
}

#[test]
fn a_task_opened_on_the_tasks_tab_picks_no_tab() {
    let mut deck = demo_scene();
    let before = row(&deck);
    assert!(before.starts_with('>'), "{before}");
    walk::open_from_tab(&mut deck.state, Path::new(WEATHER), 2);
    deck.state.news.tab = TopTab::Tasks;
    deck.settle();
    assert_eq!(format!(">{}", row(&deck)), before, "the tab waits");
    deck.key_with(Key::W, CTRL);
    deck.settle();
    assert_eq!(row(&deck), before, "Ctrl+W goes back to it");
    assert!(!deck.state.page.walk.is_from_tab());
}

#[test]
fn a_chat_in_a_folded_group_keeps_its_tab_and_ctrl_enter_opens_it() {
    let mut deck = with_tabs(&["a1", "b1"]);
    let groups = &mut deck.state.saved.groups;
    let beta = groups.iter_mut().find(|group| group.name == "Beta");
    beta.expect("the group").folded = true;
    deck.build();
    pick(&mut deck, "a1");
    deck.requests();
    click_tab(&mut deck, "Chat b1");
    assert_eq!(row(&deck), "a1 >b1");
    let hidden = |text: &(String, egui::Rect)| text.0 == "Chat b1" && text.1.left() < LIST;
    assert!(!deck.settle().rects.iter().any(hidden), "it stays folded");
    deck.key_with(Key::Enter, CTRL);
    let asked = deck.requests();
    assert!(asked
        .iter()
        .any(|one| matches!(one, HostRequest::Arrange { .. })));
}

#[test]
fn the_demo_reads_and_writes_no_file() {
    assert!(!demo::on());
    let deck = demo_scene();
    assert!(deck.state.chat_tabs.file.is_none());
}
