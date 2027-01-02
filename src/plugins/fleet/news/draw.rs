//! Drawing the tabs (a strip at the top of the list, or in the window's
//! title bar, `title_bar`), the tab that is on, and the count of the Inbox
//! in mini mode. The strip is 30 px high (design section 13).

use std::sync::Arc;

use egui::{pos2, vec2, Color32, CursorIcon, Galley, Painter, Pos2, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::find;
use super::super::inbox;
use super::super::list;
use super::super::model::Line as ChatLine;
use super::super::page::walk;
use super::super::projects;
use super::super::rows::Look;
use super::super::scale::{self, Tips};
use super::super::servers;
use super::super::stats;
use super::super::tab_keys::{self, Row};
use super::super::window::{empty, DeckUi};
use super::view;
use super::Tab;

pub const TABS: f32 = 30.0;
const TAB_PAD: f32 = 10.0;
/// In a narrow list.
const TAB_PAD_LEAST: f32 = 4.0;
const DOT: f32 = 6.0;
const TAB_GAP: f32 = 2.0;
const STRIP_PAD: f32 = 6.0;
const TAB_SIZE: f32 = 13.0;
const SMALL: f32 = 12.0;
const BADGE_H: f32 = 16.0;
const BADGE_MIN: f32 = 18.0;
const BADGE_PAD: f32 = 5.0;

const PART_GAP: f32 = 6.0;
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
        tabs(ui, strip, state, look.tokens);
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
    if let Some(says) = state.cache.says.filter(|_| state.news.tab == Tab::Chats) {
        below = super::super::no_windows::line(ui, below, says, look.tokens);
    }
    if state.news.tab == Tab::Chats {
        below = super::super::by_agent::line(ui, below, &mut state.agents, look.tokens);
    }
    let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(below));
    let gone = match state.news.tab {
        Tab::Servers => !state.servers.is_on(),
        Tab::Projects => !state.projects.on,
        _ => false,
    };
    if gone {
        // Nobody turned to it, so the keyboard stays where it is.
        state.news.tab = Tab::Chats;
    }
    // The picked chat's page shows the same numbers as the mark.
    let mark = look.settings.token_mark != super::super::token_mark::Style::Off;
    state.stats.bar_on = mark || state.page.shown;
    match state.news.tab {
        Tab::Stats => stats::draw::show(&mut list_ui, look, state, to_host),
        Tab::Inbox => inbox::draw::show(&mut list_ui, look, state, to_host),
        Tab::Tasks if walk::over(state) => walk::show(&mut list_ui, below, look, state, to_host),
        Tab::Tasks => super::super::tasks::show(&mut list_ui, look, state, to_host),
        Tab::Projects => projects::tab::show(&mut list_ui, look, state, to_host),
        Tab::Servers => servers::tab::draw::show(&mut list_ui, look, state),
        Tab::Chats if state.find.active() && lines.is_empty() => {
            find::no_match(&mut list_ui, &state.find.text, look.tokens);
        }
        Tab::Chats if !servers::draw::has_lines(lines, state) => {
            // No words that may be wrong a moment later.
            if state.cache.only_open() && state.last_list.too_early() && !state.chats.is_empty() {
                return;
            }
            empty(&mut list_ui, look.tokens, !state.chats.is_empty());
        }
        Tab::Chats => list::show(&mut list_ui, lines, look, state, to_host),
    }
}

fn galley(painter: &Painter, words: &str, font: egui::FontId, colour: Color32) -> Arc<Galley> {
    painter.layout_job(text::job(words, font, colour, None))
}

fn put(painter: &Painter, left: f32, middle: f32, galley: Arc<Galley>) -> f32 {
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

/// What a list too narrow for all tabs leaves out: the numbers.
#[derive(Clone, Copy, PartialEq)]
enum Less {
    No,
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
        Tab::Inbox => inbox::TAB,
        Tab::Tasks => super::super::tasks::TAB,
        Tab::Projects => projects::TAB,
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

/// The tabs, laid out: "Chats", "Inbox" with the count of chats that need the
/// user, "Tasks" with the count of ready tasks in the projects' task lists,
/// "Projects" while its setting is on, "Servers" with its red count of problems while a server is listed, and
/// "Stats".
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
        (room, most): (f32, f32),
        factor: f32,
    ) -> Self {
        let problems = if state.servers.is_on() {
            servers::tab::view::problems(&state.servers.views())
        } else {
            Vec::new()
        };
        let lay = |tab: Tab, less: Less, size: f32| {
            let (number, colour) = match tab {
                Tab::Chats | Tab::Projects | Tab::Stats => (0, tokens.accent),
                Tab::Inbox => (inbox::count(state), inbox::colour(state, tokens)),
                Tab::Tasks => (state.tasks.ready(), tokens.accent),
                Tab::Servers => (problems.len(), tokens.danger),
            };
            let name = name_of(tab);
            let on = state.news.tab == tab;
            let words = if on {
                tokens.text_primary
            } else {
                tokens.text_secondary
            };
            let count = (number > 0).then(|| Badge::lay(painter, &number.to_string(), tokens));
            let dot = less == Less::Dots;
            TabWords {
                tab,
                name,
                dot,
                size,
                words: galley(painter, name, font_of(on, size), words),
                count,
                colour,
            }
        };
        let all = |less, size| -> Vec<TabWords> {
            let tabs = super::keys::tabs(state);
            tabs.iter().map(|&tab| lay(tab, less, size)).collect()
        };
        let fit = |tabs: &[TabWords]| {
            let words = tabs.iter().map(|tab| tab.width(0.0)).sum();
            tab_pad(words, tabs.len(), room).map(|pad| pad.min(most))
        };
        let mut shown = all(Less::No, 1.0);
        let mut pad = fit(&shown);
        if pad.is_none() {
            shown = all(Less::Dots, 1.0);
            pad = fit(&shown);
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
    pub fn widest(painter: &Painter, state: &DeckUi, pad: f32, tokens: &Tokens) -> f32 {
        let count = PART_GAP + Badge::lay(painter, "99", tokens).width;
        let tabs = super::keys::tabs(state).into_iter();
        tabs.map(|tab| {
            let wide = |on: bool| {
                let words = galley(painter, name_of(tab), font_of(on, 1.0), tokens.text_primary);
                words.size().x
            };
            let count = if matches!(tab, Tab::Chats | Tab::Projects | Tab::Stats) {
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
        for one in self.tabs {
            let number = super::keys::digit_of(one.tab, state);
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
                super::turn_to(state, tab);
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
fn tabs(ui: &Ui, strip: Rect, state: &mut DeckUi, tokens: &Tokens) {
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, tokens.window_bg);
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, tokens.border),
    );
    let room = (strip.width() - STRIP_PAD - find::ICON_ROOM, TAB_PAD);
    let laid = Strip::lay(&painter, state, tokens, room, scale::factor(ui));
    laid.show(ui, strip, strip.left() + STRIP_PAD, state, tokens);
}

/// The count of the Inbox under the Full list button in mini mode. True when
/// it was clicked: the full window then opens on the Inbox.
pub fn mini_count(
    ui: &mut Ui,
    rect: Rect,
    (count, colour): (usize, Color32),
    tokens: &Tokens,
) -> bool {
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
        .interact(badge, ui.id().with("cd-mini-inbox"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(format!("{}: a click opens it", inbox::count_words(count)));
    painter.rect_filled(badge, BADGE_H / 2.0, colour);
    let size = words.size();
    painter.galley(badge.center() - size / 2.0, words, Color32::PLACEHOLDER);
    response.clicked()
}
