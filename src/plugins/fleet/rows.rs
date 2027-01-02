//! One line of the list, painted: a group's header, a chat's row, the thin
//! line of a sub-session, or the line of hidden chats. Sizes are the design
//! page's: a 22 px row (34 px with a line of text under the name, 22 px more
//! with a note), a 24 px group header (`sections`), a 24 px hidden line. A
//! sub-session's line starts 26 px further in and has a height of its own
//! setting (`subs::view`). The line above a group is in `sections`.

use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Color32, Galley, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::sync::Arc;

use deck_engine::list::spaces::SpaceLine;
use deck_engine::list::status::LAST;
use deck_engine::list::subs;

use crate::core::agents::engine;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::by_agent::Names;
use super::context;
use super::family;
use super::favorites;
use super::find;
use super::labels::{chats_label, hidden_label, jobs_label, time_label};
use super::marks;
use super::model::{ChatLine, GroupLine, HiddenLine, InboxRow, Line, Mark};
use super::news::draw::Badge;
use super::sections::{END_LINE, GROUP_GAP, GROUP_NAME, HEADER};
use super::stats::{bar, RowShares};
use super::store::Colour;
use super::subs::eye;
use super::subs::view::{self, View};
use super::token_mark;
use super::{MarkStyle, Settings};

pub const ROW: f32 = 22.0;
/// A row with its line of text under the name.
pub const ROW_TWO: f32 = 34.0;
/// The line of hidden chats, and a server's lines of cold and hidden chats.
pub const FOLD_LINE: f32 = 24.0;
/// The note line under a chat's one or two lines.
pub const NOTE: f32 = 22.0;
/// The space above a fold line.
pub const FOLD_GAP: f32 = 4.0;
const PAD_LEFT: f32 = 12.0;
pub(super) const PAD_RIGHT: f32 = 10.0;
const GROUP_PAD: f32 = 10.0;
/// How much further in the line of a sub-session starts.
const SUB: f32 = 26.0;
const GAP: f32 = 5.0;
const PART_GAP: f32 = 6.0;
pub const CHEVRON: f32 = 10.0;
/// From a row's top: the mark, and the middle of the text.
const MARK_TOP: f32 = 5.0;
const TEXT_MIDDLE: f32 = 11.5;
/// The middle of the line of text in a two-line row.
const LINE_TWO_MIDDLE: f32 = 25.5;
/// The eye of a sub-session at the right: how far its middle stands from the
/// end of the time, so the eyes are one column, and the size of a click.
const EYE_FROM: f32 = 57.0;
const EYE: Vec2 = vec2(22.0, 20.0);
pub const CHAT_NAME: f32 = 13.0;
/// The room to click for the replies of a row of the Inbox.
const MORE: f32 = 36.0;
const SMALL: f32 = 12.0;
/// A branch or model squeezed below this is left out instead.
const SMALLEST_TAG: f32 = 24.0;
/// In a row with less room than this for the chat's own name, the agent's
/// name is left out.
const SMALLEST_NAME: f32 = 90.0;
/// In a list too narrow for its text size the count of jobs, the ring and
/// then the time go before the name gets less than this.
const LEAST_NAME: f32 = 40.0;
const STAND_IN_OPACITY: f32 = 0.6;
/// A hidden sub-session at the right: dim, and its name still easy to read.
pub(super) const HIDDEN_OPACITY: f32 = 0.7;
const DOT: f32 = 8.0;
/// The drop line: 2 px, 12 px in from the left and 10 px from the right.
const DROP_LEFT: f32 = 12.0;
const DROP_RIGHT: f32 = 10.0;
/// The frame of the group a chat lands in stands this far from the sides.
const DROP_GROUP: f32 = 4.0;

/// What every line needs to be painted.
pub struct Look<'a> {
    pub tokens: &'a Tokens,
    pub settings: &'a Settings,
    pub now: u64,
    /// The time the moving marks follow (`motion`); None while they stand
    /// still.
    pub clock: Option<f32>,
    /// Each chat's token mark.
    pub shares: &'a RowShares,
    /// The search text, trimmed and in lower case: its letters are marked.
    pub find: &'a str,
    /// The agents of the list's chats.
    pub agents: &'a Names,
}

/// The height a line takes, its gap above included. With the line of text
/// every chat row has it, so rows line up; sub-sessions have a view of their
/// own. Buttons are placed by `list::place` and `subs::lay`.
pub fn height(line: &Line, first: bool, settings: &Settings) -> f32 {
    let two = settings.two_lines();
    match line {
        Line::Chat(c) => {
            let base = if has_two(c, settings) { ROW_TWO } else { ROW };
            base + if c.note.is_some() { NOTE } else { 0.0 }
        }
        Line::Space(SpaceLine::Space(_)) if two => ROW_TWO,
        Line::Space(_) => ROW,
        Line::Group(_) if first => HEADER,
        Line::Group(_) => HEADER + GROUP_GAP,
        Line::Hidden(_) | Line::Add(_) => FOLD_LINE + FOLD_GAP,
        Line::HiddenSubs(_) => ROW,
        Line::Forgotten(_) | Line::Sub(_) => family::height(line, first, two),
    }
}

/// The part of a line's rect that is drawn, without its gap above.
pub fn body(line: &Line, rect: Rect) -> Rect {
    let high = match line {
        Line::Chat(_) | Line::Space(_) | Line::HiddenSubs(_) | Line::Sub(_) => return rect,
        Line::Group(_) => HEADER,
        Line::Forgotten(_) => END_LINE,
        Line::Hidden(_) | Line::Add(_) => FOLD_LINE,
    };
    rect.with_min_y(rect.bottom() - high)
}

/// The row has the line of text under the name.
fn has_two(line: &ChatLine, settings: &Settings) -> bool {
    match view::of(line, settings) {
        Some(view) => settings.text && view == View::Two,
        None => settings.two_lines(),
    }
}

/// The text stands beside the name.
fn has_beside(line: &ChatLine, settings: &Settings) -> bool {
    match view::of(line, settings) {
        Some(view) => settings.text && view == View::One,
        None => settings.text_beside(),
    }
}

/// The eye of a sub-session's row at the right, as large as a click on it.
pub fn eye_rect(row: Rect, settings: &Settings) -> Rect {
    let from = if settings.time { EYE_FROM } else { EYE.x / 2.0 };
    let middle = pos2(row.right() - PAD_RIGHT - from, row.top() + TEXT_MIDDLE);
    Rect::from_center_size(middle, EYE)
}

/// Where a chat's note line goes: under the row's one or two lines, from
/// where its text starts (after the mark).
pub fn note_room(row: Rect, line: &ChatLine, settings: &Settings) -> Rect {
    let row = super::favorites::draw::shifted(row, line);
    let mut left = row.left() + PAD_LEFT + indent(line.depth) + CHEVRON + GAP;
    let mark = marks::width(style(settings));
    if mark > 0.0 {
        left += mark + GAP;
    }
    left += super::icons::draw::row_width(&line.icon);
    let two = has_two(line, settings);
    let top = row.top() + if two { ROW_TWO } else { ROW };
    Rect::from_min_max(pos2(left, top), pos2(row.right() - PAD_RIGHT, top + NOTE))
}

/// How a row draws its mark. The word goes to the line of text, when rows
/// have one.
pub(super) fn style(settings: &Settings) -> MarkStyle {
    match settings.mark {
        MarkStyle::ShapesAndWords if settings.text => MarkStyle::Shapes,
        style => style,
    }
}

/// The line of text under the name, with the status in words before it when
/// the setting asks. A stand-in has no status of its own.
fn line_two(
    line: &ChatLine,
    words: Option<&str>,
    settings: &Settings,
    tokens: &Tokens,
) -> Option<LayoutJob> {
    if settings.mark == MarkStyle::ShapesAndWords && !line.stand_in {
        return Some(marks::before(line.chat.mark, words, tokens));
    }
    words.map(|words| text::job(words, theme::regular(SMALL), tokens.text_secondary, None))
}

/// The text after the name, where a row has one line. The round mark says
/// "Idle" already, and "Last:" takes room a short line needs; the line of a
/// sub-session never has it.
fn beside_name(line: &ChatLine, settings: &Settings, tokens: &Tokens) -> Option<LayoutJob> {
    if !has_beside(line, settings) {
        return None;
    }
    let idle = matches!(line.chat.mark, Mark::Idle(_));
    let mut words = line.chat.text.as_deref();
    if line.is_sub() || idle {
        words = words.map(|words| words.strip_prefix(LAST).unwrap_or(words));
    }
    if idle {
        return words
            .map(|words| text::job(words, theme::regular(SMALL), tokens.text_secondary, None));
    }
    line_two(line, words, settings, tokens)
}

/// The row has the arrow that folds its sub-sessions (`subs::fold`). A
/// search lists what it found, so it folds nothing.
pub(super) fn has_arrow(line: &ChatLine, look: &Look) -> bool {
    line.depth == 0 && line.subs.count > 0 && look.find.is_empty()
}

/// The top left corner of that arrow, in the free space before the mark.
pub(super) fn arrow_at(row: Rect, line: &ChatLine) -> Pos2 {
    let row = favorites::draw::shifted(row, line);
    let middle = row.top() + MARK_TOP + marks::SIZE / 2.0;
    pos2(row.left() + PAD_LEFT, middle - CHEVRON / 2.0)
}

/// Where a click folds: from the row's end or a favorite's badge to the mark.
pub(super) fn arrow_hit(row: Rect, line: &ChatLine) -> Rect {
    let mark = favorites::draw::shifted(row, line).left() + mark_left(0);
    let left = match line.badge {
        Some(_) => favorites::draw::badge_rect(row).right(),
        None => row.left(),
    };
    Rect::from_min_max(pos2(left, row.top()), pos2(mark, row.top() + ROW))
}

/// How far from a row's left end the mark of a chat at this depth stands.
pub(super) fn mark_left(depth: usize) -> f32 {
    PAD_LEFT + indent(depth) + CHEVRON + GAP
}

fn indent(depth: usize) -> f32 {
    if depth == 0 {
        0.0
    } else {
        SUB
    }
}

/// The fold arrow: pointing down when open, right when folded.
pub(super) fn chevron(painter: &Painter, at: Pos2, folded: bool, colour: Color32) {
    let points: [(f32, f32); 3] = if folded {
        [(3.5, 8.0), (6.5, 5.0), (3.5, 2.0)]
    } else {
        [(2.0, 3.5), (5.0, 6.5), (8.0, 3.5)]
    };
    let points = points
        .iter()
        .map(|(x, y)| pos2(at.x + x, at.y + y))
        .collect();
    painter.add(Shape::line(points, Stroke::new(1.4, colour)));
}

fn galley(painter: &Painter, words: &str, size: f32, colour: Color32) -> Arc<Galley> {
    painter.layout_job(text::job(words, theme::regular(size), colour, None))
}

/// One line of text cut to `width` with an ellipsis.
pub(super) fn cut(painter: &Painter, mut job: LayoutJob, width: f32) -> Arc<Galley> {
    job.wrap = TextWrapping {
        max_width: width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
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

/// A chat's row. Returns the rect of the chat's Quick access number box,
/// which goes after the mark.
pub fn chat(
    painter: &Painter,
    row: Rect,
    line: &ChatLine,
    look: &Look,
    hovered: bool,
    selected: bool,
) -> Option<Rect> {
    let tokens = look.tokens;
    let settings = look.settings;
    if selected {
        painter.rect_filled(row, 0.0, tokens.selection_bg);
        painter.rect_stroke(
            row,
            0.0,
            Stroke::new(1.0, tokens.accent),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(row, 0.0, tokens.hover_bg);
    }
    let token = token_mark::share_of(look, line);
    bar::under(painter, row, settings.token_mark, token, tokens);
    if has_arrow(line, look) {
        // Not dimmed on a stand-in: it can be clicked.
        let folded = line.subs.folded.is_some();
        let at = arrow_at(row, line);
        chevron(painter, at, folded, tokens.text_secondary);
    }
    let mut painter = painter.clone();
    if line.stand_in || line.hidden || line.adding {
        painter.multiply_opacity(STAND_IN_OPACITY);
    } else if line.subs.eye.is_some_and(|eye| eye.hidden) {
        painter.multiply_opacity(HIDDEN_OPACITY);
    }
    // A row in Favorites starts with its number badge; the rest moves right.
    let place = favorites::draw::place(line).filter(|_| settings.quick_numbers);
    let badge = favorites::draw::badge(&painter, row, place, tokens);
    let row = favorites::draw::shifted(row, line);
    let mut x = row.left() + PAD_LEFT + indent(line.depth);
    x += CHEVRON + GAP;
    let mark_at = pos2(x, row.top() + MARK_TOP);
    if line.stand_in {
        if settings.mark != MarkStyle::Off {
            marks::stand_in(
                &painter,
                Rect::from_min_size(mark_at, vec2(marks::SIZE, marks::SIZE)),
                tokens,
            );
            x += marks::width(style(settings)) + GAP;
        }
    } else {
        let used = marks::paint(
            &painter,
            mark_at,
            line.chat.mark,
            style(settings),
            tokens,
            look.clock,
        );
        if used > 0.0 {
            x += used + GAP;
        }
    }
    let mark_middle = mark_at.y + marks::SIZE / 2.0;
    x += super::icons::draw::row(&painter, x, mark_middle, &line.icon, tokens);
    // A favorite's number is its badge; the box after the mark is for a
    // number given by hand.
    let quick = (!line.stand_in && settings.quick_numbers && line.badge.is_none())
        .then(|| super::quick_number::slot_of(&line.chat.id))
        .flatten()
        .map(|slot| {
            super::quick_number::paint(&painter, pos2(x, row.top() + MARK_TOP), slot, tokens)
        });
    let name_x = quick.map_or(x, |rect| x + rect.width() + GAP);
    parts(&painter, row, name_x, line, look);
    if has_two(line, settings) {
        if let Some(job) = line_two(line, line.chat.text.as_deref(), settings, tokens) {
            let replies = line.inbox.as_ref().filter(|inbox| inbox.open.is_some());
            let taken = replies.map_or(0.0, |inbox| more(&painter, row, inbox, tokens));
            let room = row.right() - PAD_RIGHT - taken - x;
            put(
                &painter,
                x,
                row.top() + LINE_TWO_MIDDLE,
                cut(&painter, job, room),
            );
        }
    }
    if let Some(note) = &line.note {
        let room = note_room(row, line, settings);
        super::note::paint(&painter, room, (note, look.find), tokens, hovered);
    }
    let mark_bottom = row.top() + MARK_TOP + marks::SIZE;
    bar::over(
        &painter,
        row,
        mark_bottom,
        settings.token_mark,
        token,
        tokens,
    );
    quick.or(badge)
}

/// Where a click on a row of the Inbox shows its replies: at the right, level
/// with the line of text.
pub fn more_rect(row: Rect) -> Rect {
    let middle = row.top() + LINE_TWO_MIDDLE;
    Rect::from_min_max(
        pos2(row.right() - PAD_RIGHT - MORE, middle - 8.0),
        pos2(row.right(), row.bottom().min(middle + 8.0)),
    )
}

/// The arrow of the replies of a row of the Inbox. Returns the room it
/// takes.
fn more(painter: &Painter, row: Rect, inbox: &InboxRow, tokens: &Tokens) -> f32 {
    let right = row.right() - PAD_RIGHT;
    let middle = row.top() + LINE_TWO_MIDDLE;
    let at = pos2(right - CHEVRON, middle - CHEVRON / 2.0);
    let folded = inbox.open != Some(true);
    chevron(painter, at, folded, tokens.text_secondary);
    CHEVRON + PART_GAP
}

/// The name and its parts after the mark, and the time at the right edge.
fn parts(painter: &Painter, row: Rect, left: f32, line: &ChatLine, look: &Look) {
    let tokens = look.tokens;
    let settings = look.settings;
    let chat = &line.chat;
    let middle = row.top() + TEXT_MIDDLE;
    let mut right = row.right() - PAD_RIGHT;
    let time = (settings.time && !line.stand_in).then(|| {
        let time = time_label(chat.since, look.now);
        galley(painter, &time, SMALL, tokens.text_secondary)
    });
    let beside = |time: &Arc<Galley>| right - time.size().x - PART_GAP;
    let time = time.filter(|time| beside(time) >= left + LEAST_NAME);
    let timed = time.is_some();
    if let Some(time) = time {
        let after = beside(&time);
        put(painter, after + PART_GAP, middle, time);
        right = after;
    }
    let new = line.inbox.as_ref().map_or(0, |inbox| inbox.new);
    if new > 1 {
        let badge = Badge::lay(painter, &new.to_string(), tokens);
        let at = right - badge.width;
        if at >= left + LEAST_NAME {
            badge.paint(painter, pos2(at, middle), tokens.accent);
            right = at - PART_GAP;
        }
    }
    if let Some(looks) = line.subs.eye {
        let rect = eye_rect(row, settings);
        eye::paint(painter, rect, looks, false, tokens);
        right = right.min(rect.left());
    }
    // A sub-session has only its name, its text and its time.
    let is_sub = line.is_sub();
    let mut jobs = (settings.jobs && chat.jobs > 0 && !is_sub)
        .then(|| galley(painter, &jobs_label(chat.jobs), SMALL, tokens.info));
    let least = |jobs: &Option<Arc<Galley>>| {
        let jobs = jobs.as_ref().map_or(0.0, |jobs| jobs.size().x + PART_GAP);
        left + LEAST_NAME + jobs
    };
    if right < least(&jobs) {
        jobs = None;
    }
    if !line.stand_in && !is_sub && timed == settings.time {
        let edge = row.right() - PAD_RIGHT;
        right = context::in_row(
            painter,
            (right, least(&jobs)),
            edge,
            timed,
            middle,
            chat.context,
            tokens,
        );
    }
    let beside = has_beside(line, settings);
    if let Some(jobs) = jobs.take_if(|_| beside) {
        right -= jobs.size().x;
        put(painter, right, middle, jobs);
        right -= PART_GAP;
    }
    let room = (right - left).max(0.0);
    let mut fixed: Vec<Arc<Galley>> = Vec::new();
    let agent = look.agents.name_of(chat);
    let agent = agent.filter(|_| !line.stand_in && !is_sub);
    if let Some(name) = agent {
        let job = match look.agents.hits(line, look.find) {
            true => find::marked(
                name,
                theme::regular(SMALL),
                tokens.text_secondary,
                look.find,
                tokens,
            ),
            false => text::job(name, theme::regular(SMALL), tokens.text_secondary, None),
        };
        let name = painter.layout_job(job);
        if name.size().x + SMALLEST_NAME <= room {
            fixed.push(name);
        }
    }
    fixed.extend(jobs);
    let mut tags: Vec<String> = Vec::new();
    let project = find::project_tag(line, look.find);
    if is_sub {
        // Its main chat says where it is.
    } else if project.is_some() {
        tags.extend(project.clone());
    } else {
        tags.extend(chat.server.clone());
    }
    if beside {
        // It says where the chat is, so it does not wait for free room.
        fixed.extend(tags.drain(..).map(|place| {
            let font = theme::regular(SMALL);
            painter.layout_job(find::marked(
                &place,
                font,
                tokens.text_disabled,
                look.find,
                tokens,
            ))
        }));
    }
    if project.is_none() && !is_sub {
        tags.extend(chat.branch.clone().filter(|_| settings.branch));
    }
    if settings.model && !is_sub {
        let model = chat.model.as_deref();
        tags.extend(model.map(|m| engine().short_model(&chat.id, m).to_string()));
    }
    let tag = tags.join(" \u{b7} ");
    let main = line.inbox.as_ref().and_then(|inbox| inbox.main.as_deref());
    let name_job = {
        let colour = if line.stand_in {
            tokens.text_secondary
        } else {
            tokens.text_primary
        };
        let font = theme::regular(CHAT_NAME);
        let under = main.map(|main| subs::under(main, &chat.title));
        // A search marks the letters it found, so the name is whole then.
        let short = line.subs.short.as_ref().filter(|_| look.find.is_empty());
        let name = under.as_ref().or(short).unwrap_or(&chat.title);
        let mut job = find::marked(name, font, colour, look.find, tokens);
        if line.stand_in {
            for section in &mut job.sections {
                section.format.italics = true;
            }
        }
        job
    };
    let main = main.map(|main| {
        let font = theme::regular(CHAT_NAME);
        text::job(main, font, tokens.text_primary, None)
    });
    let wide = |job: &LayoutJob| painter.layout_job(job.clone()).size().x;
    let own_width = wide(&name_job);
    let name_width = own_width + main.as_ref().map_or(0.0, wide);
    let fixed_width: f32 = fixed.iter().map(|g| g.size().x + PART_GAP).sum();
    let tag_job = find::marked(
        &tag,
        theme::regular(SMALL),
        tokens.text_disabled,
        look.find,
        tokens,
    );
    let whole_tag = (!tag.is_empty()).then(|| painter.layout_job(tag_job.clone()));
    let tag_natural = whole_tag
        .as_ref()
        .map_or(0.0, |tag| tag.size().x + PART_GAP);
    let icon = if chat.terminal.is_some() {
        TERMINAL_W + GAP
    } else {
        0.0
    };
    // An unseen reply: an amber dot after the name.
    let dot = if chat.news { DOT + PART_GAP } else { 0.0 };
    let kept = super::keep::marks(painter, line, tokens);
    let sign = super::window_sign::width(line);
    let subs = eye::sign(painter, line, tokens);
    let room = room - fixed_width - icon - dot - kept.width - sign - subs.width;
    // The name is whole before the tag gets anything.
    let tag_room = (room - name_width).min(tag_natural);
    let tag_room = if beside || tag_room < SMALLEST_TAG {
        0.0
    } else {
        tag_room
    };
    let name_room = (room - tag_room).max(0.0);
    let mut x = left;
    if chat.terminal.is_some() {
        x += terminal_icon(painter, x, middle, tokens.text_secondary) + GAP;
    }
    let name_end = x + name_room;
    if let Some(main) = main {
        // A long name of the main chat leaves room for its sub-session's.
        let room = (name_room - own_width).max(name_room / 3.0);
        x += put(painter, x, middle, cut(painter, main, room));
    }
    x += put(painter, x, middle, cut(painter, name_job, name_end - x)) + PART_GAP;
    x += eye::paint_sign(painter, (x, middle), subs, tokens);
    x += super::keep::paint(painter, (x, middle), &chat.id, kept, tokens);
    x += super::window_sign::paint(painter, (x, middle), line, tokens);
    if chat.news {
        painter.circle_filled(pos2(x + DOT / 2.0, middle), DOT / 2.0, tokens.accent);
        x += dot;
    }
    for part in fixed {
        x += put(painter, x, middle, part) + PART_GAP;
    }
    if tag_room > 0.0 {
        x += put(
            painter,
            x,
            middle,
            cut(painter, tag_job, tag_room - PART_GAP),
        ) + PART_GAP;
    }
    if !beside {
        return;
    }
    let mut whole = true;
    if let Some(job) = beside_name(line, settings, tokens) {
        let text = cut(painter, job, right - x);
        whole = !text.elided;
        if whole || right - x >= SMALLEST_TAG {
            x += put(painter, x, middle, text) + PART_GAP;
        }
    }
    // The branch and the model are the first to go.
    if let Some(tag) = whole_tag.filter(|tag| whole && x + tag.size().x <= right) {
        put(painter, x, middle, tag);
    }
}

const TERMINAL_W: f32 = 14.0;
const TERMINAL_H: f32 = 10.0;

/// A small terminal: a rounded box with `>_`. Returns its width.
fn terminal_icon(painter: &Painter, left: f32, middle: f32, colour: Color32) -> f32 {
    let stroke = Stroke::new(1.0, colour);
    let top = middle - TERMINAL_H / 2.0;
    let frame = Rect::from_min_size(pos2(left, top), vec2(TERMINAL_W, TERMINAL_H));
    painter.rect_stroke(frame, 2.0, stroke, StrokeKind::Inside);
    painter.add(Shape::line(
        vec![
            pos2(left + 3.5, middle - 2.0),
            pos2(left + 6.0, middle),
            pos2(left + 3.5, middle + 2.0),
        ],
        stroke,
    ));
    painter.line_segment(
        [
            pos2(left + 7.5, middle + 2.0),
            pos2(left + 10.5, middle + 2.0),
        ],
        stroke,
    );
    TERMINAL_W
}

/// The theme colour of a group colour.
pub fn colour_of(colour: Colour, tokens: &Tokens) -> Color32 {
    match colour {
        Colour::Blue => tokens.info,
        Colour::Green => tokens.success,
        Colour::Yellow => tokens.warning,
        Colour::Red => tokens.danger,
        Colour::Grey => tokens.text_secondary,
    }
}

/// How a group header is drawn besides its line.
#[derive(Clone, Copy, Default)]
pub struct GroupState {
    pub hovered: bool,
    pub selected: bool,
    /// The name is being renamed: a box is drawn where it goes, and the
    /// caller puts the text field in it.
    pub renaming: bool,
}

/// A group's header: the fold arrow, its emoji or colour dot, the name, and the
/// count, or while folded the most urgent mark and "N chats". Returns the
/// room the name has.
pub fn group(
    painter: &Painter,
    rect: Rect,
    line: &GroupLine,
    look: &Look,
    state: GroupState,
) -> Rect {
    let tokens = look.tokens;
    if state.selected {
        painter.rect_filled(rect, 0.0, tokens.selection_bg);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, tokens.accent),
            StrokeKind::Inside,
        );
    } else if state.hovered {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
    let middle = rect.center().y;
    let left = rect.left() + GROUP_PAD;
    chevron(
        painter,
        pos2(left, middle - CHEVRON / 2.0),
        line.folded,
        tokens.text_secondary,
    );
    let mut right = rect.right() - GROUP_PAD;
    let count = if line.folded {
        chats_label(line.chats)
    } else {
        line.chats.to_string()
    };
    let count = galley(painter, &count, SMALL, tokens.text_secondary);
    right -= count.size().x;
    put(painter, right, middle, count);
    if line.folded && look.settings.mark != MarkStyle::Off {
        right -= PART_GAP + marks::SIZE;
        marks::shape(
            painter,
            Rect::from_min_size(
                pos2(right, middle - marks::SIZE / 2.0),
                vec2(marks::SIZE, marks::SIZE),
            ),
            line.roll,
            tokens,
            look.clock,
        );
    }
    let mut name_left = left + CHEVRON + PART_GAP;
    if line.key == favorites::GROUP_ID {
        name_left += favorites::draw::star(painter, name_left, middle, tokens) + PART_GAP;
    }
    if let Some(emoji) = &line.icon {
        name_left +=
            super::icons::draw::group(painter, name_left, middle, emoji, tokens) + PART_GAP;
    } else if let Some(colour) = line.colour {
        let dot = Rect::from_min_size(pos2(name_left, middle - DOT / 2.0), vec2(DOT, DOT));
        painter.rect_filled(dot, 2.0, colour_of(colour, tokens));
        name_left += DOT + PART_GAP;
    }
    let room = Rect::from_min_max(
        pos2(name_left, middle - 10.0),
        pos2(right - PART_GAP, middle + 10.0),
    );
    if state.renaming {
        painter.rect_filled(room, 3.0, tokens.elevated_bg);
        painter.rect_stroke(
            room,
            3.0,
            Stroke::new(1.0, tokens.accent),
            StrokeKind::Inside,
        );
        return room;
    }
    let job = find::marked(
        &line.name,
        theme::semibold(GROUP_NAME),
        tokens.text_primary,
        look.find,
        tokens,
    );
    let name = cut(painter, job, right - PART_GAP - name_left);
    put(painter, name_left, middle, name);
    room
}

/// The group a dragged chat lands in, its header and all its rows.
pub fn drop_group(painter: &Painter, group: Rect, tokens: &Tokens) {
    let group = group.shrink2(vec2(DROP_GROUP, 0.0));
    painter.rect_filled(group, 4.0, tokens.accent.gamma_multiply(0.14));
    let line = Stroke::new(1.5, tokens.accent);
    painter.rect_stroke(group, 4.0, line, StrokeKind::Inside);
}

/// The line that shows where a dragged group or favorite lands.
pub fn drop_line(painter: &Painter, width: Rect, y: f32, tokens: &Tokens) {
    let line = Rect::from_min_max(
        pos2(width.left() + DROP_LEFT, y - 1.0),
        pos2(width.right() - DROP_RIGHT, y + 1.0),
    );
    painter.rect_filled(line, 1.0, tokens.accent);
}

/// The line that holds the chats the user hid; a click lists them.
pub fn hidden(painter: &Painter, rect: Rect, line: &HiddenLine, look: &Look, hovered: bool) {
    fold_line(
        painter,
        rect,
        (&hidden_label(line.chats), line.open),
        look,
        hovered,
    );
}

/// A dashed line with a fold arrow and a label, `open` or folded: the
/// hidden chats' line and the "Add a chat…" line.
pub fn fold_line(
    painter: &Painter,
    rect: Rect,
    (label, open): (&str, bool),
    look: &Look,
    hovered: bool,
) {
    let tokens = look.tokens;
    if hovered {
        painter.rect_filled(rect, 0.0, tokens.hover_bg);
    }
    painter.extend(Shape::dashed_line(
        &[rect.left_top(), rect.right_top()],
        Stroke::new(1.0, tokens.border),
        3.0,
        3.0,
    ));
    let middle = rect.center().y;
    let left = rect.left() + GROUP_PAD;
    chevron(
        painter,
        pos2(left, middle - CHEVRON / 2.0),
        !open,
        tokens.text_secondary,
    );
    let label_left = left + CHEVRON + PART_GAP;
    let label = text::job(label, theme::regular(SMALL), tokens.text_secondary, None);
    put(
        painter,
        label_left,
        middle,
        cut(painter, label, rect.right() - PAD_RIGHT - label_left),
    );
}
