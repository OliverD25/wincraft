//! What the sub-sessions say.

use deck_engine::list::folded::Inside;
use deck_engine::list::subs::Eye;

use super::super::model::ChatLine;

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

/// Followed by their number.
pub const HEADING: &str = "Sub-sessions";

pub const FOLD: &str = "Fold its sub-sessions";
pub const UNFOLD: &str = "Unfold its sub-sessions";
pub const FOLD_TIP: &str = "Fold its sub-sessions (Space)";
pub const UNFOLD_TIP: &str = "Show its sub-sessions (Space)";

/// "3 sub-sessions, folded".
pub fn folded(count: usize) -> String {
    match count {
        1 => "1 sub-session, folded".to_string(),
        count => format!("{count} sub-sessions, folded"),
    }
}

/// "1 asks you, 2 with new replies"; None when nothing waits inside.
pub fn inside(inside: Inside) -> Option<String> {
    let many = |count: usize, one: &str, more: &str| match count {
        0 => None,
        1 => Some(format!("1 {one}")),
        count => Some(format!("{count} {more}")),
    };
    let parts = [
        many(
            inside.approvals,
            "needs your approval",
            "need your approval",
        ),
        many(inside.asks, "asks you", "ask you"),
        many(inside.new, "with a new reply", "with new replies"),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// The end of the hover panel of a folded chat, which has no lines under it
/// that say so.
pub fn below(line: &ChatLine) -> Option<String> {
    line.subs.folded.as_ref()?;
    let mut words = folded(line.subs.count);
    if let Some(inside) = inside(line.subs.inside) {
        words = format!("{words}: {inside}");
    }
    if line.subs.hidden > 0 {
        words = format!("{words}\n{}", hidden_below(line.subs.hidden));
    }
    Some(words)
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
