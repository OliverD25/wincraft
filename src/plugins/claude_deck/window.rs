//! ClaudeDeck's own window, drawn with egui on the UI thread: a slim frame
//! with no Windows title bar, the header, and the list. It is dragged by
//! the header, resized by its edges, and comes back at the same place and
//! size. While it is open it asks the host for fresh data every few
//! seconds; it repaints only for that, for the times, for the turning
//! ring of a working chat when Windows allows animations, when another
//! window comes to the front (`front`), and for the
//! short fade step. The list's lines are built again only when the chats,
//! the arrangement or the view changed.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{pos2, vec2, Color32, Rect, Ui};
use serde_json::Value;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;

use crate::core::claude_jobs;
use crate::core::claude_sessions;
use crate::core::claude_windows;
use crate::core::theme::{self, Tokens};
use crate::core::traits::{PluginWindow, WindowFrame};
use crate::core::ui_bridge::{ArrangeAction, HostChannel, HostRequest};
use crate::ui::reveal::Reveal;
use crate::ui::widgets::{focus, text};

use super::arrange::hidden_chats;
use super::edges;
use super::fade::Fade;
use super::front;
use super::header::{self, Click};
use super::mini;
use super::model::{self, Archived, Chat, Line, Mark, View};
use super::modes::{fade_step, give_back, keep_min_size, min_size, switch_mode, tell_tray};
use super::news;
use super::no_windows;
use super::open_app;
use super::place::{self, Place};
use super::quick;
use super::reading;
use super::reveal;
use super::rows::Look;
use super::select;
use super::servers::Deck;
use super::status::Seen;
use super::store::{self, Saved};
use super::taskbar;
use super::tray_home::{self, rules::hides};
use super::{Handle, ID, MINI_KEY, ONLY_OPEN_KEY, STAY_ON_TOP_KEY};

pub const WINDOW_ID: &str = "deck";
pub(super) const TITLE: &str = "WinCraft \u{b7} ClaudeDeck";
pub(super) const SIZE: [f32; 2] = [360.0, 480.0];
pub(super) const MIN_SIZE: [f32; 2] = [220.0, 90.0];
/// How often the host is asked to read the chats again; the reader itself
/// reads at most this often too.
const ASK_EVERY: Duration = claude_sessions::READ_EVERY;
/// How often the list is built again from what was read.
const BUILD_EVERY: Duration = Duration::from_secs(1);
/// How often the list looks which window is in front.
const FRONT_EVERY: Duration = Duration::from_millis(400);
const EMPTY_SIZE: f32 = 13.0;
const EMPTY_PAD: f32 = 28.0;

const EMPTY: &str = "No Claude chats yet.\nChats show here when Claude Code runs.";
const NONE_OPEN: &str = "No chat has a window open.";

/// A line the keyboard or a drag acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Chat(String),
    Group(String),
    /// The cold header.
    Cold,
}

/// A group whose name is being changed.
pub(super) struct Rename {
    pub id: String,
    pub text: String,
    /// The text is to be selected whole on the next frame.
    pub fresh: bool,
    /// The field has had the keyboard; losing it again saves.
    pub focused: bool,
}

/// The lines built last, and what they were built from.
#[derive(Default)]
pub(super) struct Cache {
    built: Option<Instant>,
    saved: Saved,
    view: (bool, bool, bool, u64),
    pub(super) lines: Arc<Vec<Line>>,
    pub(super) counts: Vec<(Mark, usize)>,
    pub(super) waiting: usize,
    pub(super) waiting_ids: Vec<String>,
    /// No chat window is open, so all chats show (design section 23).
    pub(super) all_shown: bool,
}

#[derive(Default)]
pub(super) struct DeckUi {
    pub window: isize,
    pub(super) placed: bool,
    pub(super) focus_wanted: bool,
    /// Hidden until it is in its place, then covered until it has drawn.
    pub(super) reveal: Reveal,
    pub(super) closed: bool,
    pub(super) asked: Option<Instant>,
    pub(super) built: Option<Instant>,
    pub chats: Vec<Chat>,
    pub(super) archived: Archived,
    pub(super) animate: bool,
    /// The user's arrangement, and the copy last written to its file
    /// (None until the file was read).
    pub saved: Saved,
    pub(super) written: Option<Saved>,
    pub(super) writable: bool,
    pub hidden_open: bool,
    pub selected: Option<Pick>,
    pub scroll_to_selected: bool,
    pub drag: Option<Pick>,
    pub renaming: Option<Rename>,
    /// The note box open on a chat's row.
    pub(super) noting: Option<super::note::NoteEdit>,
    /// A rename or a note ended this frame: its Enter or Esc is not the
    /// list's.
    pub renamed: bool,
    /// The keyboard asked for this line's menu.
    pub menu_for: Option<Pick>,
    pub menu_at: Option<egui::Pos2>,
    pub menu_key_down: bool,
    pub(super) border: Option<Color32>,
    pub(super) kept: Option<Place>,
    pub(super) started: Option<Instant>,
    pub(super) seen: Seen,
    /// The keyboard is in use: the rows show their digits.
    pub keyboard: bool,
    /// When the hotkey opened the window and the keyboard has not reached
    /// it yet (`keeps_keyboard`).
    pub(super) keyboard_coming: Option<Instant>,
    /// The chat ids the digits 1 to 9 pick, top to bottom.
    pub digit_rows: Vec<String>,
    /// The hotkey opened the window: select the row it should.
    select_on_open: bool,
    /// The window in front when the list last looked, once chats are in.
    pub(super) front_seen: Option<isize>,
    /// The row the window in front named when the list last looked.
    pub(super) front_pick: Option<Pick>,
    /// The window in front when the hotkey was pressed.
    pub(super) before: Option<isize>,
    /// The mode the window has now; None before the first frame.
    pub(super) mini_on: Option<bool>,
    pub(super) mini_size: Option<egui::Vec2>,
    /// The mini mode's hover panel shows once it has drawn.
    pub(super) mini_hover: crate::ui::reveal::Immediate,
    pub(super) quick: quick::Quick,
    /// The mode and scale the smallest size was last sent for.
    pub(super) min_for: Option<(bool, f32)>,
    pub(super) fade: Fade,
    pub(super) waiting_before: Vec<String>,
    pub(super) cache: Cache,
    pub(super) tip_sent: Option<Option<(usize, usize)>>,
    /// The homelab servers; dropping it stops reading them.
    pub(super) servers: Deck,
    /// The News tab.
    pub(super) news: news::NewsUi,
    /// The Stats tab and the token bars.
    pub(super) stats: super::stats::StatsUi,
    /// The search box and what it found.
    pub(super) find: super::find::Find,
    /// The Waits for you tab's chats, built with the list.
    pub(super) waits: super::waits::Waits,
}

pub struct DeckWindow {
    shared: Handle,
    state: Arc<Mutex<DeckUi>>,
    /// The pin and the mini mode as read last, for a frame whose locks
    /// were busy: a changed builder would move or resize the window.
    look: (bool, bool),
}

impl DeckWindow {
    pub fn new(shared: Handle, state: Arc<Mutex<DeckUi>>) -> Self {
        Self {
            shared,
            state,
            look: (true, false),
        }
    }
}

pub(super) fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("wincraft-claude-deck")
}

impl PluginWindow for DeckWindow {
    fn id(&self) -> &'static str {
        WINDOW_ID
    }

    /// The hotkey again: brings the window to the front, or closes it when
    /// it is already in front. Brought by the hotkey, it selects the chat
    /// that waits longest and remembers the window that was in front.
    fn open(&mut self) {
        let Ok(mut shared) = self.shared.lock() else {
            return;
        };
        let by_hotkey = shared.by_hotkey.take();
        let keep_open = std::mem::take(&mut shared.keep_open);
        if let Ok(mut state) = self.state.lock() {
            if tray_home::open_asked(&mut shared, &mut state) {
                return;
            }
            let in_front = tray_home::in_front_now(&mut shared, &state);
            if hides(true, in_front, keep_open) {
                if !tray_home::hides_instead(&mut shared, &mut state) {
                    state.closed = true;
                }
            } else {
                tray_home::unhide(&mut shared, &mut state);
                if state.window != 0 && unsafe { IsIconic(state.window as HWND) } != 0 {
                    reveal::restore(&mut state);
                }
                state.focus_wanted = true;
            }
            if let Some(id) = shared.pick_wanted.take() {
                state.selected = Some(Pick::Chat(id));
                state.scroll_to_selected = true;
            }
            if let Some(before) = by_hotkey.filter(|_| !in_front) {
                state.before = Some(before).filter(|hwnd| *hwnd != state.window);
                state.select_on_open = true;
                state.keyboard = true;
                state.keyboard_coming = Some(Instant::now());
            }
        }
    }

    fn close(&mut self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.open = false;
        }
        if let Ok(mut state) = self.state.lock() {
            forget(&mut state);
        }
    }

    fn is_open(&self) -> bool {
        self.shared.lock().is_ok_and(|shared| shared.open)
    }

    fn show(&mut self, ctx: &egui::Context, frame: &WindowFrame) {
        // Never waits for a lock: the host thread may hold one (`reveal`).
        if let Some(look) = reveal::main_frame(ctx, &self.shared, &self.state, frame.palette_hwnd) {
            if look != self.look {
                // The window's next frame sets the new pin (`keep_level`).
                ctx.request_repaint_of(viewport_id());
            }
            self.look = look;
        }
        let (on_top, mini) = self.look;
        // No window level here: `keep_level` sets it without the blink a
        // level change through winit causes.
        let mut builder = egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_decorations(false)
            .with_resizable(true)
            .with_inner_size(SIZE)
            .with_min_inner_size(min_size(mini))
            // Shown by `reveal` once it is in its place.
            .with_visible(false);
        builder = builder.with_icon(taskbar::window_icon());
        let shared = Arc::clone(&self.shared);
        let state = Arc::clone(&self.state);
        let palette = frame.palette_hwnd;
        let to_host = Arc::clone(&frame.to_host);
        ctx.show_viewport_deferred(viewport_id(), builder, move |ui, _class| {
            focus::track(ui.ctx());
            let (Ok(mut shared), Ok(mut state)) = (shared.lock(), state.lock()) else {
                return;
            };
            // egui can draw the window once more after it was closed. That
            // frame must not find the dying window and mark it as placed.
            if !shared.open || shared.home.hidden {
                return;
            }
            let tokens = Tokens::get(ui.ctx());
            reveal::find_and_place(&mut state, palette, &tokens);
            if tray_home::keep_style(&mut shared, state.window) {
                reveal::covered_again(&mut state);
            }
            tray_home::keep_level(&mut shared, state.window, on_top);
            reveal::on_window_frame(ui.ctx(), &mut state, &to_host);
            let repaint = ui.ctx().clone();
            let wake = Arc::new(move || repaint.request_repaint_of(viewport_id()));
            state.servers.tick(&shared.settings.servers, wake);
            state.servers.cold.set(shared.settings.cold_ms());
            refresh(&mut state, &to_host, shared.settings.cold_ms());
            let settings = shared.settings.clone();
            let now = claude_sessions::now_ms();
            build(&mut state, &settings, now);
            let lines = super::find::lines(&mut state, &settings, now);
            let needle = state.find.needle();
            let counts = state.cache.counts.clone();
            if state.select_on_open && !state.chats.is_empty() {
                state.select_on_open = false;
                state.selected = select::open_pick(&lines, state.selected.as_ref());
                state.scroll_to_selected = true;
            }
            front::listen(ui.ctx());
            front::follow(&mut state, &lines);
            keep_min_size(ui.ctx(), &mut state, settings.mini);
            switch_mode(ui.ctx(), &mut state, settings.mini, &lines);
            let clock = mark_clock(&state, settings.animate);
            let shares = Arc::clone(&state.stats.rows);
            let menu_was_open = egui::Popup::is_any_open(ui.ctx());
            let mut clicked = None;
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(tokens.window_bg))
                .show(ui, |ui| {
                    let full = ui.max_rect();
                    let look = Look {
                        tokens: &tokens,
                        settings: &settings,
                        now,
                        clock,
                        shares: &shares,
                        find: &needle,
                    };
                    if settings.mini {
                        if mini::show(ui, &lines, &look, &mut state, &to_host) {
                            clicked = Some(Click::Mini);
                        }
                        return;
                    }
                    let top = Rect::from_min_size(full.min, vec2(full.width(), header::HEIGHT));
                    clicked = header::show(ui, top, &counts, &settings, &tokens, &mut state.quick);
                    let rest = Rect::from_min_max(pos2(full.left(), top.bottom()), full.max);
                    news::draw::body(ui, rest, &lines, &look, &mut state, &to_host);
                });
            if settings.mini {
                state.digit_rows = mini::first_nine(&lines);
            } else {
                edges::resize(ui);
            }
            let (any_click, focused) = ui.ctx().input(|i| (i.pointer.any_click(), i.focused));
            if focused {
                state.keyboard_coming = None;
            }
            let waited = state.keyboard_coming.map(|at| at.elapsed());
            if !keeps_keyboard(any_click, focused, waited) {
                state.keyboard = false;
                state.keyboard_coming = None;
            }
            let asked = news::keys::keys(
                ui,
                &lines,
                &mut state,
                &to_host,
                menu_was_open,
                (now, settings.mini),
            );
            if asked.give_back {
                give_back(&mut state, &to_host);
            }
            if asked.mini {
                clicked = Some(Click::Mini);
            }
            if asked.hide {
                clicked = Some(Click::Minimize);
            }
            if asked.quick || std::mem::take(&mut shared.quick_wanted) {
                state.quick.by_key = true;
            }
            if let Some(pick) = quick::show(ui, &mut state, &settings, &tokens) {
                clicked = quick::apply(&mut shared.settings, pick, &to_host).or(clicked);
            }
            commit(&mut state);
            shared.picked = picked_chat(&lines, &state);
            match clicked {
                Some(Click::OnlyOpen) => {
                    shared.settings.only_open = !settings.only_open;
                    save(&to_host, ONLY_OPEN_KEY, shared.settings.only_open);
                }
                Some(Click::Pin) => {
                    shared.settings.stay_on_top = !settings.stay_on_top;
                    save(&to_host, STAY_ON_TOP_KEY, shared.settings.stay_on_top);
                }
                Some(Click::Mini) => {
                    shared.settings.mini = !settings.mini;
                    save(&to_host, MINI_KEY, shared.settings.mini);
                    ui.ctx().request_repaint();
                }
                Some(Click::Minimize) if tray_home::hides_instead(&mut shared, &mut state) => {}
                Some(Click::Minimize) => {
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                Some(Click::Close) => state.closed = true,
                None => {}
            }
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                state.closed = true;
            }
            if state.closed && tray_home::hides_instead(&mut shared, &mut state) {
                return;
            }
            if state.closed {
                shared.open = false;
                tell_tray(&mut shared, &mut state, None);
                forget(&mut state);
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
                return;
            }
            let counts = Some((state.cache.waiting, state.news.count));
            tell_tray(&mut shared, &mut state, counts);
            let fade_next = fade_step(ui.ctx(), &mut state, settings.fade);
            let drawn = super::motion::take_drawn(ui.ctx());
            let next = next_frame(&state, &lines, now, drawn);
            ui.ctx().request_repaint_after(
                fade_next
                    .map_or(next, |fade| fade.min(next))
                    .min(FRONT_EVERY),
            );
        });
    }
}

/// Builds the lines again when the chats, the arrangement or the view
/// changed since they were built last.
pub(super) fn build(state: &mut DeckUi, settings: &super::Settings, now: u64) {
    let all_shown = no_windows::all_shown(state, settings.only_open);
    let only_open = no_windows::only_open(settings.only_open, all_shown);
    let view_now = (
        only_open,
        settings.fold_cold,
        state.hidden_open,
        settings.cold_ms(),
    );
    let cache = &state.cache;
    let same = cache.built.is_some() && cache.built == state.built && cache.view == view_now;
    if same && cache.saved == state.saved {
        return;
    }
    let view = View {
        only_open,
        fold_cold: settings.fold_cold,
        hidden_open: state.hidden_open,
        saved: state.saved.clone(),
        cold_ms: settings.cold_ms(),
    };
    open_app::show_opening(&mut state.chats);
    let lines = model::lines(&state.chats, &state.archived, &view, now);
    state.waits = super::waits::build(&state.chats, &state.archived, &view, now);
    let listed = listed(state);
    state.cache = Cache {
        built: state.built,
        saved: view.saved,
        view: view_now,
        lines: Arc::new(lines),
        counts: model::counts(&listed, only_open),
        waiting: select::waiting(&listed, only_open),
        waiting_ids: select::waiting_ids(&listed),
        all_shown,
    };
}

/// Keeps the place, and stops what only an open window needs: the jobs
/// it wanted read and the list of open chat windows.
pub(super) fn forget(state: &mut DeckUi) {
    front::stop();
    if state.window != 0 {
        keep_place(state);
        taskbar::release(state.window);
    }
    claude_windows::set_wanted(false);
    claude_jobs::want_for_deck(Vec::new());
    claude_windows::publish(Vec::new());
    commit(state);
    *state = DeckUi {
        kept: state.kept,
        saved: std::mem::take(&mut state.saved),
        written: state.written.take(),
        writable: state.writable,
        // The row used last is selected when the hotkey opens it again.
        selected: state.selected.take(),
        news: state.news.carry(),
        ..DeckUi::default()
    };
}

fn save(to_host: &HostChannel, key: &str, on: bool) {
    to_host.send(HostRequest::SetSetting {
        plugin: ID.to_string(),
        key: key.to_string(),
        value: Value::Bool(on),
    });
}

/// Asks the host for fresh data, and builds the chats again from what was
/// read last.
fn refresh(state: &mut DeckUi, to_host: &HostChannel, cold_ms: u64) {
    if state.asked.is_none_or(|at| at.elapsed() >= ASK_EVERY) {
        state.asked = Some(Instant::now());
        claude_windows::set_wanted(true);
        to_host.send(HostRequest::ClaudeDeckRefresh);
    }
    if state.built.is_some_and(|at| at.elapsed() < BUILD_EVERY) {
        return;
    }
    reading::read(state, cold_ms);
    open_app::send_pending_clears(to_host);
    keep_place(state);
}

/// Writes the arrangement when it changed.
/// The id and name of the picked chat, when the Claude app can show it.
fn picked_chat(lines: &[Line], state: &DeckUi) -> Option<(String, String)> {
    let Some(Pick::Chat(id)) = &state.selected else {
        return None;
    };
    lines.iter().find_map(|line| match line {
        Line::Chat(c) if &c.chat.id == id && super::menu::can_show_in_app(c) => {
            Some((c.chat.id.clone(), c.chat.title.clone()))
        }
        _ => None,
    })
}

pub(super) fn commit(state: &mut DeckUi) {
    if !state.writable || state.written.as_ref() == Some(&state.saved) || state.written.is_none() {
        return;
    }
    store::save(&store::path(), &state.saved);
    state.written = Some(state.saved.clone());
}

/// The chats that are not hidden, for the header's counts.
pub(super) fn listed(state: &DeckUi) -> Vec<Chat> {
    let hidden = hidden_chats(&state.chats, &state.saved.hidden);
    state
        .chats
        .iter()
        .enumerate()
        .filter(|(at, _)| !hidden.contains(at))
        .map(|(_, chat)| chat.clone())
        .collect()
}

/// Saves the window's place and size when they changed; never the
/// column's, so the full place comes back after mini mode.
pub(super) fn keep_place(state: &mut DeckUi) {
    if state.mini_on == Some(true) {
        return;
    }
    let Some(now) = place::read(state.window) else {
        return;
    };
    if state.kept != Some(now) {
        state.kept = Some(now);
        place::save(&place::path(), now);
    }
}

/// The time the moving marks follow, None while they stand still: the
/// setting, with Windows' animation effects for Follow Windows.
pub(super) fn mark_clock(state: &DeckUi, animate: super::motion::Animate) -> Option<f32> {
    super::motion::clock(state.started, super::motion::moving(animate, state.animate))
}

/// When to paint next: 20 times a second while a moving mark was `drawn`
/// in view, each second while a time counts seconds, else when fresh data
/// is due.
pub(super) fn next_frame(state: &DeckUi, lines: &[Line], now: u64, drawn: bool) -> Duration {
    if let Some(step) = super::motion::next_step(drawn, true) {
        return step;
    }
    let shown = lines.iter().filter_map(|line| match line {
        Line::Chat(chat) => Some(&chat.chat),
        _ => None,
    });
    // The first read takes a moment; look again soon until it is in.
    let mut wait = if state.chats.is_empty() {
        BUILD_EVERY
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

pub(super) fn empty(ui: &mut Ui, tokens: &Tokens, filtered: bool) {
    empty_words(ui, tokens, if filtered { NONE_OPEN } else { EMPTY });
}

/// Words in the middle of an empty list, as the Chats tab draws them.
pub(super) fn empty_words(ui: &mut Ui, tokens: &Tokens, words: &str) {
    let mut job = text::job(
        words,
        theme::regular(EMPTY_SIZE),
        tokens.text_secondary,
        None,
    );
    job.halign = egui::Align::Center;
    job.wrap.max_width = (ui.max_rect().width() - 36.0).max(0.0);
    let galley = ui.painter().layout_job(job);
    let rect = ui.max_rect();
    ui.painter().galley(
        pos2(rect.center().x, rect.top() + EMPTY_PAD),
        galley,
        Color32::PLACEHOLDER,
    );
}

/// How long the keyboard may take to reach the window the hotkey opened.
const KEYBOARD_COMING: Duration = Duration::from_secs(1);

/// Whether the rows keep their digits this frame. A click or a window
/// without the keyboard ends them, but not while the keyboard is still on
/// its way to a window the hotkey just opened (`waited`): Windows hands it
/// over a frame or more later, and the digits then went away and came
/// back, so the names jumped to the right and back (2026-12-14).
pub(super) fn keeps_keyboard(clicked: bool, focused: bool, waited: Option<Duration>) -> bool {
    !clicked && (focused || waited.is_some_and(|waited| waited < KEYBOARD_COMING))
}

/// Brings a chat's window to the front through the plugin, which checks
/// that it is a Claude window and that this is not a test copy. A chat
/// with no window does nothing.
pub(super) fn bring_forward(window: Option<isize>, to_host: &HostChannel) {
    if let Some(hwnd) = window {
        to_host.send(HostRequest::Arrange {
            plugin: ID.to_string(),
            action: ArrangeAction::Activate(hwnd),
        });
    }
}
