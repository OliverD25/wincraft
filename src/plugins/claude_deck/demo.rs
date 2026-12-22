//! Invented chats, projects and tasks for the scene pictures of ClaudeDeck
//! (`tools/scene-shot.ps1`, the pictures on the product page). Only a test
//! instance started with `--claude-deck-demo=<view>` uses it: nothing is
//! read from the Claude app, the open windows, a server or the user's
//! files, and a normal start never looks at the flag (Principle 1).
//!
//! The views: `chats` (the Chats tab), `mini`, `tasks`, `answer` (the answer
//! card with a question, and no window) and `menu` (the right-click menu
//! open on a chat).

mod agent;
mod chats;
mod projects;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

#[cfg(test)]
use deck_engine::engine::Engine;

use crate::core::agents::{self, engine};
use crate::core::{claude_hold, clock, instance, quick_pins};

use super::answer::held::held;
use super::news::Tab;
use super::stats::RowShares;
#[cfg(test)]
use super::store;
use super::window::{DeckUi, Pick};
use super::ClaudeDeck;

const FLAG: &str = "--claude-deck-demo=";
/// The hold shown on the card: the normal one, so the countdown reads like a real card.
const HOLD_S: u64 = super::answer::DEFAULT_HOLD_S;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Chats,
    Mini,
    Tasks,
    Answer,
    Menu,
}

/// The view the command line asks for. A normal start never has one.
pub fn parse(args: &[String], test_instance: bool) -> Option<View> {
    if !test_instance {
        return None;
    }
    let value = args.iter().find_map(|arg| arg.strip_prefix(FLAG))?;
    match value {
        "chats" => Some(View::Chats),
        "mini" => Some(View::Mini),
        "tasks" => Some(View::Tasks),
        "answer" => Some(View::Answer),
        "menu" => Some(View::Menu),
        _ => None,
    }
}

pub fn view() -> Option<View> {
    static VIEW: OnceLock<Option<View>> = OnceLock::new();
    *VIEW.get_or_init(|| {
        let args: Vec<String> = std::env::args().skip(1).collect();
        parse(&args, instance::is_test())
    })
}

pub fn on() -> bool {
    view().is_some()
}

/// The window's size for a scene that shows the whole list: tall enough
/// for every status, on a work area of 1392 px at 150 %.
pub fn size() -> Option<[f32; 2]> {
    matches!(view(), Some(View::Chats | View::Tasks | View::Menu)).then_some([460.0, 720.0])
}

/// A scene picture must not show the hover of the real mouse, which may
/// rest anywhere on the screen: the window sees no pointer.
pub fn calm(ctx: &egui::Context) {
    if on() {
        ctx.input_mut(|input| input.pointer = egui::PointerState::default());
    }
}

/// What the Tasks tab reads instead of the user's folders.
pub fn task_roots() -> Vec<String> {
    projects::roots()
}

/// Lists the invented chats instead of the user's: they are the only agent
/// tool of the engine then. Before anything asks the engine.
pub fn connect() {
    if on() && !agents::connect_only(Arc::new(agent::Demo)) {
        log::warn!("Fleet: the engine was in use before the demo's chats");
    }
}

/// The window's read of the chats. It does what `reading::read` does, minus
/// everything that looks at the real PC.
pub(super) fn read(state: &mut DeckUi, cold_ms: u64) {
    super::reading::begin(state);
    let snapshot = agent::snapshot(engine(), &state.saved, (clock::now_ms(), cold_ms));
    state.chats = snapshot.chats;
    state.saved = snapshot.saved;
    chats::icons(&mut state.saved);
    state.favorites.set(chats::favorites());
    state.stats.rows = Arc::new(RowShares::from_marks(&chats::token_shares()));
    start_once(state);
    open_tasks(state);
}

/// The invented list as `read` builds it at `now`: the chats, their
/// arrangement with its icons, and the favorites.
#[cfg(test)]
pub(super) fn scene(
    now: u64,
    cold_ms: u64,
) -> (Vec<super::model::Chat>, store::Saved, Vec<String>) {
    let engine = Engine::new(vec![Arc::new(agent::Demo)]);
    let mut shown = agent::snapshot(&engine, &store::Saved::default(), (now, cold_ms));
    chats::icons(&mut shown.saved);
    (shown.chats, shown.saved, chats::favorites())
}

/// The Tasks view shows the projects unfolded and one task open, once the
/// tab has read the invented task lists.
fn open_tasks(state: &mut DeckUi) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if view() != Some(View::Tasks) || state.tasks.projects.is_none() {
        return;
    }
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    let projects = state
        .tasks
        .listed()
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    for project in &projects {
        state.tasks.fold(&project.path, false);
    }
    state.tasks.open = projects
        .iter()
        .find_map(|p| p.tasks.first().map(|task| (p.path.clone(), task.number)));
}

/// What the view needs once, on the window's first read.
fn start_once(state: &mut DeckUi) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    match view() {
        Some(View::Tasks) => state.news.tab = Tab::Tasks,
        Some(View::Menu) => {
            let id = chats::menu_chat().to_string();
            state.selected = Some(Pick::Chat(id.clone()));
            state.menu_for = Some(Pick::Chat(id));
        }
        _ => {}
    }
}

impl ClaudeDeck {
    /// At start: Quick access places for the invented chats, and the
    /// window (or the card) the view shows.
    pub(super) fn demo_start(&mut self, view: View) {
        quick_pins::open(1, chats::quick_places());
        if view == View::Answer {
            self.demo_card();
        } else {
            self.open();
        }
    }

    fn demo_card(&mut self) {
        let now = clock::now_ms();
        let request = chats::question();
        let title = chats::question_chat();
        let Some(asked) = held(
            &request,
            (title.0.to_string(), Some(title.1.to_string())),
            now,
            HOLD_S,
            super::answer::IN_APP_BUTTON,
        ) else {
            return;
        };
        if let Ok(mut board) = self.notice.answers.lock() {
            // The board ends a question whose request file is gone.
            if claude_hold::write_request(&board.dir_of(""), &request).is_err() {
                return;
            }
            board.add(asked);
        }
        self.answer_look();
    }
}

#[cfg(test)]
mod tests;
