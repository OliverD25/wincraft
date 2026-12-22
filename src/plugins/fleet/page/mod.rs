//! The right part of Fleet's window: the page of the picked chat (design
//! section 27, layout C, "work first"). A title, a row of page names, and
//! under it the page. It follows the chat picked last, also while a group
//! or another tab is picked, and never the mouse.
//!
//! What the list knows shows at once. The rest is read from the chat's
//! file by its agent (`deck_engine::agent::session`), in the background and
//! only once the pick has rested, so holding an arrow key reads nothing.
//!
//! - `view`: what the page says, worked out without drawing.
//! - `words`: its words and short numbers.
//! - `work`: the question, the session's plan and the user's tasks.
//! - `numbers`: the slim column of numbers.
//! - `lines`: the few things both are drawn with.
//! - `keys`: the keyboard while the right part has it.

pub(super) mod keys;
mod lines;
mod numbers;
mod view;
mod words;
mod work;

use std::sync::Arc;
use std::time::Duration;

use deck_engine::agent::session::{SessionBook, SessionStats};
use deck_engine::chats::ChatId;
use deck_engine::engine::Engine;
use egui::{pos2, vec2, Color32, CursorIcon, Margin, Rect, ScrollArea, Sense, Ui, UiBuilder};

use crate::core::agents;
use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::keep;
use super::marks;
use super::model::{Chat, Mark};
use super::news::Tab;
use super::rows::Look;
use super::tasks;
use super::window::{DeckUi, Pick};
use super::MarkStyle;
use view::{Given, Key, View};

/// The slim column of numbers, and the width of the whole page from which
/// it stands beside the rest.
const NUMBERS: f32 = 320.0;
const BESIDE: f32 = 720.0;
/// A pick is read after it rested this long, in seconds.
const RESTS: f64 = 0.15;
const COUNTING_EVERY: Duration = Duration::from_millis(500);
/// The reader looks at a file every 2 seconds.
const READ_AFTER: Duration = Duration::from_secs(3);

const TITLE_ROW: f32 = 44.0;
const TITLE: f32 = 18.0;
const TITLE_PAD: f32 = 20.0;
const NAMES: f32 = 30.0;
const NAMES_PAD: f32 = 14.0;
const NAME_PAD: f32 = 10.0;
const NAME: f32 = 13.0;
const PAD: f32 = 24.0;
const NUMBERS_PAD: f32 = 20.0;

/// The pages of the right part, in the order of their names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Stats,
}

const PAGES: [(Page, &str); 1] = [(Page::Stats, words::STATS)];

/// What the keyboard stops on in the right part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    Open,
    Task(u32),
    ShowAll,
}

/// The sessions of one agent, read while the page looks at one of them.
struct Book {
    agent: String,
    sessions: Option<Arc<dyn SessionBook>>,
}

/// A picked chat that runs on a server.
struct Away {
    id: String,
    title: String,
    server: String,
}

#[derive(Default)]
pub struct PageUi {
    /// The right part shows in this window now.
    pub shown: bool,
    /// The right part has the keyboard.
    pub focused: bool,
    page: Page,
    /// The chat picked last, and when, in the window's own time.
    pub(super) chat: Option<String>,
    picked_at: f64,
    away: Option<Away>,
    book: Option<Book>,
    looked: bool,
    stats: Option<Arc<SessionStats>>,
    view: Option<(Key, Arc<View>)>,
    /// What Enter presses, and all that is there, as drawn last.
    pub(super) control: Option<Control>,
    pub(super) controls: Vec<Control>,
    scroll_to_control: bool,
    /// How far the keys ask the page to scroll down, in points.
    scroll: f32,
    /// The engine a test asks instead of the app's.
    #[cfg(test)]
    pub engine: Option<Arc<Engine>>,
    /// The task lists a test's clicks would have opened.
    #[cfg(test)]
    pub opened: Vec<(std::path::PathBuf, usize)>,
}

impl PageUi {
    /// The right part does not show any more: nothing is read for it.
    pub fn let_go(&mut self) {
        self.shown = false;
        self.focused = false;
        self.book = None;
        self.looked = false;
    }

    /// Takes the pick of the list, and what a server chat is called.
    fn follow(&mut self, picked: Option<&Pick>, server: Option<&super::servers::Target>, at: f64) {
        let Some(Pick::Chat(id)) = picked else {
            return;
        };
        if let Some(target) = server {
            self.away = Some(Away {
                id: id.clone(),
                title: target.title.clone(),
                server: target.server.clone(),
            });
        }
        if self.chat.as_ref() != Some(id) {
            self.chat = Some(id.clone());
            self.picked_at = at;
            self.looked = false;
            self.stats = None;
            self.control = None;
        }
    }

    /// Has the picked chat read once it rested, and takes what was read.
    /// Whether its agent reads sessions at all, and when to look again.
    fn read(&mut self, chat: &ChatId, engine: &Engine, at: f64) -> (bool, Option<Duration>) {
        if self.book.as_ref().is_none_or(|b| b.agent != chat.agent()) {
            self.looked = false;
            self.book = Some(Book {
                agent: chat.agent().to_string(),
                sessions: engine.agent(chat).and_then(|agent| agent.sessions()),
            });
        }
        let book = self.book.as_ref().and_then(|book| book.sessions.as_ref());
        let Some(book) = book else {
            return (false, None);
        };
        if !self.looked {
            let rested = at - self.picked_at;
            if rested < RESTS {
                return (true, Some(Duration::from_secs_f64(RESTS - rested)));
            }
            self.looked = true;
        }
        // On every frame: the reader stops soon after the last look, so a
        // window nobody sees costs nothing.
        book.look(chat.id());
        if let Some(stats) = book.latest(chat.id()) {
            self.stats = Some(stats);
        }
        let counting = self.stats.as_ref().is_none_or(|stats| stats.counting);
        (true, counting.then_some(COUNTING_EVERY))
    }
}

/// What the page asks for, done after drawing.
enum Act {
    Open,
    Task(usize),
    ShowAll,
}

/// One frame of the right part, in the whole of `ui`.
pub(super) fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, look.tokens.window_bg);
    let at = ui.input(|i| i.time);
    let target = state.selected.as_ref();
    let target = target.and_then(|pick| state.servers.target(pick));
    state.page.follow(state.selected.as_ref(), target, at);
    let Some(chat) = shown_chat(state) else {
        state.page.controls.clear();
        let id = state.page.chat.as_ref();
        match state.page.away.as_ref().filter(|away| Some(&away.id) == id) {
            Some(away) => {
                title(ui, full, &away.title, None, look);
                middle(ui, full, &words::elsewhere(&away.server), look.tokens);
            }
            None => middle(ui, full, words::PICK, look.tokens),
        }
        return;
    };
    let view = view_of(ui, &chat, look, state, at);
    title(ui, full, &view.title, Some(view.mark), look);
    let names = Rect::from_min_size(
        pos2(full.left(), full.top() + TITLE_ROW),
        vec2(full.width(), NAMES),
    );
    names_of_pages(ui, names, &mut state.page, look.tokens);
    let below = Rect::from_min_max(pos2(full.left(), names.bottom()), full.max);
    let act = match state.page.page {
        Page::Stats => stats(ui, below, &view, look, &mut state.page),
    };
    if let Some(act) = act {
        perform(act, &chat, &view, state, to_host);
    }
}

/// The chat the page is about; None when none was picked, or it is gone.
fn shown_chat(state: &DeckUi) -> Option<Chat> {
    let id = state.page.chat.as_ref()?;
    state.chats.iter().find(|chat| &chat.id == id).cloned()
}

fn view_of(ui: &Ui, chat: &Chat, look: &Look, state: &mut DeckUi, at: f64) -> Arc<View> {
    #[cfg(test)]
    let own = state.page.engine.clone();
    #[cfg(test)]
    let engine = own.as_deref().unwrap_or_else(|| agents::engine());
    #[cfg(not(test))]
    let engine: &Engine = agents::engine();
    let (knows, again) = state.page.read(&chat.id, engine, at);
    if let Some(again) = again {
        ui.ctx().request_repaint_after(again);
    }
    let given = Given {
        chat,
        knows,
        stats: state.page.stats.clone(),
        usage: state.stats.latest.clone(),
        chat_of: &state.stats.chat_of,
        tasks: &state.tasks,
        now: look.now,
    };
    let key = given.key();
    if let Some((built, view)) = &state.page.view {
        if *built == key {
            return Arc::clone(view);
        }
    }
    if knows {
        // The chat went on, and its file is read a moment later.
        ui.ctx().request_repaint_after(READ_AFTER);
    }
    let view = Arc::new(view::build(&given, engine));
    state.page.view = Some((key, Arc::clone(&view)));
    view
}

/// The chat's mark and name.
fn title(ui: &Ui, full: Rect, name: &str, mark: Option<Mark>, look: &Look) {
    let painter = ui.painter();
    let mut x = full.left() + TITLE_PAD;
    let middle = full.top() + 12.0 + 12.0;
    if let Some(mark) = mark {
        let at = pos2(x, middle - marks::SIZE / 2.0);
        marks::paint(
            painter,
            at,
            mark,
            MarkStyle::Shapes,
            look.tokens,
            look.clock,
        );
        x += marks::SIZE + 8.0;
    }
    let room = full.right() - TITLE_PAD - x;
    let name = lines::cut(
        painter,
        name,
        theme::semibold(TITLE),
        look.tokens.text_primary,
        room,
    );
    painter.galley(
        pos2(x, middle - name.size().y / 2.0),
        name,
        Color32::PLACEHOLDER,
    );
}

/// The strip with the names of the pages, as the tabs at the left.
fn names_of_pages(ui: &Ui, strip: Rect, page: &mut PageUi, tokens: &Tokens) {
    let painter = ui.painter();
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let mut x = strip.left() + NAMES_PAD;
    for (at, name) in PAGES {
        let on = page.page == at;
        let (font, colour) = if on {
            (theme::semibold(NAME), tokens.text_primary)
        } else {
            (theme::regular(NAME), tokens.text_secondary)
        };
        let words = painter.layout_job(text::job(name, font, colour, None));
        let size = vec2(words.size().x + 2.0 * NAME_PAD, NAMES - 1.0);
        let rect = Rect::from_min_size(pos2(x, strip.top()), size);
        let response = ui
            .interact(rect, ui.id().with(("fleet-page", name)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.clicked() {
            page.page = at;
        }
        if on {
            let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
            painter.rect_filled(line, 0.0, tokens.accent);
        } else if response.hovered() {
            painter.rect_filled(rect, 4.0, tokens.hover_bg);
        }
        let place = rect.center() - words.size() / 2.0;
        painter.galley(place, words, Color32::PLACEHOLDER);
        x = rect.right() + 2.0;
    }
}

/// Words in the middle of an empty page.
fn middle(ui: &Ui, full: Rect, words: &str, tokens: &Tokens) {
    let mut job = text::job(
        words,
        theme::regular(NAME),
        tokens.text_secondary,
        Some(20.0),
    );
    job.halign = egui::Align::Center;
    job.wrap.max_width = (full.width() - 2.0 * PAD).max(1.0);
    let galley = ui.painter().layout_job(job);
    let top = full.center().y - galley.size().y / 2.0;
    ui.painter()
        .galley(pos2(full.center().x, top), galley, Color32::PLACEHOLDER);
}

/// The Stats page: the work at the left and the numbers in a slim column
/// beside it, or all in one column that scrolls when there is less room.
fn stats(ui: &mut Ui, below: Rect, view: &View, look: &Look, page: &mut PageUi) -> Option<Act> {
    let tokens = look.tokens;
    let down = std::mem::take(&mut page.scroll);
    let chat = page.chat.clone();
    let scroll = |ui: &mut Ui, rect: Rect, name: &str, add: &mut dyn FnMut(&mut Ui)| {
        let mut part = ui.new_child(UiBuilder::new().id_salt(name).max_rect(rect));
        part.set_clip_rect(rect.intersect(ui.clip_rect()));
        ScrollArea::vertical()
            .id_salt((name, &chat))
            .auto_shrink(false)
            .show(&mut part, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if down != 0.0 {
                    ui.scroll_with_delta(vec2(0.0, -down));
                }
                add(ui);
            });
    };
    let mut act = None;
    if below.width() >= BESIDE {
        let x = below.right() - NUMBERS;
        let left = Rect::from_min_max(below.min, pos2(x, below.bottom()));
        let right = Rect::from_min_max(pos2(x, below.top()), below.max);
        ui.painter().rect_filled(right, 0.0, tokens.panel_bg);
        ui.painter().vline(
            x + 0.5,
            right.y_range(),
            theme::line(ui.ctx(), tokens.border),
        );
        scroll(ui, left, "fleet-work", &mut |ui| {
            act = padded(ui, PAD, |ui| {
                work::show(ui, view, Some(below.height()), tokens, page)
            });
        });
        scroll(ui, right, "fleet-numbers", &mut |ui| {
            padded(ui, NUMBERS_PAD, |ui| numbers::show(ui, view, tokens));
        });
        return act;
    }
    scroll(ui, below, "fleet-page", &mut |ui| {
        act = padded(ui, PAD, |ui| work::show(ui, view, None, tokens, page));
        let top = ui.cursor().top();
        let back = ui.painter().add(egui::Shape::Noop);
        padded(ui, PAD, |ui| numbers::show(ui, view, tokens));
        let bottom = ui.cursor().top().max(ui.clip_rect().bottom());
        let whole = Rect::from_min_max(pos2(below.left(), top), pos2(below.right(), bottom));
        let fill = egui::Shape::rect_filled(whole, 0.0, tokens.panel_bg);
        ui.painter().set(back, fill);
        ui.painter().hline(
            whole.x_range(),
            top + 0.5,
            theme::line(ui.ctx(), tokens.border),
        );
    });
    act
}

/// A column with the design's room around it: 4 above, 20 below.
fn padded<R>(ui: &mut Ui, sides: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let margin = Margin {
        left: sides as i8,
        right: sides as i8,
        top: 4,
        bottom: 20,
    };
    egui::Frame::NONE.inner_margin(margin).show(ui, add).inner
}

fn perform(act: Act, chat: &Chat, view: &View, state: &mut DeckUi, to_host: &HostChannel) {
    match act {
        Act::Open => keep::open(chat, to_host),
        Act::Task(line) => {
            #[cfg(test)]
            state.page.opened.push((view.tasks.file.clone(), line));
            tasks::open::file(&view.tasks.file, line);
        }
        Act::ShowAll => {
            if let Some(path) = &view.tasks.path {
                state.tasks.reveal(path);
            }
            state.news.tab = Tab::Tasks;
            state.page.focused = false;
        }
    }
}

/// Presses what the keyboard is on.
fn press(control: &Control, state: &mut DeckUi, to_host: &HostChannel) {
    let Some(chat) = shown_chat(state) else {
        return;
    };
    let Some((_, view)) = &state.page.view else {
        return;
    };
    let view = Arc::clone(view);
    let act = match control {
        Control::Open => Some(Act::Open),
        Control::ShowAll => Some(Act::ShowAll),
        Control::Task(number) => {
            let mut rows = view.tasks.rows.iter();
            let row = rows.find(|task| task.number == *number);
            row.map(|task| Act::Task(task.line))
        }
    };
    if let Some(act) = act {
        perform(act, &chat, &view, state, to_host);
    }
}

#[cfg(test)]
mod tests;
