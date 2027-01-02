//! Reading the chats into the window's state: the engine's picture of the
//! list, with Fleet's own rows, and what is built beside it (the news,
//! the statistics). The window does it while it shows; while Fleet is
//! hidden in the tray, the plugin's timer does it on the host thread
//! (`tray_home`).

use std::sync::Arc;
use std::time::Instant;

use deck_engine::engine::Engine;
use deck_engine::snapshot::{Given, Shown, Snapshot};
use deck_engine::time::now_ms;

use crate::core::agents::engine;
use crate::core::clock::tick_ms;
use crate::core::{animations, claude_windows};

use super::data::Own;
use super::demo;
use super::family;
use super::keep;
use super::news;
use super::no_windows;
use super::store;
use super::window::DeckUi;

/// Builds the chats again from what was read last. `cold_ms` is the cold
/// time ("Cold after"), `only_open` the setting "Only open windows".
pub(super) fn read(state: &mut DeckUi, cold_ms: u64, only_open: bool) {
    engine().unwatched(false);
    // The next look while hidden starts from what the window left.
    state.hidden_built = None;
    build(state, cold_ms, only_open);
    let stats_open = state.news.tab == news::Tab::Stats;
    if !demo::on() {
        state.stats.tick(engine(), stats_open);
    }
}

/// The same while the window is hidden.
pub(super) fn read_hidden(state: &mut DeckUi, cold_ms: u64, only_open: bool) {
    build(state, cold_ms, only_open);
    if !demo::on() {
        state.stats.tick_hidden(engine());
    }
}

/// Notes the chats whose window the user has in front now.
pub(super) fn note_seen(state: &mut DeckUi) {
    let windows = claude_windows::latest();
    let shown = claude_windows::shown(&windows, &claude_windows::waits());
    look(state, &shown, now_ms());
}

fn look(state: &mut DeckUi, shown: &[Shown], now: u64) {
    let front = claude_windows::foreground();
    let front = (front != 0).then(|| front.into());
    state.seen.note(shown, front, now);
}

fn build(state: &mut DeckUi, cold_ms: u64, only_open: bool) {
    if demo::on() {
        return demo::read(state, cold_ms);
    }
    state.animate = animations::on();
    begin(state);
    let now = now_ms();
    let open = claude_windows::latest_read();
    let windows = open.as_ref().map_or(&[][..], |open| &open.windows);
    let shown = claude_windows::shown(windows, &claude_windows::waits());
    look(state, &shown, now);
    let snapshot = engine().snapshot(
        Given {
            shown: &shown,
            seen: &state.seen,
            saved: &state.saved,
            times: (now, cold_ms),
        },
        &mut Own::new(&mut state.servers, (now, cold_ms)),
    );
    take(state, snapshot, engine(), (now, only_open), open.as_ref());
}

/// Notes the read, and loads the user's arrangement on the first one.
pub(super) fn begin(state: &mut DeckUi) {
    state.built = Some(Instant::now());
    state.started.get_or_insert_with(Instant::now);
    if state.written.is_none() {
        let (saved, writable) = store::load(&store::path()).start();
        state.written = Some(saved.clone());
        state.saved = saved;
        state.writable = writable;
        super::one_list::step(state);
        super::own_order::begin(state, &store::path());
    }
}

fn take(
    state: &mut DeckUi,
    snapshot: Snapshot,
    engine: &Engine,
    (now, only_open): (u64, bool),
    open: Option<&claude_windows::Open>,
) {
    state.chats = snapshot.chats;
    state.archived = snapshot.archived;
    state.saved = snapshot.saved;
    let known = snapshot.known.iter().map(|known| &known.record);
    state.family.started = known
        .filter(|record| record.started)
        .map(|record| record.id.to_string())
        .collect();
    state.family.attic = Arc::new(snapshot.attic);
    super::own_order::step(state, &snapshot.known, now);
    no_windows::follow(state, only_open, open, tick_ms());
    family::leave_out(state, only_open);
    news::refresh(state, &snapshot.known, engine, now);
    keep::share(&state.saved.kept);
}
