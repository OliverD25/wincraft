//! F8 and Shift+F8: the next, or the one before, of the sessions in Waits
//! for you shows at the right, by picking its row. From every tab and from
//! both parts, in the tab's order, round at the ends. It only shows.

use egui::{pos2, Id, Key, Rect, Ui};

use crate::core::theme::Tokens;

use super::keys::{self, step_round};
use super::model::Line;
use super::page::{self, walk};
use super::window::{DeckUi, Pick};

pub(super) const NONE: &str = "No session waits for you";

/// F8 (Some(false)) or Shift+F8 (Some(true)); a key held down counts once.
fn asked(events: &[egui::Event]) -> Option<bool> {
    events.iter().find_map(|event| match event {
        egui::Event::Key {
            key: Key::F8,
            pressed: true,
            repeat: false,
            modifiers,
            ..
        } if !modifiers.command && !modifiers.alt => Some(modifiers.shift),
        _ => None,
    })
}

/// The PC chats as the tab lists them, then the server chats.
fn waiting(state: &DeckUi) -> Vec<&str> {
    let pc = state.waits.lines.iter().filter_map(|line| match line {
        Line::Chat(line) => Some(line.chat.id.key()),
        _ => None,
    });
    pc.chain(state.waits.servers.iter().map(|(id, _)| id.as_str()))
        .collect()
}

/// Where to go from `shown`. From a session that does not wait, F8 goes to
/// the first and Shift+F8 to the last.
fn next<'a>(all: &[&'a str], shown: Option<&str>, back: bool) -> Option<&'a str> {
    let listed = shown.and_then(|shown| all.iter().find(|id| **id == shown));
    match listed {
        Some(at) => step_round(all, at, back),
        None if back => all.last().copied(),
        None => all.first().copied(),
    }
}

/// Does F8 of this frame, and draws the line that says none waits.
pub(super) fn keys(ui: &Ui, state: &mut DeckUi, menu_was_open: bool, mini: bool) {
    let id = Id::new("fleet-next-wait-none");
    let now = ui.input(|i| i.time);
    let back = ui.input(|i| asked(&i.events));
    if let Some(back) = back {
        if !keys::busy(ui, state, menu_was_open) && !ui.ctx().text_edit_focused() {
            let none = !show(state, back);
            ui.data_mut(|data| {
                if none {
                    data.insert_temp(id, now);
                } else {
                    data.remove::<f64>(id);
                }
            });
        }
    }
    let since = ui.data(|data| data.get_temp::<f64>(id));
    // The column of mini mode has no room for words.
    if !mini && walk::still_copied(ui, since, now) {
        let view = ui.clip_rect();
        let under = pos2(view.right() - 8.0, view.top() + super::header::HEIGHT);
        let tokens = Tokens::get(ui.ctx());
        walk::said_copied(ui, Rect::from_min_max(under, under), NONE, &tokens);
    }
}

/// Picks the row of the next waiting session. False when none waits.
fn show(state: &mut DeckUi, back: bool) -> bool {
    let shown = match &state.selected {
        Some(Pick::Chat(id) | Pick::Sub { id, .. }) => Some(id.as_str()),
        _ => None,
    };
    let Some(id) = next(&waiting(state), shown, back).map(str::to_string) else {
        return false;
    };
    let server = state.waits.servers.iter().find(|(of, _)| *of == id);
    if let Some((_, target)) = server.cloned() {
        // Its row may not have been drawn, on this tab or ever.
        page::runs_on(state, &id, &target);
    }
    state.selected = Some(Pick::Chat(id));
    state.scroll_to_selected = true;
    state.keyboard = true;
    // A project opened on the Tasks tab does not stay in front of it.
    state.page.walk.follow_chat();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::fleet::servers::Target;

    #[test]
    fn it_goes_round_the_waiting_ones_and_starts_at_an_end() {
        let all = ["a", "b", "c"];
        assert_eq!(next(&all, Some("a"), false), Some("b"));
        assert_eq!(next(&all, Some("c"), false), Some("a"), "round");
        assert_eq!(next(&all, Some("a"), true), Some("c"), "round back");
        for other in [None, Some("x")] {
            assert_eq!(next(&all, other, false), Some("a"));
            assert_eq!(next(&all, other, true), Some("c"));
        }
        assert_eq!(next(&["a"], Some("a"), false), Some("a"), "the only one");
        assert_eq!(next(&[], Some("a"), false), None);
    }

    #[test]
    fn a_server_chat_is_picked_with_its_server() {
        let mut state = DeckUi::default();
        let target = Target {
            server: "home9".into(),
            folder: None,
            title: "A chat there".into(),
        };
        state.waits.servers = vec![("s1".into(), target)];
        assert!(show(&mut state, false));
        assert_eq!(state.selected, Some(Pick::Chat("s1".into())));
        assert_eq!(page::away(&state, "s1"), Some(("A chat there", "home9")));
    }
}
