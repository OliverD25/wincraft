//! What the News tab shows, worked out without drawing
//! (`deck_engine::view::news::lines`), and the tray's words about it.

pub use deck_engine::view::news::lines::*;

/// The tray tooltip: the chats that wait and the unseen replies. It
/// always names WinCraft; None leaves the plain tooltip.
pub fn tray_tip(on: bool, waiting: usize, news: usize) -> Option<String> {
    if !on {
        return None;
    }
    let mut parts = Vec::new();
    match waiting {
        0 => {}
        1 => parts.push("1 chat waits for you".to_string()),
        n => parts.push(format!("{n} chats wait for you")),
    }
    match news {
        0 => {}
        1 => parts.push("1 new reply".to_string()),
        n => parts.push(format!("{n} new replies")),
    }
    (!parts.is_empty()).then(|| format!("WinCraft \u{2014} {}", parts.join(", ")))
}
