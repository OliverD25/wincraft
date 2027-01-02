//! Small rules for the keyboard and the tray count: which row the hotkey
//! selects, and what the tray tooltip
//! says.

use egui::Key;

use super::model::{Chat, Line, Mark};
use super::projects::pick_of;
use super::window::Pick;

/// The digit keys 0 to 9, so the position in the list is the digit.
pub const NUMBER_KEYS: [Key; 10] = [
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

/// Whether the chat waits for the user: it needs approval or asks.
pub fn waits(mark: Mark) -> bool {
    mark.asks_user()
}

/// The row the hotkey selects: the shown chat that has waited longest
/// (approval first when two began at the same time), else the row used
/// last if it is still shown, else the first chat. A waiting chat inside a
/// folded group is picked by the line that holds it, which shows its mark;
/// one under a folded chat is picked itself, and its chat is marked for it.
/// Nothing unfolds by itself.
pub fn open_pick(lines: &[Line], last: Option<&Pick>) -> Option<Pick> {
    let chats = || {
        lines.iter().filter_map(|line| match line {
            Line::Chat(chat) if !chat.stand_in && !chat.hidden => Some(&chat.chat),
            _ => None,
        })
    };
    let folded = || {
        let rows = lines.iter().filter_map(|line| match line {
            Line::Chat(chat) => chat.subs.folded.as_ref(),
            _ => None,
        });
        rows.flatten()
    };
    let longest = lines
        .iter()
        .filter_map(|line| match line {
            Line::Chat(c) if !c.hidden && waits(c.chat.mark) => Some((
                (c.chat.since.unwrap_or(u64::MAX), c.chat.mark.rank()),
                Pick::Chat(c.chat.id.to_string()),
            )),
            Line::Group(g) if g.folded && waits(g.roll) => Some((
                (g.roll_since.unwrap_or(u64::MAX), g.roll.rank()),
                Pick::Group(g.key.clone()),
            )),
            _ => None,
        })
        .chain(folded().filter(|sub| waits(sub.mark)).map(|sub| {
            let order = (sub.since.unwrap_or(u64::MAX), sub.mark.rank());
            (order, Pick::Chat(sub.id.clone()))
        }))
        .min_by_key(|(order, _)| *order);
    if let Some((_, pick)) = longest {
        return Some(pick);
    }
    let shown = |pick: &Pick| {
        let inside = |id: &String| folded().any(|sub| sub.id == *id);
        matches!(pick, Pick::Chat(id) if inside(id))
            || lines.iter().any(|line| match (line, pick) {
                (Line::Chat(c), Pick::Chat(id)) => &c.chat.id == id,
                (Line::Group(g), Pick::Group(id)) => &g.key == id,
                (Line::Space(space), Pick::Space(_)) => pick_of(space) == *pick,
                (Line::HiddenSubs(line), Pick::HiddenSubs(main)) => line.main == *main,
                (line, Pick::Forgotten | Pick::Sub { .. }) => {
                    super::family::pick_of(line).as_ref() == Some(pick)
                }
                _ => false,
            })
    };
    if let Some(last) = last.filter(|pick| shown(pick)) {
        return Some(last.clone());
    }
    chats().next().map(|chat| Pick::Chat(chat.id.to_string()))
}

/// The row of the chat whose window is in front, so the list marks the
/// chat the user works in. The Claude app's main window is titled "Claude
/// Home" whatever chat it shows, so when it is in front, `home` (the main
/// window and the chat a link showed there last) names the chat. None
/// when the window in front is no shown chat's window: the row marked
/// before then stays.
pub fn front_pick(lines: &[Line], front: isize, home: Option<(isize, &str)>) -> Option<Pick> {
    let shown = |line: &Line, wanted: &dyn Fn(&Chat) -> bool| match line {
        Line::Chat(c) if !c.stand_in && !c.hidden && wanted(&c.chat) => {
            Some(Pick::Chat(c.chat.id.to_string()))
        }
        _ => None,
    };
    if let Some((_, id)) = home.filter(|(hwnd, _)| *hwnd != 0 && *hwnd == front) {
        if let Some(pick) = lines
            .iter()
            .find_map(|line| shown(line, &|chat| chat.id == id))
        {
            return Some(pick);
        }
    }
    lines
        .iter()
        .find_map(|line| shown(line, &|chat| chat.window == Some(front.into())))
}

/// The ids of the chats that wait now, to see when a new one starts.
pub fn waiting_ids(chats: &[Chat]) -> Vec<String> {
    chats
        .iter()
        .filter(|chat| waits(chat.mark))
        .map(|chat| chat.id.to_string())
        .collect()
}

/// Whether a chat waits now that did not wait before.
pub fn new_wait(before: &[String], now: &[String]) -> bool {
    now.iter().any(|id| !before.contains(id))
}
