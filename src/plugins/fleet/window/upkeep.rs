//! Keeping the window's state: building the lines, forgetting on close, refreshing from the host, writing the arrangement and the place, and when to draw next.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::core::agents::engine;
use crate::core::claude_windows;
use crate::core::ui_bridge::{HostChannel, HostRequest};

use super::super::arrange::hidden_chats;
use super::super::demo;
use super::super::front;
use super::super::listed;
use super::super::maximize;
use super::super::model::{self, Chat, Line, View};
use super::super::no_windows;
use super::super::open_app;
use super::super::order::{self, Times};
use super::super::place;
use super::super::projects;
use super::super::reading;
use super::super::select;
use super::super::store;
use super::super::subs::view::View as SubsView;
use super::super::taskbar;
use super::super::ID;
use super::{Cache, DeckUi, Pick, ASK_EVERY, BUILD_EVERY, FIRST_EVERY, FIRST_FOR};

/// Builds the lines again when the chats, the arrangement or the view
/// changed since they were built last, and sorts the Inbox and the projects, on
/// every tab.
pub(in crate::plugins::fleet) fn build(
    state: &mut DeckUi,
    settings: &super::super::Settings,
    now: u64,
) {
    build_lines(state, settings, now);
    state.projects.on = settings.projects;
    projects::tab::track(state);
    super::super::family::read_words(state, settings.mini);
    super::super::handled_rows::track(state, now);
}

fn build_lines(state: &mut DeckUi, settings: &super::super::Settings, now: u64) {
    let says = no_windows::says(state, settings.only_open);
    let only_open = no_windows::only_open(state, settings.only_open);
    let stays = state.last_list.stays();
    let view_now = (only_open, state.hidden_open, state.add_open);
    let projects = projects::shown(state, settings);
    state.subs.steady = settings.subs_right == SubsView::Buttons;
    let cache = &state.cache;
    let same = cache.built.is_some() && cache.built == state.built && cache.view == view_now;
    let same_agent = cache.agent.as_deref() == state.agents.only(settings.mini);
    let same_own = cache.favorites == state.favorites.list && cache.projects == projects;
    let same_order = !cache.late || state.rows_rest;
    let steady = settings.subs_list == SubsView::Buttons;
    let same_own = same_own && cache.steady == steady;
    let same_own = same_own && cache.says == says && cache.stays == stays;
    let same = same && cache.mini == settings.mini && cache.named.as_deref() == state.named();
    if same && same_agent && same_own && same_order && cache.saved == state.saved {
        return;
    }
    let view = View {
        only_open,
        stays: Arc::clone(&stays),
        hidden_open: state.hidden_open,
        add_open: state.add_open,
        subs_open: false,
        attic: Arc::clone(&state.family.attic),
        saved: state.saved.clone(),
        times: Some(sort_times(state)),
        favorites: state.favorites.list.clone(),
        named: state.named().map(str::to_string),
    };
    open_app::show_opening(&mut state.chats);
    state.waits = super::super::waits::build(&state.chats, &state.archived, &view, now);
    let chats = listed(state);
    let built = model::build(&state.chats, &state.archived, &view, now);
    let shown = chats
        .iter()
        .filter(|chat| built.listed.contains(chat.id.key()));
    state.agents.look(shown);
    let lines = super::super::find::of_agent(state, settings, now).unwrap_or(built.lines);
    let lines = match steady {
        true => super::super::subs::as_made(lines),
        false => lines,
    };
    let mut lines = lines;
    if settings.mini {
        // A column of marks: what the user hid is told beside the main chat.
        lines.retain(|line| !matches!(line, Line::HiddenSubs(_)));
    }
    state.cache = Cache {
        built: state.built,
        saved: view.saved,
        view: view_now,
        mini: settings.mini,
        steady,
        named: view.named,
        blocks: built.blocks,
        times: Arc::clone(&state.cache.times),
        sorted: state.cache.sorted,
        late: state.cache.late,
        agent: state.agents.only(settings.mini).map(str::to_string),
        favorites: view.favorites.clone(),
        projects,
        lines: Arc::new(lines),
        counts: listed::counts(&chats, &built.listed),
        waiting_ids: select::waiting_ids(&chats),
        says,
        stays,
    };
}

/// The times to sort the rows by: those of the last build while no row may
/// move. The search and the filter by agent take them from the cache.
fn sort_times(state: &mut DeckUi) -> Arc<Times> {
    let times = order::times(&state.chats, &state.saved);
    let cache = &mut state.cache;
    let same = times == *cache.times;
    cache.late = !same && state.rows_rest && cache.sorted > 0;
    if !same && !cache.late {
        cache.times = Arc::new(times);
        cache.sorted += 1;
    }
    Arc::clone(&cache.times)
}

/// Whether the list was arranged, folded or unfolded since its lines were
/// built.
pub(in crate::plugins::fleet) fn lines_are_old(state: &DeckUi) -> bool {
    let cache = &state.cache;
    let (_, hidden_open, add_open) = cache.view;
    (hidden_open, add_open) != (state.hidden_open, state.add_open)
        || cache.favorites != state.favorites.list
        || cache.saved != state.saved
}

/// Keeps the place, and stops what only an open window needs: the jobs
/// it wanted read and the list of open chat windows.
pub(in crate::plugins::fleet) fn forget(state: &mut DeckUi) {
    front::stop();
    super::super::monitor_keys::off("Fleet closed");
    if state.window != 0 {
        keep_place(state);
        taskbar::release(state.window);
    }
    claude_windows::set_wanted(false);
    engine().watch(&[]);
    claude_windows::clear();
    claude_windows::set_rows(Default::default());
    commit(state);
    super::super::chat_tabs::save_now(state);
    no_windows::let_go(state);
    *state = DeckUi {
        kept: state.kept,
        saved: std::mem::take(&mut state.saved),
        written: state.written.take(),
        writable: state.writable,
        // The row used last is selected when the hotkey opens it again.
        selected: state.selected.take(),
        news: state.news.carry(),
        handled: std::mem::take(&mut state.handled),
        last_list: std::mem::take(&mut state.last_list),
        inbox: state.inbox.carry(),
        parts: std::mem::take(&mut state.parts),
        page: state.page.carry(),
        chat_tabs: state.chat_tabs.carry(),
        favorites: super::super::favorites::Favs {
            quick: std::mem::take(&mut state.favorites.quick),
            ..Default::default()
        },
        ..DeckUi::default()
    };
}

pub(super) fn save(to_host: &HostChannel, key: &str, on: bool) {
    to_host.send(HostRequest::SetSetting {
        plugin: ID.to_string(),
        key: key.to_string(),
        value: Value::Bool(on),
    });
}

/// Asks the host for fresh data, and builds the chats again from what was
/// read last. `only_open` is the setting "Only open windows".
pub(super) fn refresh(
    state: &mut DeckUi,
    to_host: &HostChannel,
    (cold_ms, only_open): (u64, bool),
) {
    if !demo::on() && state.asked.is_none_or(|at| at.elapsed() >= ASK_EVERY) {
        state.asked = Some(Instant::now());
        claude_windows::set_wanted(true);
        to_host.send(HostRequest::FleetRefresh);
    }
    if state
        .built
        .is_some_and(|at| at.elapsed() < build_every(state))
    {
        return;
    }
    reading::read(state, cold_ms, only_open);
    open_app::send_pending_clears(to_host);
    keep_place(state);
}

/// How often the list is built again from what was read.
fn build_every(state: &DeckUi) -> Duration {
    let young = |at: Instant| at.elapsed() < FIRST_FOR;
    if state.chats.is_empty() && state.started.is_some_and(young) {
        FIRST_EVERY
    } else {
        BUILD_EVERY
    }
}

/// The id and name of the picked chat, when the Claude app can show it.
pub(super) fn picked_chat(state: &DeckUi) -> Option<(String, String)> {
    let Some(Pick::Chat(id)) = &state.selected else {
        return None;
    };
    // Also a chat with no line now: a sub-session, or one in a folded group.
    let chat = state.chats.iter().find(|chat| chat.id == *id)?;
    let line = model::ChatLine::of(chat.clone());
    super::super::menu::can_show_in_app(&line).then(|| (chat.id.to_string(), chat.title.clone()))
}

/// Writes the arrangement when it changed.
pub(in crate::plugins::fleet) fn commit(state: &mut DeckUi) {
    if !state.writable || state.written.as_ref() == Some(&state.saved) || state.written.is_none() {
        return;
    }
    store::save(&store::path(), &state.saved);
    state.written = Some(state.saved.clone());
}

/// The chats that are not hidden, for the header's counts.
fn listed(state: &DeckUi) -> Vec<Chat> {
    listed_where(state, |_| true)
}

/// The listed chats that pass `keep`; only those are copied.
pub(in crate::plugins::fleet) fn listed_where(
    state: &DeckUi,
    keep: impl Fn(&Chat) -> bool,
) -> Vec<Chat> {
    let hidden = hidden_chats(&state.chats, &state.saved.hidden);
    state
        .chats
        .iter()
        .enumerate()
        .filter(|(at, chat)| !hidden.contains(at) && keep(chat))
        .map(|(_, chat)| chat.clone())
        .collect()
}

/// Saves the window's place and size when they changed; never the
/// column's or the maximized one, so the full place comes back after mini mode.
pub(in crate::plugins::fleet) fn keep_place(state: &mut DeckUi) {
    if state.mini_on == Some(true) || state.full.is_some() {
        return;
    }
    let maximized = maximize::is(state.window);
    let now = if maximized {
        maximize::kept(state.kept, state.window)
    } else {
        place::read(state.window)
    };
    let Some(now) = now else {
        return;
    };
    if state.kept != Some(now) {
        state.kept = Some(now);
        place::save(&place::path(), now);
        if !maximized {
            super::super::monitors::remember(now);
        }
    }
}

/// The time the moving marks follow, None while they stand still: the
/// setting, with Windows' animation effects for Follow Windows.
pub(in crate::plugins::fleet) fn mark_clock(
    state: &DeckUi,
    animate: super::super::motion::Animate,
) -> Option<f32> {
    super::super::motion::clock(
        state.started,
        super::super::motion::moving(animate, state.animate),
    )
}

/// The longest wait before the list looks again which window is in front:
/// slower after a minute without input (`idle_ms` since the last input).
pub(in crate::plugins::fleet) fn front_every(idle_ms: u64) -> Duration {
    if idle_ms < crate::core::clock::WATCHED_MS {
        super::FRONT_EVERY
    } else {
        super::FRONT_IDLE_EVERY
    }
}

/// When to paint next: 20 times a second while a moving mark was `drawn`
/// in view and the user touched the PC `idle_ms` ago, less than a minute;
/// each second while a time counts seconds, else when fresh data is due.
pub(in crate::plugins::fleet) fn next_frame(
    state: &DeckUi,
    lines: &[Line],
    now: u64,
    drawn: bool,
    idle_ms: u64,
) -> Duration {
    if let Some(step) = super::super::motion::next_step(drawn, true, idle_ms) {
        return step;
    }
    let shown = lines.iter().filter_map(|line| match line {
        Line::Chat(chat) => Some(&chat.chat),
        _ => None,
    });
    // The first read takes a moment; look again soon until it is in.
    let mut wait = if state.chats.is_empty() {
        build_every(state)
    } else {
        ASK_EVERY
    };
    for chat in shown {
        if chat.since.is_some_and(|at| now.saturating_sub(at) < 60_000) {
            wait = BUILD_EVERY;
        }
    }
    wait
}
