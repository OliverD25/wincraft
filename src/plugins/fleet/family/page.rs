//! The page Sessions: the family of the picked chat, part by part. A
//! sub-session shows the family of its main chat, with a bar at its own row.
//! In a narrow page the buttons of a row go under its words.

use std::sync::Arc;

use deck_engine::list::kin::{Came, Kin, Member};
use egui::{
    pos2, vec2, Color32, CursorIcon, Margin, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder,
};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::keep;
use super::super::labels::time_label;
use super::super::marks;
use super::super::model::Away;
use super::super::page::lines;
use super::super::rows::{chevron, put, Look, CHEVRON};
use super::super::scale::Tips;
use super::super::sizes;
use super::super::subs;
use super::super::window::DeckUi;
use super::super::MarkStyle;
use super::rows::{button, button_width, BUTTON};
use super::{words, Stop};

const PAD: f32 = 24.0;
const HEADING: f32 = 15.0;
const NAME: f32 = 14.0;
const TEXT: f32 = 13.0;
const ROW: f32 = 52.0;
/// The space a line of buttons takes under the words of a row.
const UNDER: f32 = 28.0;
const GAP: f32 = 12.0;
const AGE: f32 = 74.0;
/// The words of a row keep this much, or the buttons go under them.
const LEAST_WORDS: f32 = 220.0;
/// The frame of the picked row is wider than the row.
const OUT: f32 = 8.0;
const BAR: f32 = 3.0;
const FOLDS: f32 = 24.0;

/// What a click or a key asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Act {
    Add(String),
    Open(String),
    Mark(String),
    Pick(Stop),
    Fold(Stop),
}

/// The rows of a family, top to bottom.
pub(super) fn members(kin: &Kin) -> impl Iterator<Item = &Member> {
    kin.main
        .iter()
        .chain(&kin.outside)
        .chain(&kin.inside)
        .chain(&kin.folder)
        .chain(&kin.archived)
        .chain(&kin.unneeded)
}

/// What the buttons of a row do, in their order. The first one stands out.
pub(super) fn acts_of(member: &Member) -> Vec<(&'static str, Act)> {
    let id = member.chat.id.to_string();
    let open = (words::OPEN, Act::Open(id.clone()));
    match member.chat.away {
        Some(Away::NotFound) => return Vec::new(),
        Some(Away::Archived) => return vec![open],
        None => {}
    }
    let mark = Act::Mark(id.clone());
    if member.unneeded {
        return vec![(subs::words::SHOW, mark), open];
    }
    let mark = (subs::words::HIDE, mark);
    if member.in_list {
        // Only a sub-session has a line the user can hide.
        let is_sub = member.came != Came::Opened;
        return [open].into_iter().chain(is_sub.then_some(mark)).collect();
    }
    let add = (words::ADD_TO, Act::Add(id));
    vec![add, open, mark]
}

/// What a row needs besides its chat.
struct Rows<'a> {
    look: &'a Look<'a>,
    /// Where the keyboard is, and whether the page has it.
    at: Option<Stop>,
    focused: bool,
    /// The chat the page is about.
    picked: &'a str,
    /// Its main chat is another one.
    of_main: bool,
    scroll: bool,
}

pub(in crate::plugins::fleet) fn show(
    ui: &mut Ui,
    below: Rect,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let Some((made, kin)) = state.family.kin.as_ref() else {
        return;
    };
    let (picked, kin) = (made.chat.clone(), Arc::clone(kin));
    let own = &mut state.family;
    own.stops = stops(&kin, own.archived_open, own.marked_open);
    if !own.at.as_ref().is_some_and(|at| own.stops.contains(at)) {
        let itself = Stop::Chat(picked.clone());
        let first = own.stops.iter().find(|stop| **stop == itself);
        own.at = first.or(own.stops.first()).cloned();
    }
    let rows = Rows {
        look,
        at: own.at.clone(),
        focused: state.page.focused,
        picked: &picked,
        of_main: kin.main.is_some(),
        scroll: std::mem::take(&mut own.scroll_to_stop),
    };
    let down = std::mem::take(&mut own.scroll);
    let open = (own.archived_open, own.marked_open);
    let mut part = ui.new_child(UiBuilder::new().id_salt("fleet-sessions").max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let mut acts = Vec::new();
    let shown = ScrollArea::vertical()
        .id_salt(("fleet-sessions", &picked))
        .auto_shrink(false)
        .show(&mut part, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if down != 0.0 {
                ui.scroll_with_delta(vec2(0.0, -down));
            }
            let margin = Margin {
                left: PAD as i8,
                right: PAD as i8,
                top: 4,
                bottom: 28,
            };
            egui::Frame::NONE
                .inner_margin(margin)
                .show(ui, |ui| family(ui, &kin, &rows, open, &mut acts));
        });
    sizes::scrolled(&part, shown);
    state.family.rows = members(&kin)
        .filter(|one| one.chat.away.is_none())
        .map(|one| one.chat.id.to_string())
        .collect();
    for act in acts {
        perform(state, &act, to_host);
    }
}

/// Everything the keyboard goes through, top to bottom.
fn stops(kin: &Kin, archived_open: bool, marked_open: bool) -> Vec<Stop> {
    let chats = |part: &[Member]| -> Vec<Stop> {
        let ids = part.iter().map(|one| one.chat.id.to_string());
        ids.map(Stop::Chat).collect()
    };
    let main = kin.main.iter().map(|one| one.chat.id.to_string());
    let mut stops: Vec<Stop> = main.map(Stop::Chat).collect();
    stops.extend(chats(&kin.outside));
    stops.extend(chats(&kin.inside));
    stops.extend(chats(&kin.folder));
    stops.extend((!kin.archived.is_empty()).then_some(Stop::Archived));
    stops.extend((!kin.unneeded.is_empty()).then_some(Stop::Hidden));
    if archived_open {
        stops.extend(chats(&kin.archived));
    }
    if marked_open {
        stops.extend(chats(&kin.unneeded));
    }
    stops
}

fn family(
    ui: &mut Ui,
    kin: &Kin,
    rows: &Rows,
    (archived_open, marked_open): (bool, bool),
    acts: &mut Vec<Act>,
) {
    let tokens = rows.look.tokens;
    let mut part = |ui: &mut Ui, name: &str, count: &str, members: &[Member]| {
        if members.is_empty() {
            return;
        }
        heading(ui, &words::own(name), count, tokens);
        for member in members {
            row(ui, member, rows, acts);
        }
    };
    let main = kin.main.as_slice();
    part(ui, words::MAIN, "", main);
    let missing = words::outside_count(kin.missing(), rows.of_main);
    part(ui, words::OUTSIDE, &missing, &kin.outside);
    let inside = kin.inside.len().to_string();
    part(ui, words::INSIDE, &inside, &kin.inside);
    let folder = words::folder_count(kin.folder.len());
    part(ui, words::FOLDER, &folder, &kin.folder);
    if kin.older > 0 {
        if kin.folder.is_empty() {
            heading(ui, words::FOLDER, "", tokens);
        }
        ui.add_space(4.0);
        lines::small(ui, &words::older(kin.older), tokens);
    }
    let archived = words::archived(kin.archived.len());
    let marked = words::hidden(kin.unneeded.len());
    let folds = [
        (Stop::Archived, &archived, archived_open, &kin.archived),
        (Stop::Hidden, &marked, marked_open, &kin.unneeded),
    ];
    let folds = folds.map(|(stop, name, open, members)| {
        let there = !members.is_empty();
        there.then_some((stop, name.as_str(), open))
    });
    if folds.iter().any(Option::is_some) {
        ui.add_space(22.0);
        fold_line(ui, folds.into_iter().flatten(), rows, acts);
    }
    let mut part = |ui: &mut Ui, name: &str, members: &[Member]| {
        heading(ui, name, &members.len().to_string(), tokens);
        for member in members {
            row(ui, member, rows, acts);
        }
    };
    if archived_open && !kin.archived.is_empty() {
        part(ui, words::ARCHIVED, &kin.archived);
    }
    if marked_open && !kin.unneeded.is_empty() {
        part(ui, words::HIDDEN, &kin.unneeded);
    }
    ui.add_space(18.0);
    let font = theme::regular(TEXT);
    let keys = words::own(words::KEYS);
    lines::wrapped(ui, &keys, font, tokens.text_secondary, (19.0, 3));
}

/// "Not in Fleet  3 that this chat started or that were forked from it".
fn heading(ui: &mut Ui, name: &str, count: &str, tokens: &Tokens) {
    ui.add_space(20.0);
    let mut job = text::job(
        name,
        theme::semibold(HEADING),
        tokens.text_primary,
        Some(22.0),
    );
    let small = text::format(theme::regular(TEXT), tokens.text_secondary, Some(22.0));
    job.append(count, 8.0, small);
    job.wrap.max_width = ui.available_width().max(1.0);
    let galley = ui.painter().layout_job(job);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, Color32::PLACEHOLDER);
    ui.add_space(4.0);
}

fn fold_line<'a>(
    ui: &mut Ui,
    folds: impl Iterator<Item = (Stop, &'a str, bool)>,
    rows: &Rows,
    acts: &mut Vec<Act>,
) {
    let tokens = rows.look.tokens;
    let size = vec2(ui.available_width(), FOLDS);
    let (line, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let mut x = line.left();
    for (at, (stop, name, open)) in folds.enumerate() {
        if at > 0 {
            let dot = text::job("\u{b7}", theme::regular(TEXT), tokens.text_secondary, None);
            x += 10.0;
            x += put(painter, x, line.center().y, painter.layout_job(dot)) + 10.0;
        }
        let job = text::job(name, theme::regular(TEXT), tokens.text_secondary, None);
        let words = painter.layout_job(job);
        let wide = CHEVRON + 6.0 + words.size().x;
        let rect = Rect::from_min_size(pos2(x, line.top()), vec2(wide, FOLDS));
        let id = ui.id().with(("fleet-sessions-fold", name.len(), at));
        let response = ui
            .interact(rect.expand2(vec2(4.0, 0.0)), id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let here = rows.at.as_ref() == Some(&stop);
        frame(
            ui,
            rect.expand2(vec2(5.0, 0.0)),
            (here, rows, response.hovered()),
        );
        let arrow = pos2(x, line.center().y - CHEVRON / 2.0);
        chevron(painter, arrow, !open, tokens.text_secondary);
        put(painter, x + CHEVRON + 6.0, line.center().y, words);
        if here && rows.scroll {
            ui.scroll_to_rect(rect, None);
        }
        if response.clicked() {
            acts.push(Act::Fold(stop));
        }
        x = rect.right();
    }
}

/// What a row or a fold stands on: the pick while the keyboard is here.
fn frame(ui: &Ui, rect: Rect, (here, rows, hovered): (bool, &Rows, bool)) {
    let (painter, tokens) = (ui.painter(), rows.look.tokens);
    if here && rows.focused {
        painter.rect_filled(rect, 4.0, tokens.selection_bg);
        let line = Stroke::new(1.0, tokens.accent);
        painter.rect_stroke(rect, 4.0, line, StrokeKind::Inside);
    } else if hovered {
        painter.rect_filled(rect, 4.0, tokens.hover_bg);
    }
}

/// Where the buttons under the words stand: how far from the left they
/// start, and for each how far from there and in which line. They start
/// under the words, or at the edge when the widest needs that room.
fn under_words(widths: &[f32], indent: f32, room: f32) -> (f32, Vec<(f32, usize)>) {
    let widest = widths.iter().copied().fold(0.0, f32::max);
    let indent = if indent + widest <= room { indent } else { 0.0 };
    let (mut x, mut line) = (0.0, 0);
    let place = |width: &f32| {
        if x > 0.0 && indent + x + width > room {
            (x, line) = (0.0, line + 1);
        }
        let from = x;
        x += width + GAP;
        (from, line)
    };
    (indent, widths.iter().map(place).collect())
}

fn row(ui: &mut Ui, member: &Member, rows: &Rows, acts: &mut Vec<Act>) {
    let look = rows.look;
    let tokens = look.tokens;
    let chat = &member.chat;
    let id = chat.id.key();
    let buttons = acts_of(member);
    let named: Vec<(String, Act)> = buttons
        .into_iter()
        .map(|(name, act)| (words::own(name), act))
        .collect();
    let widths: Vec<f32> = named
        .iter()
        .map(|(name, _)| button_width(ui.painter(), name))
        .collect();
    let wide: f32 = widths.iter().map(|width| width + GAP).sum();
    let width = ui.available_width();
    let beside = width - marks::SIZE - GAP - AGE - wide >= LEAST_WORDS;
    let under = !beside && !named.is_empty();
    let indent = marks::SIZE + GAP;
    let (indent, places) = under_words(&widths, indent, width);
    let lines_under = places.last().filter(|_| under).map_or(0, |last| last.1 + 1);
    let high = ROW + UNDER * lines_under as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
    if rows.scroll && rows.at == Some(Stop::Chat(id.to_string())) {
        ui.scroll_to_rect(rect, None);
    }
    if !ui.is_rect_visible(rect) {
        return;
    }
    let key = ui.id().with(("fleet-session", id));
    let area = rect.expand2(vec2(OUT, 0.0));
    let response = ui.interact(area, key, Sense::click());
    let stop = Stop::Chat(id.to_string());
    let painter = ui.painter();
    painter.hline(
        rect.x_range(),
        rect.top() + 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let here = rows.at.as_ref() == Some(&stop);
    frame(ui, area, (here, rows, response.hovered()));
    let picked = rows.picked == id;
    if picked {
        let bar = area.with_max_x(area.left() + BAR).shrink2(vec2(0.0, 8.0));
        painter.rect_filled(bar, 1.5, tokens.accent);
    }
    let middle = rect.top() + ROW / 2.0;
    let at = pos2(rect.left(), middle - marks::SIZE / 2.0);
    let shapes = MarkStyle::Shapes;
    marks::paint(painter, at, chat.mark, shapes, tokens, look.clock);
    let left = rect.left() + marks::SIZE + GAP;
    let mut right = rect.right();
    let below = rect.top() + ROW + BUTTON / 2.0 - 4.0;
    let mut x = rect.right() - wide + GAP;
    for (at, (name, act)) in named.into_iter().enumerate() {
        let mut ends = middle;
        if under {
            let (from, line) = places[at];
            x = rect.left() + indent + from;
            ends = below + UNDER * line as f32;
        }
        let end = x + widths[at];
        let main = at == 0;
        let response = button(
            ui,
            painter,
            (end, ends),
            (&name, main),
            key.with(at),
            tokens,
        );
        let response = match act {
            Act::Add(_) => response.tip(words::ADD_TIP),
            Act::Mark(_) if member.unneeded => response.tip(words::SHOW_TIP),
            Act::Mark(_) => response.tip(words::own(words::HIDE_TIP)),
            _ => response,
        };
        if response.clicked() {
            acts.push(Act::Pick(stop.clone()));
            acts.push(act);
        }
        x = end + GAP;
    }
    if !under {
        right -= wide;
    }
    let grey = tokens.text_secondary;
    let mut aged = AGE;
    if chat.since.is_some() {
        let age = time_label(chat.since, look.now);
        let age = lines::cut(painter, &age, theme::regular(TEXT), grey, AGE);
        if under {
            aged = age.size().x + GAP;
        }
        put(painter, right - age.size().x, middle, age);
    }
    let room = right - aged - left;
    let font = theme::semibold(NAME);
    let colour = if member.unneeded {
        grey
    } else {
        tokens.text_primary
    };
    let name = lines::cut(painter, &chat.title, font, colour, room);
    put(painter, left, middle - 9.0, name);
    let about = words::about(member, rows.of_main, picked);
    let about = lines::cut(painter, &about, theme::regular(TEXT), grey, room);
    painter.galley(
        pos2(left, middle + 9.0 - about.size().y / 2.0),
        about,
        Color32::PLACEHOLDER,
    );
    if response.clicked() {
        acts.push(Act::Pick(stop));
    }
}

/// Does what a button, a click or a key asks.
pub(super) fn perform(state: &mut DeckUi, act: &Act, to_host: &HostChannel) {
    let Some((_, kin)) = state.family.kin.as_ref() else {
        return;
    };
    let kin = Arc::clone(kin);
    let chat = |id: &str| {
        let mut all = members(&kin);
        all.find(|one| one.chat.id == *id).map(|one| &one.chat)
    };
    match act {
        Act::Add(id) => {
            if let Some(chat) = chat(id) {
                keep::set(&mut state.saved, id, &chat.title, true);
            }
        }
        Act::Open(id) => {
            if let Some(chat) = chat(id) {
                keep::open(chat, to_host);
            }
        }
        Act::Mark(id) => {
            super::mark(state, id);
            state.family.stays = Some(id.clone());
        }
        Act::Pick(stop) => state.family.pick(stop.clone()),
        Act::Fold(stop) => {
            let open = match stop {
                Stop::Archived => &mut state.family.archived_open,
                _ => &mut state.family.marked_open,
            };
            *open = !*open;
            state.family.pick(stop.clone());
        }
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Add(_) => to::row("chats.add"),
        Act::Open(_) => to::row("chats.open"),
        Act::Mark(_) => to::row("chats.sub"),
        Act::Pick(_) | Act::Fold(_) => to::no(to::LOOKS),
    }
}
