//! The link between QuickJump and Fleet, so neither plugin calls the
//! other. QuickJump writes what each Quick access place (a number or a
//! letter) holds here every time its pins change; Fleet reads it to
//! show a chat's place and asks QuickJump through here to give a chat a
//! place or take it away. The agent door (`wincraft pins`) asks the same
//! way.
//! QuickJump applies the asks on its own thread. While QuickJump is off,
//! nothing is written and every ask is dropped.
//! The Fleet app has no QuickJump: there `link` fills the list with what
//! WinCraft's holds, and takes the asks to it.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, SendMessageW, WM_APP};

/// The most numbers Quick access has: one per digit.
pub const SLOTS: usize = 10;

/// The letter places A to Z, which come after the numbers: place 10 is A.
pub const LETTERS: usize = 26;

/// Every place: the ten numbers, then the 26 letters.
pub const PLACES: usize = SLOTS + LETTERS;

mod grid;
pub mod link;
#[cfg(test)]
pub mod painted;
pub use grid::{cells as letter_cells, letter_grid, pressed_letter, LetterCell};

/// Posted to QuickJump's window when an ask waits.
pub const WM_APP_QUICK_PINS: u32 = WM_APP + 44;

/// What a number in the menu says when no pin holds it.
pub const FREE: &str = "free";

/// What one taken Quick access place holds; the list is in place order
/// (the numbers, then the letters) and leaves out the free places.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    /// The place, counted from 0: 0 to 9 are the numbers, 10 on the
    /// letters.
    pub slot: usize,
    /// What the pin is called.
    pub name: String,
    /// The Claude chat (its `local_` sessionId) when the pin is a chat.
    pub session: Option<String>,
    /// The pin's open window, when QuickJump has found it.
    pub window: Option<isize>,
}

/// What Fleet asks QuickJump to do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ask {
    /// Give the chat a place: `at` (a number or a letter, counted from 0),
    /// or the first free number when None. `window` is the chat's open
    /// window.
    Put {
        session: String,
        name: String,
        window: Option<isize>,
        at: Option<usize>,
    },
    /// Take the chat's place away.
    Remove { session: String },
    /// Move the pin at place `from` to place `to`, as Put at number and
    /// Put at letter do.
    Move { from: usize, to: usize },
    /// Pin the open window `window` at place `to`.
    Window { window: isize, to: usize },
    /// Take the pin at place `at` away.
    Clear { at: usize },
    /// Fleet's favorites changed: favorite N holds number N (the
    /// first ten), and a hand-given pin on one of those numbers moves to
    /// the next free number after them. The pins of `dropped` (chats that
    /// stopped being favorites) are taken away.
    Favorites {
        chats: Vec<Favorite>,
        dropped: Vec<String>,
    },
}

/// One favorite chat, in the order of Fleet's Favorites group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Favorite {
    pub session: String,
    pub name: String,
    /// The chat's open window, if any.
    pub window: Option<isize>,
}

/// None while QuickJump is off.
static HELD: Mutex<Option<Vec<Held>>> = Mutex::new(None);
static ASKS: Mutex<Vec<Ask>> = Mutex::new(Vec::new());
/// QuickJump's jump shortcut as the user set it; empty for none.
static KEYS: Mutex<String> = Mutex::new(String::new());
/// QuickJump's own window; 0 while it is off.
static OWNER: AtomicIsize = AtomicIsize::new(0);

/// The digit that reaches a place: 1 to 9, and 0 for the tenth, as with
/// Win+number.
pub fn digit_of_slot(slot: usize) -> u8 {
    if slot == 9 {
        0
    } else {
        slot as u8 + 1
    }
}

/// Whether a place is one of the letters A to Z.
pub fn is_letter(slot: usize) -> bool {
    (SLOTS..PLACES).contains(&slot)
}

/// The key that reaches a place: '1' to '9' and '0' for the numbers, 'A'
/// to 'Z' for the letters.
pub fn key_of_slot(slot: usize) -> char {
    if is_letter(slot) {
        char::from(b'A' + (slot - SLOTS) as u8)
    } else {
        char::from(b'0' + digit_of_slot(slot))
    }
}

/// The place a key names: "1" to "9" and "0" for the numbers, "A" to
/// "Z" in either case for the letters; None for anything else.
pub fn slot_of_key(key: &str) -> Option<usize> {
    let mut chars = key.trim().chars();
    let (Some(key), None) = (chars.next(), chars.next()) else {
        return None;
    };
    match key.to_digit(10) {
        Some(0) => Some(9),
        Some(digit) => Some(digit as usize - 1),
        None => slot_of_letter(key),
    }
}

/// The place of a letter, in either case; None for anything else.
pub fn slot_of_letter(letter: char) -> Option<usize> {
    let letter = letter.to_ascii_uppercase();
    letter
        .is_ascii_uppercase()
        .then(|| SLOTS + (letter as u8 - b'A') as usize)
}

/// How many of `held` are at a number; a full set of numbers takes no
/// new pin.
pub fn numbers_held(held: &[Held]) -> usize {
    held.iter().filter(|held| held.slot < SLOTS).count()
}

/// QuickJump is on: asks go to `owner`, and this is what it holds.
pub fn open(owner: isize, held: Vec<Held>) {
    OWNER.store(owner, Ordering::Release);
    publish(held, "");
}

/// QuickJump's pins or its jump shortcut changed.
pub fn publish(held: Vec<Held>, jump_keys: &str) {
    if OWNER.load(Ordering::Acquire) == 0 {
        return;
    }
    store(link::List {
        held: Some(held),
        jump_keys: jump_keys.to_string(),
    });
    link::changed();
}

fn store(list: link::List) {
    if let Ok(mut latest) = HELD.lock() {
        *latest = list.held;
    }
    if let Ok(mut keys) = KEYS.lock() {
        *keys = list.jump_keys;
    }
}

fn list_now() -> link::List {
    link::List {
        held: held(),
        jump_keys: KEYS.lock().map(|keys| keys.clone()).unwrap_or_default(),
    }
}

/// The tip of a chat's place box: "Win+` then 3 jumps here".
pub fn tip(slot: usize) -> String {
    let keys = KEYS.lock().map(|keys| keys.clone()).unwrap_or_default();
    tip_text(&keys, slot)
}

pub fn tip_text(jump_keys: &str, slot: usize) -> String {
    let key = key_of_slot(slot);
    let kind = if is_letter(slot) { "letter" } else { "number" };
    if jump_keys.trim().is_empty() {
        format!("Quick access {kind} {key}")
    } else {
        format!("{} then {key} jumps here", jump_keys.trim())
    }
}

/// QuickJump is off: no numbers, and asks still waiting are dropped.
pub fn close() {
    OWNER.store(0, Ordering::Release);
    if let Ok(mut latest) = HELD.lock() {
        *latest = None;
    }
    take_asks();
    link::changed();
}

/// What each number holds; None while QuickJump is off.
pub fn held() -> Option<Vec<Held>> {
    HELD.lock().ok().and_then(|latest| latest.clone())
}

/// The chat's place: None while QuickJump is off, Some(None) when the
/// chat has no number and no letter.
pub fn number_of(session: &str) -> Option<Option<usize>> {
    let latest = HELD.lock().ok()?;
    latest.as_deref().map(|held| slot_of(held, session))
}

/// The place of the chat in `held`.
pub fn slot_of(held: &[Held], session: &str) -> Option<usize> {
    held.iter()
        .find(|held| held.session.as_deref() == Some(session))
        .map(|held| held.slot)
}

/// The lowest free number; None when all ten are taken. Letters are
/// never filled by themselves.
pub fn first_free(held: &[Held]) -> Option<usize> {
    (0..SLOTS).find(|&slot| held.iter().all(|held| held.slot != slot))
}

/// A line of the number menu: "3 · WinCraft Rust Master" or "4 · free".
pub fn menu_line(slot: usize, held: &[Held]) -> String {
    let what = held
        .iter()
        .find(|held| held.slot == slot)
        .map_or(FREE, |held| held.name.as_str());
    format!("{} \u{b7} {what}", digit_of_slot(slot))
}

/// Whether the number menu lets the user pick `slot`. A pin keeps its
/// number, so any number but the chat's own (`own`) can be picked: a free
/// one simply takes the chat, and a pin at a taken one is pushed down.
/// Full numbers (`count` pins at a number) take no chat that has none.
pub fn can_pick(slot: usize, count: usize, own: Option<usize>) -> bool {
    let has_number = own.is_some_and(|own| own < SLOTS);
    slot < SLOTS && own != Some(slot) && (has_number || count < SLOTS)
}

/// Hands an ask to QuickJump, also to the one of the other app; dropped
/// while QuickJump is off.
pub fn ask(ask: Ask) {
    let owner = OWNER.load(Ordering::Acquire);
    if owner == 0 {
        if held().is_some() {
            link::ask(ask);
        }
        return;
    }
    if let Ok(mut asks) = ASKS.lock() {
        asks.push(ask);
    }
    unsafe { PostMessageW(owner as HWND, WM_APP_QUICK_PINS, 0, 0) };
}

/// Hands an ask to QuickJump and lets it run it before this returns, so
/// the caller can read the result back. It must be called on QuickJump's
/// thread, the host's; a busy QuickJump runs it a moment later instead.
/// False while QuickJump is off.
pub fn ask_now(ask: Ask) -> bool {
    let owner = OWNER.load(Ordering::Acquire);
    if owner == 0 {
        return false;
    }
    if let Ok(mut asks) = ASKS.lock() {
        asks.push(ask);
    }
    unsafe { SendMessageW(owner as HWND, WM_APP_QUICK_PINS, 0, 0) };
    true
}

pub fn take_asks() -> Vec<Ask> {
    ASKS.lock()
        .map(|mut asks| std::mem::take(&mut *asks))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(names: &[(&str, Option<&str>)]) -> Vec<Held> {
        names
            .iter()
            .enumerate()
            .map(|(slot, (name, session))| Held {
                window: None,
                slot,
                name: name.to_string(),
                session: session.map(str::to_string),
            })
            .collect()
    }

    #[test]
    fn a_key_names_its_place_and_anything_else_names_none() {
        assert_eq!(slot_of_key("1"), Some(0));
        assert_eq!(slot_of_key("0"), Some(9));
        assert_eq!(slot_of_key("A"), Some(SLOTS));
        assert_eq!(slot_of_key(" z "), Some(PLACES - 1));
        for key in ["", "10", "AB", "#", "\u{e9}"] {
            assert_eq!(slot_of_key(key), None, "{key}");
        }
        for slot in 0..PLACES {
            assert_eq!(slot_of_key(&key_of_slot(slot).to_string()), Some(slot));
        }
    }

    #[test]
    fn the_menu_line_names_what_holds_a_number_or_says_it_is_free() {
        let list = held(&[("Notepad", None), ("WinCraft Rust Master", Some("local_a"))]);
        assert_eq!(menu_line(1, &list), "2 \u{b7} WinCraft Rust Master");
        assert_eq!(menu_line(2, &list), "3 \u{b7} free");
        assert_eq!(menu_line(9, &list), "0 \u{b7} free");
    }

    #[test]
    fn only_a_chat_pin_gives_a_chat_its_number() {
        let list = held(&[("Notepad", None), ("Chat", Some("local_a"))]);
        assert_eq!(slot_of(&list, "local_a"), Some(1));
        assert_eq!(slot_of(&list, "local_b"), None);
        assert_eq!(slot_of(&list, ""), None);
    }

    #[test]
    fn the_first_free_number_is_the_lowest_and_a_full_list_has_none() {
        assert_eq!(first_free(&[]), Some(0));
        let mut list = held(&[("A", None), ("B", None), ("C", Some("local_c"))]);
        assert_eq!(first_free(&list), Some(3));
        list.remove(1);
        assert_eq!(first_free(&list), Some(1));
        assert_eq!(slot_of(&list, "local_c"), Some(2));
        assert_eq!(menu_line(1, &list), "2 \u{b7} free");
        assert_eq!(menu_line(2, &list), "3 \u{b7} C");
        let names = vec![("X", None); SLOTS];
        assert_eq!(first_free(&held(&names)), None);
    }

    #[test]
    fn the_menu_offers_every_number_but_the_chats_own() {
        // Three pins, the chat has none: number 9 is fine too.
        assert!(can_pick(0, 3, None));
        assert!(can_pick(8, 3, None));
        assert!(!can_pick(SLOTS, 3, None));
        // A full list takes no new chat.
        assert!(!can_pick(0, SLOTS, None));
        // The chat is number 2: it can move to any number but 2.
        assert!(can_pick(0, 3, Some(1)));
        assert!(!can_pick(1, 3, Some(1)));
        assert!(can_pick(8, 3, Some(1)));
    }

    #[test]
    fn the_tip_names_the_jump_keys_and_the_digit() {
        assert_eq!(tip_text("Win+`", 2), "Win+` then 3 jumps here");
        assert_eq!(tip_text("", 9), "Quick access number 0");
    }

    #[test]
    fn the_letters_come_after_the_numbers_and_have_their_own_key() {
        assert_eq!(key_of_slot(0), '1');
        assert_eq!(key_of_slot(9), '0');
        assert_eq!(key_of_slot(10), 'A');
        assert_eq!(key_of_slot(PLACES - 1), 'Z');
        assert_eq!(slot_of_letter('c'), Some(12));
        assert_eq!(slot_of_letter('Z'), Some(35));
        assert_eq!(slot_of_letter('3'), None);
        assert!(!is_letter(9) && is_letter(10) && !is_letter(PLACES));
        assert_eq!(tip_text("Win+`", 12), "Win+` then C jumps here");
        assert_eq!(tip_text("", 12), "Quick access letter C");
    }

    #[test]
    fn letters_never_fill_by_themselves_and_do_not_fill_the_numbers() {
        let mut list = held(&[("X", None); SLOTS - 1]);
        list.push(Held {
            slot: 12,
            name: "Mail".to_string(),
            session: Some("local_m".to_string()),
            window: None,
        });
        assert_eq!(first_free(&list), Some(9), "a number, never a letter");
        assert_eq!(numbers_held(&list), 9);
        assert!(can_pick(9, numbers_held(&list), None));
        // A chat at a letter is no number: full numbers take it no more
        // than a chat with no place.
        list.push(Held {
            slot: 9,
            name: "Y".to_string(),
            session: None,
            window: None,
        });
        assert_eq!(first_free(&list), None);
        assert!(!can_pick(0, numbers_held(&list), Some(12)));
        assert!(can_pick(0, numbers_held(&list), Some(9)));
    }

    #[test]
    fn the_tenth_place_is_digit_zero() {
        assert_eq!(digit_of_slot(0), 1);
        assert_eq!(digit_of_slot(8), 9);
        assert_eq!(digit_of_slot(9), 0);
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_ask: Ask {
        Ask::Put{..} | Ask::Move{..} | Ask::Window{..} => to::row("pins.put"),
        Ask::Remove{..} | Ask::Clear{..} => to::row("pins.remove"),
        Ask::Favorites{..} => to::row("chats.favorite-move"),
    }
}
