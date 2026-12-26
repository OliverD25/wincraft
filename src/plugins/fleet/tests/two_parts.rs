//! The window in two parts: when the right one shows, what a click does
//! then, and the keyboard's way between them.

use std::sync::Arc;

use egui::{pos2, Event, Key, Modifiers, PointerButton, Pos2, Rect};

use super::deck::{sample, Deck};
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::header::{Click, HIDE_RIGHT_TIP, RIGHT_KEYS, SHOW_RIGHT_TIP};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::Control;
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::{demo, parts, Settings};

const PICK: &str = "Pick a chat at the left\nto see its stats here.";

fn wide(chats: Vec<Chat>, width: f32) -> Deck {
    let mut deck = Deck::new(chats, Settings::default());
    deck.state.page.engine = Some(Arc::new(Engine::new(Vec::new())));
    deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(width, 900.0));
    deck
}

/// The invented chats in half a screen, the chat with a question picked.
fn scene(name: &str) -> Deck {
    let now = crate::core::clock::now_ms();
    let (state, engine, size) = demo::picture(name, now);
    let mut deck = Deck::new(Vec::new(), Settings::default());
    deck.now = now;
    deck.state = state;
    deck.state.page.engine = Some(engine);
    deck.screen = Screen::sized(ThemeChoice::Dark, size.into());
    deck.settle();
    deck
}

fn opened(deck: &Deck) -> bool {
    deck.requests().iter().any(|request| {
        let action = ArrangeAction::Activate(1234);
        matches!(request, HostRequest::Arrange { action: asked, .. } if *asked == action)
    })
}

fn picked(deck: &Deck) -> Option<&str> {
    deck.state.page.chat.as_deref()
}

fn press(at: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

/// The row at the left, not the page's title.
fn row(painted: &Painted, words: &str) -> Pos2 {
    let (_, rect) = painted
        .rects
        .iter()
        .find(|(text, rect)| text == words && rect.left() < 360.0)
        .expect("the row");
    rect.center()
}

#[test]
fn the_right_part_shows_from_800_points_while_the_setting_is_on() {
    for (width, setting, shows) in [
        (799.0, true, false),
        (800.0, true, true),
        (1463.0, true, true),
        (1463.0, false, false),
    ] {
        let mut deck = wide(sample(), width);
        deck.settings.right_part = setting;
        let painted = deck.settle();
        assert_eq!(painted.has(PICK), shows, "{width} {setting}");
        assert_eq!(deck.state.page.shown, shows);
        assert!(painted.has("Chat b1"), "the list is always there");
    }
    let mut mini = wide(sample(), 1463.0);
    mini.settings.mini = true;
    assert!(!mini.settle().has(PICK), "mini mode has no right part");
}

#[test]
fn the_token_reader_runs_for_the_page_with_the_mark_off() {
    for (width, runs) in [(1000.0, true), (700.0, false)] {
        let mut deck = wide(sample(), width);
        deck.settings.token_mark = crate::plugins::fleet::token_mark::Style::Off;
        deck.settle();
        assert_eq!(deck.state.stats.bar_on, runs, "{width}");
    }
}

#[test]
fn the_list_alone_is_drawn_as_it_was() {
    let texts = |on: bool| {
        let mut deck = wide(sample(), 799.0);
        deck.settings.right_part = on;
        let painted = deck.settle();
        (painted.rects.clone(), painted.shapes)
    };
    assert_eq!(texts(true), texts(false));
}

#[test]
fn the_arrow_keys_change_the_page_and_another_tab_keeps_it() {
    let mut deck = wide(sample(), 1000.0);
    deck.settle();
    let mut seen = Vec::new();
    for _ in 0..8 {
        deck.key(Key::ArrowDown);
        deck.settle();
        seen.extend(picked(&deck).map(str::to_string));
    }
    seen.dedup();
    assert!(seen.len() >= 4, "{seen:?}");
    let last = picked(&deck).map(str::to_string);
    let title = format!("Chat {}", last.as_deref().expect("a chat"));
    for tab in [Tab::Tasks, Tab::News, Tab::Stats] {
        deck.state.news.tab = tab;
        let painted = deck.settle();
        assert_eq!(picked(&deck), last.as_deref());
        assert!(painted.at(&title).x > 360.0, "{tab:?}");
    }
    deck.state.selected = Some(Pick::Cold);
    deck.settle();
    assert_eq!(picked(&deck), last.as_deref(), "a group changes nothing");
    deck.state
        .chats
        .retain(|chat| Some(chat.id.key()) != last.as_deref());
    deck.state.cache = Default::default();
    assert!(deck.settle().has(PICK), "the chat is gone");
}

#[test]
fn the_header_button_and_ctrl_e_ask_for_the_other_way() {
    let mut deck = wide(sample(), 1000.0);
    let button = pos2(1000.0 - 4.0 - 3.5 * 22.0 - 3.0 * 3.0, 13.0);
    let tip = deck.rest(button, 12);
    assert!(tip.has(&format!("{HIDE_RIGHT_TIP} ({RIGHT_KEYS})")));
    deck.click(button);
    assert_eq!(deck.clicked, [Click::RightPart]);
    deck.key_with(Key::E, Modifiers::COMMAND);
    assert_eq!(deck.clicked, [Click::RightPart; 2]);
    deck.key(Key::E);
    assert_eq!(deck.clicked.len(), 2, "a plain E searches");

    let ctx = deck.screen.ctx.clone();
    assert!(!parts::toggle(&ctx, &mut deck.state), "it showed");
    let mut narrow = wide(sample(), 500.0);
    let button = pos2(500.0 - 4.0 - 3.5 * 22.0 - 3.0 * 3.0, 13.0);
    let tip = narrow.rest(button, 12);
    assert!(tip.has(&format!("{SHOW_RIGHT_TIP} ({RIGHT_KEYS})")));
    assert!(parts::toggle(&ctx, &mut narrow.state), "it did not");

    let mut mini = wide(sample(), 1000.0);
    mini.settings.mini = true;
    mini.settle();
    mini.key_with(Key::E, Modifiers::COMMAND);
    assert!(!mini.clicked.contains(&Click::RightPart));
}

#[test]
fn ctrl_u_updates_only_while_there_is_a_newer_version() {
    let mut deck = wide(sample(), 1000.0);
    deck.key_with(Key::U, Modifiers::COMMAND);
    assert!(deck.clicked.is_empty());
    deck.state.quick.update = Some("0.6.0".to_string());
    assert!(deck.settle().has("Update to 0.6.0"));
    deck.key_with(Key::U, Modifiers::COMMAND);
    assert_eq!(deck.clicked, [Click::Update]);
}

#[test]
fn f6_goes_to_the_page_and_esc_comes_back() {
    let mut deck = scene("half");
    deck.key(Key::Escape);
    assert!(deck.asked.pop().is_some_and(|asked| asked.give_back));
    deck.key(Key::F6);
    assert!(deck.state.page.focused);
    assert_eq!(deck.state.page.control, Some(Control::Open));
    let list = deck.state.selected.clone();
    deck.key(Key::ArrowDown);
    assert_eq!(deck.state.page.control, Some(Control::Task(1)));
    assert_eq!(deck.state.selected, list, "the list's pick stays");
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(painted.has("\u{2039} All tasks"), "the task is on the page");
    assert!(deck.state.page.opened.is_empty(), "no longer in VS Code");
    deck.key(Key::Escape);
    assert!(deck.state.page.focused, "first back to the project's tasks");
    deck.key(Key::Escape);
    assert!(!deck.state.page.focused);
    assert!(deck.asked.is_empty(), "this Esc is not the list's");
    deck.key(Key::F6);
    deck.key(Key::F6);
    assert!(!deck.state.page.focused, "F6 goes back too");
    deck.key(Key::F6);
    let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    let tab = deck.state.news.tab;
    deck.key_with(Key::Tab, ctrl);
    assert!(deck.state.page.focused, "Ctrl+Tab is the open tabs'");
    assert_eq!(deck.state.news.tab, tab);
    deck.key_with(Key::F, ctrl);
    assert!(!deck.state.page.focused, "Ctrl+F is the list's");

    let mut narrow = wide(sample(), 500.0);
    narrow.settle();
    narrow.key(Key::F6);
    assert!(!narrow.state.page.focused, "there is no other part");
}

#[test]
fn the_branch_at_the_top_is_copied_with_a_click_and_with_enter() {
    let mut deck = scene("half");
    let painted = deck.settle();
    let mut texts = painted.rects.iter();
    let branch = texts.find(|(text, rect)| text == "main" && rect.left() > 360.0);
    let rect = branch.expect("the branch").1;
    let at = pos2(rect.left() - 12.0, rect.center().y);
    deck.frame(press(at, true));
    deck.frame(press(at, false));
    assert_eq!(deck.state.page.walk.clip, ["main"], "on the branch mark");
    assert!(deck.frame(Vec::new()).has("Copied"));
    assert!(!opened(&deck), "it opens no chat");
    deck.key(Key::F6);
    assert_eq!(deck.state.page.control, Some(Control::Open));
    deck.key(Key::ArrowUp);
    assert_eq!(deck.state.page.control, Some(Control::Branch));
    deck.key(Key::Enter);
    assert_eq!(deck.state.page.walk.clip, ["main", "main"]);
}

#[test]
fn show_all_goes_to_the_project_on_the_tasks_tab() {
    let mut deck = scene("half");
    let painted = deck.settle();
    assert!(painted.has("6. Read the two pages about the storage"));
    assert!(!painted.has("8. Answer the mail"), "five where it scrolls");
    deck.key(Key::F6);
    deck.key(Key::End);
    assert_eq!(deck.state.page.control, Some(Control::ShowAll));
    deck.key(Key::Enter);
    assert_eq!(deck.state.news.tab, Tab::Tasks);
    assert!(!deck.state.page.focused, "the keyboard is at the list");
    let painted = deck.settle();
    assert!(painted.at("Answer the mail of the map provider").x < 360.0);

    let painted = scene("parts").settle();
    assert!(painted.has("8. Answer the mail"), "all where there is room");
    assert!(!painted.has("Show all on the Tasks tab"));
}

#[test]
fn down_past_the_last_control_scrolls_to_the_numbers() {
    let mut deck = scene("empty");
    let before = deck.settle().at("Context").y;
    deck.key(Key::F6);
    deck.key(Key::ArrowDown);
    for _ in 0..8 {
        deck.settle();
    }
    assert!(deck.settle().at("Context").y < before - 40.0);
}

#[test]
fn the_empty_states_have_the_designs_words() {
    let painted = scene("nothing").settle();
    assert!(painted.has(PICK));
    let painted = scene("empty").settle();
    assert!(painted.has("This session has no plan right now."));
    assert!(painted.has("Your tasks in blog-engine"));
    assert!(painted.has("Nothing waits for you in this project."));
    let painted = scene("counting").settle();
    assert!(painted.has("counting\u{2026}"));
    let mut deck = wide(sample(), 1463.0);
    deck.state.selected = Some(Pick::Chat("a2".into()));
    deck.settle();
    let painted = deck.settle();
    let unknown = |text: &&String| *text == "Not known for this chat.";
    assert_eq!(painted.texts.iter().filter(unknown).count(), 4);
}

#[test]
fn the_line_between_is_dragged_and_the_width_is_kept() {
    let mut deck = wide(sample(), 1000.0);
    deck.settle();
    let (from, to) = (pos2(361.0, 400.0), pos2(420.0, 400.0));
    deck.frame(vec![Event::PointerMoved(from)]);
    deck.frame(press(from, true));
    for x in [370.0, 390.0, 420.0] {
        deck.frame(vec![Event::PointerMoved(pos2(x, 400.0))]);
    }
    deck.frame(press(to, false));
    let sent = deck
        .requests()
        .into_iter()
        .find_map(|request| match request {
            HostRequest::SetSetting { key, value, .. } if key == "list_width" => value.as_u64(),
            _ => None,
        });
    assert_eq!(sent, Some(420));
    assert_eq!(picked(&deck), None, "the drag picks no chat");
}

#[test]
fn the_hover_panel_stays_over_the_list() {
    let mut deck = wide(sample(), 1000.0);
    let painted = deck.settle();
    let at = row(&painted, "Chat b1");
    let painted = deck.rest(pos2(350.0, at.y), 12);
    let words = painted
        .rects
        .iter()
        .find(|(text, _)| text == "No open window" || text.contains("then the tests"));
    let (_, rect) = words.expect("the panel");
    assert!(rect.right() <= 360.0, "{rect:?}");
}

#[test]
fn a_menu_opened_near_the_line_lies_over_the_page_and_takes_its_clicks() {
    let mut deck = scene("half");
    let painted = deck.settle();
    let at = row(&painted, "Choose the forecast storage");
    deck.right_click(pos2(350.0, at.y));
    let painted = deck.settle();
    let item = painted.at(crate::plugins::fleet::menu::HIDE);
    assert!(item.x > 361.0, "over the right part: {item:?}");
    deck.click(item);
    assert_eq!(deck.state.saved.hidden.len(), 1);
    assert!(deck.state.page.opened.is_empty() && !opened(&deck));
    let painted = deck.settle();
    assert!(!painted.has(crate::plugins::fleet::menu::HIDE));
}

#[test]
fn the_tabs_move_closer_in_a_narrow_list_and_never_overlap() {
    use crate::plugins::fleet::news::draw::tab_pad;
    // The words of five tabs, two with a badge, at the default list width.
    assert_eq!(tab_pad(200.0, 5, 600.0), Some(10.0), "room for all");
    let pad = tab_pad(262.0, 5, 322.0).unwrap();
    assert!(pad < 10.0 && 262.0 + 5.0 * (2.0 * pad + 2.0) <= 322.0);
    assert_eq!(tab_pad(300.0, 6, 322.0), None, "then a shorter word");
}

/// The page's link to the desk, long or short.
fn desk_link(painted: &Painted) -> Option<(String, Rect)> {
    let link = |text: &String| ["Notion: Open the desk", "Notion"].contains(&text.as_str());
    let mut texts = painted.rects.iter();
    texts.find(|(text, _)| link(text)).cloned()
}

#[test]
fn the_notion_desk_is_opened_by_a_click_and_by_the_keys() {
    let address = "https://app.notion.com/p/0a1b2c3d?v=2";
    for scene_name in ["parts", "half"] {
        let mut deck = scene(scene_name);
        assert_eq!(desk_link(&deck.settle()), None, "no desk, no link");
        deck.state.page.desk.given = Some(address.into());
        let painted = deck.settle();
        let (words, link) = desk_link(&painted).expect("the link");
        assert_eq!(words, "Notion: Open the desk");
        let open = painted.at("Open the chat");
        assert!(link.center().y < open.y, "over the first button");
        let own_line = painted.texts.iter().any(|text| text == "Notion");
        assert!(!own_line, "no line under About");
        deck.key(Key::F6);
        deck.key(Key::ArrowUp);
        assert_eq!(deck.state.page.control, Some(Control::Desk));
        deck.key(Key::Enter);
        assert_eq!(deck.state.page.walk.links, [address]);
        assert!(
            deck.rest(link.center(), 15).has(address),
            "the whole address"
        );
        deck.click(link.center());
        assert_eq!(deck.state.page.walk.links, [address, address]);
        deck.key(Key::ArrowUp);
        assert_eq!(deck.state.page.control, Some(Control::Branch));
    }
}

/// With less room the link gets shorter, then the branch is cut, then the
/// model goes. The link and the sign after it stay whole.
#[test]
fn the_notion_link_stays_whole_at_every_width() {
    const LONG: &str = "work/fleet/a-branch-with-a-very-long-name-that-never-fits";
    // The link's words, how much of the branch shows, and the model.
    let shown = |width: f32, branch: Option<&str>| {
        let (state, engine, _) = demo::picture("half", crate::core::clock::now_ms());
        let mut deck = Deck::new(Vec::new(), Settings::default());
        deck.state = state;
        for chat in &mut deck.state.chats {
            chat.branch = branch.map(str::to_string);
            chat.model = Some("Opus 5.6".into());
        }
        deck.state.page.engine = Some(engine);
        deck.state.page.desk.given = Some("https://app.notion.com/p/0a1b2c3d".into());
        deck.screen = Screen::sized(ThemeChoice::Dark, egui::vec2(width, 900.0));
        deck.settle();
        let painted = deck.settle();
        let (words, link) =
            desk_link(&painted).unwrap_or_else(|| panic!("{width}: {:?}", painted.texts));
        assert!(link.right() + 17.0 <= width - 8.0, "{width}: {link:?}");
        let on_line = |rect: &Rect| (rect.center().y - link.center().y).abs() < 2.0;
        let mut on_line = painted.rects.iter().filter(|(_, rect)| on_line(rect));
        let model = on_line.clone().any(|(text, _)| text.contains("Opus 5.6"));
        let name = on_line.find(|(text, rect)| {
            rect.right() < link.left() && branch.is_some_and(|b| text.starts_with(&b[..4]))
        });
        (words, name.map_or(0.0, |(_, rect)| rect.width()), model)
    };
    let (long, short) = ("Notion: Open the desk", "Notion");
    let (words, main, model) = shown(1200.0, Some("main"));
    assert_eq!((words.as_str(), model), (long, true));
    assert!(main > 20.0);
    let (words, _, model) = shown(1200.0, None);
    assert_eq!((words.as_str(), model), (long, true), "on no branch");
    let mut seen = Vec::new();
    for width in (800..1500).step_by(50) {
        let (words, name, model) = shown(width as f32, Some(LONG));
        assert!(name > 40.0, "{width}: something of the branch shows");
        seen.push((words == long, name, model));
    }
    assert!(
        seen.iter().any(|(long, _, model)| *long && *model),
        "{seen:?}"
    );
    let cut = seen.iter().filter(|(long, ..)| !long);
    assert!(cut.clone().count() > 0, "{short}: {seen:?}");
}
