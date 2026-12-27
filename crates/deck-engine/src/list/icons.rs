//! Which emoji each row shows: the chat's own, else its parent chat's, else
//! its group's. The user picks them; they are kept in the saved list.

use std::collections::HashMap;

use super::model::{Chat, Line};
use super::store::Saved;

/// What a chat row shows in the emoji's place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Slot {
    /// No chat in the list has an emoji: the row is drawn as before.
    #[default]
    Off,
    /// Other chats have one, this one not: an empty place keeps the names
    /// in line.
    Empty,
    /// The chat's own emoji.
    Own(String),
    /// From its parent chat or its group, shown faded.
    Inherited(String),
}

impl Slot {
    pub fn emoji(&self) -> Option<&str> {
        match self {
            Slot::Own(emoji) | Slot::Inherited(emoji) => Some(emoji),
            Slot::Off | Slot::Empty => None,
        }
    }

    pub fn faded(&self) -> bool {
        matches!(self, Slot::Inherited(_))
    }

    /// Whether the row keeps a place for an emoji.
    pub fn has_place(&self) -> bool {
        *self != Slot::Off
    }
}

/// The emoji a chat shows: its own; else, for a fork, the nearest parent
/// chat's own; else its group's. True when it is not its own.
pub fn shown_for(id: &str, chats: &[Chat], saved: &Saved) -> Option<(String, bool)> {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    shown(id, &by_id, saved)
}

/// `shown_for` of several chats: the chats are looked through once.
pub fn shown_for_each<'a>(
    ids: impl IntoIterator<Item = &'a str>,
    chats: &[Chat],
    saved: &Saved,
) -> Vec<Option<(String, bool)>> {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    let ids = ids.into_iter();
    ids.map(|id| shown(id, &by_id, saved)).collect()
}

fn shown(id: &str, by_id: &HashMap<&str, &Chat>, saved: &Saved) -> Option<(String, bool)> {
    if let Some(own) = saved.icons.get(id) {
        return Some((own.clone(), false));
    }
    // The family's key: its top chat, or the missing chat it came from.
    let mut key = id;
    for _ in 0..by_id.len() + 1 {
        let Some(parent) = by_id.get(key).and_then(|chat| chat.parent.as_deref()) else {
            break;
        };
        if parent == key {
            break;
        }
        if let Some(own) = saved.icons.get(parent) {
            return Some((own.clone(), true));
        }
        key = parent;
    }
    saved
        .groups
        .iter()
        .find(|group| group.chats.iter().any(|chat| chat == key))
        .and_then(|group| group.icon.clone())
        .map(|icon| (icon, true))
}

/// Fills in what each chat row shows in the emoji's place. With no emoji
/// in the whole list every row stays `Off`, so a list without icons looks
/// as before.
pub fn apply(lines: &mut [Line], chats: &[Chat], saved: &Saved) {
    let by_id: HashMap<&str, &Chat> = chats.iter().map(|chat| (chat.id.key(), chat)).collect();
    let mut any = false;
    for line in lines.iter_mut() {
        if let Line::Chat(row) = line {
            row.icon = match shown(&row.chat.id, &by_id, saved) {
                Some((emoji, false)) => Slot::Own(emoji),
                Some((emoji, true)) => Slot::Inherited(emoji),
                None => Slot::Off,
            };
            any |= row.icon.emoji().is_some();
        }
    }
    if !any {
        return;
    }
    for line in lines.iter_mut() {
        if let Line::Chat(row) = line {
            if row.icon == Slot::Off {
                row.icon = Slot::Empty;
            }
        }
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
