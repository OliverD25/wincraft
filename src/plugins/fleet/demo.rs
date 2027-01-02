//! Invented chats, projects and tasks for the scene pictures of Fleet
//! (`tools/fleet-demo-shots.ps1` draws those of the product page with no
//! window, `tools/scene-shot.ps1` copies the screen). Only a test instance
//! started with `--fleet-demo=<view>` uses it: nothing is
//! read from the Claude app, the open windows, a server or the user's
//! files, and a normal start never looks at the flag (Principle 1).
//!
//! The views: `chats` (the Chats tab), `mini`, `tasks`, `answer` (the answer
//! card with a question, and no window), `menu` (the right-click menu
//! open on a chat), and the two parts of the window (`page`): `parts` (a
//! tall window), `half` (half a screen), `empty` (a chat with no plan in a
//! project with no tasks), `counting` (a chat read for the first time) and
//! `nothing` (no chat picked).

mod agent;
mod chats;
mod numbers;
mod projects;
pub mod roadmap;
mod spaces;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

#[cfg(test)]
use deck_engine::engine::Engine;

use crate::core::agents::{self, engine};
use crate::core::{claude_hold, claude_windows, clock, instance, quick_pins};

use super::answer::held::held;
use super::news::Tab;
use super::stats::RowShares;
#[cfg(test)]
use super::store;
use super::window::{DeckUi, Pick};
use super::Fleet;

pub(super) use spaces::spaces;

pub(super) const FLAG: &str = "--fleet-demo=";
/// The window of a scene that shows only the list, in points.
const LIST: [f32; 2] = [460.0, 720.0];
/// The hold shown on the card: the normal one, so the countdown reads like a real card.
const HOLD_S: u64 = super::answer::DEFAULT_HOLD_S;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Chats,
    Mini,
    Tasks,
    Answer,
    Menu,
    Parts,
    Half,
    Empty,
    Counting,
    Nothing,
}

impl View {
    /// The scenes of the window's two parts: its size in points, and the
    /// chat picked in it.
    fn two_parts(self) -> Option<([f32; 2], Option<&'static str>)> {
        const HALF: [f32; 2] = [800.0, 700.0];
        match self {
            View::Parts => Some(([1463.0, 1598.0], Some(chats::picked_chat()))),
            View::Half => Some((HALF, Some(chats::picked_chat()))),
            View::Empty => Some((HALF, Some(numbers::EMPTY))),
            View::Counting => Some((HALF, Some(numbers::COUNTING))),
            View::Nothing => Some((HALF, None)),
            _ => None,
        }
    }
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
        "parts" => Some(View::Parts),
        "half" => Some(View::Half),
        "empty" => Some(View::Empty),
        "counting" => Some(View::Counting),
        "nothing" => Some(View::Nothing),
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
    let view = view()?;
    if let Some((size, _)) = view.two_parts() {
        return Some(size);
    }
    matches!(view, View::Chats | View::Tasks | View::Menu).then_some(LIST)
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
    projects::roots(view().and_then(View::two_parts).is_some())
}

/// Lists the invented chats instead of the user's: they are the only agent
/// tool of the engine then. Before anything asks the engine.
pub fn connect() {
    if on() && !agents::connect_only(Arc::new(agent::Demo)) {
        log::warn!("Fleet: the engine was in use before the demo's chats");
    }
}

/// The same for the pictures drawn with no window. They are a run of their
/// own: the engine belongs to the whole process.
#[cfg(test)]
pub(super) fn connect_for_pictures() {
    agents::connect_only(Arc::new(agent::Demo));
}

/// The window's read of the chats. It does what `reading::read` does, minus
/// everything that looks at the real PC.
pub(super) fn read(state: &mut DeckUi, cold_ms: u64) {
    super::reading::begin(state);
    let snapshot = agent::snapshot(engine(), &state.saved, (clock::now_ms(), cold_ms));
    state.chats = snapshot.chats;
    state.saved = snapshot.saved;
    chats::own_look(&mut state.saved, &state.chats);
    state.favorites.set(chats::favorites());
    let open = claude_windows::Open::default();
    super::no_windows::follow(state, true, Some(&open), clock::tick_ms());
    fill(state, clock::now_ms());
    state.tasks.set_homes(projects::homes());
    start_once(state);
    open_tasks(state);
}

/// The numbers of the chats, for the rows and for the page about one.
fn fill(state: &mut DeckUi, now: u64) {
    let (usage, chat_of) = numbers::usage(now);
    state.stats.chat_of = chat_of;
    state.stats.set_latest(usage);
    state.stats.rows = Arc::new(RowShares::from_marks(&chats::token_shares()));
}

/// The window's state for a picture of a scene, drawn with no window, the
/// engine its page asks, and the window's size.
#[cfg(test)]
pub(super) fn picture(name: &str, now: u64) -> (DeckUi, Arc<Engine>, [f32; 2]) {
    let flag = format!("{FLAG}{name}");
    let view = parse(&[flag], true).expect("a scene");
    let two = view.two_parts();
    let mut state = DeckUi::default();
    let (chats, saved, favorites) = scene(now, 48 * chats::HOUR);
    state.chats = chats;
    state.saved = saved;
    state.favorites.set(favorites);
    start(&mut state, view);
    state.tasks.set_projects(projects::parsed(two.is_some()));
    if two.is_some() {
        let (folder, loaded) = roadmap::loaded(now);
        state.page.roadmap.set(&folder, Some(loaded));
    }
    if view == View::Tasks {
        unfold_tasks(&mut state);
    }
    fill(&mut state, now);
    (
        state,
        Arc::new(Engine::new(vec![Arc::new(agent::Demo)])),
        two.map_or(LIST, |(size, _)| size),
    )
}

/// The question of the `answer` scene, as the card holds it.
#[cfg(test)]
pub(super) fn asked(now: u64) -> super::answer::held::Held {
    let (title, chat) = chats::question_chat();
    let chat = (title.to_string(), Some(chat.to_string()));
    let shows_in_app = super::answer::IN_APP_BUTTON;
    held(&chats::question(), chat, now, HOLD_S, shows_in_app).expect("a question")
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
    chats::own_look(&mut shown.saved, &shown.chats);
    (shown.chats, shown.saved, chats::favorites())
}

/// The Tasks view shows the projects unfolded, once the
/// tab has read the invented task lists.
fn open_tasks(state: &mut DeckUi) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if view() != Some(View::Tasks) || state.tasks.projects.is_none() {
        return;
    }
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    unfold_tasks(state);
}

fn unfold_tasks(state: &mut DeckUi) {
    let projects = state
        .tasks
        .listed()
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
    for project in &projects {
        state.tasks.fold(&project.path, false);
    }
}

/// What the view needs once, on the window's first read.
fn start_once(state: &mut DeckUi) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::AcqRel) {
        return;
    }
    if let Some(view) = view() {
        start(state, view);
    }
}

fn start(state: &mut DeckUi, view: View) {
    match view {
        View::Tasks => state.news.tab = Tab::Tasks,
        View::Menu => {
            let id = chats::menu_chat().to_string();
            state.selected = Some(Pick::Chat(id.clone()));
            state.menu_for = Some(Pick::Chat(id));
        }
        view => {
            if let Some((_, Some(id))) = view.two_parts() {
                state.selected = Some(Pick::Chat(id.to_string()));
            }
        }
    }
}

/// As if QuickJump held the invented chats.
pub(super) fn show_quick_places() {
    quick_pins::open(1, chats::quick_places());
}

impl Fleet {
    /// At start: Quick access places for the invented chats, and the
    /// window (or the card) the view shows.
    pub(super) fn demo_start(&mut self, view: View) {
        if super::has_quick_numbers() {
            show_quick_places();
        }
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
