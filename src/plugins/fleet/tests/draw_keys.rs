//! The keys of the list and the mini column, fed as key events to a
//! headless window frame.

use egui::{pos2, Key, Modifiers};

use super::deck::{sample, Deck};
use super::*;
use crate::core::ui_bridge::{ArrangeAction, HostRequest};
use crate::plugins::fleet::header::Click;
use crate::plugins::fleet::menu;
use crate::plugins::fleet::mini::{self, Item};
use crate::plugins::fleet::window::Pick;
use crate::plugins::fleet::Settings;

fn deck() -> Deck {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.settle();
    deck
}

fn selected(deck: &Deck) -> String {
    match &deck.state.selected {
        Some(Pick::Chat(id)) => format!("chat {id}"),
        Some(Pick::Group(id)) => format!("group {id}"),
        Some(Pick::Cold) => "cold".into(),
        Some(Pick::Add) => "add".into(),
        Some(Pick::Space(id)) => format!("space {id}"),
        Some(Pick::Outside(id)) => format!("outside {id}"),
        Some(Pick::Forgotten) => "forgotten".into(),
        Some(Pick::Sub { id, .. }) => format!("sub {id}"),
        None => "none".into(),
    }
}

fn group_named(deck: &Deck, name: &str) -> String {
    deck.state
        .saved
        .groups
        .iter()
        .find(|group| group.name == name)
        .map(|group| group.id.clone())
        .expect("a group")
}

#[test]
fn the_arrows_walk_the_list_and_home_and_end_jump_to_its_ends() {
    let mut deck = deck();
    assert_eq!(selected(&deck), "none");
    deck.key(Key::ArrowDown);
    let first = selected(&deck);
    assert!(first.starts_with("group"), "the first line: {first}");
    assert!(
        deck.state.keyboard,
        "the digits show while the keys are used"
    );
    deck.key(Key::ArrowDown);
    assert!(selected(&deck).starts_with("chat"), "{}", selected(&deck));
    deck.key(Key::ArrowUp);
    assert_eq!(selected(&deck), first);
    deck.key(Key::End);
    let last = selected(&deck);
    assert_ne!(last, first);
    deck.key(Key::ArrowDown);
    assert_eq!(selected(&deck), last, "the end stays the end");
    deck.key(Key::Home);
    assert_eq!(selected(&deck), first);
    deck.key(Key::ArrowUp);
    assert_eq!(selected(&deck), first, "the top stays the top");
}

#[test]
fn using_the_keyboard_paints_no_digit_boxes() {
    let mut deck = deck();
    let before = deck.settle().texts;
    deck.key(Key::ArrowDown);
    deck.key(Key::ArrowDown);
    assert!(deck.state.keyboard);
    let after = deck.settle().texts;
    assert_eq!(
        before, after,
        "the keyboard adds no text to the rows, no pick digits"
    );
}

#[test]
fn left_and_right_fold_a_group_and_the_forks_of_a_chat() {
    let mut deck = deck();
    let alpha = group_named(&deck, "Alpha");
    deck.state.selected = Some(Pick::Group(alpha.clone()));
    deck.key(Key::ArrowLeft);
    assert!(deck
        .state
        .saved
        .groups
        .iter()
        .any(|g| g.id == alpha && g.folded));
    deck.key(Key::ArrowLeft);
    assert!(
        deck.state
            .saved
            .groups
            .iter()
            .any(|g| g.id == alpha && g.folded),
        "Left on a folded group keeps it"
    );
    deck.key(Key::ArrowRight);
    assert!(deck
        .state
        .saved
        .groups
        .iter()
        .any(|g| g.id == alpha && !g.folded));
    deck.settle();
    deck.state.selected = Some(Pick::Chat("a1".into()));
    deck.key(Key::ArrowLeft);
    assert!(deck.state.saved.folded_chats.contains("a1"));
    deck.key(Key::ArrowRight);
    assert!(!deck.state.saved.folded_chats.contains("a1"));
    deck.state.selected = Some(Pick::Chat("n".into()));
    let before = deck.state.saved.clone();
    deck.key(Key::ArrowLeft);
    assert_eq!(
        deck.state.saved, before,
        "a chat with no forks has nothing to fold"
    );
}

#[test]
fn enter_folds_a_group_brings_a_window_forward_and_f2_renames() {
    let mut deck = deck();
    let beta = group_named(&deck, "Beta");
    deck.state.selected = Some(Pick::Group(beta.clone()));
    deck.key(Key::Enter);
    assert!(deck
        .state
        .saved
        .groups
        .iter()
        .any(|g| g.id == beta && g.folded));
    deck.key(Key::Enter);
    deck.state.selected = Some(Pick::Chat("b1".into()));
    deck.requests();
    deck.key_with(Key::Enter, Modifiers::COMMAND);
    let sent = deck.requests();
    assert!(sent.iter().any(|r| matches!(
        r,
        HostRequest::Arrange {
            action: ArrangeAction::Activate(1234),
            ..
        }
    )));
    deck.state.selected = Some(Pick::Chat("gone".into()));
    deck.key(Key::Enter);
    assert!(
        deck.state.saved.folded_chats.contains("gone"),
        "Enter on a stand-in folds it"
    );
    deck.state.selected = Some(Pick::Group(beta));
    deck.key(Key::F2);
    let rename = deck.state.renaming.as_ref().expect("renaming");
    assert_eq!(rename.text, "Beta");
}

#[test]
fn alt_arrows_move_the_picked_chat_or_group() {
    let mut deck = deck();
    deck.state.selected = Some(Pick::Chat("a2".into()));
    let before = deck.state.saved.clone();
    let alt = Modifiers::ALT;
    deck.key_with(Key::ArrowUp, alt);
    assert_ne!(deck.state.saved, before, "a2 moved above a1");
    let order: Vec<String> = deck
        .state
        .saved
        .groups
        .iter()
        .flat_map(|g| g.chats.clone())
        .collect();
    let a1 = order.iter().position(|id| id == "a1");
    let a2 = order.iter().position(|id| id == "a2");
    assert!(a2 < a1, "{order:?}");
    let alpha = group_named(&deck, "Alpha");
    deck.state.selected = Some(Pick::Group(alpha.clone()));
    let names = |deck: &Deck| -> Vec<String> {
        deck.state
            .saved
            .groups
            .iter()
            .map(|g| g.name.clone())
            .collect()
    };
    let before = names(&deck);
    deck.key_with(Key::ArrowDown, alt);
    assert_ne!(names(&deck), before);
    deck.key_with(Key::ArrowUp, alt);
    assert_eq!(names(&deck), before);
}

#[test]
fn escape_asks_to_give_the_keyboard_back_and_ctrl_m_asks_for_mini_mode() {
    let mut deck = deck();
    deck.key(Key::Escape);
    deck.key_with(Key::M, Modifiers::COMMAND);
    assert!(deck.asked.iter().any(|a| a.give_back));
    assert!(deck.asked.iter().any(|a| a.mini));
}

#[test]
fn shift_f10_opens_the_menu_of_the_picked_line() {
    let mut deck = deck();
    deck.state.selected = Some(Pick::Chat("a1".into()));
    deck.key_with(Key::F10, Modifiers::SHIFT);
    let painted = deck.settle();
    assert!(painted.has(menu::HIDE), "{:?}", painted.texts);
    assert!(painted.has(menu::FOLD_FORKS), "a1 has a fork");
    deck.key(Key::Escape);
    let after = deck.settle();
    assert!(!after.has(menu::HIDE), "Esc closes the menu");
}

fn mini_deck() -> Deck {
    let settings = Settings {
        mini: true,
        ..Settings::default()
    };
    let mut deck = Deck::new(sample(), settings);
    deck.settle();
    deck
}

pub(super) fn mark_at(deck: &Deck, id: &str) -> egui::Pos2 {
    let lines = deck.lines();
    let items = mini::items(&lines);
    let tops = mini::tops(&items);
    let at = items
        .iter()
        .position(|item| match item {
            Item::Chat(at) => matches!(&lines[*at], Line::Chat(c) if c.chat.id == id),
            _ => false,
        })
        .expect("a mark");
    pos2(15.0, mini::TOP + tops[at] + 7.0)
}

#[test]
fn the_mini_column_clicks_bring_windows_forward_and_the_button_goes_back_to_the_list() {
    let mut deck = mini_deck();
    deck.requests();
    let on = mark_at(&deck, "b1");
    deck.click(on);
    assert_eq!(deck.state.selected, Some(Pick::Chat("b1".into())));
    let sent = deck.requests();
    assert!(sent.iter().any(|r| matches!(
        r,
        HostRequest::Arrange {
            action: ArrangeAction::Activate(1234),
            ..
        }
    )));
    deck.click(pos2(180.0, mini::TOP - 12.0));
    assert_eq!(deck.clicked, [Click::Mini]);
}

#[test]
fn mini_mode_keys_pick_marks_and_a_group_mark_has_a_tip() {
    let mut deck = mini_deck();
    deck.key(Key::ArrowDown);
    assert!(selected(&deck).starts_with("chat") || selected(&deck).starts_with("group"));
    let painted = deck.settle();
    assert!(
        painted.shapes > 10,
        "a mark for each chat and a line between groups"
    );
    let first = match &deck.lines()[mini::items(&deck.lines())
        .iter()
        .find_map(|item| match item {
            mini::Item::Chat(at) => Some(*at),
            _ => None,
        })
        .expect("a mark")]
    {
        Line::Chat(line) => line.chat.id.clone(),
        _ => unreachable!(),
    };
    let at = mark_at(&deck, &first);
    deck.rest(at, 12);
    deck.state.selected = None;
    deck.key(Key::End);
    assert!(deck.state.selected.is_some());
}

#[test]
fn mini_mode_paints_a_folded_group_as_one_mark() {
    let mut deck = mini_deck();
    let alpha = group_named(&deck, "Alpha");
    deck.state
        .saved
        .groups
        .iter_mut()
        .for_each(|g| g.folded = g.id == alpha);
    deck.settle();
    let lines = deck.lines();
    let items = mini::items(&lines);
    assert!(items.iter().any(|item| matches!(item, Item::Group(_))));
    let size = mini::size(&items, false);
    assert_eq!(size.x, mini::WIDTH);
    let tops = mini::tops(&items);
    let group_at = items
        .iter()
        .position(|i| matches!(i, Item::Group(_)))
        .expect("group");
    deck.rest(pos2(15.0, mini::TOP + tops[group_at] + 7.0), 4);
}

#[test]
fn f2_on_a_chat_asks_to_rename_the_chat_in_the_app() {
    let mut deck = deck();
    deck.settle();
    deck.state.selected = Some(Pick::Chat("b1".into()));
    deck.requests();
    deck.key(Key::F2);
    let sent = deck.requests();
    assert!(!sent.iter().any(|r| matches!(
        r,
        HostRequest::Arrange {
            action: ArrangeAction::AskName(_),
            ..
        }
    )));
    let waiting = crate::plugins::fleet::open_app::pending_rename()
        .expect("a rename waits for the host thread");
    assert!(!waiting.title.is_empty());
    assert_eq!(waiting.id, "b1");
    assert_eq!(waiting.window, Some(1234));
    assert!(deck.state.renaming.is_none(), "no group rename starts");
}

#[test]
fn delete_does_nothing_in_fleet() {
    let mut deck = deck();
    deck.settle();
    deck.state.selected = Some(Pick::Chat("f".into()));
    deck.requests();
    deck.key(Key::Delete);
    assert!(deck.requests().is_empty(), "no request for Delete");
    assert_eq!(selected(&deck), "chat f");
}

#[test]
fn the_arrows_reach_the_cold_header_and_fold_it() {
    let mut deck = deck();
    let picks = crate::plugins::fleet::keys::picks(&deck.lines());
    let at = picks.iter().position(|p| *p == Pick::Cold);
    let at = at.expect("the cold header can be picked");
    deck.state.selected = Some(picks[at - 1].clone());
    deck.key(Key::ArrowDown);
    assert_eq!(selected(&deck), "cold");
    assert!(!deck.state.saved.cold_open, "folded the first time");
    deck.key(Key::ArrowRight);
    assert!(deck.state.saved.cold_open, "Right opens");
    deck.key(Key::ArrowRight);
    assert!(deck.state.saved.cold_open, "and stays open");
    deck.key(Key::ArrowLeft);
    assert!(!deck.state.saved.cold_open, "Left folds");
    deck.key(Key::Space);
    assert!(deck.state.saved.cold_open, "Space opens");
    deck.key(Key::Space);
    assert!(!deck.state.saved.cold_open, "and folds");
    deck.key(Key::Enter);
    assert!(deck.state.saved.cold_open, "Enter opens");
    assert!(deck.settle().has("Chat old"));
    deck.key(Key::Enter);
    assert!(!deck.state.saved.cold_open, "and folds");
}

#[test]
fn ctrl_t_asks_for_stay_on_top_and_plain_t_does_not() {
    let mut deck = deck();
    deck.key(Key::T);
    assert!(deck.clicked.is_empty(), "T alone is not a shortcut");
    deck.key_with(Key::T, Modifiers::COMMAND);
    assert_eq!(deck.clicked, [Click::Pin]);
}

#[test]
fn ctrl_t_waits_while_an_answer_is_being_typed() {
    let mut deck = deck();
    deck.state.answer_typing = true;
    deck.key_with(Key::T, Modifiers::COMMAND);
    assert!(deck.clicked.is_empty());
}

#[test]
fn the_palette_command_switches_stay_on_top_on_and_off() {
    use crate::core::traits::{Risk, WinCraftPlugin};
    let mut plugin = crate::plugins::fleet::Fleet::new();
    let command = plugin
        .palette_commands()
        .into_iter()
        .find(|command| command.name == "stay-on-top")
        .expect("the command");
    assert_eq!(command.label, "WinCraft Chats: Stay on top");
    assert_eq!(command.risk, Risk::Low);
    let on =
        |plugin: &crate::plugins::fleet::Fleet| plugin.shared.lock().unwrap().settings.stay_on_top;
    let before = on(&plugin);
    plugin.on_palette_command(command.id);
    assert_eq!(on(&plugin), !before);
    plugin.on_palette_command(command.id);
    assert_eq!(on(&plugin), before);
}

#[test]
fn a_command_switches_the_taskbar_button_in_both_apps() {
    use crate::core::app::tests::as_app;
    use crate::core::traits::WinCraftPlugin;
    let flips = |name: &str, label: &str| {
        let mut plugin = crate::plugins::fleet::Fleet::new();
        let commands = plugin.palette_commands();
        let command = commands.iter().find(|command| command.name == name);
        let command = command.expect("the command");
        assert_eq!(command.label, label);
        let id = command.id;
        assert_eq!(commands.iter().filter(|one| one.id == id).count(), 1);
        let now = |plugin: &crate::plugins::fleet::Fleet| {
            let shared = plugin.shared.lock().unwrap();
            (shared.settings.taskbar_button, shared.settings.tray_home)
        };
        let before = now(&plugin);
        plugin.on_palette_command(id);
        let after = now(&plugin);
        plugin.on_palette_command(id);
        assert_eq!(now(&plugin), before);
        (before, after)
    };
    let tool = flips("live-in-tray", "WinCraft Chats: Live in the tray");
    assert_eq!(tool, ((false, true), (true, false)));
    let app = as_app(&crate::FLEET, || {
        flips("taskbar-button", "Fleet: Show in the taskbar and Alt+Tab")
    });
    assert_eq!((app.0 .1, app.1 .1), (true, true), "its tray icon stays");
    assert_ne!(app.0 .0, app.1 .0);
}
