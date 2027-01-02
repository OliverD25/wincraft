//! What the sub-sessions say.

use deck_engine::list::subs::Eye;

pub const SHOW: &str = "Show in the list";
pub const HIDE: &str = "Hide from the list";
/// On the hover panel of a hidden one at the right.
pub const HIDDEN: &str = "Hidden by you. Press H to show it.";

/// "2 hidden by you".
pub fn hidden(chats: usize) -> String {
    format!("{chats} hidden by you")
}

/// The same on a main chat's hover panel in mini mode, which has no such line.
pub fn hidden_below(chats: usize) -> String {
    match chats {
        1 => "1 sub-session hidden by you".to_string(),
        chats => format!("{chats} sub-sessions hidden by you"),
    }
}

/// What a click on that line does, and the way to only one of them.
pub fn hidden_tip(chats: usize) -> String {
    let all = match chats {
        1 => "Click to show it in the list again.".to_string(),
        chats => format!("Click to show all {chats} in the list again."),
    };
    format!("{all}\nAt the right every sub-session of the chat stands. There you can show a single one: pick it and press H, or click its eye.")
}

/// "Sub-sessions 3".
pub fn heading(count: usize) -> String {
    format!("Sub-sessions {count}")
}

/// What a click on the eye does.
pub fn eye_tip(eye: Eye) -> String {
    let does = if eye.open { HIDE } else { SHOW };
    let why = if eye.hidden {
        "You hid it. Only you hide a sub-session, and it stays hidden until you show it."
    } else if eye.open {
        "It stands under its chat as long as the chat is in the list."
    } else {
        "Its chat is not in the list now. This puts both there."
    };
    format!("{does} (H)\n{why}")
}
