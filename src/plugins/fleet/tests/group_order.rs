//! The user's own order in a group, in a whole window: the mouse, Alt+Up
//! and Alt+Down, chats that do not show, and the one-time move with its
//! file.

use std::path::{Path, PathBuf};

use egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2};

use super::deck::Deck;
use super::screen::Screen;
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::edit::{fold_group, move_to, new_group};
use crate::plugins::fleet::group_order::{place, Home, Spot};
use crate::plugins::fleet::menu;
use crate::plugins::fleet::order::ALL_ID;
use crate::plugins::fleet::own_order::{copy_of, step_at};
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::Settings;

/// Group One with a (and its sub-session s), b, c and d, group Two with e,
/// group None with no chat, and x and y in All chats.
fn deck() -> Deck {
    let mut chats: Vec<Chat> = ["a", "b", "c", "d"]
        .iter()
        .map(|id| chat(id, Some(r"E:\1\One"), 1))
        .collect();
    chats.push(chat("e", Some(r"E:\2\Two"), 1));
    chats.extend(["x", "y"].map(|id| chat(id, None, 1)));
    let mut sub = fork("s", "a", 2);
    sub.title = "Side work".into();
    chats.push(sub);
    let mut deck = Deck::new(chats, Settings::default());
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(420.0, 900.0));
    let id = new_group(&mut deck.state.saved, None, None);
    deck.state.saved.groups.last_mut().expect("a group").name = "None".into();
    assert_eq!(id, "g3");
    deck.settle();
    deck
}

fn order(deck: &Deck) -> [String; 3] {
    let chats = |at: usize| deck.state.saved.groups[at].chats.join(" ");
    [chats(0), chats(1), chats(2)]
}

/// The chats with a row, top to bottom, without sub-sessions.
fn rows(deck: &Deck) -> String {
    let lines = deck.lines();
    let ids = lines.iter().filter_map(|line| match line {
        Line::Chat(row) if row.depth == 0 => Some(row.chat.id.to_string()),
        _ => None,
    });
    ids.collect::<Vec<_>>().join(" ")
}

fn button(at: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Takes the row with the name `from` and holds it at this height.
fn hold(deck: &mut Deck, from: &str, y: f32) -> Pos2 {
    let start = deck.settle().at(from);
    let to = pos2(start.x, y);
    deck.frame(vec![Event::PointerMoved(start)]);
    deck.frame(vec![button(start, true)]);
    deck.frame(vec![Event::PointerMoved(start + vec2(0.0, 12.0))]);
    deck.frame(vec![Event::PointerMoved(to)]);
    deck.frame(Vec::new());
    to
}

fn drag(deck: &mut Deck, from: &str, y: f32) {
    let to = hold(deck, from, y);
    assert!(deck.state.drag.is_some(), "{from}");
    deck.frame(vec![button(to, false)]);
    deck.settle();
}

/// The height of a row's name; the name stands in the upper half of a row.
fn y(deck: &mut Deck, name: &str) -> f32 {
    deck.settle().at(name).y
}

#[test]
fn a_drag_inside_a_group_puts_the_chat_between_two_others() {
    let mut deck = deck();
    assert_eq!(order(&deck), ["a b c d", "e", ""]);
    let to = y(&mut deck, "Chat b") - 4.0;
    drag(&mut deck, "Chat d", to);
    assert_eq!(order(&deck), ["a d b c", "e", ""]);
    // A new message changes nothing there.
    deck.state.saved.messages.insert("c".into(), NOW + 9);
    deck.settle();
    assert!(rows(&deck).starts_with("a d b c e"));
    // Over the upper half of the next row it is where it was, and so over
    // its own row.
    for name in ["Chat b", "Chat d"] {
        let to = y(&mut deck, name) - 4.0;
        drag(&mut deck, "Chat d", to);
        assert_eq!(order(&deck), ["a d b c", "e", ""], "{name}");
    }
    // The header: the end.
    let to = y(&mut deck, "One");
    drag(&mut deck, "Chat d", to);
    assert_eq!(order(&deck), ["a b c d", "e", ""]);
}

#[test]
fn a_drag_to_another_group_lands_at_the_line_and_all_chats_takes_it_out() {
    let mut deck = deck();
    let to = y(&mut deck, "Chat e") - 4.0;
    drag(&mut deck, "Chat c", to);
    assert_eq!(order(&deck), ["a b d", "c e", ""]);
    let to = y(&mut deck, "Chat b") - 4.0;
    drag(&mut deck, "Chat x", to);
    assert_eq!(order(&deck), ["a x b d", "c e", ""]);
    let to = y(&mut deck, "None");
    drag(&mut deck, "Chat b", to);
    assert_eq!(order(&deck), ["a x d", "c e", "b"], "an empty group");
    fold_group(&mut deck.state.saved, "g2");
    let to = y(&mut deck, "Two");
    drag(&mut deck, "Chat a", to);
    assert_eq!(order(&deck), ["x d", "c e a", "b"], "a folded group");
    let to = y(&mut deck, "All chats");
    drag(&mut deck, "Chat x", to);
    assert_eq!(order(&deck), ["d", "c e a", "b"]);
}

#[test]
fn a_drop_never_lands_between_a_chat_and_its_sub_sessions() {
    let mut deck = deck();
    let to = y(&mut deck, "Side work") + 5.0;
    drag(&mut deck, "Chat d", to);
    assert_eq!(order(&deck)[0], "a d b c");
    let lines = deck.lines();
    let at = |id: &str| {
        let mut all = lines.iter();
        all.position(|line| matches!(line, Line::Chat(row) if row.chat.id == *id))
    };
    assert_eq!(at("a").map(|at| at + 1), at("s"));
    assert_eq!(at("s").map(|at| at + 1), at("d"));
}

#[test]
fn a_chat_that_does_not_show_keeps_its_place_beside_the_others() {
    let mut deck = deck();
    let hide = |deck: &mut Deck, id: &str| {
        deck.state.saved.hidden.insert(id.into());
    };
    hide(&mut deck, "b");
    // Between a and c: before c, so b stays above it.
    let to = y(&mut deck, "Chat c") - 4.0;
    drag(&mut deck, "Chat d", to);
    assert_eq!(order(&deck)[0], "a b d c");
    // a to the same place between its neighbours: nothing.
    let to = y(&mut deck, "Chat d") - 4.0;
    drag(&mut deck, "Chat a", to);
    assert_eq!(order(&deck)[0], "a b d c");
    // After the last row that shows: what is hidden below it stays below.
    hide(&mut deck, "c");
    let to = y(&mut deck, "Chat d") + 16.0;
    drag(&mut deck, "Chat a", to);
    assert_eq!(order(&deck)[0], "b d a c");
    deck.state.saved.hidden.clear();
    deck.settle();
    assert!(rows(&deck).starts_with("b d a c"));
}

#[test]
fn escape_stops_a_drag_in_a_group() {
    let mut deck = deck();
    let before = order(&deck);
    let to = y(&mut deck, "Chat b") - 4.0;
    let at = hold(&mut deck, "Chat d", to);
    deck.key(Key::Escape);
    deck.frame(vec![button(at, false)]);
    assert_eq!(order(&deck), before);
}

fn alt(deck: &mut Deck, id: &str, key: Key) -> String {
    deck.state.selected = Some(Pick::Chat(id.into()));
    deck.settle();
    deck.key_with(key, Modifiers::ALT);
    assert_eq!(deck.state.selected, Some(Pick::Chat(id.into())), "picked");
    deck.settle();
    order(deck)[0].clone()
}

#[test]
fn alt_and_an_arrow_move_a_chat_one_place_and_stop_at_the_ends() {
    let mut deck = deck();
    let (up, down) = (Key::ArrowUp, Key::ArrowDown);
    assert_eq!(alt(&mut deck, "c", up), "a c b d");
    assert_eq!(alt(&mut deck, "c", up), "c a b d");
    assert_eq!(alt(&mut deck, "c", up), "c a b d", "the first");
    assert_eq!(alt(&mut deck, "d", down), "c a b d", "the last");
    assert_eq!(alt(&mut deck, "s", down), "c b a d", "its main chat");
    assert!(deck.state.stays_told.is_none());
    assert_eq!(order(&deck)[1], "e");
    alt(&mut deck, "x", up);
    assert!(deck.state.stays_told.is_some(), "All chats says why");
}

#[test]
fn alt_and_an_arrow_go_past_what_does_not_show_and_leave_it_alone() {
    let mut deck = deck();
    deck.state.saved.hidden.insert("b".into());
    assert_eq!(alt(&mut deck, "c", Key::ArrowUp), "c a b d");
    assert_eq!(alt(&mut deck, "c", Key::ArrowDown), "a c b d");
}

#[test]
fn a_search_and_a_fold_change_nothing_and_alt_moves_past_what_was_found() {
    let mut deck = deck();
    for chat in &mut deck.state.chats {
        if ["a", "d"].contains(&chat.id.key()) {
            chat.title = format!("Photo {}", chat.id);
        }
    }
    deck.state.cache = Default::default();
    deck.state.find.start("photo", false);
    deck.settle();
    assert_eq!(order(&deck)[0], "a b c d");
    assert_eq!(alt(&mut deck, "d", Key::ArrowUp), "d a b c");
    deck.state.find.close();
    for _ in 0..2 {
        fold_group(&mut deck.state.saved, "g1");
        deck.settle();
    }
    assert_eq!(order(&deck)[0], "d a b c");
}

#[test]
fn the_picked_chat_stays_in_sight() {
    let chats = (0..40).map(|at| chat(&format!("c{at}"), Some(r"E:\1\One"), 1));
    let mut deck = Deck::new(chats.collect(), Settings::default());
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(400.0, 500.0));
    deck.state.selected = Some(Pick::Chat("c0".into()));
    deck.settle();
    for _ in 0..39 {
        deck.key_with(Key::ArrowDown, Modifiers::ALT);
    }
    let first = &deck.state.saved.groups[0].chats;
    assert_eq!(first.last().map(String::as_str), Some("c0"));
    let painted = deck.settle();
    assert!(painted.has("Chat c0"));
    let y = painted.at("Chat c0").y;
    assert!(y > 0.0 && y < 500.0, "{y}");
}

#[test]
fn the_menu_puts_a_chat_at_the_end_of_a_group() {
    let mut deck = deck();
    deck.screen = Screen::sized(ThemeChoice::Dark, vec2(900.0, 900.0));
    deck.settings.right_part = false;
    let at = deck.settle().at("Chat x");
    deck.right_click(at);
    let painted = deck.settle();
    let more = painted.at(menu::MOVE_TO);
    deck.click(more);
    let painted = deck.settle();
    let here = painted.rects.iter().filter(|(text, _)| text == "One");
    let pick = here
        .map(|(_, at)| at.center())
        .max_by(|a, b| a.x.total_cmp(&b.x));
    let pick = pick.expect("the group in the submenu");
    deck.click(pick);
    deck.settle();
    assert_eq!(order(&deck)[0], "a b c d x");
}

#[test]
fn a_chat_is_put_in_at_the_end_and_stays_when_it_is_put_there_again() {
    let mut saved = deck().state.saved;
    let order = |saved: &Saved| saved.groups[0].chats.join(" ");
    move_to(&mut saved, "b", "g1");
    assert_eq!(order(&saved), "a b c d");
    move_to(&mut saved, "b", ALL_ID);
    move_to(&mut saved, "b", "g1");
    assert_eq!(order(&saved), "a c d b");
}

#[test]
fn a_place_is_taken_and_given_back_exactly() {
    let start = deck().state.saved;
    let order = |saved: &Saved| saved.groups[0].chats.join(" ");
    let spots = [
        (Spot::First, "c a b d"),
        (Spot::Before("b".into()), "a c b d"),
        (Spot::After("d".into()), "a b d c"),
        (Spot::End, "a b d c"),
        (Spot::Before("c".into()), "a b c d"),
    ];
    for (spot, wanted) in spots {
        let mut saved = start.clone();
        let home = Home::of(&saved, "c");
        place(&mut saved, "c", "g1", &spot);
        assert_eq!(order(&saved), wanted, "{spot:?}");
        assert!(home.restore(&mut saved, "c"));
        assert_eq!(saved, start);
    }
    // Its next one left meanwhile, and the last one.
    let mut saved = start.clone();
    let (b, d) = (Home::of(&saved, "b"), Home::of(&saved, "d"));
    for id in ["b", "c", "d"] {
        move_to(&mut saved, id, ALL_ID);
    }
    assert!(b.restore(&mut saved, "b") && d.restore(&mut saved, "d"));
    assert_eq!(order(&saved), "a b d");
    saved.groups.remove(0);
    assert!(!b.restore(&mut saved, "b"), "the group is gone");
}

/// A folder of its own for one test, removed at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let name = format!("wincraft-own-order-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a folder");
        Self(path)
    }

    fn list(&self) -> PathBuf {
        self.0.join("fleet.list.json")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const OLD: &str = r#"{
  "version": 1,
  "favorites_ready": true,
  "one_list": true,
  "groups": [{ "id": "g1", "name": "Mine", "keep": true, "chats": ["a", "b", "away"] }],
  "messages": { "a": 1, "b": 3, "away": 2 }
}"#;

/// The state after a start with this file, and after `step_at`.
fn started(path: &Path) -> DeckUi {
    let (saved, writable) = load(path).start();
    let mut state = DeckUi::default();
    state.chats = vec![chat("a", None, 1), chat("b", None, 2)];
    (state.saved, state.writable) = (saved, writable);
    assert_eq!(step_at(&mut state, path), None);
    state
}

#[test]
fn the_order_is_written_once_also_when_an_older_version_runs_in_between() {
    let folder = Folder::new("once");
    let list = folder.list();
    std::fs::write(&list, OLD).expect("write");
    let state = started(&list);
    assert_eq!(state.saved.groups[0].chats, ["b", "away", "a"]);
    assert!(state.saved.own_order && state.writable);
    let read = |path: &Path| std::fs::read_to_string(path).expect("read");
    assert_eq!(read(&copy_of(&list)), OLD, "byte for byte");
    // What the user does then is there after a restart.
    let mut saved = state.saved.clone();
    place(&mut saved, "a", "g1", &Spot::First);
    crate::plugins::fleet::store::save(&list, &saved);
    assert_eq!(load(&list).start().0.groups[0].chats, ["a", "b", "away"]);
    // An older version wrote it, and knows no such mark.
    let text = read(&list).replace("  \"own_order\": true,\n", "");
    std::fs::write(&list, text).expect("write");
    let state = started(&list);
    assert_eq!(state.saved.groups[0].chats, ["a", "b", "away"], "as it is");
    assert!(state.saved.own_order);
}

#[test]
fn a_new_list_is_only_marked_also_for_an_older_version() {
    let folder = Folder::new("new");
    let list = folder.list();
    let state = started(&list);
    assert!(state.saved.own_order && state.writable);
    assert!(copy_of(&list).exists() && !list.exists());
    std::fs::write(&list, OLD).expect("write");
    assert_eq!(started(&list).saved.groups[0].chats, ["a", "b", "away"]);
}

#[test]
fn a_list_that_cannot_be_copied_stays_as_it_is() {
    let folder = Folder::new("refused");
    std::fs::create_dir_all(folder.list()).expect("a folder");
    let mut state = DeckUi::default();
    state.saved = serde_json::from_str(OLD).expect("read");
    state.writable = true;
    let told = step_at(&mut state, &folder.list()).expect("a notice");
    assert!(told.contains("not saved"), "{told}");
    assert!(!state.writable && state.saved.own_order);
}

/// For a person to look at (`.screenshots/q49`).
#[test]
#[ignore]
fn own_order_pictures() {
    use super::canvas::Canvas;
    use super::more_rows::{drawn, THREE};
    use super::pictures::paint;
    let save = |name: &str, mode, folded: bool| {
        let mut deck = drawn(&THREE, false, 810.0);
        deck.screen = Screen::sized(mode, vec2(810.0, 1390.0));
        deck.screen.canvas = Some(Canvas::new(1.0));
        deck.settings.right_part = false;
        deck.settle();
        let groups = &mut deck.state.saved.groups;
        groups[0].name = "House".into();
        groups[1].folded = folded;
        let group = groups[1].name.clone();
        let chats = groups[0].chats.clone();
        let painted = deck.settle();
        let lines = deck.lines();
        let name_of = |id: &str| chat_line(&lines, id).chat.title.clone();
        let from = name_of(chats.last().expect("a chat"));
        let to = match folded {
            true => painted.at(&group).y + 11.0,
            false => painted.at(&name_of(&chats[1])).y - 4.0,
        };
        hold(&mut deck, &from, to);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        paint(
            &root.join(format!(".screenshots/q49/{name}.png")),
            1.0,
            deck,
        );
    };
    save("drag-in-group-dark", ThemeChoice::Dark, false);
    save("drag-in-group-light", ThemeChoice::Light, false);
    save("drag-over-folded-dark", ThemeChoice::Dark, true);
}
