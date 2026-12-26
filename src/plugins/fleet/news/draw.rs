//! Drawing the tabs (a strip at the top of the list, or in the window's
//! title bar, `title_bar`), the News tab, and the unseen count in mini mode.
//! Sizes are the design page's (sections 13 and 14): a 30 px strip, 24 px
//! group lines, and one block per chat drawn by `groups`, with a thin line
//! between the blocks.

use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Pos2, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::find;
use super::super::list;
use super::super::model::Line as ChatLine;
use super::super::open_app::open_chat;
use super::super::page::walk;
use super::super::rows::Look;
use super::super::scale::{self, Tips};
use super::super::servers;
use super::super::sizes;
use super::super::stats;
use super::super::tab_keys::{self, Row};
use super::super::window::{empty, DeckUi};
use super::super::Settings;
use super::collect::Item;
use super::groups::{self, BlockParts, Shown};
pub(in crate::plugins::fleet) use super::head::chevron;
use super::head::{head_line, HeadParts};
use super::view::{self, ChatFold, Head, Line};
use super::Tab;

pub const TABS: f32 = 30.0;
const TAB_PAD: f32 = 10.0;
/// In a narrow list.
const TAB_PAD_LEAST: f32 = 4.0;
const DOT: f32 = 6.0;
const TAB_GAP: f32 = 2.0;
const STRIP_PAD: f32 = 6.0;
const TAB_SIZE: f32 = 13.0;
pub(super) const SMALL: f32 = 12.0;
const BADGE_H: f32 = 16.0;
const BADGE_MIN: f32 = 18.0;
const BADGE_PAD: f32 = 5.0;

const HEAD: f32 = 24.0;
const HEAD_GAP: f32 = 4.0;
pub(super) const PAD: f32 = 10.0;
const LINE: f32 = 16.0;
pub(super) const PART_GAP: f32 = 6.0;
const LIST_BOTTOM: f32 = 6.0;
/// The count's height in mini mode.
pub const MINI_COUNT: f32 = 20.0;

/// Draws the tabs strip, unless the title bar has the tabs, and under it
/// the tab that is on.
pub(in crate::plugins::fleet) fn body(
    ui: &mut Ui,
    rest: Rect,
    lines: &[ChatLine],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let one_bar = state.parts.one_bar;
    let high = if one_bar { 0.0 } else { TABS };
    let strip = Rect::from_min_size(rest.min, vec2(rest.width(), high));
    let waiting = super::super::waits::count(state);
    let ctx = ui.ctx().clone();
    let roots = if super::super::demo::on() {
        super::super::demo::task_roots()
    } else {
        look.settings.task_folders.clone()
    };
    state.tasks.tick(
        &roots,
        &look.settings.hidden,
        (look.settings.tasks_sort, look.settings.tasks_order),
        move || {
            ctx.request_repaint_of(super::super::window::viewport_id());
        },
    );
    if !one_bar {
        tabs(ui, strip, state, look.tokens, waiting);
    }
    let mut below = Rect::from_min_max(pos2(rest.left(), strip.bottom()), rest.max);
    if state.news.tab == Tab::Chats && !one_bar {
        find::icon(ui, strip, state, look.tokens);
    }
    if state.news.tab == Tab::Chats && state.find.open {
        let room = Rect::from_min_size(below.min, vec2(below.width(), find::ROOM));
        find::field(ui, room, lines, state, to_host);
        below.min.y = room.bottom();
    }
    if state.news.tab == Tab::Chats && state.cache.all_shown {
        below = super::super::no_windows::line(ui, below, look.tokens);
    }
    if state.news.tab == Tab::Chats {
        below = super::super::by_agent::line(ui, below, &mut state.agents, look.tokens);
    }
    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(below));
    if state.news.tab == Tab::Servers && !state.servers.is_on() {
        state.news.tab = Tab::Chats;
    }
    // The picked chat's page shows the same numbers as the mark.
    let mark = look.settings.token_mark != super::super::token_mark::Style::Off;
    state.stats.bar_on = mark || state.page.shown;
    match state.news.tab {
        Tab::News => show(&mut list_ui, look, state, to_host),
        Tab::Stats => stats::draw::show(&mut list_ui, look, state, to_host),
        Tab::Waits => {
            // The question is the point there, so it keeps its own line.
            let settings = Settings {
                one_line: false,
                ..look.settings.clone()
            };
            let look = Look {
                settings: &settings,
                ..*look
            };
            super::super::waits::show(&mut list_ui, &look, state, to_host, waiting);
        }
        Tab::Tasks if walk::over(state) => walk::show(&mut list_ui, below, look, state, to_host),
        Tab::Tasks => super::super::tasks::show(&mut list_ui, look, state, to_host),
        Tab::Servers => servers::tab::draw::show(&mut list_ui, look, state),
        Tab::Chats if state.find.active() && lines.is_empty() => {
            find::no_match(&mut list_ui, &state.find.text, look.tokens);
        }
        Tab::Chats if !servers::draw::has_lines(lines, state) => {
            empty(&mut list_ui, look.tokens, !state.chats.is_empty());
        }
        Tab::Chats => list::show(&mut list_ui, lines, look, state, to_host),
    }
}

pub(super) fn galley(
    painter: &Painter,
    words: &str,
    font: egui::FontId,
    colour: Color32,
) -> Arc<Galley> {
    painter.layout_job(text::job(words, font, colour, None))
}

pub(super) fn cut_job(mut job: LayoutJob, width: f32, rows: usize) -> LayoutJob {
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: rows,
        break_anywhere: rows == 1,
        overflow_character: Some('\u{2026}'),
    };
    job
}

pub(super) fn put(painter: &Painter, left: f32, middle: f32, galley: Arc<Galley>) -> f32 {
    let size = galley.size();
    painter.galley(
        pos2(left, middle - size.y / 2.0),
        galley,
        Color32::PLACEHOLDER,
    );
    size.x
}

/// One tab of the strip with its texts laid out.
struct TabWords {
    tab: Tab,
    name: &'static str,
    words: Arc<Galley>,
    count: Option<Badge>,
    /// Its count is only a dot.
    dot: bool,
    /// Its size beside the design's: less than 1 in a list drawn so much
    /// larger that the tabs have no room at full size.
    size: f32,
    colour: Color32,
}

/// A count in a filled pill, at a tab's name and at a page's.
pub(in crate::plugins::fleet) struct Badge {
    count: Arc<Galley>,
    pub(in crate::plugins::fleet) width: f32,
}

impl Badge {
    pub(in crate::plugins::fleet) fn lay(painter: &Painter, count: &str, tokens: &Tokens) -> Self {
        let count = galley(painter, count, theme::semibold(SMALL), tokens.window_bg);
        let width = (count.size().x + 2.0 * BADGE_PAD).max(BADGE_MIN);
        Self { count, width }
    }

    /// `at`: the middle of its left end.
    pub(in crate::plugins::fleet) fn paint(self, painter: &Painter, at: Pos2, colour: Color32) {
        let size = vec2(self.width, BADGE_H);
        let pill = Rect::from_min_size(pos2(at.x, at.y - BADGE_H / 2.0), size);
        painter.rect_filled(pill, BADGE_H / 2.0, colour);
        let at = pill.center() - self.count.size() / 2.0;
        painter.galley(at, self.count, Color32::PLACEHOLDER);
    }
}

/// What a list too narrow for all tabs leaves out, one step after another.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Less {
    No,
    ShortName,
    NewsDot,
    Dots,
}

impl TabWords {
    fn badge(&self) -> f32 {
        let wide = |badge: &Badge| PART_GAP + if self.dot { DOT } else { badge.width };
        self.count.as_ref().map_or(0.0, wide) * self.size
    }

    fn width(&self, pad: f32) -> f32 {
        2.0 * pad + self.words.size().x + self.badge()
    }
}

/// The space at both sides of each tab's words, so that all fit in `room`:
/// the usual one, or less in a narrow list. None when even the least is
/// too much.
pub(in crate::plugins::fleet) fn tab_pad(words: f32, count: usize, room: f32) -> Option<f32> {
    let spare = room - words - TAB_GAP * count as f32;
    let pad = (spare / (2.0 * count as f32)).min(TAB_PAD);
    (pad >= TAB_PAD_LEAST).then_some(pad)
}

/// The part of their size with which the tabs fit in `room`. On the screen
/// the names are never under 12 px.
fn tab_size(tabs: &[TabWords], room: f32, factor: f32) -> f32 {
    let wide = tabs.iter().map(|tab| tab.width(TAB_PAD_LEAST) + TAB_GAP);
    // A little less, for letters end on whole pixels.
    let size = (room - tabs.len() as f32) / wide.sum::<f32>();
    size.clamp((SMALL / TAB_SIZE / factor).min(1.0), 1.0)
}

/// What a tab is called where there is room.
fn name_of(tab: Tab) -> &'static str {
    match tab {
        Tab::Chats => view::CHATS,
        Tab::Waits => super::super::waits::TAB,
        Tab::Tasks => super::super::tasks::TAB,
        Tab::News => view::NEWS,
        Tab::Servers => servers::tab::view::TAB,
        Tab::Stats => stats::view::TAB,
    }
}

fn font_of(on: bool, size: f32) -> egui::FontId {
    if on {
        theme::semibold(TAB_SIZE * size)
    } else {
        theme::regular(TAB_SIZE * size)
    }
}

/// The tabs, laid out: "Chats", "Waits for you" with the count of chats that
/// wait, "Tasks" with the count of ready tasks in the projects' task lists,
/// "News" with its amber count of unseen replies, "Servers" with its red
/// count of problems while a server is listed, and "Stats".
pub(in crate::plugins::fleet) struct Strip {
    tabs: Vec<TabWords>,
    /// The space at both sides of each tab's words.
    pad: f32,
    /// The part of the design's size the tabs have.
    size: f32,
    problems: Vec<String>,
}

impl Strip {
    /// `room` is what the tabs may take, and `most` the space at both sides
    /// of a tab's words where there is enough. `factor` is the text size the
    /// tabs are drawn at.
    pub fn lay(
        painter: &Painter,
        state: &DeckUi,
        tokens: &Tokens,
        waiting: usize,
        (room, most): (f32, f32),
        factor: f32,
    ) -> Self {
        let problems = if state.servers.is_on() {
            servers::tab::view::problems(&state.servers.views())
        } else {
            Vec::new()
        };
        let lay = |tab: Tab, less: Less, size: f32| {
            let asks = super::super::model::Mark::AsksYou;
            let (number, colour) = match tab {
                Tab::Chats | Tab::Stats => (0, tokens.accent),
                Tab::Waits => (waiting, super::super::marks::colour(asks, tokens)),
                Tab::Tasks => (state.tasks.ready(), tokens.accent),
                Tab::News => (state.news.count, tokens.accent),
                Tab::Servers => (problems.len(), tokens.danger),
            };
            let name = name_of(tab);
            let shown = if less >= Less::ShortName && tab == Tab::Waits {
                super::super::waits::TAB_SHORT
            } else {
                name
            };
            let on = state.news.tab == tab;
            let words = if on {
                tokens.text_primary
            } else {
                tokens.text_secondary
            };
            let count = (number > 0).then(|| Badge::lay(painter, &number.to_string(), tokens));
            let dot = less == Less::Dots || less == Less::NewsDot && tab == Tab::News;
            TabWords {
                tab,
                name,
                dot,
                size,
                words: galley(painter, shown, font_of(on, size), words),
                count,
                colour,
            }
        };
        let all = |less, size| -> Vec<TabWords> {
            let tabs = super::keys::tabs(state.servers.is_on());
            tabs.iter().map(|&tab| lay(tab, less, size)).collect()
        };
        let fit = |tabs: &[TabWords]| {
            let words = tabs.iter().map(|tab| tab.width(0.0)).sum();
            tab_pad(words, tabs.len(), room).map(|pad| pad.min(most))
        };
        let mut shown = all(Less::No, 1.0);
        let mut pad = fit(&shown);
        for less in [Less::ShortName, Less::NewsDot, Less::Dots] {
            if pad.is_none() {
                shown = all(less, 1.0);
                pad = fit(&shown);
            }
        }
        let mut size = 1.0;
        if pad.is_none() {
            size = tab_size(&shown, room, factor);
            shown = all(Less::Dots, size);
        }
        Self {
            tabs: shown,
            pad: pad.unwrap_or(TAB_PAD_LEAST * size),
            size,
            problems,
        }
    }

    /// The most the tabs take, whichever is on, with `pad` at both sides of
    /// their words and a number of two digits on each that can have one.
    pub fn widest(painter: &Painter, servers: bool, pad: f32, tokens: &Tokens) -> f32 {
        let count = PART_GAP + Badge::lay(painter, "99", tokens).width;
        let tabs = super::keys::tabs(servers).iter();
        tabs.map(|&tab| {
            let wide = |on: bool| {
                let words = galley(painter, name_of(tab), font_of(on, 1.0), tokens.text_primary);
                words.size().x
            };
            let count = if matches!(tab, Tab::Chats | Tab::Stats) {
                0.0
            } else {
                count
            };
            wide(true).max(wide(false)) + count + 2.0 * pad + TAB_GAP
        })
        .sum()
    }

    pub fn width(&self) -> f32 {
        let wide = |tab: &TabWords| tab.width(self.pad) + TAB_GAP * self.size;
        self.tabs.iter().map(wide).sum()
    }

    /// Draws the tabs from `left` on, as high as `strip`.
    pub fn show(self, ui: &Ui, strip: Rect, left: f32, state: &mut DeckUi, tokens: &Tokens) {
        let painter = ui.painter_at(strip);
        let (pad, size) = (self.pad, self.size);
        let high = strip.height() - 1.0;
        let mut x = left;
        let digits = state.tab_keys.on(Row::Top);
        for (number, one) in (1..).zip(self.tabs) {
            let (tab, width) = (one.tab, one.width(pad));
            let on = state.news.tab == tab;
            let rect = Rect::from_min_size(pos2(x, strip.bottom() - high), vec2(width, high));
            let response = ui
                .interact(rect, ui.id().with(("cd-tab", one.name)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.hovered() && !on {
                painter.rect_filled(rect, 4.0, tokens.hover_bg);
            }
            let middle = rect.center().y;
            let mut at = rect.left() + pad;
            at += put(&painter, at, middle, one.words) + PART_GAP * size;
            if one.dot && one.count.is_some() {
                let radius = DOT * size / 2.0;
                painter.circle_filled(pos2(at + radius, middle), radius, one.colour);
            } else if let Some(count) = one.count {
                count.paint(&painter, pos2(at, middle), one.colour);
            }
            if on {
                let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
                painter.rect_filled(line, 0.0, tokens.accent);
            }
            if response.clicked() {
                state.news.tab = tab;
            }
            if digits {
                tab_keys::chip(&painter, (rect, pad), number, tokens);
            }
            let mut tip = format!("{} (Alt+{number})", one.name);
            if tab == Tab::Servers && !self.problems.is_empty() {
                tip = format!(
                    "{tip}\n{}",
                    servers::tab::view::problems_text(&self.problems)
                );
            }
            response.tip(tip);
            x += width + TAB_GAP * size;
        }
    }
}

/// The tabs in a row of their own.
fn tabs(ui: &Ui, strip: Rect, state: &mut DeckUi, tokens: &Tokens, waiting: usize) {
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, tokens.window_bg);
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, tokens.border),
    );
    let room = (strip.width() - STRIP_PAD - find::ICON_ROOM, TAB_PAD);
    let laid = Strip::lay(&painter, state, tokens, waiting, room, scale::factor(ui));
    laid.show(ui, strip, strip.left() + STRIP_PAD, state, tokens);
}

/// The text of an item, laid out: its first lines when closed, its whole
/// reply cut at `LONG_LINES` when open. With the link's words when cut.
fn text_of(
    painter: &Painter,
    item: &Item,
    open: bool,
    whole: bool,
    width: f32,
    tokens: &Tokens,
) -> (Arc<Galley>, Option<String>) {
    let colour = if item.unseen || open {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    if !open {
        let job = text::job(
            &view::short_text(&item.text),
            theme::regular(SMALL),
            colour,
            Some(LINE),
        );
        return (
            painter.layout_job(cut_job(job, width, view::SHORT_LINES)),
            None,
        );
    }
    let job = text::job(item.text.trim(), theme::regular(SMALL), colour, Some(LINE));
    let all = painter.layout_job(cut_job(job.clone(), width, usize::MAX));
    let (rows, link) = view::cut(all.rows.len(), whole);
    if link.is_none() {
        return (all, None);
    }
    (painter.layout_job(cut_job(job, width, rows)), link)
}

fn head_height(first: bool) -> f32 {
    if first {
        HEAD
    } else {
        HEAD + HEAD_GAP
    }
}

/// A reply's text, laid out, the words of its "Show all" link, its time.
type Laid = (Arc<Galley>, Option<String>, Arc<Galley>);

/// What a frame of the tab asks for, applied after drawing.
#[derive(Default)]
pub(super) struct Asks {
    pub toggle: Option<String>,
    pub open_chat: Option<Item>,
    /// A block line's chat to open.
    pub open_block: Option<Item>,
    pub whole: Option<String>,
    pub fold: Option<Head>,
    /// A chat and how it is to fold.
    pub fold_chat: Option<(String, ChatFold)>,
    pub only_unseen: bool,
    pub mark_all: bool,
    pub select: Option<String>,
}

/// Whether the line at `at` is the last of a chat's block.
fn ends_block(lines: &[Line], at: usize) -> bool {
    matches!(
        lines[at],
        Line::Block { .. } | Line::Item(_) | Line::Earlier { .. }
    ) && !matches!(
        lines.get(at + 1),
        Some(Line::Item(_) | Line::Earlier { .. })
    )
}

/// One frame of the News tab.
fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let tokens = look.tokens;
    let news = Arc::clone(&state.news.news);
    let lines = view::lines(&news, &*state.news);
    state.news.picks = view::picks(&lines);
    if lines == [Line::Empty] {
        empty_tab(ui, tokens);
        return;
    }
    let mut asks = Asks::default();
    let shown = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let width = ui.available_width();
            let painter = ui.painter().clone();
            let laid: Vec<(f32, f32, Option<Laid>)> = lines
                .iter()
                .enumerate()
                .map(|(at, line)| {
                    let bottom = if ends_block(&lines, at) {
                        groups::BLOCK_BOTTOM
                    } else {
                        0.0
                    };
                    match line {
                        Line::Head { .. } => (head_height(at == 0), 0.0, None),
                        Line::Block { .. } => (
                            groups::BLOCK_TOP + groups::BLOCK_LINE + bottom,
                            bottom,
                            None,
                        ),
                        Line::Item(item) => {
                            let open = state.news.open.as_deref() == Some(item.key.as_str());
                            let whole = state.news.whole.contains(&item.key);
                            let time = groups::time(&painter, item, look);
                            let room = groups::text_width(width, &time);
                            let (galley, link) = text_of(&painter, item, open, whole, room, tokens);
                            let height = groups::reply_height(&galley, open, link.is_some());
                            (height + bottom, bottom, Some((galley, link, time)))
                        }
                        Line::Earlier { .. } => (groups::EARLIER + bottom, bottom, None),
                        Line::Empty => (0.0, 0.0, None),
                    }
                })
                .collect();
            let total: f32 = laid.iter().map(|(h, _, _)| h).sum::<f32>() + LIST_BOTTOM;
            let (area, _) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
            let painter = ui.painter_at(area);
            let mut top = area.top();
            for ((line, (height, bottom, laid)), at) in lines.iter().zip(&laid).zip(0..) {
                let whole = Rect::from_min_size(pos2(area.left(), top), vec2(width, *height));
                let rect =
                    Rect::from_min_max(whole.min, pos2(whole.right(), whole.bottom() - bottom));
                top += height;
                let key = match line {
                    Line::Head { head, .. } => Some(head.key()),
                    Line::Block { head, item, .. } => Some(view::block_key(*head, &item.chat)),
                    Line::Item(item) => Some(item.key.clone()),
                    Line::Earlier { .. } | Line::Empty => None,
                };
                let selected = key.is_some() && state.news.selected == key;
                sizes::picked(ui, rect, selected, &mut state.news.scroll_to_selected);
                if !ui.is_rect_visible(whole) {
                    continue;
                }
                match line {
                    Line::Head {
                        head,
                        count,
                        folded,
                        dot,
                    } => {
                        let rect = Rect::from_min_max(
                            pos2(whole.left(), whole.bottom() - HEAD),
                            whole.max,
                        );
                        let parts = HeadParts {
                            head: *head,
                            count: *count,
                            folded: *folded,
                            dot: *dot,
                            selected,
                            only_unseen: state.news.only_unseen,
                        };
                        head_line(ui, &painter, rect, &parts, tokens, &mut asks, at);
                    }
                    Line::Block {
                        head,
                        item,
                        unseen,
                        open,
                        fold,
                    } => {
                        let parts = BlockParts {
                            head: *head,
                            fold: *fold,
                            item,
                            unseen: *unseen,
                            open: *open,
                            selected,
                            after_block: at > 0 && !matches!(lines[at - 1], Line::Head { .. }),
                        };
                        groups::block_line(ui, &painter, rect, &parts, look, &mut asks);
                    }
                    Line::Item(item) => {
                        let Some((galley, link, time)) = laid else {
                            continue;
                        };
                        let shown = Shown {
                            open: state.news.open.as_deref() == Some(item.key.as_str()),
                            selected,
                            galley: galley.clone(),
                            link: link.clone(),
                            time: time.clone(),
                        };
                        groups::reply(ui, &painter, rect, item, &shown, look, &mut asks);
                    }
                    Line::Earlier { chat, count } => {
                        groups::earlier(ui, &painter, rect, chat, *count, tokens, &mut asks);
                    }
                    Line::Empty => {}
                }
            }
        });
    sizes::scrolled(ui, shown);
    apply(asks, state, to_host, look.now);
}

/// Applies what the clicks asked for.
fn apply(asks: Asks, state: &mut DeckUi, to_host: &HostChannel, now: u64) {
    let news = &mut state.news;
    if let Some(key) = asks.select {
        news.selected = Some(key);
    }
    if let Some(key) = asks.toggle {
        news.toggle(&key, now);
    }
    if let Some(key) = asks.whole {
        news.whole.insert(key);
    }
    if let Some(head) = asks.fold {
        let folded = news.is_folded(head);
        news.fold(head, !folded);
    }
    if let Some((chat, folded)) = asks.fold_chat {
        news.fold_chat(&chat, folded);
    }
    if asks.only_unseen {
        news.only_unseen = !news.only_unseen;
    }
    if asks.mark_all {
        news.mark_all(now);
    }
    if let Some(item) = asks.open_chat {
        open_item(state, &item, to_host, now);
    }
    if let Some(item) = asks.open_block {
        open_block(state, &item, to_host, now);
    }
}

/// Opens an item's chat the way the Chats tab does: its window, the
/// Claude app, or a terminal on its server. The reply counts as seen.
pub fn open_item(state: &mut DeckUi, item: &Item, to_host: &HostChannel, now: u64) {
    state.news.read(&item.key, now);
    match &item.server {
        Some(server) => servers::open_terminal(server, item.folder.as_deref()),
        None => open_chat(
            item.window.map(isize::from),
            &item.chat,
            &item.title,
            to_host,
        ),
    }
}

/// Opens a block line's chat; every reply of the chat counts as seen,
/// since the user goes to the chat itself.
pub fn open_block(state: &mut DeckUi, item: &Item, to_host: &HostChannel, now: u64) {
    state.news.read_chat(&item.chat, now);
    open_item(state, item, to_host, now);
}

/// The words of an empty tab.
fn empty_tab(ui: &mut Ui, tokens: &Tokens) {
    let mut job = text::job(
        view::EMPTY,
        theme::regular(13.0),
        tokens.text_secondary,
        None,
    );
    job.halign = egui::Align::Center;
    job.wrap.max_width = (ui.max_rect().width() - 36.0).max(0.0);
    let galley = ui.painter().layout_job(job);
    let rect = ui.max_rect();
    ui.painter().galley(
        pos2(rect.center().x, rect.top() + 28.0),
        galley,
        Color32::PLACEHOLDER,
    );
}

/// The count of unseen replies under the Full list button in mini mode.
/// True when it was clicked: the full window then opens on the News tab.
pub fn mini_count(ui: &mut Ui, rect: Rect, count: usize, tokens: &Tokens) -> bool {
    if count == 0 {
        return false;
    }
    let painter = ui.painter_at(rect);
    let words = galley(
        &painter,
        &count.to_string(),
        theme::semibold(SMALL),
        tokens.window_bg,
    );
    let width = (words.size().x + 2.0 * BADGE_PAD).max(BADGE_MIN);
    let badge = Rect::from_center_size(rect.center(), vec2(width, BADGE_H));
    let response = ui
        .interact(badge, ui.id().with("cd-mini-news"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(view::mini_tip(count));
    painter.rect_filled(badge, BADGE_H / 2.0, tokens.accent);
    let size = words.size();
    painter.galley(badge.center() - size / 2.0, words, Color32::PLACEHOLDER);
    response.clicked()
}
