//! The Tasks page of the right part (stage D10): the user goes through the
//! tasks of a project step by step. It shows the project of the picked
//! chat, or the one whose task was opened on the Tasks tab, until a chat is
//! picked again. Where the right part does not show, the task lies over the
//! tab's list.
//!
//! What the user did is kept by `tasks::walks`: each task has its place, a
//! tick goes into the task file's box and into Fleet's memory.
//!
//! - `list`: every task of the project, and the line to continue.
//! - `task`: one task; `step` its steps, `note` what looked wrong, `end`
//!   the report and the options of a decision.
//! - `drafts`: the notes that were begun and not saved, and their file.
//! - `pieces`: text with code and links, and what can be copied.
//! - `remark`: the icon that copies a line for the chat about a step.
//! - `words`: the words, the ages and the progress.
//! - `act`: what a click or a key does.
//! - `keys`: the keyboard while the page has it.

mod act;
mod drafts;
mod end;
pub(in crate::plugins::fleet) mod keys;
mod list;
mod note;
mod pieces;
mod remark;
mod step;
mod task;
pub(in crate::plugins::fleet) mod words;

pub(in crate::plugins::fleet) use remark::said as said_copied;
pub(in crate::plugins::fleet) use step::still_copied;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use egui::{vec2, Margin, Pos2, Rect, ScrollArea, Ui, UiBuilder};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;

use super::super::model::{group_name, NO_PROJECT};
use super::super::news::Tab;
use super::super::rows::Look;
use super::super::tasks::read::Project;
use super::super::tasks::{self, Pick};
use super::super::window::DeckUi;
use super::view::{self, Task};
use super::{lines, select, shown_chat, Page};

pub(super) use act::copy;
pub(in crate::plugins::fleet) use act::copy_for_chat;
use act::Act;

/// The page's text is no wider than this, so it stays easy to read.
const WIDEST: f32 = 812.0;
const PAD: f32 = 24.0;
/// In a page narrower than `NARROW`.
const PAD_LEAST: f32 = 12.0;
const NARROW: f32 = 420.0;
const TOP: f32 = 16.0;
const BOTTOM: f32 = 24.0;
/// Between the row over a task and the task.
const UNDER_HEAD: f32 = 10.0;
/// More than any task is high.
const TO_THE_TOP: f32 = -100_000.0;

/// What the arrow keys stop on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// "Check with the agent", over the tasks.
    Check,
    Continue,
    Row(u32),
    /// The links over a task.
    File,
    Chat,
    /// A step by its key, an option by its name.
    Step(String),
    Choice(String),
    /// The end card, or "Mark as done".
    End,
    Why,
    Hide,
}

/// The note about a step that looks wrong, while it is written.
pub(super) struct Note {
    pub step: String,
    pub text: String,
    /// The saved note it goes on from: that one is no draft.
    pub was: String,
}

#[derive(Default)]
pub struct WalkUi {
    /// The project whose task was opened on the Tasks tab.
    from_tab: Option<PathBuf>,
    /// The task that is open, by its project; a project not here shows its
    /// list.
    pub(in crate::plugins::fleet) open: BTreeMap<PathBuf, u32>,
    /// The task lies over the list of the Tasks tab.
    over: bool,
    /// Where the keys are; None for the place that is next.
    pub(super) at: Option<Stop>,
    /// Every stop as drawn last, top to bottom.
    pub(super) stops: Vec<Stop>,
    /// The stop as drawn last: a new one is scrolled into view.
    drawn: Option<Stop>,
    /// How far the keys ask the page to scroll down, in points.
    scroll: f32,
    pub(super) note: Option<Note>,
    /// The notes that were begun, this one too.
    pub(in crate::plugins::fleet) drafts: drafts::Drafts,
    /// The note's field has the keyboard this frame.
    typing: bool,
    /// "Why and history" is unfolded.
    why: bool,
    /// "Mark as done" was pressed on this task.
    marked: bool,
    /// The copy whose button says "Copied", and since when.
    copied: Option<(usize, f64)>,
    /// The copy the key C takes next.
    next_copy: usize,
    /// The file or link the key O opens next.
    next_open: usize,
    /// The file of the framed step whose menu the keyboard asked for.
    menu_for: Option<pieces::To>,
    /// The text of a box that belongs to no step, and when it was copied.
    copied_text: Option<(String, f64)>,
    /// What the remark icon copied last, and when.
    remarked: Option<(remark::Of, f64)>,
    /// The step whose box was changed last, for the line under it.
    ticked: Option<String>,
    /// When the files of the open task were looked for.
    looked: Option<Looked>,
    /// The project and the task that showed last.
    seen: Option<(PathBuf, Option<u32>)>,
    /// What a test's clicks would have put on the clipboard and opened.
    #[cfg(test)]
    pub clip: Vec<String>,
    #[cfg(test)]
    pub links: Vec<String>,
}

/// The task, its framed step, the window's keyboard and the frame, as of
/// the last draw.
#[derive(Clone)]
struct Looked {
    of: (PathBuf, u32, Option<String>),
    focused: bool,
    pass: u64,
}

/// Where the user is on the page, for a tab that does not show: the project
/// with its open task, and the step the keys are on.
#[derive(Clone)]
pub(in crate::plugins::fleet) struct Place {
    of: (PathBuf, Option<u32>),
    at: Option<Stop>,
    drawn: Option<Stop>,
}

/// A place as the file of the open tabs has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::plugins::fleet) struct SavedPlace {
    pub project: String,
    pub task: Option<u32>,
    pub step: Option<String>,
}

impl Place {
    pub fn saved(&self) -> SavedPlace {
        SavedPlace {
            project: self.of.0.to_string_lossy().into_owned(),
            task: self.of.1,
            step: match &self.at {
                Some(Stop::Step(step)) => Some(step.clone()),
                _ => None,
            },
        }
    }

    pub fn of_saved(saved: SavedPlace) -> Option<Place> {
        (!saved.project.is_empty()).then(|| Place {
            of: (saved.project.into(), saved.task),
            at: saved.step.map(Stop::Step),
            drawn: None,
        })
    }

    /// Whether a note about a step of its task was begun.
    pub fn has_draft(&self, drafts: &drafts::Drafts) -> bool {
        let (project, task) = &self.of;
        task.is_some_and(|task| drafts.has((project, task)))
    }
}

/// What the page shows: a project with its tasks, one of them open or not.
struct Shown {
    project: Project,
    /// Its tasks that are not hidden, ready first.
    rows: Vec<Task>,
    number: Option<u32>,
    /// There is a chat to send a report to.
    chat: bool,
}

/// How the page is drawn this frame.
struct Face<'a> {
    look: &'a Look<'a>,
    tokens: &'a Tokens,
    /// The page has the keyboard.
    keys: bool,
    /// The task lists are read now.
    reading: bool,
}

impl WalkUi {
    /// The note's field has the keyboard: no other key acts.
    pub fn typing(&self) -> bool {
        self.typing
    }

    pub fn stop_typing(&mut self) {
        self.typing = false;
    }

    /// Whether the page is about a project opened on the Tasks tab.
    pub fn is_from_tab(&self) -> bool {
        self.from_tab.is_some()
    }

    /// A chat was picked: the page is about its project again.
    /// As when the window comes to the front.
    #[cfg(test)]
    pub fn look_again(&mut self) {
        self.looked = None;
    }

    pub fn follow_chat(&mut self) {
        self.from_tab = None;
    }

    /// Notes in `place` where the user is now. Whether they went there from
    /// another place of the page.
    pub fn note_place(&self, place: &mut Option<Place>) -> bool {
        let Some(of) = &self.seen else {
            return false;
        };
        let known = place.as_ref();
        if known.is_some_and(|p| p.of == *of && p.at == self.at && p.drawn == self.drawn) {
            return false;
        }
        let moved = known.is_some_and(|p| p.of != *of || p.at != self.at);
        *place = Some(Place {
            of: of.clone(),
            at: self.at.clone(),
            drawn: self.drawn.clone(),
        });
        moved
    }

    /// What a window that opens next needs of this one.
    pub fn carry(&mut self) -> WalkUi {
        WalkUi {
            drafts: std::mem::take(&mut self.drafts),
            ..WalkUi::default()
        }
    }

    /// The open task, when the page shows one.
    fn task(&self) -> Option<(PathBuf, u32)> {
        let (project, number) = self.seen.as_ref()?;
        Some((project.clone(), (*number)?))
    }

    /// The text of the note changed: it is kept from now on.
    fn keep_note(&mut self) {
        let (Some((project, task)), Some(note)) = (self.task(), &self.note) else {
            return;
        };
        let of = (project.as_path(), task);
        if note.text.trim().is_empty() || note.text == note.was {
            self.drafts.drop(of, &note.step);
        } else {
            self.drafts.keep(of, &note.step, &note.text);
        }
    }

    /// The user saves the note or cancels it.
    fn end_note(&mut self) -> Option<Note> {
        let note = self.note.take()?;
        if let Some((project, task)) = self.task() {
            self.drafts.drop((&project, task), &note.step);
        }
        Some(note)
    }

    /// Opens the note that was begun about the step in the frame, or one
    /// whose own step is not in the task any more.
    fn bring_note(&mut self, framed: &str, has: impl Fn(&str) -> bool) {
        if self.note.as_ref().is_some_and(|note| note.step == framed) {
            return;
        }
        let Some((project, task)) = self.task() else {
            return;
        };
        let of = (project.as_path(), task);
        let own = self.drafts.text(of, framed).map(str::to_string);
        let text = own.or_else(|| {
            let step = self.drafts.lost(of, has)?;
            let text = self.drafts.text(of, &step)?.to_string();
            self.drafts.drop(of, &step);
            self.drafts.keep(of, framed, &text);
            Some(text)
        });
        if let Some(text) = text {
            self.note = Some(Note {
                step: framed.to_string(),
                text,
                was: String::new(),
            });
        }
    }

    /// Another tab shows: the page is where its user left it, or starts
    /// afresh.
    pub fn put(&mut self, place: Option<&Place>) {
        self.leave_task();
        self.at = None;
        self.seen = None;
        let Some(place) = place else {
            return;
        };
        let (project, number) = &place.of;
        match number {
            Some(number) => self.open.insert(project.clone(), *number),
            None => self.open.remove(project),
        };
        self.at = place.at.clone();
        self.drawn = place.drawn.clone();
        self.seen = Some(place.of.clone());
    }

    /// Starts afresh when another project or task shows.
    fn settle(&mut self, shown: &Shown) {
        let now = (shown.project.path.clone(), shown.number);
        if self.seen.as_ref() == Some(&now) {
            return;
        }
        // Back in the list the keys are on the task they came from.
        let from = self.seen.take().filter(|(path, _)| *path == now.0);
        self.at = match (from, now.1) {
            (Some((_, Some(number))), None) => Some(Stop::Row(number)),
            _ => None,
        };
        self.seen = Some(now);
        self.leave_task();
    }

    /// Forgets what is only about the task that showed.
    fn leave_task(&mut self) {
        self.drawn = None;
        self.note = None;
        self.why = false;
        self.marked = false;
        self.copied = None;
        self.next_copy = 0;
        self.next_open = 0;
        self.menu_for = None;
        self.ticked = None;
    }

    /// Opens the menu the keyboard asked for at `at`.
    fn menu_at(&mut self, at: Pos2) -> Option<Act> {
        let to = self.menu_for.take()?;
        let by_key = true;
        Some(Act::Menu { to, at, by_key })
    }

    /// Notes the stop the keys are on; whether to scroll to it. Only a new
    /// one is scrolled to. A task that opens shows its step, and otherwise
    /// its top.
    fn arrives(&mut self, stop: &Stop) -> bool {
        if self.drawn.as_ref() == Some(stop) {
            return false;
        }
        let opens = self.drawn.replace(stop.clone()).is_none();
        !opens || matches!(stop, Stop::Step(_) | Stop::Row(_))
    }
}

/// Whether the open task lies over the Tasks tab's list now.
pub(in crate::plugins::fleet) fn over(state: &DeckUi) -> bool {
    let walk = &state.page.walk;
    let open = walk.from_tab.as_ref();
    walk.over
        && !state.page.shown
        && state.news.tab == Tab::Tasks
        && open.is_some_and(|path| walk.open.contains_key(path))
}

/// Whether the Tasks page shows one task, not the list of them.
pub(in crate::plugins::fleet) fn has_open(state: &DeckUi) -> bool {
    let project = project(state);
    project.is_some_and(|project| state.page.walk.open.contains_key(&project.path))
}

/// Whether the right part is about a project opened on the Tasks tab.
pub(in crate::plugins::fleet) fn is_from_tab(state: &DeckUi) -> bool {
    state.page.walk.is_from_tab()
}

/// Opens a task of the Tasks tab: at the right, or over the list.
pub(in crate::plugins::fleet) fn open_from_tab(state: &mut DeckUi, path: &Path, number: u32) {
    state.page.walk.from_tab = Some(path.to_path_buf());
    state.page.walk.over = !state.page.shown;
    open(state, path, number);
}

/// Opens a task on the page, which gets the keyboard.
pub(in crate::plugins::fleet) fn open(state: &mut DeckUi, path: &Path, number: u32) {
    state.page.page = Page::Tasks;
    state.page.focused = state.page.shown;
    state.page.walk.open.insert(path.to_path_buf(), number);
    if state.page.walk.is_from_tab() {
        state.tasks.selected = Some(Pick::Task(path.to_path_buf(), number));
        state.tasks.scroll_to_selected = true;
    }
}

/// Opens the page at the list of a project's tasks.
pub(in crate::plugins::fleet) fn open_list(state: &mut DeckUi, path: &Path) {
    state.page.page = Page::Tasks;
    state.page.focused = state.page.shown;
    state.page.walk.open.remove(path);
}

/// The folder of the project that was opened on the Tasks tab.
pub(in crate::plugins::fleet) fn tab_project(state: &DeckUi) -> Option<&Path> {
    state.page.walk.from_tab.as_deref()
}

/// The project the page is about: opened on the tab, else the picked
/// chat's.
pub(in crate::plugins::fleet) fn project(state: &DeckUi) -> Option<Project> {
    if let Some(path) = &state.page.walk.from_tab {
        let mut all = state.tasks.projects.iter().flat_map(|all| all.iter());
        return all.find(|project| project.path == *path).cloned();
    }
    let folder = shown_chat(state)?.folder?;
    state.tasks.project_of(&folder).cloned()
}

fn shown(state: &mut DeckUi, now: u64) -> Option<Shown> {
    let project = project(state)?;
    let rows = view::rows(&project, &mut state.tasks, now);
    let walk = &mut state.page.walk;
    let open = walk.open.get(&project.path).copied();
    let number = open.filter(|number| rows.iter().any(|row| row.number == *number));
    if number != open {
        // An agent closed the task, or the user hid it.
        walk.open.remove(&project.path);
    }
    let chat = project.chat.is_some() || !walk.is_from_tab() && shown_chat(state).is_some();
    Some(Shown {
        project,
        rows,
        number,
        chat,
    })
}

/// The name of the project the page was opened for on the Tasks tab, for
/// the title.
pub(super) fn title(state: &DeckUi) -> Option<String> {
    let path = state.page.walk.from_tab.as_ref()?;
    let name = path.file_name()?;
    Some(project(state).map_or_else(|| name.to_string_lossy().into_owned(), |p| p.name))
}

/// How many tasks of the project are ready, for the page's name.
pub(super) fn ready(state: &DeckUi) -> usize {
    let Some(project) = project(state) else {
        return 0;
    };
    let hidden = |task: &&tasks::parse::Task| {
        task.ready && !state.tasks.hidden.is_task_hidden(&project.path, task)
    };
    project.tasks.iter().filter(hidden).count()
}

/// One frame of the page, in the whole of `below`.
pub(in crate::plugins::fleet) fn show(
    ui: &mut Ui,
    below: Rect,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let Some(shown) = shown(state, look.now) else {
        state.page.walk.stops.clear();
        let words = if state.tasks.projects.is_none() {
            tasks::READING.to_string()
        } else {
            nothing(state)
        };
        super::middle(ui, below, &words, look.tokens);
        return;
    };
    state.page.walk.settle(&shown);
    look_for_files(ui, &shown, state);
    let face = Face {
        look,
        tokens: look.tokens,
        keys: state.page.focused || over(state),
        reading: state.tasks.reading(),
    };
    let tab = state.chat_tabs.slot();
    let name = ("fleet-walk", &shown.project.path, shown.number, tab);
    let mut part = ui.new_child(UiBuilder::new().id_salt(name).max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let sides = if below.width() < NARROW {
        PAD_LEAST
    } else {
        PAD
    };
    let mut margin = Margin {
        left: sides as i8,
        right: sides as i8,
        top: TOP as i8,
        bottom: BOTTOM as i8,
    };
    let mut top = None;
    if let Some(number) = shown.number {
        let mut head = part.new_child(UiBuilder::new().id_salt("head").max_rect(below));
        head.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let row = egui::Frame::NONE
            .inner_margin(margin)
            .show(&mut head, |ui| {
                ui.set_max_width(ui.available_width().min(WIDEST));
                task::head(ui, &shown, number, &face, state)
            });
        top = row.inner;
        // The task goes on under the row.
        let bottom = row.response.rect.bottom() - BOTTOM + UNDER_HEAD;
        part.advance_cursor_after_rect(below.with_max_y(bottom));
        margin.top = 0;
    }
    let edge = part.cursor().top();
    let down = std::mem::take(&mut state.page.walk.scroll);
    let mut act = None;
    let drawn = ScrollArea::vertical()
        .id_salt(name)
        .auto_shrink(false)
        .show(&mut part, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if down != 0.0 {
                ui.scroll_with_delta(vec2(0.0, -down));
            }
            act = select::area(ui, name, |ui| {
                let page = egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(WIDEST));
                    match shown.number {
                        Some(number) => task::show(ui, &shown, number, &face, state),
                        None => list::show(ui, &shown, &face, state),
                    }
                });
                page.inner
            });
        });
    if top_line(shown.number, drawn.state.offset.y) {
        let line = theme::line(part.ctx(), look.tokens.border);
        part.painter().hline(below.x_range(), edge, line);
    }
    super::super::sizes::scrolled(&part, drawn);
    act = top.or(act);
    // Its step is not in the frame any more.
    state.page.walk.menu_for = None;
    let time = ui.input(|i| i.time);
    if matches!(act, Some(Act::Menu { .. } | Act::MenuAny { .. })) {
        // The menu of a marked text has the click when both are there.
        if let Some(menu) = act.take_if(|_| !select::has_menu(ui.ctx())) {
            act::perform(menu, &shown, (look.now, time), state, to_host);
        }
        act = None;
        ui.ctx().request_repaint();
    }
    let picked = state.open_with.show(&part, look.tokens);
    let picked = picked.map(|(pick, target)| Act::Picked(pick, target));
    if let Some(act) = picked.or(act) {
        act::perform(act, &shown, (look.now, time), state, to_host);
        ui.ctx().request_repaint();
    }
}

/// Looks for the files of the open task again: when the task comes into view,
/// when the step in the frame changes and when the window comes to the front.
fn look_for_files(ui: &Ui, shown: &Shown, state: &mut DeckUi) {
    let Some(number) = shown.number else {
        return;
    };
    let step = task::framed(shown, state);
    let now = Looked {
        of: (shown.project.path.clone(), number, step),
        focused: ui.input(|i| i.focused),
        pass: ui.ctx().cumulative_pass_nr(),
    };
    let was = state.page.walk.looked.replace(now.clone());
    let same = was.is_some_and(|was| {
        was.of == now.of && now.pass <= was.pass + 1 && (was.focused || !now.focused)
    });
    if !same {
        state.tasks.look_again(&shown.project.path);
    }
}

/// A line under the row over a task, while a part of the task is behind it.
fn top_line(number: Option<u32>, offset: f32) -> bool {
    number.is_some() && offset > 0.5
}

/// The words of a project with no task list.
fn nothing(state: &DeckUi) -> String {
    let folder = shown_chat(state).and_then(|chat| chat.folder);
    let project = folder.map_or_else(|| NO_PROJECT.to_string(), |folder| group_name(&folder));
    let heading = super::words::tasks(&project, &[]);
    format!("{heading}\n{}", super::words::NO_TASKS)
}

/// The keyboard's mark on a stop, and the scroll that brings it in view.
fn mark(ui: &Ui, rect: Rect, stop: &Stop, face: &Face, walk: &mut WalkUi) {
    if walk.at.as_ref() != Some(stop) {
        return;
    }
    super::super::sizes::framed(ui, rect);
    if walk.arrives(stop) {
        ui.scroll_to_rect(rect.expand(8.0), None);
    }
    if face.keys {
        super::buttons::ring(ui, rect, face.tokens);
    }
}

/// The same for a stop in the row over a task. The row is always in view;
/// what is scrolled is the task, to its beginning.
fn mark_on_top(ui: &Ui, rect: Rect, stop: &Stop, face: &Face, walk: &mut WalkUi) {
    if walk.at.as_ref() != Some(stop) {
        return;
    }
    if walk.arrives(stop) {
        walk.scroll = TO_THE_TOP;
    }
    if face.keys {
        super::buttons::ring(ui, rect, face.tokens);
    }
}

/// A small line in the secondary colour.
fn small(ui: &mut Ui, words: &str, tokens: &Tokens) {
    let font = theme::regular(lines::SMALL);
    lines::wrapped(ui, words, font, tokens.text_secondary, (17.0, 3));
}
