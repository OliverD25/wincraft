//! What the list of sub-sessions says.

pub const SHOW: &str = "Show in the list";
pub const HIDE: &str = "Hide from the list";
pub const AUTOMATIC: &str = "Automatic";
/// Before the choice that holds now, in the menu.
pub const CHOSEN: &str = "\u{2713} ";

const OF: &str = "Sub-sessions of";

/// "Sub-sessions of Photo tagger", for a chat called "Photo tagger: roadmap
/// and stage 1".
pub fn title(main: &str) -> String {
    let short = main.split(':').next().map(str::trim);
    match short.filter(|name| !name.is_empty()).unwrap_or(main.trim()) {
        "" => "Sub-sessions".to_string(),
        name => format!("{OF} {name}"),
    }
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
