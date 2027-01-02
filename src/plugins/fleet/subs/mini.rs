//! Mini mode is a column of marks for what goes on, so there a sub-session
//! has a place only while it works, asks or has a reply nobody saw, or when
//! the user wants it there always. The full window lists them all.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use deck_engine::list::listed::is_wanted;
use deck_engine::list::subs::{automatic, is_hidden};

use super::super::model::Line;
use super::super::window::DeckUi;
use super::super::Settings;
use super::picked_id;

/// A mark stays this long after its last reason ended, so one that stops and
/// starts again does not blink.
const STAYS_MS: u64 = 5_000;

/// Works out which sub-sessions have a place: also the picked one, all of
/// them while rows may not move, and each a few seconds after its reason
/// ended.
pub(in crate::plugins::fleet) fn follow(state: &mut DeckUi, settings: &Settings, now: u64) {
    let before = std::mem::take(&mut state.subs.wanted);
    if !settings.mini {
        state.subs.busy = None;
        return;
    }
    let picked = picked_id(state);
    let mut wanted = HashMap::new();
    for chat in state.chats.iter().filter(|chat| chat.parent.is_some()) {
        let id = chat.id.key();
        if is_hidden(&state.saved, chat) {
            continue;
        }
        let last = before.get(id).copied();
        let stays = last.is_some() && (state.rows_rest || picked == Some(id));
        if stays || automatic(chat.mark, chat.news) || is_wanted(&state.saved, id) {
            wanted.insert(id.to_string(), now);
        } else if let Some(last) = last.filter(|last| now.saturating_sub(*last) < STAYS_MS) {
            wanted.insert(id.to_string(), last);
        }
    }
    let busy: BTreeSet<String> = wanted.keys().cloned().collect();
    state.subs.wanted = wanted;
    if state.subs.busy.as_deref() != Some(&busy) {
        state.subs.busy = Some(Arc::new(busy));
    }
}

/// The lines without those that have no place in mini mode.
pub(in crate::plugins::fleet) fn lines(state: &DeckUi, mut lines: Vec<Line>) -> Vec<Line> {
    if let Some(busy) = &state.subs.busy {
        lines.retain(|line| match line {
            Line::Chat(row) => row.depth == 0 || busy.contains(row.chat.id.key()),
            Line::HiddenSubs(_) => false,
            _ => true,
        });
    }
    lines
}
