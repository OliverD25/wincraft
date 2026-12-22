//! What QuickJump's notices say. The notice itself is the shared one in
//! `core::notice`.

use crate::core::app::{app, Name};
use crate::core::notice::Glyph;
pub use crate::core::notice::{click_point, Clock, Message, Notice, UNDO_MS};
pub use crate::core::notice::{WM_APP_NOTICE_CLICK, WM_APP_NOTICE_HOVER};

use super::pins::{place_key, place_name, Pinned};

/// QuickJump's own class for its notice window.
pub static CLASS_NAME: Name = Name::new(|app| app.class("QuickJumpNotice"));

fn message(glyph: Glyph, text: String) -> Message {
    Message::new("QuickJump", glyph, text)
}

/// After adding or placing a window. One that is where it was asked to go
/// already, or a full list, says so without Undo, since nothing changed.
pub fn pinned(name: &str, done: &Pinned) -> Message {
    match done {
        Pinned::New { at } => message(Glyph::Pin, format!("Added {name} as {}", place_name(*at)))
            .with_undo_key("Ctrl+Z"),
        Pinned::Moved { from, to } => moved(name, *from, *to),
        Pinned::Took { at, unpinned, .. } => took(name, *at, unpinned),
        Pinned::Same { at } => message(Glyph::Info, already(*at)),
        Pinned::Full => message(Glyph::Info, FULL.to_string()),
    }
}

/// What the tip and a notice say when Quick access holds ten windows.
pub const FULL: &str = "Quick access is full";

/// What the tip and a notice say when the window is in the list already.
pub fn already(at: usize) -> String {
    format!("Already {}", place_name(at))
}

/// A window was put at a free place it was asked for, by the pin
/// shortcut or Alt with a key after the jump shortcut.
pub fn put(name: &str, at: usize) -> Message {
    message(Glyph::Pin, format!("Put {name} at {}", place_name(at))).with_undo_key("Ctrl+Z")
}

/// After putting a window at a place: a free place it was asked for says
/// "Put", the other changes say what `pinned` says.
pub fn put_at(name: &str, done: &Pinned) -> Message {
    match done {
        Pinned::New { at } => put(name, *at),
        _ => pinned(name, done),
    }
}

/// A window took a place another window held; that one is unpinned, as a
/// window holds one place. One line, so both names show at once.
pub fn took(name: &str, at: usize, unpinned: &str) -> Message {
    message(
        Glyph::Pin,
        format!("Put {name} at {}. {unpinned} is unpinned.", place_name(at)),
    )
    .with_undo_key("Ctrl+Z")
}

pub fn moved(name: &str, from: usize, to: usize) -> Message {
    message(
        Glyph::Pin,
        format!("Moved {name} from {} to {}", place_key(from), place_key(to)),
    )
    .with_undo_key("Ctrl+Z")
}

pub fn removed(name: &str, slot: usize) -> Message {
    message(
        Glyph::Trash,
        format!("Unpinned {name} (was {})", place_name(slot)),
    )
    .with_undo_key("Ctrl+Z")
}

pub fn changed(name: &str, slot: usize) -> Message {
    message(
        Glyph::Pin,
        format!("Changed how {} finds {name}", place_name(slot)),
    )
    .with_undo_key("Ctrl+Z")
}

/// `jump_keys` is the jump shortcut as the user set it, or empty for none.
pub fn empty(slot: usize, jump_keys: &str) -> Message {
    // "Number 5 is empty", "Letter C is empty".
    let place = place_name(slot);
    let (first, rest) = place.split_at(1);
    let message = message(
        Glyph::Info,
        format!("{}{rest} is empty", first.to_uppercase()),
    );
    if jump_keys.is_empty() {
        message.detail("Open Quick access to see the pinned windows.".to_string())
    } else {
        message.detail(format!(
            "{jump_keys}, then Shift+A adds the window in front."
        ))
    }
}

pub fn starting(name: &str, slot: usize) -> Message {
    message(
        Glyph::Loader,
        format!("Starting {name} for {}\u{2026}", place_name(slot)),
    )
}

/// A jump to a closed Claude chat opens it by its link.
pub fn opening_chat(name: &str) -> Message {
    message(Glyph::Info, format!("Opening {name} in the Claude app"))
}

pub fn repinned(name: &str, at: usize) -> Message {
    message(
        Glyph::Pin,
        format!("Re-pinned {name} as {}", place_name(at)),
    )
    .with_undo_key("Ctrl+Z")
}

pub fn not_open(name: &str, slot: usize) -> Message {
    message(
        Glyph::Info,
        format!("{name} at {} is not open", place_name(slot)),
    )
    .detail("Its pin is set not to start the app.".to_string())
}

pub fn not_started(name: &str) -> Message {
    message(Glyph::Info, format!("{name} did not open a window"))
        .detail("QuickJump stopped waiting for it.".to_string())
}

pub fn no_keys() -> Message {
    message(
        Glyph::Info,
        "QuickJump cannot read the next key".to_string(),
    )
    .detail("Windows refused it, so Quick access opens instead.".to_string())
}

/// What "Add this window" says when no window is in front to add.
pub fn no_window() -> Message {
    message(Glyph::Info, "There is no window to pin".to_string())
}

/// Fleet's favorites took numbers that pins the user placed held.
/// None when no such pin had to move.
pub fn made_room(pins: &[super::favorites::Moved]) -> Option<Message> {
    let why = app().list_words("Fleet's favorites hold the first numbers.");
    let message = match pins {
        [] => return None,
        [one] => match one.to {
            Some(to) => moved(&one.name, one.from, to),
            None => removed(&one.name, one.from),
        },
        many => message(
            Glyph::Pin,
            format!("Moved {} pins after the favorites", many.len()),
        )
        .with_undo_key("Ctrl+Z"),
    };
    Some(message.detail(why))
}

pub fn undone(what: &str) -> Message {
    message(Glyph::Info, "Undone".to_string()).detail(what.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_messages_name_the_app_and_the_numbers() {
        let added = pinned("Claude", &Pinned::New { at: 2 });
        assert_eq!(added.text, "Added Claude as number 3");
        assert!(added.has_button());
        let moved = pinned("Claude", &Pinned::Moved { from: 5, to: 2 });
        assert_eq!(moved.text, "Moved Claude from 6 to 3");
        assert!(moved.has_button());
        let same = pinned("Claude", &Pinned::Same { at: 9 });
        assert!(!same.has_button());
        assert_eq!(same.text, "Already number 10");
        assert_eq!(pinned("Claude", &Pinned::Full).text, FULL);
        assert!(!pinned("Claude", &Pinned::Full).has_button());
        assert_eq!(
            pinned("Claude", &Pinned::Full).detail,
            None,
            "the design shows no second line"
        );
        assert_eq!(removed("Code", 3).text, "Unpinned Code (was number 4)");
        let empty = empty(4, "Win+`");
        assert_eq!(empty.text, "Number 5 is empty");
        assert_eq!(
            empty.detail.as_deref(),
            Some("Win+`, then Shift+A adds the window in front.")
        );
        assert_eq!(super::empty(12, "Win+`").text, "Letter C is empty");
        let took = pinned(
            "Code",
            &Pinned::Took {
                at: 29,
                from: Some(1),
                unpinned: "Terminal".to_string(),
            },
        );
        assert_eq!(took.text, "Put Code at letter T. Terminal is unpinned.");
        assert_eq!(took.detail, None, "one line, as the design shows");
        assert!(took.has_button(), "Undo gives Terminal its letter back");
        assert_eq!(
            pinned("Code", &Pinned::Moved { from: 0, to: 12 }).text,
            "Moved Code from 1 to C"
        );
        let put = put_at("Notion", &Pinned::New { at: 23 });
        assert_eq!(put.text, "Put Notion at letter N");
        assert!(put.has_button(), "Undo takes it out again");
        assert_eq!(
            put_at("Notion", &Pinned::New { at: 2 }).text,
            "Put Notion at number 3"
        );
        let wincraft = Pinned::Took {
            at: 32,
            from: None,
            unpinned: "WinCraft Rust".to_string(),
        };
        assert_eq!(
            put_at("Notion", &wincraft).text,
            "Put Notion at letter W. WinCraft Rust is unpinned."
        );
        assert_eq!(
            put_at("Notion", &Pinned::Moved { from: 8, to: 23 }).text,
            "Moved Notion from 9 to N"
        );
        assert_eq!(
            starting("Claude", 1).text,
            "Starting Claude for number 2\u{2026}"
        );
        assert!(super::empty(4, "").detail.is_some());
        use super::super::favorites::Moved;
        assert!(made_room(&[]).is_none());
        let one = Moved {
            name: "Notepad".into(),
            from: 0,
            to: Some(3),
        };
        let room = made_room(std::slice::from_ref(&one)).unwrap();
        assert_eq!(room.text, "Moved Notepad from 1 to 4");
        assert!(room.has_button());
        let gone = Moved {
            to: None,
            ..one.clone()
        };
        assert_eq!(
            made_room(&[gone]).unwrap().text,
            "Unpinned Notepad (was number 1)"
        );
        assert_eq!(
            made_room(&[one.clone(), one]).unwrap().text,
            "Moved 2 pins after the favorites"
        );
        for message in [
            not_open("Code", 0),
            not_started("Code"),
            no_keys(),
            no_window(),
            undone("Added Claude as number 3"),
            changed("Code", 0),
        ] {
            assert!(!message.text.is_empty());
        }
    }
}
