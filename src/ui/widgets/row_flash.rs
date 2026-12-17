//! The row a search result opened: Settings scrolls to it, gives its first
//! control the keyboard, and marks it with an accent tint and frame that
//! fade out over about 1.5 s. With Windows "Animation effects" off the mark
//! stays steady and then goes at once.

use egui::{Align, Context, Id, Rect, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};

/// How long the mark shows.
pub const SHOWN_FOR: f64 = 1.5;
/// How long Settings keeps scrolling the row into view, while the page
/// settles its layout; after that the user's own scrolling wins.
const SCROLL_FOR: f64 = 0.5;

#[derive(Clone, Debug, PartialEq)]
struct Flash {
    anchor: String,
    since: f64,
    animate: bool,
    scrolled: bool,
    focused: bool,
}

fn key() -> Id {
    Id::new("wincraft-row-flash")
}

/// Marks the row whose `id_salt` is `anchor` as the next one to show.
pub fn point_at(ctx: &Context, anchor: &str) {
    if anchor.is_empty() {
        clear(ctx);
        return;
    }
    let flash = Flash {
        anchor: anchor.to_string(),
        since: ctx.input(|input| input.time),
        animate: crate::core::animations::on(),
        scrolled: false,
        focused: false,
    };
    ctx.data_mut(|data| data.insert_temp(key(), flash));
    ctx.request_repaint();
}

pub fn clear(ctx: &Context) {
    ctx.data_mut(|data| data.remove::<Flash>(key()));
}

/// The row being marked, if any.
#[cfg(test)]
pub fn pointed(ctx: &Context) -> Option<String> {
    ctx.data(|data| data.get_temp::<Flash>(key()))
        .map(|flash| flash.anchor)
}

/// How strong the mark of row `anchor` is now, from 1 down to 0; None when
/// this row is not marked.
pub fn strength(ctx: &Context, anchor: &str) -> Option<f32> {
    let flash: Flash = ctx.data(|data| data.get_temp(key()))?;
    if flash.anchor != anchor {
        return None;
    }
    let age = ctx.input(|input| input.time) - flash.since;
    if age >= SHOWN_FOR {
        clear(ctx);
        return None;
    }
    ctx.request_repaint();
    Some(if flash.animate {
        (1.0 - age / SHOWN_FOR) as f32
    } else {
        1.0
    })
}

/// Called by a settings row after it drew itself: scrolls it into view,
/// gives its first control the keyboard once, and paints the mark under
/// its contents through `background`.
pub fn paint(ui: &Ui, anchor: &str, rect: Rect, background: egui::layers::ShapeIdx) {
    let ctx = ui.ctx();
    let Some(strength) = strength(ctx, anchor) else {
        return;
    };
    let Some(mut flash) = ctx.data(|data| data.get_temp::<Flash>(key())) else {
        return;
    };
    let age = ctx.input(|input| input.time) - flash.since;
    if !flash.scrolled {
        if ui.clip_rect().contains_rect(rect) || age > SCROLL_FOR {
            flash.scrolled = true;
        } else {
            ui.scroll_to_rect(rect, Some(Align::Center));
        }
    }
    if !flash.focused {
        flash.focused = true;
        if let Some(id) = first_control(ui, rect) {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
    }
    ctx.data_mut(|data| data.insert_temp(key(), flash));

    let tokens = Tokens::get(ctx);
    ui.painter().set(
        background,
        egui::epaint::RectShape::filled(
            rect,
            tokens.radius_row,
            tokens.accent.gamma_multiply(0.16 * strength),
        ),
    );
    ui.painter().rect_stroke(
        rect,
        tokens.radius_row,
        theme::stroke(ctx, 2.0, tokens.accent.gamma_multiply(strength)),
        StrokeKind::Inside,
    );
}

/// The first widget inside `rect` that takes the keyboard: the row's
/// switch, box, list or button.
fn first_control(ui: &Ui, rect: Rect) -> Option<Id> {
    let layer = ui.layer_id();
    ui.ctx().viewport(|viewport| {
        viewport
            .this_pass
            .widgets
            .get_layer(layer)
            .find(|widget| {
                widget.enabled && widget.sense.is_focusable() && rect.contains_rect(widget.rect)
            })
            .map(|widget| widget.id)
    })
}
