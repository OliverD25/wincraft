//! The right part of Fleet's window: the page of the picked chat (design
//! section 27, layout C, "work first"). A title, a row of page names, and
//! under it the page: Stats about the chat, Tasks with the tasks of its
//! project, or Roadmap with the map of the project (`roadmap`), which only
//! a project with a roadmap has. It follows the chat picked last, also while
//! a group or another tab is picked, and never the mouse.
//!
//! What the list knows shows at once. The rest is read from the chat's
//! file by its agent (`deck_engine::agent::session`), in the background and
//! only once the pick has rested, so holding an arrow key reads nothing.
//!
//! - `view`: what the page says, worked out without drawing.
//! - `words`: its words and short numbers.
//! - `work`: the question, the session's plan and the user's tasks.
//! - `rows`, `buttons`: the rows and buttons of both pages.
//! - `walk`: the Tasks page, a task step by step.
//! - `numbers`: the slim column of numbers.
//! - `after`: what stands after a page's name.
//! - `lines`: the few things both are drawn with.
//! - `select`: marking text with the mouse, to copy it.
//! - `keys`: the keyboard while the right part has it.

mod after;
pub(super) mod buttons;
mod desk;
pub(super) mod keys;
pub(super) mod lines;
mod numbers;
mod rows;
pub(super) mod select;
mod view;
pub(super) mod walk;
mod words;
mod work;

use std::sync::Arc;
use std::time::Duration;

use deck_engine::agent::session::{SessionBook, SessionStats};
use deck_engine::chats::ChatId;
use deck_engine::engine::Engine;
use egui::{
    pos2, vec2, Color32, CursorIcon, Galley, Margin, Rect, ScrollArea, Sense, Ui, UiBuilder,
};

use crate::core::agents;
use crate::core::claude_app;
use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::family;
use super::keep;
use super::keys::step_round;
use super::marks;
use super::model::{Chat, Mark};
use super::news::draw::Badge;
use super::news::{self, Tab};
use super::projects;
use super::roadmap;
use super::rows::Look;
use super::scale::Tips;
use super::subs;
use super::tab_keys::{self, Row};
use super::window::{DeckUi, Pick};
use super::MarkStyle;
use after::After;
use deck_engine::list::subs::UNDER;
use view::{Given, Key, View};

/// The slim column of numbers, and the width of the whole page from which
/// it stands beside the rest.
const NUMBERS: f32 = 320.0;
const BESIDE: f32 = 720.0;
/// A pick is read after it rested this long, in seconds.
pub(super) const RESTS: f64 = 0.15;
const COUNTING_EVERY: Duration = Duration::from_millis(500);
/// The reader looks at a file every 2 seconds.
const READ_AFTER: Duration = Duration::from_secs(3);

/// The title of the chat; its sub-sessions stand under it (`subs`).
pub(super) const TITLE_ROW: f32 = 44.0;
const TITLE: f32 = 18.0;
const TITLE_PAD: f32 = 20.0;
const LEAST_MAIN: f32 = 60.0;
const NAMES: f32 = 30.0;
const NAMES_PAD: f32 = 14.0;
const NAME_PAD: f32 = 10.0;
const NAME: f32 = 13.0;
const NAME_PAD_LEAST: f32 = 2.0;
const NAME_GAP: f32 = 2.0;
const BADGE_GAP: f32 = 6.0;
const PAD: f32 = 24.0;
const NUMBERS_PAD: f32 = 20.0;

/// "4 of 9" and "Reported 21:52" at a task, also on the Tasks tab.
pub(super) use walk::words::reported;
pub(super) use words::{minutes as time, of as through};

/// The pages of the right part, in the order of their names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Stats,
    Tasks,
    Sessions,
    Roadmap,
}

impl Page {
    /// Its name in a file.
    pub fn word(self) -> &'static str {
        match self {
            Page::Stats => "stats",
            Page::Tasks => "tasks",
            Page::Sessions => "sessions",
            Page::Roadmap => "roadmap",
        }
    }

    /// The page of a file's word: Stats for one that nobody knows.
    pub fn of_word(word: &str) -> Page {
        let all = PAGES.into_iter().map(|(page, ..)| page);
        all.into_iter()
            .find(|page| page.word() == word)
            .unwrap_or_default()
    }
}

/// The pages with their names and tooltips.
const PAGES: [(Page, &str, &str); 4] = [
    (Page::Stats, words::STATS, words::STATS_TIP),
    (Page::Tasks, words::TASKS, words::TASKS_TIP),
    (Page::Sessions, family::words::PAGE, family::words::PAGE_TIP),
    (
        Page::Roadmap,
        roadmap::words::ROADMAP,
        roadmap::words::ROADMAP_TIP,
    ),
];

/// Whether it is known that the shown chat has no such page.
fn is_missing(state: &DeckUi, page: Page) -> bool {
    match page {
        Page::Stats | Page::Tasks => false,
        Page::Sessions => !family::has_page(state),
        Page::Roadmap => roadmap::has(state) == Some(false),
    }
}

/// The pages the shown chat has, in the order of their names. The Roadmap
/// comes when its file was found.
fn pages(state: &DeckUi) -> impl Iterator<Item = (Page, &'static str, &'static str)> {
    let sessions = family::has_page(state);
    let roadmap = roadmap::has(state) == Some(true);
    PAGES.into_iter().filter(move |(page, ..)| match page {
        Page::Stats | Page::Tasks => true,
        Page::Sessions => sessions,
        Page::Roadmap => roadmap,
    })
}

/// The page that shows: Stats in place of a picked page that is not there.
pub(super) fn on(state: &DeckUi) -> Page {
    let picked = state.page.page;
    if is_missing(state, picked) {
        Page::Stats
    } else {
        picked
    }
}

/// What the keyboard stops on in the right part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Control {
    /// The branch, to copy it.
    Branch,
    Open,
    Task(u32),
    ShowAll,
    /// The project's Notion desk.
    Desk,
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
    /// Ctrl+2 or Ctrl+4 asked for its page while the right part did not
    /// show: when, in the window's own time.
    pub(super) coming: Option<f64>,
    pub(super) page: Page,
    pub(super) walk: walk::WalkUi,
    pub(super) roadmap: roadmap::RoadmapUi,
    /// The chat picked last, and when, in the window's own time.
    pub(super) chat: Option<String>,
    picked_at: f64,
    away: Option<Away>,
    book: Option<Book>,
    looked: bool,
    stats: Option<Arc<SessionStats>>,
    pub(super) desk: desk::Desk,
    view: Option<(Key, Arc<View>)>,
    /// What Enter presses, and all that is there, as drawn last.
    pub(super) control: Option<Control>,
    pub(super) controls: Vec<Control>,
    /// The branch that was copied, and when, in the window's own time.
    copied: Option<(String, f64)>,
    /// The time of this frame, in the window's own time.
    at: f64,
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
    /// What the page of the window that opens next needs of this one.
    pub fn carry(&mut self) -> PageUi {
        PageUi {
            walk: self.walk.carry(),
            ..PageUi::default()
        }
    }

    /// The right part does not show any more: nothing is read for it.
    pub fn let_go(&mut self) {
        self.shown = false;
        self.focused = false;
        self.walk.stop_typing();
        self.roadmap.let_go();
        self.book = None;
        self.looked = false;
    }

    /// What was read of this chat's own file, while it is the picked one.
    pub(super) fn stats_of(&self, chat: &str) -> Option<Arc<SessionStats>> {
        let picked = self.chat.as_deref() == Some(chat);
        let stats = self.stats.as_ref().filter(|stats| picked && !stats.missing);
        stats.cloned()
    }

    /// Takes the pick of the list, and what a server chat is called.
    fn follow(&mut self, picked: Option<&Pick>, server: Option<&super::servers::Target>, at: f64) {
        let Some(Pick::Chat(id) | Pick::Sub { id, .. }) = picked else {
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
            // With the keyboard at the right Enter opens the chat at once.
            self.control = self.focused.then_some(Control::Open);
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

/// What a key or a click changes on the page (`again`).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Stands {
    page: Page,
    focused: bool,
    control: Option<Control>,
    task: Option<walk::Stop>,
    session: Option<family::Stop>,
    roadmap: Option<roadmap::Stop>,
}

impl Stands {
    pub fn of(state: &DeckUi) -> Self {
        let page = &state.page;
        Self {
            page: page.page,
            focused: page.focused,
            control: page.control.clone(),
            task: page.walk.at.clone(),
            session: state.family.at.clone(),
            roadmap: page.roadmap.at().cloned(),
        }
    }
}

/// What the page asks for, done after drawing.
enum Act {
    Open,
    CopyBranch,
    /// Opens a task on the Tasks page.
    Task(u32),
    /// Reads the task lists again.
    Read,
    ShowAll,
    /// Opens the project's Notion desk in the browser.
    Desk,
}

/// Turns the right part to the picked row. Whether that is a project of the
/// Claude app. A second time in a frame it changes nothing.
pub(super) fn take_pick(ui: &Ui, state: &mut DeckUi) -> bool {
    let at = ui.input(|i| i.time);
    state.page.at = at;
    if projects::page::follow(state) {
        return true;
    }
    let target = state.selected.as_ref();
    let target = target.and_then(|pick| state.servers.target(pick));
    let before = state.page.chat.clone();
    state.page.follow(state.selected.as_ref(), target, at);
    let another = state.page.chat != before && state.news.tab != Tab::Tasks;
    if another || clicked_chat(ui, state) {
        state.page.walk.follow_chat();
    }
    false
}

/// The server and the title of the chat the page shows as running elsewhere.
pub(super) fn away_shown(state: &DeckUi) -> Option<(String, String)> {
    let id = state.page.chat.as_ref()?;
    let (title, server) = away(state, id)?;
    Some((server.to_string(), title.to_string()))
}

/// The name of a picked chat that runs on a server, and the server.
pub(super) fn away<'a>(state: &'a DeckUi, id: &str) -> Option<(&'a str, &'a str)> {
    let away = state.page.away.as_ref().filter(|away| away.id == id)?;
    Some((&away.title, &away.server))
}

/// The chat about to be picked runs on a server. For a pick whose row was
/// not drawn: the drawn rows say it themselves (`take_pick`).
pub(super) fn runs_on(state: &mut DeckUi, id: &str, target: &super::servers::Target) {
    state.page.away = Some(Away {
        id: id.to_string(),
        title: target.title.clone(),
        server: target.server.clone(),
    });
}

/// The last tab was closed: the right part is as with no chat picked.
pub(super) fn show_nothing(state: &mut DeckUi) {
    state.page.chat = None;
    state.page.control = None;
    projects::page::leave(state);
}

/// One frame of the right part, in the whole of `ui`, with a gap this high
/// between the title and the names of the pages.
pub(super) fn show(ui: &mut Ui, gap: f32, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, look.tokens.window_bg);
    if take_pick(ui, state) {
        if !projects::page::show(ui, look, state) {
            middle(ui, full, words::PICK, look.tokens);
        }
        return;
    }
    let at = state.page.at;
    let names = Rect::from_min_size(
        pos2(full.left(), full.top() + TITLE_ROW + gap),
        vec2(full.width(), NAMES),
    );
    let below = Rect::from_min_max(pos2(full.left(), names.bottom()), full.max);
    let rested = at - state.page.picked_at >= RESTS;
    if !rested {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(RESTS));
    }
    let full_map = state.page.page == Page::Roadmap;
    roadmap::follow(ui, state, full_map, rested);
    let chat = shown_chat(state);
    family::follow(state, chat.as_ref(), look);
    let page = on(state);
    if page != Page::Sessions {
        family::page_gone(state);
    }
    let of_a_project = matches!(page, Page::Tasks | Page::Roadmap);
    if let Some(project) = walk::title(state).filter(|_| of_a_project) {
        title(ui, full, (None, &project), None, look);
        names_of_pages(ui, names, state, look.tokens);
        return of_project(ui, below, page, look, state, to_host);
    }
    let Some(chat) = chat else {
        state.page.controls.clear();
        let id = state.page.chat.as_ref();
        match state.page.away.as_ref().filter(|away| Some(&away.id) == id) {
            Some(away) => {
                title(ui, full, (None, &away.title), None, look);
                middle(ui, full, &words::elsewhere(&away.server), look.tokens);
            }
            None => {
                // The chat above the sub-sessions can be gone.
                let family =
                    subs::drawn(state).filter(|family| gap > 0.0 && !family.name.is_empty());
                if let Some(family) = family {
                    title(ui, full, (None, &family.name), None, look);
                }
                middle(ui, full, words::PICK, look.tokens);
            }
        }
        return;
    };
    if page != Page::Stats {
        let (main, name) = subs::title(state, &chat.id, &chat.title);
        title(ui, full, (main.as_deref(), &name), Some(chat.mark), look);
        names_of_pages(ui, names, state, look.tokens);
        return of_project(ui, below, page, look, state, to_host);
    }
    let view = view_of(ui, &chat, look, state, at);
    let (main, name) = subs::title(state, &chat.id, &view.title);
    title(ui, full, (main.as_deref(), &name), Some(view.mark), look);
    names_of_pages(ui, names, state, look.tokens);
    let reading = state.tasks.reading();
    let act = stats(ui, below, &view, (look, reading), &mut state.page);
    if let Some(act) = act {
        perform(act, &chat, &view, state, to_host);
        ui.ctx().request_repaint();
    }
}

/// A page that is about the project, not about the chat.
fn of_project(
    ui: &mut Ui,
    below: Rect,
    page: Page,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    match page {
        Page::Roadmap => roadmap::show(ui, below, look, state, to_host),
        Page::Sessions => family::page::show(ui, below, look, state, to_host),
        Page::Stats | Page::Tasks => walk::show(ui, below, look, state, to_host),
    }
}

/// A click in the list on the chat that is picked already.
fn clicked_chat(ui: &Ui, state: &DeckUi) -> bool {
    let chats = matches!(state.news.tab, Tab::Chats | Tab::Inbox);
    let rows = state.parts.rows();
    chats
        && matches!(state.selected, Some(Pick::Chat(_) | Pick::Sub { .. }))
        && ui.input(|i| {
            i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|at| rows.contains(at))
        })
}

/// Turns to a page. Stats and Sessions are about the picked chat, so a
/// project opened on the Tasks tab is left then.
fn turn_to(state: &mut DeckUi, page: Page) {
    state.page.page = page;
    let of_a_chat = matches!(page, Page::Stats | Page::Sessions);
    if of_a_chat && shown_chat(state).is_some() {
        state.page.walk.follow_chat();
    }
}

/// The next page the shown chat has, or the one before, round at the ends.
/// The keyboard stays where it is.
pub(super) fn step_page(state: &mut DeckUi, back: bool) {
    let all: Vec<Page> = pages(state).map(|(page, ..)| page).collect();
    if let Some(next) = step_round(&all, on(state), back) {
        turn_to(state, next);
    }
}

/// The chat the page is about; None when none was picked, or it is gone.
pub(super) fn shown_chat(state: &DeckUi) -> Option<Chat> {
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
    let (window, id) = (ui.ctx().clone(), ui.ctx().viewport_id());
    let desk = &mut state.page.desk;
    let desk = desk.of(chat, move || window.request_repaint_of(id));
    let given = Given {
        chat,
        knows,
        stats: state.page.stats.clone(),
        usage: state.stats.latest.clone(),
        chat_of: &state.stats.chat_of,
        now: look.now,
        desk,
    };
    let key = given.key(&state.tasks);
    if let Some((built, view)) = &state.page.view {
        if *built == key {
            return Arc::clone(view);
        }
    }
    if knows {
        // The chat went on, and its file is read a moment later.
        ui.ctx().request_repaint_after(READ_AFTER);
    }
    let view = Arc::new(view::build(&given, &mut state.tasks, engine));
    state.page.view = Some((key, Arc::clone(&view)));
    view
}

/// The chat's mark and name. A sub-session has the name of its main chat
/// before its own; in a narrow page that one is cut first.
fn title(ui: &Ui, full: Rect, (main, name): (Option<&str>, &str), mark: Option<Mark>, look: &Look) {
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
    let cut = |words: &str, room: f32| {
        let colour = look.tokens.text_primary;
        lines::cut(painter, words, theme::semibold(TITLE), colour, room)
    };
    let mut put = |words: Arc<Galley>| {
        let at = pos2(x, middle - words.size().y / 2.0);
        x += words.size().x;
        painter.galley(at, words, Color32::PLACEHOLDER);
    };
    let Some(main) = main else {
        return put(cut(name, room));
    };
    let own = cut(&format!("{UNDER}{name}"), room - LEAST_MAIN);
    let left = room - own.size().x;
    put(cut(main, left));
    put(own);
}

/// The strip with the names of the pages, as the tabs at the left. Tasks
/// has the count of the project's ready tasks, Sessions that of the
/// sub-sessions that are not in Fleet, Roadmap a flag with no goal.
fn names_of_pages(ui: &Ui, strip: Rect, state: &mut DeckUi, tokens: &Tokens) {
    let painter = ui.painter();
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let ready = walk::ready(state);
    let missing = family::missing(state);
    let no_goal = roadmap::has_no_goal(state);
    let shown = on(state);
    let digits = state.tab_keys.on(Row::Page);
    let laid = |(at, name, tip): (Page, &'static str, &'static str)| {
        let on = shown == at;
        let (font, colour) = if on {
            (theme::semibold(NAME), tokens.text_primary)
        } else {
            (theme::regular(NAME), tokens.text_secondary)
        };
        let words = painter.layout_job(text::job(name, font, colour, None));
        let count = match at {
            Page::Stats | Page::Roadmap => 0,
            Page::Tasks => ready,
            Page::Sessions => missing,
        };
        let count = (count > 0).then(|| count.to_string());
        let after = count.map(|count| After::Count(Badge::lay(painter, &count, tokens)));
        if at == Page::Roadmap && no_goal {
            let tip = roadmap::words::NO_GOAL_TIP;
            return (at, name, tip, words, Some(After::NoGoal));
        }
        (at, name, tip, words, after)
    };
    let mut names: Vec<_> = pages(state).map(laid).collect();
    let wide = |words: &Galley, badge: &Option<After>| {
        words.size().x
            + badge
                .as_ref()
                .map_or(0.0, |badge| BADGE_GAP + badge.width())
    };
    let sum = |names: &[(_, _, _, Arc<Galley>, Option<After>)]| {
        let all = names.iter().map(|(.., words, badge)| wide(words, badge));
        all.sum::<f32>()
    };
    let mut pad = name_pad(sum(&names), names.len(), strip.width());
    if pad.is_none() {
        // The names go before the counts.
        names.iter_mut().for_each(|(.., badge)| *badge = None);
        pad = name_pad(sum(&names), names.len(), strip.width());
    }
    let pad = pad.unwrap_or(NAME_PAD_LEAST);
    let mut x = strip.left() + NAMES_PAD + NAME_PAD - pad;
    for (at, name, tip, words, badge) in names {
        let on = shown == at;
        let size = vec2(wide(&words, &badge) + 2.0 * pad, NAMES - 1.0);
        let rect = Rect::from_min_size(pos2(x, strip.top()), size);
        let response = ui
            .interact(rect, ui.id().with(("fleet-page", name)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .tip(tip);
        if response.clicked() {
            turn_to(state, at);
            // A click on a page with keys of its own gives it the keyboard,
            // as one in the page.
            state.page.focused = at != Page::Stats;
            ui.ctx().request_repaint();
        }
        if on {
            let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
            painter.rect_filled(line, 0.0, tokens.accent);
        } else if response.hovered() {
            painter.rect_filled(rect, 4.0, tokens.hover_bg);
        }
        let place = pos2(rect.left() + pad, rect.center().y - words.size().y / 2.0);
        let after = place.x + words.size().x + BADGE_GAP;
        painter.galley(place, words, Color32::PLACEHOLDER);
        if let Some(badge) = badge {
            badge.paint(painter, pos2(after, rect.center().y), tokens);
        }
        let number = PAGES.iter().position(|(page, ..)| *page == at);
        if let Some(number) = number.filter(|_| digits) {
            tab_keys::chip(painter, (rect, pad), number + 1, tokens);
        }
        x = rect.right() + NAME_GAP;
    }
}

/// The space at both sides of each page's name, so that all fit into `room`:
/// the usual one, or less in a narrow page. None when even the least is too
/// much.
fn name_pad(words: f32, count: usize, room: f32) -> Option<f32> {
    let gaps = count.saturating_sub(1) as f32;
    let spare = room - 2.0 * NAMES_PAD - NAME_PAD - words - NAME_GAP * gaps;
    let pad = (spare / (2.0 * gaps.max(1.0))).min(NAME_PAD);
    (pad >= NAME_PAD_LEAST).then_some(pad)
}

/// Words in the middle of an empty page.
pub(super) fn middle(ui: &Ui, full: Rect, words: &str, tokens: &Tokens) {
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
fn stats(
    ui: &mut Ui,
    below: Rect,
    view: &View,
    (look, reading): (&Look, bool),
    page: &mut PageUi,
) -> Option<Act> {
    let tokens = look.tokens;
    let down = std::mem::take(&mut page.scroll);
    let chat = page.chat.clone();
    let scroll = |ui: &mut Ui, rect: Rect, name: &str, add: &mut dyn FnMut(&mut Ui)| {
        let mut part = ui.new_child(UiBuilder::new().id_salt(name).max_rect(rect));
        part.set_clip_rect(rect.intersect(ui.clip_rect()));
        let shown = ScrollArea::vertical()
            .id_salt((name, &chat))
            .auto_shrink(false)
            .show(&mut part, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                if down != 0.0 {
                    ui.scroll_with_delta(vec2(0.0, -down));
                }
                select::area(ui, (name, &chat), |ui| {
                    add(ui);
                    None::<()>
                });
            });
        super::sizes::scrolled(&part, shown);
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
                work::show(ui, view, Some(below.height()), (look, reading), page)
            });
        });
        scroll(ui, right, "fleet-numbers", &mut |ui| {
            padded(ui, NUMBERS_PAD, |ui| numbers::show(ui, view, tokens));
        });
        return act;
    }
    scroll(ui, below, "fleet-page", &mut |ui| {
        act = padded(ui, PAD, |ui| {
            work::show(ui, view, None, (look, reading), page)
        });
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
        Act::CopyBranch => {
            let branch = view.branch.clone().unwrap_or_default();
            if walk::copy(state, &branch) {
                state.page.copied = Some((branch, state.page.at));
            }
        }
        Act::Task(number) => {
            if let Some(path) = &view.tasks.path {
                walk::open(state, path, number);
            }
        }
        Act::Read => state.tasks.read_now(),
        Act::ShowAll => {
            if let Some(path) = &view.tasks.path {
                state.tasks.reveal(path);
            }
            news::turn_to(state, Tab::Tasks);
        }
        Act::Desk => {
            if let Some(address) = &view.desk {
                #[cfg(test)]
                state.page.walk.links.push(address.clone());
                claude_app::open_link(address);
            }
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
        Control::Branch => Some(Act::CopyBranch),
        Control::ShowAll => Some(Act::ShowAll),
        Control::Desk => Some(Act::Desk),
        Control::Task(number) => {
            let mut rows = view.tasks.rows.iter();
            let listed = rows.any(|task| task.number == *number);
            listed.then_some(Act::Task(*number))
        }
    };
    if let Some(act) = act {
        perform(act, &chat, &view, state, to_host);
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Open => to::row("chats.open"),
        Act::CopyBranch => to::no(to::COPIES),
        Act::Task(_) | Act::Read | Act::ShowAll | Act::Desk => to::no(to::LOOKS),
    }
}
