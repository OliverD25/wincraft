//! The pins next to the chat lists of WinCraft and Fleet: a start of
//! either app, in any order, leaves every pin where it is. Only a favorite
//! that the user changes moves pins. Nothing here touches a window.

use super::deck::{self, chat_pin};
use super::favorites::{arrange, pins, Moved};
use super::pins::tests::pin;
use super::pins::{Slots, SLOTS};
use crate::core::quick_pins::{Ask, Held};
use crate::plugins::fleet::favorites::Sync;

/// WinCraft's QuickJump with what it holds.
struct QuickJump {
    slots: Slots,
    on: bool,
}

/// A chat list, in WinCraft or in Fleet, from its start on.
struct List {
    favorites: Vec<String>,
    sync: Sync,
}

impl List {
    fn started(favorites: &[&str]) -> Self {
        Self {
            favorites: ids(favorites),
            sync: Sync::default(),
        }
    }

    fn ask(&mut self, held: Option<&[Held]>) -> Option<Ask> {
        let named = |id: &str| (format!("Chat {id}"), None);
        self.sync.ask(&self.favorites, held, named)
    }

    /// Two looks at QuickJump, as the list has them all the time. What had
    /// to make room.
    fn looks(&mut self, quick: &mut QuickJump) -> Vec<Moved> {
        let mut moved = Vec::new();
        for _ in 0..2 {
            let held = quick.on.then(|| deck::held(&quick.slots));
            let Some(Ask::Favorites { chats, dropped }) = self.ask(held.as_deref()) else {
                continue;
            };
            let wanted = pins(&chats, &[], &quick.slots);
            moved.extend(arrange(&mut quick.slots, wanted, &dropped).moved);
        }
        moved
    }
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| id.to_string()).collect()
}

impl QuickJump {
    /// A name with a capital is an app's window, any other one a chat.
    fn with(names: &[&str]) -> Self {
        let mut slots = Slots::default();
        for (at, name) in names.iter().enumerate().filter(|(_, name)| **name != "-") {
            let app = name.starts_with(char::is_uppercase);
            slots.pin(
                at,
                if app {
                    pin(name, None)
                } else {
                    chat_pin(name, name, None, &[], &Slots::default())
                },
            );
        }
        Self { slots, on: true }
    }

    fn shape(&self) -> Vec<String> {
        let name = |at: usize| {
            self.slots.get(at).map_or("-".to_string(), |pin| {
                pin.claude_session
                    .clone()
                    .unwrap_or_else(|| pin.app_name.clone())
            })
        };
        let last = (0..SLOTS).rfind(|at| self.slots.get(*at).is_some());
        (0..last.map_or(0, |last| last + 1)).map(name).collect()
    }
}

#[test]
fn a_start_of_fleet_moves_no_pin_whatever_its_favorites_are() {
    let nine = ["a", "b", "c", "Mail", "d", "e", "f", "g", "h"];
    let fuller = ["b", "a"];
    for favorites in [&[][..], &["a"], &["a", "b"], &["z"], &["a", "z"], &fuller] {
        let mut quick = QuickJump::with(&nine);
        let mut fleet = List::started(favorites);
        assert!(fleet.looks(&mut quick).is_empty());
        assert_eq!(quick.shape(), nine, "{favorites:?}");
    }
}

#[test]
fn a_restart_of_wincraft_moves_no_pin() {
    let mut quick = QuickJump::with(&["a", "b"]);
    let mut fleet = List::started(&["a", "b"]);
    fleet.looks(&mut quick);
    // The user gives number 1 to a window by hand; a and b move down.
    quick = QuickJump::with(&["Mail", "a", "b"]);
    fleet.looks(&mut quick);
    quick.on = false;
    fleet.looks(&mut quick);
    quick.on = true;
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["Mail", "a", "b"]);
}

#[test]
fn a_restart_of_fleet_moves_no_pin_and_the_next_change_counts() {
    let mut quick = QuickJump::with(&["Mail", "a", "b"]);
    let mut fleet = List::started(&["a", "b"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["Mail", "a", "b"]);
    fleet.favorites = ids(&["a", "b", "c"]);
    let moved = fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "b", "c", "Mail"]);
    assert_eq!(moved.len(), 1, "QuickJump's notice names it, with Undo");
}

/// Both lists differ, and WinCraft's own list comes back when Fleet ends.
#[test]
fn the_two_lists_do_not_fight_over_the_pins() {
    let mut quick = QuickJump::with(&[]);
    let mut wincraft = List::started(&["a", "b"]);
    wincraft.looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "b"]);
    let mut fleet = List::started(&["c"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "b"], "Fleet only started");
    fleet.favorites = ids(&["c", "d"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["c", "d", "a", "b"]);
    // Fleet ends: WinCraft's list goes on, or starts with WinCraft.
    wincraft.looks(&mut quick);
    assert_eq!(quick.shape(), ["c", "d", "a", "b"]);
    List::started(&["a", "b"]).looks(&mut quick);
    assert_eq!(quick.shape(), ["c", "d", "a", "b"]);
}

#[test]
fn a_change_while_quickjump_is_off_reaches_it_when_it_comes_on() {
    let mut quick = QuickJump::with(&["a", "b", "Mail"]);
    let mut fleet = List::started(&["a", "b"]);
    quick.on = false;
    fleet.looks(&mut quick);
    fleet.favorites = ids(&["b"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "b", "Mail"]);
    quick.on = true;
    fleet.looks(&mut quick);
    assert_eq!(
        quick.shape(),
        ["b", "-", "Mail"],
        "a is no favorite any more"
    );
}

#[test]
fn at_a_start_the_favorites_take_only_numbers_that_are_free() {
    let mut quick = QuickJump::with(&["-", "b", "-", "Mail"]);
    List::started(&["a", "b", "c"]).looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "b", "c", "Mail"]);
    // One of them is taken, so none is given.
    let mut quick = QuickJump::with(&["-", "-", "Mail"]);
    List::started(&["a", "b", "c"]).looks(&mut quick);
    assert_eq!(quick.shape(), ["-", "-", "Mail"]);
    // The eleventh favorite would lose the number it was given by hand.
    let names: Vec<String> = (0..11).map(|n| format!("c{n}")).collect();
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut quick = QuickJump::with(&["-", "-", "-", "c10"]);
    List::started(&all).looks(&mut quick);
    assert_eq!(quick.shape(), ["-", "-", "-", "c10"]);
}

#[test]
fn copying_wincrafts_favorites_is_a_start_and_no_change() {
    let mut quick = QuickJump::with(&["a", "Mail", "b"]);
    let mut fleet = List::started(&["z"]);
    fleet.looks(&mut quick);
    fleet.sync.copied(ids(&["a", "b"]));
    fleet.looks(&mut quick);
    fleet.favorites = ids(&["a", "b"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["a", "Mail", "b"]);
    fleet.favorites = ids(&["b", "a"]);
    fleet.looks(&mut quick);
    assert_eq!(quick.shape(), ["b", "a", "Mail"]);
}

#[test]
fn the_ask_names_each_chat_once_and_nothing_new_asks_nothing() {
    let mut list = List::started(&["a"]);
    assert_eq!(list.ask(None), None, "QuickJump is off");
    let Some(Ask::Favorites { chats, dropped }) = list.ask(Some(&[])) else {
        panic!("number 1 is free");
    };
    assert_eq!(chats[0].session, "a");
    assert_eq!(chats[0].name, "Chat a");
    assert!(dropped.is_empty());
    assert_eq!(list.ask(Some(&[])), None);
    list.favorites = ids(&["b"]);
    let Some(Ask::Favorites { dropped, .. }) = list.ask(Some(&[])) else {
        panic!("changed");
    };
    assert_eq!(dropped, ["a"], "a lost its number");
}
