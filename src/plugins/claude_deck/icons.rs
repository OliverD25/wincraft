//! An emoji icon for each chat, as in Notion (stage E1, design "ClaudeDeck
//! Chat Icons"), so a chat is found in mini mode without reading. A chat
//! row shows its status mark, then the emoji, then the name; mini mode
//! shows the mark and the emoji. A group can have an emoji too: its chats
//! show it, faded, until they get their own, and a fork shows its parent's
//! emoji, faded, unless it has its own. The emoji is drawn in full colour
//! by Windows (`core::emoji_bitmap`).
//!
//! "Set an icon…" in a chat's menu and "Set a group icon…" in a group's
//! menu open the icon window (`picker`); `wincraft chats icon` and
//! `wincraft groups icon` do the same for agents (`cli`). The emoji is
//! ClaudeDeck's own, kept with the chat's note in the list's file; no real
//! chat is changed.

pub mod cli;
pub mod draw;
pub(super) mod picker;
#[cfg(test)]
mod tests;

use super::menu::Item;
use super::model::ChatLine;
use super::store::Saved;

#[cfg(test)]
pub use deck_engine::list::icons::shown_for;
pub use deck_engine::list::icons::Slot;

pub const SET: &str = "Set an icon\u{2026}";
pub const REMOVE: &str = "Remove the icon";
pub const SET_GROUP: &str = "Set a group icon\u{2026}";
pub const REMOVE_GROUP: &str = "Remove the group icon";
/// How strong an emoji from the group or the parent chat shows.
pub const FADED: f32 = 0.55;

/// The 40 emoji of the icon window, in the design's order.
pub const GRID: [&str; 40] = [
    "\u{1f980}",
    "\u{26a1}",
    "\u{1f3a8}",
    "\u{2696}\u{fe0f}",
    "\u{1f4b0}",
    "\u{1f6e0}\u{fe0f}",
    "\u{1f9ea}",
    "\u{1f4e6}",
    "\u{1f680}",
    "\u{1f525}",
    "\u{1f4a1}",
    "\u{1f4dd}",
    "\u{1f4ca}",
    "\u{1f9ed}",
    "\u{1f5c2}\u{fe0f}",
    "\u{1f512}",
    "\u{1f310}",
    "\u{1f3e0}",
    "\u{1f3af}",
    "\u{1f9e9}",
    "\u{1f916}",
    "\u{1f4f1}",
    "\u{1f5a5}\u{fe0f}",
    "\u{1f6d2}",
    "\u{1f4ee}",
    "\u{1f4da}",
    "\u{1f3b5}",
    "\u{1f9f9}",
    "\u{1f527}",
    "\u{1f41b}",
    "\u{2705}",
    "\u{2b50}",
    "\u{2764}\u{fe0f}",
    "\u{1f340}",
    "\u{1f319}",
    "\u{2600}\u{fe0f}",
    "\u{1f419}",
    "\u{1f98a}",
    "\u{1f41d}",
    "\u{1f333}",
];
/// The grid's columns.
pub const COLUMNS: usize = 8;

/// A chat that can have its own emoji: not a stand-in, not a hidden chat
/// and not a fork in a terminal, as for a note.
pub fn can_have(line: &ChatLine) -> bool {
    super::note::can_note(line)
}

/// The icon items of a chat's menu: "Set an icon…", and "Remove the icon"
/// only on a chat with its own emoji.
pub fn chat_items(line: &ChatLine) -> Vec<Item> {
    if !can_have(line) {
        return Vec::new();
    }
    match line.icon {
        Slot::Own(_) => vec![Item::SetIcon, Item::RemoveIcon],
        _ => vec![Item::SetIcon],
    }
}

/// The icon items of a group's menu.
pub fn group_items(has_icon: bool) -> Vec<Item> {
    if has_icon {
        vec![Item::SetGroupIcon, Item::RemoveGroupIcon]
    } else {
        vec![Item::SetGroupIcon]
    }
}

/// Whether `c` continues the emoji before it: a variation selector, a skin
/// tone, the keycap mark or a tag letter (the flags of England and
/// Scotland).
fn joins_on(c: char) -> bool {
    matches!(c,
        '\u{fe0e}' | '\u{fe0f}' | '\u{20e3}'
        | '\u{1f3fb}'..='\u{1f3ff}'
        | '\u{e0020}'..='\u{e007f}')
}

fn regional(c: char) -> bool {
    ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)
}

/// The first emoji of `text`, whole: a sequence joined by zero width
/// joiners (👩‍💻), a flag (two regional letters), a skin tone, a keycap.
/// None when `text` starts with no emoji: plain letters, digits and spaces
/// are not one.
pub fn clean(text: &str) -> Option<String> {
    let text = text.trim();
    let mut chars = text.chars().peekable();
    let first = chars.next()?;
    let mut out = String::from(first);
    if regional(first) {
        if let Some(&second) = chars.peek().filter(|c| regional(**c)) {
            out.push(second);
            chars.next();
        }
    }
    loop {
        match chars.peek().copied() {
            Some(c) if joins_on(c) => {
                out.push(c);
                chars.next();
            }
            Some('\u{200d}') => {
                out.push('\u{200d}');
                chars.next();
                match chars.next() {
                    Some(next) => out.push(next),
                    None => break,
                }
            }
            _ => break,
        }
    }
    let ascii_only = out.is_ascii();
    let plain = first.is_alphanumeric() && out.chars().count() == 1;
    (!ascii_only && !plain && !first.is_whitespace() && !first.is_control()).then_some(out)
}

/// Without variation selectors, which some keyboards leave out: "🛠" and
/// "🛠️" are the same emoji.
fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{fe0e}' | '\u{fe0f}'))
        .collect()
}

/// The search: whether `emoji` holds the typed text (trimmed).
pub fn hits(emoji: &str, needle: &str) -> bool {
    let needle = bare(needle.trim());
    !needle.is_empty() && bare(emoji).contains(&needle)
}

/// Gives the chat `id` its own emoji; None or text with no emoji removes it.
pub fn set_chat(saved: &mut Saved, id: &str, emoji: Option<&str>) {
    match emoji.and_then(clean) {
        Some(emoji) => {
            saved.icons.insert(id.to_string(), emoji);
        }
        None => {
            saved.icons.remove(id);
        }
    }
}

/// Gives the group `id` its emoji; None or text with no emoji removes it.
/// A group with an emoji stays, like one with a colour.
pub fn set_group(saved: &mut Saved, id: &str, emoji: Option<&str>) {
    if let Some(group) = saved.groups.iter_mut().find(|group| group.id == id) {
        group.icon = emoji.and_then(clean);
        group.keep = true;
    }
}
