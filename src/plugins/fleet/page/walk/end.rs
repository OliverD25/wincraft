//! The end of a task: the options of a decision, "Mark as done" of a task
//! that is only a text, and the card with the report.

use egui::{pos2, vec2, CursorIcon, Margin, Rect, Sense, Stroke, Ui};

use crate::core::app::app;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::super::scale::Tips;
use super::super::super::sizes;
use super::super::super::tasks::steps::Choice;
use super::super::buttons::{Button, Kind};
use super::super::{lines, select};
use super::act::Act;
use super::pieces::{self, lay};
use super::step::{quiet_face, INDENT, SIDE};
use super::{mark, words, Face, Stop, WalkUi};

const SIZE: f32 = 14.0;
const LINE: f32 = 20.0;
const RADIO: f32 = 16.0;
const PAD: f32 = 6.0;

/// An option of a decision; a click picks it, and one more clears it.
pub(super) fn option(
    ui: &mut Ui,
    choice: &Choice,
    picked: bool,
    face: &Face,
    walk: &mut WalkUi,
) -> Option<Act> {
    let tokens = face.tokens;
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let room = width - INDENT - SIDE;
    let mut job = text::job(
        &choice.name,
        theme::semibold(SIZE),
        tokens.text_primary,
        Some(LINE),
    );
    if choice.recommended {
        let small = theme::regular(lines::SMALL);
        let mut format = text::format(small, tokens.text_secondary, Some(LINE));
        format.valign = egui::Align::Center;
        job.append(&format!("  {}", words::RECOMMENDED), 0.0, format);
    }
    job.wrap.max_width = room.max(1.0);
    let name = painter.layout_job(job);
    let more = (!pieces::plain(&choice.words).is_empty()).then(|| {
        lay(
            &painter,
            ("", false),
            &choice.words,
            quiet_face(tokens),
            tokens,
            room,
            &Default::default(),
        )
    });
    let more_height = more.as_ref().map_or(0.0, |more| more.galley.size().y);
    let height = 2.0 * PAD + name.size().y + more_height;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    if response.hovered() {
        painter.rect_filled(rect, 4.0, tokens.hover_bg);
    }
    radio(ui, rect, picked, tokens);
    let at = pos2(rect.left() + INDENT, rect.top() + PAD);
    let below = at + vec2(0.0, name.size().y);
    select::text(&painter, at, name);
    let id = ui.id().with(("fleet-option", &choice.name));
    let link = more.and_then(|more| more.paint(ui, below, id));
    let stop = Stop::Choice(choice.name.clone());
    mark(ui, rect, &stop, face, walk);
    if link.is_some() {
        return link;
    }
    let choose = || Act::Choose(choice.name.clone());
    // The second click of a double-click must not take the pick back.
    let again = response.double_clicked() || response.triple_clicked();
    let clicked = response.clicked() && !again;
    if picked {
        response.tip(words::CLEAR_TIP);
    }
    clicked.then(choose)
}

fn radio(ui: &Ui, row: Rect, picked: bool, tokens: &Tokens) {
    let centre = pos2(
        row.left() + SIDE + RADIO / 2.0,
        row.top() + PAD + LINE / 2.0,
    );
    let painter = ui.painter();
    if picked {
        painter.circle_stroke(centre, RADIO / 2.0 - 0.7, Stroke::new(1.3, tokens.accent));
        painter.circle_filled(centre, 4.0, tokens.accent);
    } else {
        let stroke = Stroke::new(1.3, tokens.text_secondary);
        painter.circle_stroke(centre, RADIO / 2.0 - 0.7, stroke);
    }
}

/// "Mark as done" under a task that has no steps and no options.
pub(super) fn mark_done(ui: &mut Ui, face: &Face, walk: &mut WalkUi) -> Option<Act> {
    ui.add_space(12.0);
    let mut act = None;
    ui.horizontal(|ui| {
        ui.add_space(SIDE);
        let button = Button::new(words::MARK, words::ENTER, Kind::Main);
        let response = button.add(ui, face.tokens);
        mark(ui, response.rect, &Stop::End, face, walk);
        act = response.clicked().then_some(Act::Mark);
    });
    act
}

/// What the end card says.
pub(super) struct End<'a> {
    pub heading: &'a str,
    pub report: String,
    pub chat: bool,
    /// There is a task after this one.
    pub next: bool,
    /// What stands under the card.
    pub after: String,
}

pub(super) fn card(ui: &mut Ui, end: &End, face: &Face, walk: &mut WalkUi) -> Option<Act> {
    let tokens = face.tokens;
    let mut act = None;
    ui.add_space(10.0);
    let frame = egui::Frame::NONE
        .fill(tokens.panel_bg)
        .stroke(theme::stroke(ui.ctx(), 1.5, tokens.accent))
        .corner_radius(6.0)
        .inner_margin(Margin::same(11));
    let shown = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let font = theme::semibold(15.0);
        lines::wrapped(ui, end.heading, font, tokens.text_primary, (22.0, 2));
        ui.add_space(4.0);
        let says = if end.chat {
            words::REPORTS
        } else {
            words::REPORTS_ALONE
        };
        let font = theme::regular(SIZE);
        lines::wrapped(
            ui,
            app().list_label(says),
            font.clone(),
            tokens.text_secondary,
            (LINE, 4),
        );
        ui.add_space(8.0);
        egui::Frame::NONE
            .fill(tokens.sunken_bg())
            .stroke(theme::line(ui.ctx(), tokens.border))
            .corner_radius(4.0)
            .inner_margin(Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let font = theme::regular(lines::SIZE);
                lines::wrapped(ui, &end.report, font, tokens.text_primary, (18.0, 40));
            });
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            let send = if end.chat {
                words::REPORT
            } else {
                words::REPORT_ALONE
            };
            let send = Button::new(send, words::ENTER, Kind::Main);
            if send.add(ui, tokens).clicked() {
                act = Some(Act::Report);
            }
            let next = Button::new(words::NEXT, words::NEXT_KEY, Kind::Plain);
            if end.next && next.add(ui, tokens).clicked() {
                act = Some(Act::Next(true));
            }
        });
    });
    let rect = shown.response.rect;
    if walk.at == Some(Stop::End) {
        sizes::framed(ui, rect);
        if walk.arrives(&Stop::End) {
            ui.scroll_to_rect(rect.expand2(vec2(0.0, 32.0)), None);
        }
    }
    ui.add_space(8.0);
    super::small(ui, &end.after, tokens);
    act
}
