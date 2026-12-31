//! What the sub-sessions say.

pub const SHOW: &str = "Show in the list";
pub const HIDE: &str = "Hide from the list";
pub const AUTOMATIC: &str = "Automatic";
/// Before the choice that holds now, in the menu.
pub const CHOSEN: &str = "\u{2713} ";

/// "Sub-sessions 3".
pub fn heading(count: usize) -> String {
    format!("Sub-sessions {count}")
}

/// What a click on the eye does.
pub fn eye_tip(open: bool, own: bool) -> String {
    let does = if open { HIDE } else { SHOW };
    let why = if own {
        "Your choice. It stays until you pick Automatic in the right-click menu."
    } else if open {
        "It is in the list while it works, asks or has a new reply."
    } else {
        "It comes into the list when it works, asks or has a new reply."
    };
    format!("{does} (H)\n{why}")
}
