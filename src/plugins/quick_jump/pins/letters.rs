//! The letter places A to Z, after the ten numbers. A letter is never
//! filled by itself: only a pick of that letter puts a window there. A
//! window holds one place, so putting it at a letter frees its number,
//! and a letter another window holds unpins that window, which loses its
//! only place (the notice names both, with Undo).

use std::collections::BTreeMap;

use super::{number_of_slot, put_at, Pin, Slots, PLACES, SLOTS};

pub use crate::core::quick_pins::{is_letter, key_of_slot, slot_of_letter};

/// How a notice names a place: "number 3" or "letter C".
pub fn place_name(slot: usize) -> String {
    if is_letter(slot) {
        format!("letter {}", key_of_slot(slot))
    } else {
        format!("number {}", number_of_slot(slot))
    }
}

/// The place as the user reads it: "3", "10" or "C".
pub fn place_key(slot: usize) -> String {
    if is_letter(slot) {
        key_of_slot(slot).to_string()
    } else {
        number_of_slot(slot).to_string()
    }
}

/// How the notice names a pin that lost its letter: its label, else a
/// chat's name, else the app's name, so two Claude chats are told apart.
pub(super) fn told_name(pin: &Pin) -> String {
    let title = crate::core::window_identity::bare_title(&pin.title);
    match (&pin.label, &pin.claude_session) {
        (Some(label), _) if !label.trim().is_empty() => label.trim().to_string(),
        (_, Some(_)) if !title.trim().is_empty() => title.trim().to_string(),
        _ => pin.app_name.clone(),
    }
}

/// Puts `item` at place `to` of all the places: at a number by the rule
/// of `put_at` among the numbers alone, so a letter is never pushed into;
/// at a letter in its place, handing back what held it. Err with the item
/// when no number is free.
pub fn put_in<T>(places: &mut [Option<T>], to: usize, item: T) -> Result<Option<T>, T> {
    if is_letter(to) && to < places.len() {
        return Ok(places[to].replace(item));
    }
    let end = SLOTS.min(places.len());
    let numbers = &mut places[..end];
    if to >= numbers.len() || numbers.iter().all(Option::is_some) {
        return Err(item);
    }
    put_at(numbers, to, item);
    Ok(None)
}

/// The pins at the letters, for the saved file: "C" and the pin.
pub(super) fn to_saved(slots: &Slots) -> BTreeMap<String, Pin> {
    slots
        .iter()
        .filter(|(slot, _)| is_letter(*slot))
        .map(|(slot, pin)| (key_of_slot(slot).to_string(), pin.clone()))
        .collect()
}

/// The letters of a saved file with their places; a key that is not one
/// letter A to Z, or a pin with no program, is left out.
pub(super) fn from_saved(saved: BTreeMap<String, Pin>) -> Vec<(usize, Pin)> {
    saved
        .into_iter()
        .filter(|(_, pin)| !pin.exe.is_empty())
        .filter_map(|(key, pin)| {
            let mut chars = key.trim().chars();
            let slot = chars.next().and_then(slot_of_letter)?;
            (chars.next().is_none() && slot < PLACES).then_some((slot, pin))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{list, pin};
    use super::super::{Pinned, Undo};
    use super::*;

    const C: usize = SLOTS + 2;
    const T: usize = SLOTS + 19;

    /// "1 A, C Mail": each pin's place and name.
    fn placed(slots: &Slots) -> Vec<String> {
        slots
            .iter()
            .map(|(slot, pin)| format!("{} {}", place_key(slot), pin.name()))
            .collect()
    }

    #[test]
    fn a_window_holds_one_place_and_a_letter_frees_its_number() {
        let mut slots = list(&["A", "B", "C"]);
        let before = slots.clone();
        let (done, undo) = slots.pin(C, pin("B", Some(2)));
        assert_eq!(done, Pinned::Moved { from: 1, to: C });
        assert_eq!(placed(&slots), ["1 A", "3 C", "C B"]);
        assert!(slots.get(1).is_none(), "its number is free");
        slots.undo(undo);
        assert_eq!(slots, before);
        // And back to a number frees the letter.
        slots.pin(C, pin("B", Some(2)));
        let (done, _) = slots.pin(4, pin("B", Some(2)));
        assert_eq!(done, Pinned::Moved { from: C, to: 4 });
        assert_eq!(placed(&slots), ["1 A", "3 C", "5 B"]);
    }

    #[test]
    fn taking_a_held_letter_unpins_its_window_and_undo_puts_it_back() {
        let mut slots = list(&["Notepad", "Mail"]);
        slots.pin(T, pin("Terminal", Some(30)));
        let before = slots.clone();
        let (done, undo) = slots.pin(T, pin("Code", Some(40)));
        assert_eq!(
            done,
            Pinned::Took {
                at: T,
                from: None,
                unpinned: "Terminal".to_string()
            }
        );
        assert!(done.changed());
        assert_eq!(placed(&slots), ["1 Notepad", "2 Mail", "T Code"]);
        slots.undo(undo);
        assert_eq!(slots, before);
        // A pinned window that takes the letter leaves its number free.
        let (done, _) = slots.place_at(1, T).expect("moved");
        assert_eq!(
            done,
            Pinned::Took {
                at: T,
                from: Some(1),
                unpinned: "Terminal".to_string()
            }
        );
        assert_eq!(placed(&slots), ["1 Notepad", "T Mail"]);
    }

    #[test]
    fn letters_never_fill_by_themselves() {
        let apps = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
        let mut slots = list(&apps);
        assert!(slots.is_full());
        assert_eq!(slots.first_free(), None, "a letter is not a free number");
        let (done, undo) = slots.add(pin("K", Some(99)));
        assert_eq!(done, Pinned::Full);
        assert_eq!(undo, Undo::default());
        // A letter is still free to pick by hand.
        let (done, _) = slots.pin(C, pin("K", Some(99)));
        assert_eq!(done, Pinned::New { at: C });
        // A window at a letter cannot go to a number while all are taken,
        // and it keeps its letter.
        let before = slots.clone();
        let (done, _) = slots.pin(0, pin("K", Some(99)));
        assert_eq!(done, Pinned::Full);
        assert_eq!(slots, before);
        // A letter does not make the numbers full.
        let mut slots = list(&["A"]);
        slots.pin(C, pin("X", Some(50)));
        let (done, _) = slots.add(pin("Y", Some(60)));
        assert_eq!(done, Pinned::New { at: 1 });
    }

    #[test]
    fn a_push_among_the_numbers_never_reaches_a_letter() {
        let mut places: Vec<Option<&str>> = vec![None; PLACES];
        for (at, item) in (0..SLOTS).zip(["1", "2", "3", "4", "5", "6", "7", "8", "9"]) {
            places[at] = Some(item);
        }
        places[SLOTS] = Some("a");
        assert_eq!(put_in(&mut places, 0, "new"), Ok(None));
        assert_eq!(places[9], Some("9"), "the last number took the push");
        assert_eq!(places[SLOTS], Some("a"), "letter A kept its pin");
        assert_eq!(put_in(&mut places, 0, "more"), Err("more"), "numbers full");
        assert_eq!(put_in(&mut places, SLOTS, "b"), Ok(Some("a")));
    }

    #[test]
    fn a_reorder_moves_only_among_the_numbers() {
        let mut slots = list(&["A", "B"]);
        slots.pin(C, pin("M", Some(9)));
        assert!(slots.reorder(0, C).is_none());
        assert!(slots.reorder(C, 0).is_none());
        assert_eq!(placed(&slots), ["1 A", "2 B", "C M"]);
    }

    #[test]
    fn letters_survive_a_round_trip_beside_the_numbers() {
        let mut slots = list(&["Code"]);
        slots.pin(C, pin("Claude", Some(7)));
        slots.pin(SLOTS + 25, pin("Zed", Some(8)));
        let json = slots.to_json();
        let (back, old) = Slots::read(&json);
        assert!(!old);
        assert_eq!(placed(&back), ["1 Code", "C Claude", "Z Zed"]);
        let value: serde_json::Value = serde_json::from_str(&json).expect("json");
        assert_eq!(
            value["pins"].as_array().map(Vec::len),
            Some(1),
            "a WinCraft before the letters sees only the numbers"
        );
        assert_eq!(value["numbers"], serde_json::json!([0]));
        assert!(value["letters"]["C"].is_object());
        // No letters, no "letters" in the file.
        assert!(!list(&["A"]).to_json().contains("letters"));
    }

    #[test]
    fn an_old_settings_file_with_numbers_only_still_loads_unchanged() {
        let text = r#"{
  "pins": [
    {"exe": "C:\\a.exe", "app_name": "A", "title": "One"},
    {"exe": "C:\\b.exe", "app_name": "B", "label": "Mail"}
  ],
  "numbers": [2, 9]
}"#;
        let (slots, old) = Slots::read(text);
        assert!(!old);
        assert_eq!(placed(&slots), ["3 A", "10 Mail"]);
        assert_eq!(slots.to_json(), Slots::read(&slots.to_json()).0.to_json());
    }

    #[test]
    fn odd_letter_keys_are_left_out() {
        let text = r#"{"pins":[],"letters":{"C":{"exe":"C:\\c.exe","app_name":"C"},
            "cd":{"exe":"C:\\d.exe","app_name":"D"},"7":{"exe":"C:\\e.exe","app_name":"E"},
            "x":{"exe":"C:\\x.exe","app_name":"X"},"Q":{"exe":"","app_name":"Q"}}}"#;
        let (slots, _) = Slots::read(text);
        assert_eq!(placed(&slots), ["C C", "X X"]);
    }

    #[test]
    fn a_notice_names_a_number_or_a_letter() {
        assert_eq!(place_name(2), "number 3");
        assert_eq!(place_name(9), "number 10");
        assert_eq!(place_name(C), "letter C");
        assert_eq!(place_key(T), "T");
    }
}
