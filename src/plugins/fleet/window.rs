//! Fleet's own window, drawn with egui on the UI thread: a slim frame
//! with no Windows title bar, the header, and the list. It is dragged by
//! the header, resized by its edges, and comes back at the same place and
//! size. While it is open it asks the host for fresh data every few
//! seconds; it repaints only for that, for the times, for the turning
//! ring of a working chat when Windows allows animations, when another
//! window comes to the front (`front`), and for the
//! short fade step. The list's lines are built again only when the chats,
//! the arrangement or the view changed.

mod upkeep;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use deck_engine::view::inbox::Counts;
use egui::{pos2, Color32, Ui};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;

use crate::core::app::Name;
use crate::core::claude_sessions;
use crate::core::theme::{self, Tokens};
use crate::core::traits::{PluginWindow, WindowFrame};
use crate::core::ui_bridge::{ArrangeAction, HostChannel, HostRequest};
use crate::ui::old_strip;
use crate::ui::reveal::Reveal;
use crate::ui::widgets::{focus, text};

use super::again::Stands;
use super::edges;
use super::fade::Fade;
use super::front;
use super::header::{self, Click};
use super::keys;
use super::maximize;
use super::mini;
use super::model::{Archived, Chat, Line, Mark};
use super::modes::{fade_step, give_back, keep_min_size, min_size, switch_mode, tell_tray};
use super::news;
use super::parts;
use super::place::Place;
use super::quick;
use super::quick_view;
use super::reveal;
use super::rows::Look;
use super::select;
use super::servers::Deck;
use super::sizes;
use super::status::Seen;
use super::store::Saved;
use super::taskbar;
use super::tray_home::{self, rules::hides};
use super::{Handle, ID, MINI_KEY, ONLY_OPEN_KEY, RIGHT_KEY, STAY_ON_TOP_KEY};
pub(super) use upkeep::{
    build, commit, forget, front_every, keep_place, lines_are_old, listed_where, mark_clock,
    next_frame,
};
use upkeep::{picked_chat, refresh, save};

pub const WINDOW_ID: &str = "deck";
pub(super) static TITLE: Name = Name::new(|app| app.list_name.to_string());
pub(super) const SIZE: [f32; 2] = [360.0, 480.0];
pub(super) const MIN_SIZE: [f32; 2] = [220.0, 90.0];
/// How often the host is asked to read the chats again; the reader itself
/// reads at most this often too.
const ASK_EVERY: Duration = claude_sessions::READ_EVERY;
/// How often the list is built again from what was read.
const BUILD_EVERY: Duration = Duration::from_secs(1);
/// The same until the first read is in: a window opened right after a start
/// would stay empty for the rest of a second. A PC without any chat has no
/// first read to wait for, so this lasts `FIRST_FOR` at most.
const FIRST_EVERY: Duration = Duration::from_millis(50);
const FIRST_FOR: Duration = Duration::from_secs(10);
/// How often the list looks which window is in front. `front_watch` wakes
/// the window when another window comes to the front; this timer is for
/// what it cannot see: the same window showing another chat, and a read
/// that names a window's chat a moment later.
const FRONT_EVERY: Duration = Duration::from_millis(400);
/// The same look while nobody touched the PC for a minute: the window in
/// front does not change then, so a slower look saves the frames.
const FRONT_IDLE_EVERY: Duration = Duration::from_secs(2);
const EMPTY_SIZE: f32 = 13.0;
const EMPTY_PAD: f32 = 28.0;

const EMPTY: &str = "No Claude chats yet.\nChats show here when Claude Code runs.";
const NONE_OPEN: &str = "No chat has a window open.";

/// A line the keyboard or a drag acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Chat(String),
    Group(String),
    /// The "Add a chat…" line.
    Add,
    /// A project of the Claude app or a thread of one (`projects`).
    Space(String),
    /// "2 hidden by you" under a chat (`subs::hidden`), by the chat's id.
    HiddenSubs(String),
    /// The line of the forgotten sub-sessions.
    Forgotten,
    /// A sub-session under that line.
    Sub {
        id: String,
    },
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
    pub(super) built: Option<Instant>,
    saved: Saved,
    view: (bool, bool, bool),
    mini: bool,
    /// The sub-sessions stand in the order they were made in.
    steady: bool,
    /// The group whose name is typed.
    named: Option<String>,
    /// Each main chat's sub-sessions.
    pub(super) blocks: deck_engine::list::subs::Blocks,
    /// The times the rows are sorted by, and how often they changed.
    pub(super) times: Arc<super::order::Times>,
    pub(super) sorted: u64,
    /// A newer order waits until rows may move.
    pub(super) late: bool,
    /// The agent the filter lets through.
    agent: Option<String>,
    favorites: Vec<String>,
    projects: Option<Arc<deck_engine::spaces::Spaces>>,
    pub(super) lines: Arc<Vec<Line>>,
    pub(super) counts: Vec<(Mark, usize)>,
    pub(super) waiting_ids: Vec<String>,
    /// What the line over the list says while no chat window is open
    /// (design section 23).
    pub(super) says: Option<super::last_list::Says>,
    /// The chats that stayed though their window is gone.
    stays: Arc<std::collections::HashSet<String>>,
}

impl DeckUi {
    /// The group whose name the user types now.
    pub(super) fn named(&self) -> Option<&str> {
        self.renaming.as_ref().map(|rename| rename.id.as_str())
    }
}

impl Cache {
    /// The sub-sessions in the list stand in the order they were made in.
    pub(super) fn steady(&self) -> bool {
        self.steady
    }

    /// "Only open windows" as the list was built with it.
    pub(super) fn only_open(&self) -> bool {
        self.view.0
    }
}

#[derive(Default)]
pub(super) struct DeckUi {
    pub window: isize,
    pub(super) placed: bool,
    /// While F11 has the window over the whole monitor (`full_screen`).
    pub(super) full: Option<super::full_screen::Full>,
    pub(super) focus_wanted: bool,
    /// The window comes back after an update: its first show does not take
    /// the keyboard.
    pub(super) no_keyboard: bool,
    /// Hidden until it is in its place, then covered until it has drawn.
    pub(super) reveal: Reveal,
    pub(super) closed: bool,
    pub(super) asked: Option<Instant>,
    pub(super) built: Option<Instant>,
    /// What the list was built from while the window was hidden.
    pub(super) hidden_built: Option<super::tray_home::Built>,
    pub chats: Vec<Chat>,
    pub(super) archived: Archived,
    pub(super) animate: bool,
    /// The user's arrangement, and the copy last written to its file
    /// (None until the file was read).
    pub saved: Saved,
    pub(super) written: Option<Saved>,
    pub(super) writable: bool,
    pub hidden_open: bool,
    /// The "Add a chat…" line is open. It folds again when the window
    /// closes, as the hidden chats' line does.
    pub add_open: bool,
    pub selected: Option<Pick>,
    pub scroll_to_selected: bool,
    /// Where the picked row was, so another row height does not move it.
    pub(super) held: Option<super::list::hold::Held>,
    pub drag: Option<Pick>,
    pub renaming: Option<Rename>,
    /// The note box open on a chat's row.
    pub(super) noting: Option<super::note::NoteEdit>,
    /// Frames since the field of a rename or a note was drawn last.
    pub(super) edit_missed: u8,
    /// The icon window, while it is open (`icons::picker`).
    pub(super) icon_picker: Option<super::icons::picker::Picker>,
    /// The held questions and approvals, shared with the card.
    pub answers: super::answer::held::Handle,
    /// An answer's "Other" field has the keyboard: the list's keys wait.
    pub answer_typing: bool,
    /// The held question whose control has the keyboard in the Inbox.
    pub answer_focus: Option<String>,
    /// A rename or a note ended this frame: its Enter or Esc is not the
    /// list's.
    pub renamed: bool,
    /// No row may move now: the mouse is pressed, a menu is open or the
    /// user types in the list (`list::hold::rests`).
    pub(super) rows_rest: bool,
    /// The one-time move of the groups' order.
    pub(super) own_order: super::own_order::Once,
    /// When Alt+Up or Alt+Down last said why a chat stays.
    pub(super) stays_told: Option<Instant>,
    /// The keyboard asked for this line's menu.
    pub menu_for: Option<Pick>,
    pub menu_at: Option<egui::Pos2>,
    pub menu_key_down: bool,
    pub(super) border: Option<Color32>,
    /// The window is the one in front: the keyboard is in it.
    pub(super) in_front: bool,
    pub(super) kept: Option<Place>,
    pub(super) started: Option<Instant>,
    pub(super) seen: Seen,
    /// The keyboard is in use.
    pub keyboard: bool,
    /// When the hotkey opened the window and the keyboard has not reached
    /// it yet (`keeps_keyboard`).
    pub(super) keyboard_coming: Option<Instant>,
    /// The hotkey opened the window: select the row it should.
    select_on_open: bool,
    /// The Inbox was asked for: its first chat gets the keys.
    pub first_wait: bool,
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
    /// The mode, scale and text size the smallest size was last sent for.
    pub(super) min_for: Option<(bool, f32, f32)>,
    pub(super) fade: Fade,
    pub(super) waiting_before: Vec<String>,
    pub(super) cache: Cache,
    pub(super) tip_sent: Option<Option<Counts>>,
    /// The homelab servers; dropping it stops reading them.
    pub(super) servers: Deck,
    /// The projects of the Claude app; dropping it stops the reading.
    pub(super) projects: super::projects::Projects,
    /// The tab that is on, and the replies.
    pub(super) news: news::NewsUi,
    /// The Stats tab and the token bars.
    pub(super) stats: super::stats::StatsUi,
    /// The agents of the list's chats, and the filter by agent.
    pub(super) agents: super::by_agent::Agents,
    /// The search box and what it found.
    pub(super) find: super::find::Find,
    /// The chats that wait, built with the list.
    pub(super) waits: super::waits::Waits,
    /// The Inbox made of them and of the replies.
    pub(super) inbox: super::inbox::InboxUi,
    /// The chats that stay while their windows are gone.
    pub(super) last_list: super::last_list::LastList,
    /// The chats handled lately; kept while WinCraft runs.
    pub(super) handled: super::handled::Handled,
    /// The two parts of the window, and the page in the right one.
    pub(super) parts: parts::PartsUi,
    pub(super) page: super::page::PageUi,
    /// The open chats as tabs over the right part.
    pub(super) chat_tabs: super::chat_tabs::ChatTabs,
    /// The quick jump or the list of keys, while it is open over the window.
    pub(super) over: super::overlay::Overlay,
    pub(super) hotkeys: super::key_list::Hotkeys,
    /// The right-click menu of a file that a task's step names.
    pub(super) open_with: super::open_with::OpenWith,
    /// The keys of both rows of tabs, and the digits they show.
    pub(super) tab_keys: super::tab_keys::TabKeys,
    /// The list of the picked chat's sub-sessions, at the right.
    pub(super) subs: super::subs::SubsUi,
    /// The sub-sessions that are not in Fleet, and the page Sessions.
    pub(super) family: super::family::FamilyUi,
    /// The text sizes of the two parts.
    pub(super) sizes: super::sizes::Sizes,
    /// The Tasks tab: the projects' task lists.
    pub(super) tasks: super::tasks::TasksUi,
    /// How the window was at its last frame, to see the user turn to it.
    pub(super) looked: super::looked::Looked,
    /// The favorites' order as the window works with it.
    pub favorites: super::favorites::Favs,
}

pub struct DeckWindow {
    shared: Handle,
    state: Arc<Mutex<DeckUi>>,
    /// The pin and the mini mode as read last, for a frame whose locks
    /// were busy: a changed builder would move or resize the window.
    look: (bool, bool),
    /// The newer version it offers to install.
    update: Option<String>,
}

impl DeckWindow {
    pub fn new(shared: Handle, state: Arc<Mutex<DeckUi>>) -> Self {
        Self {
            shared,
            state,
            look: (true, false),
            update: None,
        }
    }
}

pub(super) fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("wincraft-fleet")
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
        let after_update = std::mem::take(&mut shared.after_update);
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
                // The user may work elsewhere by now, so the keyboard stays there.
                state.focus_wanted = !after_update;
                state.no_keyboard = after_update;
            }
            let waits = std::mem::take(&mut shared.waits_wanted);
            if waits {
                super::news::turn_to(&mut state, super::news::Tab::Inbox);
                state.first_wait = true;
            }
            if let Some(id) = shared.pick_wanted.take() {
                state.selected = Some(Pick::Chat(id));
                state.scroll_to_selected = true;
            }
            if let Some(before) = by_hotkey.filter(|_| !in_front) {
                state.before = Some(before).filter(|hwnd| *hwnd != state.window);
                state.select_on_open = !waits;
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
        super::measure::attach(ctx, &self.shared, &self.state);
        // Never waits for a lock: the host thread may hold one (`reveal`).
        if let Some(look) = reveal::main_frame(ctx, &self.shared, &self.state, frame.palette_hwnd) {
            if look != self.look {
                // The window's next frame sets the new pin (`keep_level`).
                ctx.request_repaint_of(viewport_id());
            }
            self.look = look;
        }
        if self.update != frame.update {
            self.update.clone_from(&frame.update);
            ctx.request_repaint_of(viewport_id());
        }
        let update = self.update.clone();
        let (on_top, mini) = self.look;
        // No window level here: `keep_level` sets it without the blink a
        // level change through winit causes.
        let mut builder = egui::ViewportBuilder::default()
            .with_title(&*TITLE)
            .with_decorations(false)
            .with_resizable(true)
            .with_inner_size(super::demo::size().unwrap_or(SIZE))
            .with_min_inner_size(min_size(mini, 1.0))
            // Shown by `reveal` once it is in its place.
            .with_visible(false);
        builder = builder.with_icon(taskbar::window_icon());
        let shared = Arc::clone(&self.shared);
        let state = Arc::clone(&self.state);
        let palette = frame.palette_hwnd;
        let to_host = Arc::clone(&frame.to_host);
        ctx.show_viewport_deferred(viewport_id(), builder, move |ui, _class| {
            focus::track(ui.ctx());
            super::demo::calm(ui.ctx());
            let (Ok(mut shared), Ok(mut state)) = (shared.lock(), state.lock()) else {
                return;
            };
            // egui can draw the window once more after it was closed. That
            // frame must not find the dying window and mark it as placed.
            if !shared.open || shared.home.hidden {
                super::monitor_keys::off("Fleet is hidden");
                state.looked = super::looked::Looked::default();
                state.page.let_go();
                state.over.close();
                return;
            }
            state.quick.update.clone_from(&update);
            state.hotkeys = Arc::clone(&shared.hotkeys);
            let tokens = Tokens::get(ui.ctx());
            reveal::find_and_place(&mut state, palette, &tokens, on_top);
            if reveal::first_frame(ui.ctx(), &mut shared, &mut state) {
                return;
            }
            if tray_home::keep_style(&mut shared, state.window) {
                reveal::covered_again(&mut state);
            }
            tray_home::keep_level(&mut shared, state.window, on_top);
            reveal::on_window_frame(ui.ctx(), &mut state, &to_host);
            let repaint = ui.ctx().clone();
            let wake = Arc::new(move || repaint.request_repaint_of(viewport_id()));
            state.servers.tick(&shared.settings.servers, wake.clone());
            state.projects.tick(shared.settings.projects, wake);
            state.servers.cold.set(shared.settings.cold_ms());
            let times = (shared.settings.cold_ms(), shared.settings.only_open);
            super::chat_tabs::load(&mut state);
            refresh(&mut state, &to_host, times);
            super::favorites::frame(&mut state, &mut shared.settings, &to_host);
            super::one_list::step(&mut state);
            let settings = shared.settings.clone();
            let now = claude_sessions::now_ms();
            super::list::hold::let_go(ui.ctx(), &mut state, settings.mini);
            state.rows_rest = super::list::hold::rests(ui.ctx(), &state);
            build(&mut state, &settings, now);
            if state.cache.late || state.inbox.late || state.projects.listed.late {
                ui.ctx()
                    .request_repaint_after(super::list::hold::LOOK_AGAIN);
            }
            let lines = super::find::lines(&mut state, &settings, now);
            let needle = state.find.needle();
            let agents = state.agents.names.clone();
            let counts = state.cache.counts.clone();
            if state.select_on_open && !state.chats.is_empty() {
                state.select_on_open = false;
                state.selected = select::open_pick(&lines, state.selected.as_ref());
                state.scroll_to_selected = true;
            }
            front::listen(ui.ctx());
            front::follow(&mut state, &lines);
            state.sizes.agree(&settings);
            keep_min_size(ui.ctx(), &mut state, settings.mini);
            switch_mode(ui.ctx(), &mut state, settings.mini, &lines);
            super::monitors::frame(ui.ctx(), &mut state);
            super::full_screen::frame(&mut state, on_top);
            super::looked::frame(&mut state, &to_host);
            let clock = mark_clock(&state, settings.animate);
            let shares = Arc::clone(&state.stats.rows);
            let menu_was_open = egui::Popup::is_any_open(ui.ctx());
            let full_screen = state.full.is_some();
            // The maximize button then shows, and does, the way back.
            let maximized = full_screen || maximize::is(state.window);
            let two_parts = state.page.shown;
            let stands = Stands::of(&state);
            let mut clicked = None;
            let copy_asks = shared.copy_asks && !settings.mini;
            let mut chosen = None;
            if settings.mini || copy_asks {
                state.page.let_go();
                state.chat_tabs.let_go();
                state.over.close();
                state.tab_keys = super::tab_keys::TabKeys::default();
            }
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
                        agents: &agents,
                    };
                    if settings.mini {
                        if mini::show(ui, &lines, &look, &mut state, &to_host) {
                            clicked = Some(Click::Mini);
                        }
                        return;
                    }
                    let window = header::Window {
                        maximized,
                        full_screen,
                        two_parts,
                        tabs: None,
                    };
                    if copy_asks {
                        let below = full.top() + header::HEIGHT;
                        let top = full.with_max_y(below);
                        let quick = &mut state.quick;
                        clicked = header::show(ui, top, &counts, &settings, &tokens, quick, window);
                        let under = below + old_strip::height();
                        let strip = full.with_min_y(below).with_max_y(under);
                        if old_strip::show(ui, strip) {
                            clicked = Some(Click::RenewOld);
                        }
                        chosen = super::copy::page::show(ui, full.with_min_y(under), &tokens);
                        return;
                    }
                    let (hit, rest) = super::title_bar::show(
                        ui, full, &counts, &look, &mut state, &to_host, window,
                    );
                    clicked = hit;
                    parts::body(ui, rest, &lines, &look, &mut state, &to_host);
                    super::overlay::show(ui, &look, &mut state, &to_host);
                });
            if !full_screen {
                super::on_top::line(ui, &tokens, on_top, state.in_front, maximized);
            }
            if !settings.mini && !maximized {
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
            match chosen {
                Some(super::copy::page::Choice::Copy) => to_host.send(HostRequest::PressButton {
                    plugin: ID.to_string(),
                    key: super::copy::KEY.to_string(),
                }),
                Some(super::copy::page::Choice::Empty) => super::copy::start_empty(&mut shared),
                None => {}
            }
            let asked = if copy_asks {
                super::copy::page::keys(ui)
            } else {
                parts::keys(
                    ui,
                    &lines,
                    &mut state,
                    &to_host,
                    menu_was_open,
                    (now, settings.mini),
                )
            };
            if !copy_asks {
                super::full_screen::keys(ui, &mut state, settings.mini);
            }
            if asked.give_back {
                give_back(&mut state, &to_host);
            }
            if keys::pin_asked(ui, &state, menu_was_open) {
                clicked = Some(Click::Pin);
            }
            if !settings.mini && !copy_asks && keys::right_part_asked(ui, &state, menu_was_open) {
                clicked = Some(Click::RightPart);
            }
            if !copy_asks && keys::one_line_asked(ui, &state, &settings, menu_was_open) {
                clicked = Some(Click::OneLine);
            }
            let view = super::subs::view::asked(ui, &mut state, &settings, menu_was_open);
            if let Some(view) = view.filter(|_| !copy_asks) {
                super::subs::view::set(&mut shared.settings, view, &to_host);
                ui.ctx().request_repaint();
            }
            if update.is_some() && keys::update_asked(ui, &state, menu_was_open) {
                clicked = Some(Click::Update);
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
                if let quick::Pick::Agent(at) = pick {
                    state.agents.choose(at);
                }
                clicked = quick::apply(&mut shared.settings, pick, &to_host).or(clicked);
            }
            super::icons::picker::show(ui.ctx(), &mut state, &tokens, settings.mini);
            commit(&mut state);
            super::chat_tabs::save_soon(ui.ctx(), &mut state);
            shared.picked = picked_chat(&state);
            match clicked {
                Some(Click::OnlyOpen) => {
                    shared.settings.only_open = !settings.only_open;
                    save(&to_host, ONLY_OPEN_KEY, shared.settings.only_open);
                }
                Some(Click::Pin) => {
                    shared.settings.stay_on_top = !settings.stay_on_top;
                    save(&to_host, STAY_ON_TOP_KEY, shared.settings.stay_on_top);
                }
                Some(Click::OneLine) => {
                    quick_view::flip_one_line(&mut shared.settings, &to_host);
                    ui.ctx().request_repaint();
                }
                Some(Click::Mini) => {
                    shared.settings.mini = !settings.mini;
                    save(&to_host, MINI_KEY, shared.settings.mini);
                    ui.ctx().request_repaint();
                }
                Some(Click::RightPart) => {
                    let on = parts::toggle(ui.ctx(), &mut state);
                    shared.settings.right_part = on;
                    save(&to_host, RIGHT_KEY, on);
                    ui.ctx().request_repaint();
                }
                Some(Click::Minimize) if tray_home::minimise_hides(&mut shared, &mut state) => {}
                Some(Click::Minimize) => {
                    state.page.let_go();
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                Some(Click::Maximize) => {
                    if state.full.is_some() {
                        super::full_screen::leave(&mut state);
                    } else {
                        maximize::set(&mut state, !maximized);
                    }
                    ui.ctx().request_repaint();
                }
                Some(Click::Update) => to_host.send(HostRequest::UpdateFromWindow),
                Some(Click::RenewOld) => to_host.send(HostRequest::RenewOldCopy),
                Some(Click::Close) => state.closed = true,
                None => {}
            }
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                state.closed = true;
            }
            if state.closed {
                sizes::closing(&mut state, &to_host);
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
            stands.draw_again(ui.ctx(), &state);
            let counts = super::inbox::icons::counts(&state);
            tell_tray(&mut shared, &mut state, Some(counts));
            let fade_next = fade_step(ui.ctx(), &mut state, settings.fade);
            // Minimised, it is drawn all the same, for nobody.
            let minimised = unsafe { IsIconic(state.window as HWND) } != 0;
            let drawn = super::motion::take_drawn(ui.ctx()) && !minimised;
            let idle_ms = super::measure::input_idle_ms();
            let next = next_frame(&state, &lines, now, drawn, idle_ms);
            ui.ctx().request_repaint_after(
                fade_next
                    .map_or(next, |fade| fade.min(next))
                    .min(front_every(idle_ms)),
            );
            let on = shared.settings.tray_count;
            drop(state);
            drop(shared);
            taskbar::overlay::show(if on { counts } else { Counts::default() });
        });
    }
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

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_pick: Pick {
        Pick::Chat(_) | Pick::Group(_) | Pick::Add | Pick::Space(_) | Pick::HiddenSubs(_) | Pick::Forgotten | Pick::Sub{..} => to::no(to::LOOKS),
    }
}
