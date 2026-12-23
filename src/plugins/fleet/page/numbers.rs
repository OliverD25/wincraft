//! The slim column of the page: the context, the tokens and their cost,
//! today and the last days, and what the chat is.

use egui::{pos2, vec2, Color32, Rect, Sense, Ui};

use crate::core::theme::{self, Tokens};

use super::super::context;
use super::super::scale::Tips;
use super::super::stats::draw::colour;
use super::lines::{self, bar, faint, legend, pair, section, small};
use super::select;
use super::view::{Activity, Context, Piece, Used, View, Week};
use super::words;
use super::{work, Act, Control, PageUi};

const BAR: f32 = 8.0;
const DAY: f32 = 16.0;
const WEEK_DAY: f32 = 12.0;
const WEEK_ROW: f32 = 23.0;
const NAME: f32 = 54.0;
const TIME: f32 = 84.0;
/// How faint the tracks and the idle square are.
const TRACK: f32 = 0.22;
const DAY_TRACK: f32 = 0.16;
const IDLE: f32 = 0.3;

pub(super) fn show(ui: &mut Ui, view: &View, tokens: &Tokens, page: &mut PageUi) -> Option<Act> {
    let heading = |ui: &mut Ui, first: bool, words: &str| {
        section(ui, first, words, tokens.text_primary, tokens);
    };
    heading(ui, true, words::CONTEXT);
    fill(ui, &view.context, tokens);
    heading(ui, false, words::TOKENS);
    used(ui, &view.used, tokens);
    heading(ui, false, words::ACTIVITY);
    today(ui, &view.activity, tokens);
    if let Some(week) = &view.week {
        heading(ui, false, &words::worked(&week.total));
        days(ui, week, tokens);
    }
    heading(ui, false, words::ABOUT);
    for (label, value) in &view.about {
        pair(ui, label, value, tokens);
    }
    let address = view.desk.as_deref()?;
    page.controls.push(Control::Desk);
    let response = lines::pair_link(ui, words::NOTION, words::OPEN_DESK, tokens);
    work::ring(ui, response.rect, &Control::Desk, tokens, page);
    response.tip(address).clicked().then_some(Act::Desk)
}

fn plain(ui: &mut Ui, words: &str, tokens: &Tokens) {
    let font = theme::regular(lines::SMALL);
    lines::wrapped(ui, words, font, tokens.text_secondary, (17.0, 4));
}

fn strip(ui: &mut Ui, height: f32) -> Rect {
    let size = vec2(ui.available_width(), height);
    ui.allocate_exact_size(size, Sense::hover()).0
}

fn fill(ui: &mut Ui, context: &Context, tokens: &Tokens) {
    let (fill, left) = match context {
        Context::Known { fill, left } => (*fill, left),
        Context::Words(words) => return plain(ui, words, tokens),
    };
    let percent = context::percent(fill);
    let rect = strip(ui, BAR);
    let full = context::colour(context::band(percent), tokens);
    let piece = (0.0, context::arc(percent), full);
    bar(ui.painter(), rect, 4, faint(tokens, TRACK), &[piece]);
    ui.add_space(6.0);
    let font = theme::regular(lines::SIZE);
    lines::wrapped(ui, &words::fill(fill), font, tokens.text_primary, (17.0, 1));
    ui.add_space(2.0);
    plain(ui, left, tokens);
}

fn used(ui: &mut Ui, used: &Used, tokens: &Tokens) {
    let Used::Known {
        rows,
        models,
        subagents,
        other_model,
    } = used
    else {
        return plain(ui, words::NOT_KNOWN, tokens);
    };
    for (label, value) in rows {
        pair(ui, label, value, tokens);
    }
    if !models.is_empty() {
        ui.add_space(10.0);
        let rect = strip(ui, BAR);
        let mut from = 0.0;
        let pieces: Vec<lines::Piece> = models
            .iter()
            .map(|model| {
                let start = from;
                from += model.part;
                (start, from, colour(model.hue, tokens))
            })
            .collect();
        bar(ui.painter(), rect, 4, faint(tokens, TRACK), &pieces);
        ui.add_space(6.0);
    }
    let models = models
        .iter()
        .map(|model| (Some(colour(model.hue, tokens)), model.words.as_str()));
    let subagents = subagents.iter().map(|words| (None, words.as_str()));
    let items: Vec<(Option<Color32>, &str)> = models.chain(subagents).collect();
    legend(ui, &items, tokens);
    small(ui, words::ESTIMATE, tokens);
    if *other_model {
        small(ui, words::OTHER_MODEL, tokens);
    }
}

fn pieces(line: &[Piece], tokens: &Tokens) -> Vec<lines::Piece> {
    line.iter()
        .map(|piece| {
            let colour = if piece.worked {
                tokens.info
            } else {
                tokens.warning
            };
            (piece.from, piece.to, colour)
        })
        .collect()
}

/// Words spread over a line's width: the first at its left end, the last at
/// its right end.
fn hours(ui: &Ui, rect: Rect, hours: &[String], tokens: &Tokens) {
    let painter = ui.painter();
    let last = hours.len().saturating_sub(1).max(1) as f32;
    for (at, words) in hours.iter().enumerate() {
        let font = theme::regular(lines::SMALL);
        let galley = lines::cut(painter, words, font, tokens.text_secondary, rect.width());
        let part = at as f32 / last;
        let x = rect.left() + (rect.width() - galley.size().x) * part;
        let y = rect.center().y - galley.size().y / 2.0;
        painter.galley(pos2(x, y), galley, Color32::PLACEHOLDER);
    }
}

fn today(ui: &mut Ui, activity: &Activity, tokens: &Tokens) {
    let Activity::Today {
        pieces: line,
        from,
        to,
        worked,
        waited,
        idle,
        answers,
    } = activity
    else {
        if let Activity::Words(words) = activity {
            plain(ui, words, tokens);
        }
        return;
    };
    let rect = strip(ui, DAY);
    let track = faint(tokens, DAY_TRACK);
    bar(ui.painter(), rect, 3, track, &pieces(line, tokens));
    ui.add_space(3.0);
    let under = strip(ui, 17.0);
    hours(ui, under, &[from.clone(), to.clone()], tokens);
    ui.add_space(6.0);
    let items = [
        (Some(tokens.info), worked.as_str()),
        (Some(tokens.warning), waited.as_str()),
        (Some(faint(tokens, IDLE)), idle.as_str()),
    ];
    legend(ui, &items, tokens);
    if let Some(answers) = answers {
        ui.add_space(6.0);
        pair(ui, words::YOU_ANSWER, answers, tokens);
    }
}

fn days(ui: &mut Ui, week: &Week, tokens: &Tokens) {
    let track = faint(tokens, DAY_TRACK);
    let line_of = |rect: Rect| {
        let left = rect.left() + NAME;
        let right = (rect.right() - TIME).max(left + 1.0);
        let middle = rect.center().y;
        Rect::from_min_max(
            pos2(left, middle - WEEK_DAY / 2.0),
            pos2(right, middle + WEEK_DAY / 2.0),
        )
    };
    for (name, line, time) in &week.days {
        let rect = strip(ui, WEEK_ROW);
        let painter = ui.painter();
        let font = theme::regular(lines::SMALL);
        let name = lines::cut(painter, name, font.clone(), tokens.text_secondary, NAME);
        let time = lines::cut(painter, time, font, tokens.text_primary, TIME);
        let top = |height: f32| rect.center().y - height / 2.0;
        let time_at = pos2(rect.right() - time.size().x, top(time.size().y));
        select::text(painter, pos2(rect.left(), top(name.size().y)), name);
        select::text(painter, time_at, time);
        bar(painter, line_of(rect), 3, track, &pieces(line, tokens));
    }
    let rect = strip(ui, WEEK_ROW);
    hours(ui, line_of(rect), &week.hours, tokens);
}
