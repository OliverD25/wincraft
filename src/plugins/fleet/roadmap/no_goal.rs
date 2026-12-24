//! What stands in the goal's place while no goal plan is active: a card with
//! a dashed line and no fill, the plan that rests, and the button that gets
//! an agent to plan the next goal.

use egui::{pos2, vec2, Rect, Sense, Shape, Ui, Vec2};

use crate::core::theme;
use crate::ui::widgets::icons::{self, Icon};

use super::super::page::buttons::{Button, Kind};
use super::super::page::{lines, select, walk};
use super::super::scale::Tips;
use super::cards::around;
use super::draw::{fold, Pen, GAP};
use super::{words, Act, Stop};

const PAD: Vec2 = vec2(20.0, 16.0);
const SIGN: f32 = 16.0;
const SIGN_GAP: f32 = 9.0;
const TITLE: f32 = 19.0;
const TITLE_LINE: f32 = 25.0;
/// With less room for the words the button goes under them.
const WORDS: f32 = 240.0;

/// `rests`: the line about the plan that rests. `copied`: the button was
/// pressed a moment ago.
pub fn show(ui: &mut Ui, rests: &str, copied: bool, pen: &mut Pen) {
    let tokens = pen.tokens;
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let button = Button::new(words::PLAN, "", Kind::Main);
    let size = button.size(&painter);
    let inside = width - 2.0 * PAD.x;
    let beside = inside - size.x - PAD.x >= WORDS;
    let room = if beside {
        inside - size.x - PAD.x
    } else {
        inside
    };
    let lead = SIGN + SIGN_GAP;
    let title = fold(
        &painter,
        words::NO_GOAL_NOW,
        theme::semibold(TITLE),
        tokens.text_primary,
        (TITLE_LINE, room - lead, 2),
    );
    let rests = fold(
        &painter,
        rests,
        theme::regular(lines::SIZE),
        tokens.text_secondary,
        (18.0, room, 3),
    );
    let high = title.size().y + 3.0 + rests.size().y;
    let under = if beside { 0.0 } else { 10.0 + size.y };
    let height = high.max(size.y) + under + 2.0 * PAD.y;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let line = theme::stroke(ui.ctx(), 1.5, tokens.accent);
    let edge = around(rect.shrink(line.width / 2.0));
    painter.extend(Shape::dashed_line(&edge, line, 6.0, 4.0));
    let x = rect.left() + PAD.x;
    let y = if beside {
        rect.center().y - high / 2.0
    } else {
        rect.top() + PAD.y
    };
    let sign = pos2(x, y + (TITLE_LINE - SIGN) / 2.0);
    let sign = Rect::from_min_size(sign, Vec2::splat(SIGN));
    icons::paint(&painter, sign, Icon::FlagOff, tokens.accent);
    let after = y + title.size().y + 3.0;
    select::text(&painter, pos2(x + lead, y), title);
    let end = after + rests.size().y;
    select::text(&painter, pos2(x, after), rests);
    let at = if beside {
        pos2(
            rect.right() - PAD.x - size.x,
            rect.center().y - size.y / 2.0,
        )
    } else {
        pos2(x, end + 10.0)
    };
    let response = button.put(ui, at, ui.id().with("fleet-plan-goal"), tokens);
    pen.stop(ui, &response, Stop::Plan, Act::Plan);
    if copied {
        let place = response.rect.expand2(vec2(0.0, GAP - 4.0));
        walk::said_copied(ui, place, words::PLAN_COPIED, tokens);
    } else {
        response.tip(words::PLAN_TIP);
    }
}
