//! A whole Fleet window frame on the headless screen: the header,
//! the list or the mini column, and the keys, the way the window runs
//! them, on chats made here.

use std::sync::Arc;

use egui::{Event, Key, Modifiers, Pos2, Ui};

use super::screen::{Painted, Screen};
use super::*;
use crate::core::claude_windows::Open;
use crate::core::config::ThemeChoice;
use crate::core::ui_bridge::{self, Bridge, HostRequest};
use crate::plugins::fleet::again::Stands;
use crate::plugins::fleet::header::{self, Click};
use crate::plugins::fleet::rows::Look;
use crate::plugins::fleet::window::{self, DeckUi};
use crate::plugins::fleet::{
    keys, mini, no_windows, on_top, overlay, parts, subs, title_bar, Settings,
};

pub struct Deck {
    pub screen: Screen,
    pub state: DeckUi,
    pub bridge: Bridge,
    pub settings: Settings,
    pub clicked: Vec<Click>,
    pub asked: Vec<keys::Asked>,
    /// The time the frames are drawn at.
    pub now: u64,
    /// Claude's main window; None is as in a restart.
    pub main: Option<isize>,
}

/// A chat of no project, a project with a fork and a chat idle for days, and
/// one with a stand-in and a chat with a window. `Deck` makes a group for
/// each project.
pub fn sample() -> Vec<Chat> {
    let mut working = chat("b1", Some(r"E:\b\Beta"), 5);
    working.mark = Mark::Working;
    working.jobs = 2;
    working.window = Some(1234.into());
    working.text = Some("Reading the files".into());
    working.full = Some("Reading the files, then the tests.".into());
    let mut asks = chat("a2", Some(r"E:\a\Alpha"), 3);
    asks.mark = Mark::AsksYou;
    asks.text = Some("Which one?".into());
    let mut child = fork("f", "a1", 4);
    child.title = "Side work".into();
    child.folder = Some(r"E:\a\Alpha".into());
    let mut orphan = fork("x", "gone", 6);
    orphan.folder = Some(r"E:\b\Beta".into());
    vec![
        chat("n", None, 1),
        chat("a1", Some(r"E:\a\Alpha"), 2),
        asks,
        child,
        working,
        orphan,
        cold("old", Some(r"E:\a\Alpha"), 5),
        chat("h", Some(r"E:\b\Beta"), 7),
    ]
}

impl Deck {
    pub fn new(chats: Vec<Chat>, settings: Settings) -> Self {
        let mut state = DeckUi::default();
        state.chats = chats;
        state.saved = grouped(&state.chats);
        let mut deck = Self {
            screen: Screen::new(ThemeChoice::Dark),
            state,
            bridge: ui_bridge::create(),
            settings,
            clicked: Vec::new(),
            asked: Vec::new(),
            now: NOW,
            main: None,
        };
        deck.build();
        deck
    }

    pub fn build(&mut self) {
        window::build(&mut self.state, &self.settings, NOW);
    }

    /// As if the chats and their windows were read at `now`.
    pub fn read_at(&mut self, now: u64) {
        let only_open = self.settings.only_open;
        let open = Open {
            windows: Vec::new(),
            main: self.main,
        };
        no_windows::follow(&mut self.state, only_open, Some(&open), now);
        self.state.built = None;
        self.build();
    }

    pub fn lines(&self) -> Arc<Vec<Line>> {
        Arc::clone(&self.state.cache.lines)
    }

    pub fn requests(&self) -> Vec<HostRequest> {
        self.bridge.host_rx.try_iter().collect()
    }

    pub fn frame(&mut self, events: Vec<Event>) -> Painted {
        self.settle_with(events)
    }

    fn settle_with(&mut self, events: Vec<Event>) -> Painted {
        let Self {
            screen,
            state,
            bridge,
            settings,
            clicked,
            asked,
            now,
            main: _,
        } = self;
        let mut draw =
            |ui: &mut Ui| window_frame(ui, state, bridge, (settings, *now), clicked, asked);
        screen.frame(events, &mut draw)
    }

    pub fn settle(&mut self) -> Painted {
        let mut last = self.frame(Vec::new());
        for _ in 0..2 {
            last = self.frame(Vec::new());
        }
        last
    }

    pub fn click(&mut self, at: Pos2) -> Painted {
        self.pointer(at, egui::PointerButton::Primary)
    }

    pub fn right_click(&mut self, at: Pos2) -> Painted {
        self.pointer(at, egui::PointerButton::Secondary)
    }

    fn pointer(&mut self, at: Pos2, button: egui::PointerButton) -> Painted {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![Event::PointerMoved(at)]);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.frame(Vec::new())
    }

    pub fn key(&mut self, key: Key) -> Painted {
        self.key_with(key, Modifiers::NONE)
    }

    pub fn key_with(&mut self, key: Key, modifiers: Modifiers) -> Painted {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let painted = self.frame(vec![
            Event::ModifiersChanged(modifiers),
            event(true),
            event(false),
        ]);
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        painted
    }

    /// Lets the pointer rest where it is, frame after frame.
    pub fn rest(&mut self, at: Pos2, frames: usize) -> Painted {
        self.frame(vec![Event::PointerMoved(at)]);
        let mut last = self.frame(Vec::new());
        for _ in 0..frames {
            last = self.frame(Vec::new());
        }
        last
    }
}

/// What the window's panel does in one frame, without the native window.
fn window_frame(
    ui: &mut Ui,
    state: &mut DeckUi,
    bridge: &Bridge,
    (settings, now): (&mut Settings, u64),
    clicked: &mut Vec<Click>,
    asked: &mut Vec<keys::Asked>,
) {
    let tokens = crate::core::theme::Tokens::get(ui.ctx());
    crate::plugins::fleet::favorites::frame(state, settings, &bridge.to_host);
    let kept = settings;
    let settings = &*kept;
    crate::plugins::fleet::list::hold::let_go(ui.ctx(), state, settings.mini);
    state.rows_rest = crate::plugins::fleet::list::hold::rests(ui.ctx(), state);
    window::build(state, settings, now);
    let lines = crate::plugins::fleet::find::lines(state, settings, now);
    let needle = state.find.needle();
    let agents = state.agents.names.clone();
    let counts = state.cache.counts.clone();
    let clock = window::mark_clock(state, settings.animate);
    let shares = std::sync::Arc::clone(&state.stats.rows);
    let menu_was_open = egui::Popup::is_any_open(ui.ctx());
    let stands = Stands::of(state);
    let mut hit = None;
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(tokens.window_bg))
        .show(ui, |ui| {
            let full = ui.max_rect();
            let look = Look {
                tokens: &tokens,
                settings,
                now,
                clock,
                shares: &shares,
                find: &needle,
                agents: &agents,
            };
            if settings.mini {
                if mini::show(ui, &lines, &look, state, &bridge.to_host) {
                    hit = Some(Click::Mini);
                }
                return;
            }
            let window = header::Window {
                two_parts: state.page.shown,
                full_screen: state.full.is_some(),
                ..Default::default()
            };
            let rest;
            (hit, rest) = title_bar::show(ui, full, &counts, &look, state, &bridge.to_host, window);
            parts::body(ui, rest, &lines, &look, state, &bridge.to_host);
            overlay::show(ui, &look, state, &bridge.to_host);
        });
    let pinned = settings.stay_on_top;
    on_top::line(ui, &tokens, pinned, state.in_front, false);
    if ui.ctx().input(|i| i.pointer.any_click() || !i.focused) {
        state.keyboard = false;
    }
    let got = parts::keys(
        ui,
        &lines,
        state,
        &bridge.to_host,
        menu_was_open,
        (now, settings.mini),
    );
    if got != keys::Asked::default() {
        asked.push(got);
    }
    if keys::pin_asked(ui, state, menu_was_open) {
        hit = Some(Click::Pin);
    }
    if state.quick.update.is_some() && keys::update_asked(ui, state, menu_was_open) {
        hit = Some(Click::Update);
    }
    if keys::one_line_asked(ui, state, settings, menu_was_open) {
        hit = Some(Click::OneLine);
    }
    if !settings.mini && keys::right_part_asked(ui, state, menu_was_open) {
        hit = Some(Click::RightPart);
    }
    let view = subs::view::asked(ui, state, settings, menu_was_open);
    if let Some(view) = view {
        subs::view::set(kept, view, &bridge.to_host);
        ui.ctx().request_repaint();
    }
    stands.draw_again(ui.ctx(), state);
    hit.into_iter().for_each(|click| clicked.push(click));
}
