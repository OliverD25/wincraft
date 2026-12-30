//! Which replies of a chat show, the cut of a long reply and the words.

use super::collect::Item;

pub const CHATS: &str = "Chats";
pub const MARK_ALL: &str = "Mark all seen";
pub const OPEN_CHAT: &str = "Open the chat";
pub const OPEN_HINT: &str = "or Ctrl+Enter, or a double-click";
pub const NOT_SEEN: &str = "Not seen yet";
/// A closed reply shows this many lines.
pub const SHORT_LINES: usize = 2;
/// An open item shows this many lines before "Show all".
pub const LONG_LINES: usize = 11;

/// The words of the line that unfolds a chat.
pub fn earlier(n: usize) -> String {
    match n {
        1 => "1 earlier reply".to_string(),
        n => format!("{n} earlier replies"),
    }
}

/// The items a folded chat lists: every unseen one, or the newest when
/// all are seen, and the kept ones. The second number is how many fold
/// away; nothing folds in an unfolded chat.
pub fn fold<'a>(
    items: &[&'a Item],
    open: bool,
    keep: impl Fn(&str) -> bool,
) -> (Vec<&'a Item>, usize) {
    if open {
        return (items.to_vec(), 0);
    }
    let any_unseen = items.iter().any(|item| item.unseen);
    let shown: Vec<&'a Item> = items
        .iter()
        .enumerate()
        .filter(|(at, item)| item.unseen || keep(&item.key) || (!any_unseen && *at == 0))
        .map(|(_, item)| *item)
        .collect();
    let folded = items.len() - shown.len();
    (shown, folded)
}

/// How many lines of an open reply show, and the link's words when it is
/// cut: "Show all · 24 lines".
pub fn cut(total: usize, whole: bool) -> (usize, Option<String>) {
    if whole || total <= LONG_LINES {
        (total, None)
    } else {
        (LONG_LINES, Some(format!("Show all \u{b7} {total} lines")))
    }
}

/// A closed item's text: its lines joined, as the design shows it.
pub fn short_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
