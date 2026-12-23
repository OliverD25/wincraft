//! The answer controls under a chat's row in the Waits for you tab: the
//! same question, options, check boxes, "Other" line, steps, countdown and
//! buttons as the card, drawn with egui. Both edit the same held question
//! (`held::Board`), so a pick on one shows on the other.

use egui::{Color32, RichText, Ui};

use super::super::scale::Tips;
use super::approval::{Approval, DENY, RISKY_LINE};
use super::card::OTHER_EMPTY;
use super::form::{Done, Form};
use super::held::{countdown, Asked, Held, Press};
use super::IN_APP_BUTTON;
use crate::core::theme::Tokens;

const TEXT: f32 = 13.0;
const SMALL: f32 = 12.0;
/// The narrowest panel that shows each option's meaning under it; a
/// narrower one shows it when the mouse rests on the option.
const MEANING_WIDTH: f32 = 260.0;

/// What the panel did this frame.
#[derive(Debug, Default)]
pub struct Drawn {
    pub done: Option<Done>,
    /// The "Other" field has the keyboard: the list's keys stay off.
    pub typing: bool,
}

/// Draws the panel for `held`, `now` in Unix ms.
pub fn show(ui: &mut Ui, held: &mut Held, tokens: &Tokens, now: u64) -> Drawn {
    let mut drawn = Drawn::default();
    let id = ui.id().with(("cd-answer", held.id.as_str()));
    egui::Frame::NONE
        .fill(tokens.panel_bg)
        .stroke(egui::Stroke::new(1.0, tokens.border))
        .corner_radius(f32::from(tokens.radius_row))
        .inner_margin(egui::Margin::same(8))
        .outer_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let ends = held.ends;
            let place = super::place(held);
            let press = match &mut held.asked {
                Asked::Question(form) => question(ui, form, tokens, id, &mut drawn),
                Asked::Approval(approval) => approve(ui, approval, tokens),
            };
            let press = footer(ui, tokens, place, (ends, now), press);
            if let Some(press) = press {
                drawn.done = Some(held.press(press));
            }
        });
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
    drawn
}

fn small(text: &str, colour: Color32) -> RichText {
    RichText::new(text).size(SMALL).color(colour)
}

fn question(
    ui: &mut Ui,
    form: &mut Form,
    tokens: &Tokens,
    id: egui::Id,
    drawn: &mut Drawn,
) -> Option<Press> {
    let question = form.question().cloned()?;
    let pick = form.pick().cloned().unwrap_or_default();
    let mut press = None;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&question.text)
                .size(TEXT)
                .strong()
                .color(tokens.text_primary),
        );
        if let Some(step) = form.step_label() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(small(&step, tokens.text_secondary));
            });
        }
    });
    for (at, option) in question.options.iter().enumerate() {
        let chosen = pick.chosen.contains(&at);
        let words = RichText::new(&option.label).size(TEXT);
        let response = if question.multi {
            let mut ticked = chosen;
            ui.checkbox(&mut ticked, words)
        } else {
            ui.selectable_label(chosen, words)
        };
        let wide = ui.available_width() >= MEANING_WIDTH;
        let response = match option.more() {
            Some(more) if !wide => response.tip(more),
            _ => response,
        };
        if response.clicked() {
            press = Some(Press::Option(at));
        }
        if let Some(more) = option.more().filter(|_| wide) {
            ui.indent(id.with(("meaning", at)), |ui| {
                ui.label(small(more, tokens.text_secondary));
            });
        }
    }
    let mut text = pick.other.clone();
    let field = ui.add(
        egui::TextEdit::singleline(&mut text)
            .id(id.with("other"))
            .hint_text(OTHER_EMPTY)
            .font(egui::FontId::proportional(TEXT))
            .desired_width(f32::INFINITY),
    );
    drawn.typing = field.has_focus();
    if field.changed() || (field.gained_focus() && !pick.other_on) {
        form.click_other();
        form.set_other(&text);
    }
    if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && form.can_next() {
        press = Some(Press::Next);
    }
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(label) = form.next_label() {
                let button = egui::Button::new(RichText::new(label).size(TEXT).color(on_accent()))
                    .fill(tokens.accent);
                if ui.add_enabled(form.can_next(), button).clicked() {
                    press = Some(Press::Next);
                }
            }
            if form.step > 0 && ui.button(RichText::new("Back").size(TEXT)).clicked() {
                press = Some(Press::Back);
            }
        });
    });
    press
}

fn on_accent() -> Color32 {
    crate::core::notice::card::ON_ACCENT
}

fn approve(ui: &mut Ui, approval: &mut Approval, tokens: &Tokens) -> Option<Press> {
    let mut press = None;
    ui.label(small(&approval.tool, tokens.text_secondary));
    let colour = if approval.risky {
        tokens.danger
    } else {
        tokens.text_primary
    };
    ui.label(
        RichText::new(&approval.command)
            .size(TEXT)
            .monospace()
            .color(colour),
    );
    if approval.risky {
        ui.label(small(RISKY_LINE, tokens.danger));
    }
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let fill = if approval.confirming {
                tokens.danger
            } else {
                tokens.accent
            };
            let text = if approval.confirming {
                Color32::WHITE
            } else {
                on_accent()
            };
            let allow =
                egui::Button::new(RichText::new(approval.allow_label()).size(TEXT).color(text))
                    .fill(fill);
            if ui.add(allow).clicked() {
                press = Some(Press::Allow);
            }
            if ui.button(RichText::new(DENY).size(TEXT)).clicked() {
                press = Some(Press::Deny);
            }
        });
    });
    press
}

/// The countdown and "Answer in the app".
fn footer(
    ui: &mut Ui,
    tokens: &Tokens,
    place: &str,
    (ends, now): (u64, u64),
    press: Option<Press>,
) -> Option<Press> {
    let mut press = press;
    let line = countdown(place, ends, now);
    ui.horizontal(|ui| {
        ui.label(small(&line, tokens.text_secondary));
        if IN_APP_BUTTON {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let link =
                    egui::Button::new(small(&super::in_app(place), tokens.accent)).frame(false);
                if ui.add(link).clicked() {
                    press = Some(Press::InApp);
                }
            });
        }
    });
    press
}
