//! The page Roadmap: its head line, the goal or that there is none, the
//! stage of now (`strip`), the tracks (`cards`), the points of the picked
//! stage and the work of now (`lanes`).

use std::sync::Arc;

use egui::text::TextWrapping;
use egui::{
    pos2, vec2, Color32, FontId, Galley, Id, Margin, Painter, Rect, Response, ScrollArea, Sense,
    StrokeKind, Ui, UiBuilder,
};

use crate::core::app::app;
use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::page::buttons::{self, Button, Kind as ButtonKind};
use super::super::page::{lines, middle, select, walk};
use super::super::rows::Look;
use super::super::window::DeckUi;
use super::view::{Card, Now, Unread, View};
use super::{band, cards, lanes, no_goal, perform, points, strip, view_of, words, Act, Spot, Stop};

pub const PAD: f32 = 24.0;
/// In a page narrower than `NARROW`.
const PAD_LEAST: f32 = 12.0;
const NARROW: f32 = 420.0;
/// The page is no wider than this: a longer line of cards is hard to follow.
const WIDEST: f32 = 1240.0;
pub const GAP: f32 = 8.0;
pub const RADIUS: u8 = 10;
/// The words between the parts: "The shop", "Work now".
pub const HEADING: f32 = 15.0;
const OVER_HEADING: f32 = 22.0;

/// The page while it is drawn: its stops, and what was clicked.
pub struct Pen<'a> {
    pub tokens: &'a Tokens,
    pub shadows: bool,
    /// The page has the keyboard.
    keys: bool,
    at: Option<Stop>,
    /// The keys moved: the stop they are on comes into view.
    comes: bool,
    /// "Plan a goal" was pressed a moment ago.
    copied: bool,
    pub stops: Vec<Spot>,
    pub act: Option<Act>,
}

impl Pen<'_> {
    /// Something that can be clicked and that the keys stop on.
    pub fn stop(&mut self, ui: &Ui, response: &Response, stop: Stop, act: Act) {
        if self.at.as_ref() == Some(&stop) {
            super::super::sizes::framed(ui, response.rect);
            if self.comes {
                ui.scroll_to_rect(response.rect.expand(12.0), None);
            }
            if self.keys {
                buttons::ring(ui, response.rect, self.tokens);
            }
        }
        if response.clicked() {
            self.act = Some(act.clone());
        }
        self.stops.push(Spot {
            stop,
            act,
            #[cfg(test)]
            rect: response.rect,
        });
    }
}

/// One frame of the page, in the whole of `below`.
pub fn show(ui: &mut Ui, below: Rect, look: &Look, state: &mut DeckUi, to_host: &HostChannel) {
    let Some((of, view)) = view_of(state, look.now) else {
        state.page.roadmap.stops.clear();
        middle(ui, below, words::READING, look.tokens);
        return;
    };
    let focused = state.page.focused;
    let tab = state.chat_tabs.slot();
    let page = &mut state.page.roadmap;
    let picked = page.picked.as_ref().filter(|(own, ..)| *own == of);
    let picked = picked.map(|(_, track, id)| (*track, id.as_str()));
    let shown = view.shown(picked);
    let now = view.now(picked);
    let planned = page.planned.as_ref().filter(|(own, _)| *own == of);
    let copied = planned.map(|(_, at)| *at);
    let mut pen = Pen {
        tokens: look.tokens,
        shadows: look.tokens.shadows,
        keys: focused,
        at: page.at.clone(),
        comes: std::mem::take(&mut page.scroll_to_stop),
        copied: walk::still_copied(ui, copied, ui.input(|i| i.time)),
        stops: Vec::new(),
        act: None,
    };
    let to_points = std::mem::take(&mut page.scroll_to_points);
    let down = std::mem::take(&mut page.scroll);
    let name = ("fleet-roadmap", &of, tab);
    let mut part = ui.new_child(UiBuilder::new().id_salt(name).max_rect(below));
    part.set_clip_rect(below.intersect(ui.clip_rect()));
    let sides = if below.width() < NARROW {
        PAD_LEAST
    } else {
        PAD
    };
    let margin = Margin {
        left: sides as i8,
        right: sides as i8,
        top: 16,
        bottom: 28,
    };
    let drawn = ScrollArea::vertical()
        .id_salt(name)
        .auto_shrink(false)
        .show(&mut part, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if down != 0.0 {
                ui.scroll_with_delta(vec2(0.0, -down));
            }
            select::area(ui, name, |ui| {
                egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(WIDEST));
                    whole(ui, &view, (&now, shown), to_points, &mut pen);
                });
                pen.act.take()
            })
        });
    let act = super::super::sizes::scrolled(&part, drawn);
    let page = &mut state.page.roadmap;
    page.stops = pen.stops;
    let known = |at: &Stop| page.stops.iter().any(|spot| spot.stop == *at);
    if !page.at.as_ref().is_some_and(known) {
        // Where the keys start: the stage that is shown, else the first.
        let start = shown.map(|(track, card, _)| Stop::Stage(track, card.id.clone()));
        let first = page.stops.first().map(|spot| spot.stop.clone());
        page.at = start.or(first);
    }
    if let Some(act) = act {
        perform(ui, act, state, to_host);
        ui.ctx().request_repaint();
    }
}

fn whole(
    ui: &mut Ui,
    view: &View,
    (now, shown): (&[Now], Option<(usize, &Card, bool)>),
    to_points: bool,
    pen: &mut Pen,
) {
    let mut unread = 0;
    head(ui, view, pen);
    if let Some(goal) = &view.goal {
        ui.add_space(14.0);
        band::show(ui, goal, pen.tokens);
    }
    if let Some(rests) = &view.idle {
        ui.add_space(14.0);
        no_goal::show(ui, rests, pen.copied, pen);
    }
    for part in view.no_goal.iter().chain(&view.no_stages) {
        ui.add_space(14.0);
        cannot(ui, part, &mut unread, pen);
    }
    if !now.is_empty() {
        ui.add_space(GAP);
        strip::show(ui, now, pen);
    }
    let mut cut = false;
    for (at, row) in view.rows.iter().enumerate() {
        heading(ui, &row.name, &row.note, pen.tokens);
        let own = shown.filter(|(track, ..)| *track == at);
        let own = own.map(|(_, card, picked)| (card, picked));
        cut |= cards::track(ui, at, &row.cards, own, pen);
    }
    if let Some((track, card, picked)) = shown {
        ui.add_space(16.0);
        let top = ui.cursor().top();
        points::show(ui, track, card, (picked, cut), pen);
        let rect = Rect::from_min_max(pos2(ui.min_rect().left(), top), ui.min_rect().max);
        if to_points && !ui.clip_rect().intersects(rect) {
            ui.scroll_to_rect(rect, None);
        }
    }
    if !view.lanes.is_empty() || !view.no_work.is_empty() {
        heading(ui, words::WORK, "", pen.tokens);
        for part in &view.no_work {
            ui.add_space(4.0);
            cannot(ui, part, &mut unread, pen);
            ui.add_space(8.0);
        }
        ui.add_space(4.0);
        lanes::show(ui, &view.lanes, pen);
    }
}

/// "The shop" and, small beside it, "3 of 6 stages done".
fn heading(ui: &mut Ui, name: &str, note: &str, tokens: &Tokens) {
    ui.add_space(OVER_HEADING);
    let width = ui.available_width();
    let painter = ui.painter().clone();
    let font = theme::regular(lines::SIZE);
    let note = lines::cut(&painter, note, font, tokens.text_secondary, width * 0.5);
    let room = width - note.size().x - GAP;
    let font = theme::semibold(HEADING);
    let name = lines::cut(&painter, name, font, tokens.text_primary, room);
    let size = vec2(width, name.size().y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let after = pos2(
        rect.left() + name.size().x + GAP,
        rect.bottom() - note.size().y - 1.0,
    );
    select::text(&painter, rect.min, name);
    select::text(&painter, after, note);
}

/// When the roadmap changed, and its two buttons at the right, or under it
/// where there is no room.
fn head(ui: &mut Ui, view: &View, pen: &mut Pen) {
    let width = ui.available_width();
    let painter = ui.painter().clone();
    let board = Button {
        small: true,
        ..Button::new(words::BOARD, "", ButtonKind::Accent)
    };
    let file = Button::small(words::FILE, "");
    let sizes = [board.size(&painter), file.size(&painter)];
    let wide = match &view.board {
        Some(_) => sizes[0].x + GAP + sizes[1].x,
        None => sizes[1].x,
    };
    let line = |width: f32| {
        let font = theme::regular(lines::SIZE);
        lines::cut(&painter, &view.head, font, pen.tokens.text_secondary, width)
    };
    let said = line(width);
    let beside = said.size().x + 2.0 * GAP + wide <= width;
    let row = |ui: &mut Ui| {
        let size = vec2(width, buttons::SMALL_HEIGHT);
        ui.allocate_exact_size(size, Sense::hover()).0
    };
    let first = row(ui);
    let at = pos2(first.left(), first.center().y - said.size().y / 2.0);
    select::text(&painter, at, said);
    let mut at = if beside {
        pos2(first.right() - wide, first.top())
    } else {
        ui.add_space(6.0);
        row(ui).min
    };
    if let Some(link) = &view.board {
        let id = ui.id().with("fleet-board");
        let response = board.put(ui, at, id, pen.tokens);
        pen.stop(ui, &response, Stop::Board, Act::Board(link.clone()));
        at.x += sizes[0].x + GAP;
    }
    let response = file.put(ui, at, ui.id().with("fleet-roadmap-file"), pen.tokens);
    let act = Act::File(view.file.clone(), 1);
    pen.stop(ui, &response, Stop::File, act);
}

/// A sentence in place of a part that cannot be read, with its file.
fn cannot(ui: &mut Ui, part: &Unread, count: &mut usize, pen: &mut Pen) {
    let tokens = pen.tokens;
    let painter = ui.painter().clone();
    let button = Button::small(words::FILE, "");
    let size = button.size(&painter);
    let width = ui.available_width();
    let beside = width - size.x - 3.0 * 14.0 >= 200.0;
    let room = width - 28.0 - if beside { size.x + 14.0 } else { 0.0 };
    let sentence = app().list_words(&part.words);
    let font = theme::regular(lines::SIZE);
    let said = fold(
        &painter,
        &sentence,
        font,
        tokens.text_primary,
        (18.0, room, 4),
    );
    let mut height = said.size().y.max(size.y) + 20.0;
    if !beside {
        height += size.y + 4.0;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    painter.rect_filled(rect, RADIUS, tokens.elevated_bg);
    let line = theme::line(ui.ctx(), tokens.warning);
    painter.rect_stroke(rect, RADIUS, line, StrokeKind::Inside);
    let at = if beside {
        pos2(rect.right() - 14.0 - size.x, rect.center().y - size.y / 2.0)
    } else {
        pos2(rect.left() + 14.0, rect.bottom() - 10.0 - size.y)
    };
    let top = if beside {
        rect.center().y - said.size().y / 2.0
    } else {
        rect.top() + 10.0
    };
    select::text(&painter, pos2(rect.left() + 14.0, top), said);
    let id = ui.id().with(("fleet-unread", *count));
    let response = button.put(ui, at, id, tokens);
    let act = Act::File(part.file.clone(), part.line);
    pen.stop(ui, &response, Stop::Unread(*count), act);
    *count += 1;
}

/// Text on at most `rows` lines of `line` points. A word that is wider than
/// a line ends with a sign that it was cut, instead of going on in the next.
pub fn fold(
    painter: &Painter,
    words: &str,
    font: FontId,
    colour: Color32,
    (line, width, rows): (f32, f32, usize),
) -> Arc<Galley> {
    let mut job = text::job("", font.clone(), colour, Some(line));
    let long = |word: &&str| word.chars().count() as f32 * font.size > width;
    let whole = if words.split_whitespace().any(|word| long(&word)) {
        let cut = |word: &str| {
            if long(&word) {
                let cut = lines::cut(painter, word, font.clone(), colour, width);
                if cut.elided {
                    let letters = cut.rows.first().map_or(0, |row| row.glyphs.len());
                    let kept: String = word.chars().take(letters.saturating_sub(1)).collect();
                    return format!("{kept}\u{2026}");
                }
            }
            word.to_string()
        };
        let cut: Vec<String> = words.split_whitespace().map(cut).collect();
        cut.join(" ")
    } else {
        words.to_string()
    };
    job.append(&whole, 0.0, text::format(font, colour, Some(line)));
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        max_rows: rows,
        break_anywhere: false,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
}

/// The id of something of the page that is clicked.
pub fn name_of(ui: &Ui, part: &str, at: usize, id: &str) -> Id {
    ui.id().with((part, at, id))
}
