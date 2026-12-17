//! ClaudeDeck's favorites in Quick access: favorite N holds number N (the
//! first ten). A pin the user gave one of those numbers by hand moves to
//! the next free number after the favorites; with none free it is taken
//! out. Either way the notice says so and Undo puts everything back. A
//! chat that stopped being a favorite loses its pin.

use crate::core::quick_pins::{Ask, Favorite};

use super::deck::chat_pin;
use super::matching::Live;
use super::notice;
use super::pins::{Pin, Slots, Undo, PLACES, SLOTS};
use super::Engine;

/// A hand-given pin that had to make room: its name, its old place, and
/// its new place (None when no number was free).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub name: String,
    pub from: usize,
    pub to: Option<usize>,
}

/// What arranging did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arranged {
    pub changed: bool,
    pub moved: Vec<Moved>,
    pub undo: Undo,
}

fn is_chat(pin: &Option<Pin>, session: &str) -> bool {
    pin.as_ref()
        .and_then(|pin| pin.claude_session.as_deref())
        .is_some_and(|own| own == session)
}

/// Puts `wanted` (the favorites' pins, in order) at numbers 1 to 10 and
/// takes the pins of `dropped` away. A favorite that has a pin already
/// keeps it, with what the user set for it, and leaves its old place (a
/// letter too: favorites own the numbers). The letters of other pins stay.
pub fn arrange(slots: &mut Slots, wanted: Vec<Pin>, dropped: &[String]) -> Arranged {
    let (mut old, undo) = slots.take_all();
    let before = old.clone();
    let count = wanted.len().min(SLOTS);
    let mut places: Vec<Option<Pin>> = vec![None; PLACES];
    for (at, pin) in wanted.into_iter().enumerate() {
        let session = pin.claude_session.clone().unwrap_or_default();
        let own = old.iter().position(|place| is_chat(place, &session));
        let kept = own.and_then(|own| old[own].take());
        if at < count {
            places[at] = Some(kept.unwrap_or(pin));
        }
    }
    for session in dropped {
        if let Some(own) = old.iter().position(|place| is_chat(place, session)) {
            old[own] = None;
        }
    }
    let mut displaced = Vec::new();
    for (at, place) in old.into_iter().enumerate() {
        let Some(pin) = place else {
            continue;
        };
        if at >= count && places[at].is_none() {
            places[at] = Some(pin);
        } else {
            displaced.push((at, pin));
        }
    }
    let mut moved = Vec::new();
    for (from, pin) in displaced {
        let to = (count..SLOTS).find(|&at| places[at].is_none());
        moved.push(Moved {
            name: pin.name().to_string(),
            from,
            to,
        });
        if let Some(to) = to {
            places[to] = Some(pin);
        }
    }
    let changed = places != before;
    slots.replace(places);
    Arranged {
        changed,
        moved,
        undo: if changed { undo } else { Undo::default() },
    }
}

/// The favorites' pins: each chat's own pin when it has one, else one
/// made like ClaudeDeck's "Give a Quick access number" makes it.
pub fn pins(chats: &[Favorite], live: &[Live], slots: &Slots) -> Vec<Pin> {
    chats
        .iter()
        .map(|chat| {
            let open = chat
                .window
                .and_then(|hwnd| live.iter().find(|live| live.hwnd == hwnd));
            chat_pin(&chat.session, &chat.name, open, live, slots)
        })
        .collect()
}

impl Engine {
    pub(super) fn deck_favorites(&mut self, ask: Ask) {
        let Ask::Favorites { chats, dropped } = ask else {
            return;
        };
        self.refresh();
        let wanted = pins(&chats, &self.live, &self.slots);
        let done = arrange(&mut self.slots, wanted, &dropped);
        if !done.changed {
            return;
        }
        log::info!(
            "QuickJump: ClaudeDeck's {} favorites hold their numbers",
            chats.len()
        );
        self.save();
        self.refresh();
        // Only a pin the user placed himself moving is news; the
        // favorites' own numbers show in ClaudeDeck.
        if let Some(message) = notice::made_room(&done.moved) {
            let text = message.text.clone();
            self.notify(message, Some((done.undo, text)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::quick_jump::pins::tests::list;

    fn chat(session: &str) -> Pin {
        chat_pin(session, session, None, &[], &Slots::default())
    }

    fn chats(sessions: &[&str]) -> Vec<Pin> {
        sessions.iter().map(|s| chat(s)).collect()
    }

    /// What each place holds: the chat, the app name, or "-" for free.
    fn shape(slots: &Slots) -> Vec<String> {
        (0..SLOTS)
            .map(|at| match slots.get(at) {
                Some(pin) => pin
                    .claude_session
                    .clone()
                    .unwrap_or_else(|| pin.app_name.clone()),
                None => "-".to_string(),
            })
            .collect()
    }

    #[test]
    fn favorites_take_numbers_one_on_and_a_hand_given_pin_moves_after_them() {
        let mut slots = list(&["notepad", "excel"]);
        let done = arrange(&mut slots, chats(&["a", "b", "c"]), &[]);
        assert!(done.changed);
        assert_eq!(&shape(&slots)[..5], ["a", "b", "c", "notepad", "excel"]);
        assert_eq!(
            done.moved,
            vec![
                Moved {
                    name: "notepad".into(),
                    from: 0,
                    to: Some(3)
                },
                Moved {
                    name: "excel".into(),
                    from: 1,
                    to: Some(4)
                },
            ]
        );
        slots.undo(done.undo);
        assert_eq!(&shape(&slots)[..2], ["notepad", "excel"]);
    }

    #[test]
    fn a_pin_after_the_favorites_stays_where_it_is() {
        let mut slots = Slots::default();
        slots.pin(6, list(&["notepad"]).get(0).cloned().unwrap());
        let done = arrange(&mut slots, chats(&["a", "b"]), &[]);
        assert!(done.moved.is_empty(), "nothing had to make room");
        assert_eq!(shape(&slots)[6], "notepad");
    }

    #[test]
    fn removing_a_favorite_closes_the_gap_and_drops_its_pin() {
        let mut slots = Slots::default();
        arrange(&mut slots, chats(&["a", "b", "c"]), &[]);
        let done = arrange(&mut slots, chats(&["a", "c"]), &["b".to_string()]);
        assert!(done.changed);
        assert_eq!(&shape(&slots)[..3], ["a", "c", "-"]);
    }

    #[test]
    fn reordering_renumbers_and_keeps_each_pins_own_settings() {
        let mut slots = Slots::default();
        arrange(&mut slots, chats(&["a", "b"]), &[]);
        slots.update(1, |pin| pin.label = Some("Bee".into()));
        arrange(&mut slots, chats(&["b", "a"]), &[]);
        assert_eq!(&shape(&slots)[..2], ["b", "a"]);
        assert_eq!(
            slots.get(0).and_then(|pin| pin.label.clone()),
            Some("Bee".into())
        );
    }

    #[test]
    fn the_eleventh_favorite_has_no_number_and_a_full_list_drops_the_rest() {
        let names: Vec<String> = (0..11).map(|n| format!("c{n}")).collect();
        let wanted: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut slots = list(&["notepad"]);
        let done = arrange(&mut slots, chats(&wanted), &[]);
        assert_eq!(shape(&slots)[9], "c9");
        assert!(!shape(&slots).contains(&"c10".to_string()));
        assert_eq!(
            done.moved,
            vec![Moved {
                name: "notepad".into(),
                from: 0,
                to: None
            }]
        );
    }

    #[test]
    fn the_same_favorites_again_change_nothing() {
        let mut slots = Slots::default();
        arrange(&mut slots, chats(&["a", "b"]), &[]);
        let again = arrange(&mut slots, chats(&["a", "b"]), &[]);
        assert!(!again.changed);
        assert_eq!(again.undo, Undo::default());
    }

    #[test]
    fn favorites_leave_the_letters_alone_and_a_favorite_leaves_its_letter() {
        let mut slots = list(&["notepad"]);
        slots.pin(SLOTS + 2, pin_of("mail"));
        slots.pin(SLOTS + 1, chat("b"));
        let done = arrange(&mut slots, chats(&["a", "b"]), &[]);
        assert!(done.changed);
        assert_eq!(&shape(&slots)[..3], ["a", "b", "notepad"]);
        assert_eq!(
            slots.get(SLOTS + 2).map(|pin| pin.app_name.as_str()),
            Some("mail"),
            "letter C keeps its pin"
        );
        assert!(slots.get(SLOTS + 1).is_none(), "b holds a number now");
    }

    fn pin_of(app: &str) -> Pin {
        crate::plugins::quick_jump::pins::tests::pin(app, Some(77))
    }
}
