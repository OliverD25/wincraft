//! The "Recently handled" part of the Waits for you tab, as plain data:
//! the chats that left the waiting part, newest first, at most `MOST`. A
//! chat leaves the waiting part when the user opens or answers it, or when
//! it changes in any other way. A chat that waits again goes back to the
//! waiting part; the user can take a chat out by hand, which never changes
//! the chat itself. It lives in memory only, so it starts empty with
//! WinCraft.

pub const TITLE: &str = "Recently handled";
/// The tooltip of the × on a row of the part.
pub const REMOVE: &str = "Remove from Recently handled";
/// The most chats the part keeps; the oldest drops off first.
pub const MOST: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Handled {
    /// Newest first.
    ids: Vec<String>,
    /// The waiting part's chats at the last look; None before the first.
    before: Option<Vec<String>>,
}

impl Handled {
    /// The chats of the part, newest first.
    pub fn ids(&self) -> &[String] {
        &self.ids
    }

    /// Takes a new look at the waiting part's chats, `waiting`, in its
    /// order. A chat that was there at the last look and is not now comes
    /// first, when it is `listed` (shown, and not hidden); several at once
    /// keep the waiting part's order. A chat that waits or is `hidden`
    /// leaves the part.
    pub fn update(
        &mut self,
        waiting: &[String],
        listed: impl Fn(&str) -> bool,
        hidden: impl Fn(&str) -> bool,
    ) {
        if let Some(before) = &self.before {
            let left: Vec<String> = before
                .iter()
                .filter(|id| !waiting.contains(id) && listed(id) && !hidden(id))
                .cloned()
                .collect();
            if !left.is_empty() {
                self.ids.retain(|id| !left.contains(id));
                self.ids.splice(0..0, left);
            }
        }
        self.ids.retain(|id| !waiting.contains(id) && !hidden(id));
        self.ids.truncate(MOST);
        if self.before.as_deref() != Some(waiting) {
            self.before = Some(waiting.to_vec());
        }
    }

    /// Takes a chat out by hand. True when it was there.
    pub fn remove(&mut self, id: &str) -> bool {
        let had = self.ids.len();
        self.ids.retain(|kept| kept != id);
        self.ids.len() != had
    }
}

/// Moves the picks that are in `order` to the end, in that order, so the
/// keys reach the part's rows after every row above it.
pub fn last<T: PartialEq + Clone>(picks: &mut Vec<T>, order: &[T]) {
    let present: Vec<T> = order
        .iter()
        .filter(|pick| picks.contains(pick))
        .cloned()
        .collect();
    picks.retain(|pick| !order.contains(pick));
    picks.extend(present);
}

/// The row to pick after `gone` left `order`: the next one, else the one
/// above it.
pub fn neighbour<T: PartialEq + Clone>(order: &[T], gone: &T) -> Option<T> {
    let at = order.iter().position(|pick| pick == gone)?;
    order
        .get(at + 1)
        .or_else(|| at.checked_sub(1).and_then(|up| order.get(up)))
        .cloned()
}

#[cfg(test)]
mod tests;
