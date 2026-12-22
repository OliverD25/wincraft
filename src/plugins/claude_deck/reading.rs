//! Reading the chats into the window's state: what the agents tell, the open
//! chat windows, the servers' jobs, the forks and the news. The window
//! does it while it shows; while ClaudeDeck is hidden in the tray, the
//! plugin's timer does it on the host thread (`tray_home`).

use std::time::Instant;

use deck_engine::time::now_ms;

use crate::core::agents::engine;
use crate::core::{animations, claude_windows};

use super::arrange::arrange;
use super::data;
use super::demo;
use super::forks;
use super::keep;
use super::news;
use super::servers;
use super::store;
use super::window::DeckUi;

/// Builds the chats again from what was read last. `cold_ms` is the cold
/// time ("Cold after").
pub(super) fn read(state: &mut DeckUi, cold_ms: u64) {
    if demo::on() {
        return demo::read(state, cold_ms);
    }
    state.built = Some(Instant::now());
    state.started.get_or_insert_with(Instant::now);
    state.animate = animations::on();
    let now = now_ms();
    let known = engine().chats(now);
    let windows = claude_windows::latest();
    state.seen.note(&windows, claude_windows::foreground(), now);
    let (chats, waits) = data::chats(
        &known,
        &windows,
        &state.seen,
        state.servers.aliases(),
        (now, cold_ms),
    );
    state.chats = chats;
    state.servers.waits = waits;
    servers::jobs::refresh(&mut state.servers, &mut state.chats, engine(), now);
    forks::add_rows(&mut state.chats, now, cold_ms);
    servers::busy::warn_pc(&mut state.chats, &state.servers.views());
    if state.written.is_none() {
        let (saved, writable) = store::load(&store::path()).start();
        state.written = Some(saved.clone());
        state.saved = saved;
        state.writable = writable;
    }
    // Before the first read every kept chat would look deleted.
    if !known.is_empty() {
        add_kept(state, &windows, (now, cold_ms));
    }
    state.archived = data::archived(&state.chats);
    news::refresh(state, &known, engine(), now);
    let stats_open = state.news.tab == news::Tab::Stats;
    state.stats.tick(engine(), stats_open);
    // Before the first read there are no chats yet; arranging then would
    // count every saved chat as gone.
    if !state.chats.is_empty() {
        state.saved = arrange(&state.saved, &state.chats, now, cold_ms);
        keep::note_names(&mut state.saved, &state.chats);
    }
    keep::share(&state.saved.kept);
}

/// The rows of the kept chats the Claude app archived or no longer has.
/// The archived chats are read only when a kept chat is missing.
fn add_kept(
    state: &mut DeckUi,
    windows: &[claude_windows::ChatWindow],
    (now, cold_ms): (u64, u64),
) {
    let missing = keep::missing(&state.chats, &state.saved.kept);
    if missing.is_empty() {
        return;
    }
    let archived = keep::archived_chats(&missing, now);
    let (rows, _) = data::chats(
        &archived,
        windows,
        &state.seen,
        state.servers.aliases(),
        (now, cold_ms),
    );
    keep::add_rows(&mut state.chats, rows, &missing, &state.saved.kept);
}
