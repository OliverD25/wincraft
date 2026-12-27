//! A part of Fleet's window at a text size of its own: the list, the page
//! at the right, and the menus, tooltips and small windows of each. All
//! that is drawn in a part keeps its design sizes. The part is laid out in
//! its own points, `factor` times larger than the window's, on a layer
//! with that transform, so egui finds the widget under the mouse too.
//!
//! The letters stay sharp because they are not stretched: while a part is
//! drawn, the window says it has `factor` times more pixels for a point, so
//! every letter is made for the pixels it covers in the end.

mod popup;

use std::sync::Arc;

use egui::emath::{GuiRounding, TSTransform};
use egui::epaint::Shape;
use egui::layers::ShapeIdx;
use egui::{
    Area, AreaState, Context, Id, LayerId, Order, Painter, Pos2, Rect, Sense, Ui, UiBuilder,
};

pub use popup::{context_menu, menu, Tips};

/// The layer the part called `name` is drawn on in `ui`.
pub fn layer(ui: &Ui, name: &str) -> LayerId {
    LayerId::new(ui.layer_id().order, Id::new(("fleet-part", name)))
}

/// From a part's points to the window's.
pub fn to_window(ctx: &Context, rect: Rect, factor: f32) -> TSTransform {
    if factor == 1.0 {
        return TSTransform::IDENTITY;
    }
    // On a whole pixel, or every letter of the part would be off by the same
    // part of a pixel.
    let at = rect.min.round_to_pixels(natural(ctx));
    TSTransform::new(at.to_vec2(), factor)
}

/// Draws a part in `rect` of the window, `factor` times its design size.
/// `add` gets a `Ui` whose `max_rect` is the part in its own points.
pub fn show<R>(
    ui: &mut Ui,
    name: &str,
    rect: Rect,
    factor: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let layer = layer(ui, name);
    ui.ctx().set_sublayer(ui.layer_id(), layer);
    on_layer(ui, (name, layer), rect, factor, add)
}

/// The same over everything else in the window, also for the mouse: nothing
/// under `rect` is hovered, clicked or scrolled.
pub fn show_over<R>(
    ui: &mut Ui,
    name: &str,
    rect: Rect,
    factor: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let layer = LayerId::new(Order::Tooltip, Id::new(("fleet-over", name)));
    on_layer(ui, (name, layer), rect, factor, add)
}

fn on_layer<R>(
    ui: &Ui,
    (name, layer): (&str, LayerId),
    rect: Rect,
    factor: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let to_window = to_window(&ctx, rect, factor);
    // On egui's own fine grid, as every place of a layout has to be.
    let own = (to_window.inverse() * rect).round_ui();
    ctx.set_transform_layer(layer, to_window);
    if AreaState::load(&ctx, layer.id).is_none() {
        // egui draws an area unseen the first time.
        ctx.request_discard("the first frame of a part");
    }
    let shown = with_pixels(&ctx, natural(&ctx) * factor, || {
        // An area and not only a layer: the mouse wheel scrolls nothing else.
        Area::new(layer.id)
            .order(layer.order)
            .fixed_pos(own.min)
            .default_size(own.size())
            .constrain_to(own)
            .sense(Sense::hover())
            .fade_in(false)
            .show(&ctx, |area| {
                let mut part = area.new_child(UiBuilder::new().id_salt(name).max_rect(own));
                part.set_clip_rect(own);
                let shown = add(&mut part);
                area.expand_to_include_rect(own);
                shown
            })
    });
    if factor != 1.0 {
        say_window_pixels(&ctx);
    }
    shown.inner
}

/// The whole of a small window that belongs to a part.
pub fn window<R>(ui: &mut Ui, name: &str, factor: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    if factor == 1.0 {
        return add(ui);
    }
    let rect = ui.max_rect();
    show(ui, name, rect, factor, add)
}

/// The window's pixels for a point, also while a part is drawn.
pub fn natural(ctx: &Context) -> f32 {
    let native = ctx.input(|i| i.viewport().native_pixels_per_point);
    native.unwrap_or(1.0) * ctx.zoom_factor()
}

/// Runs `add` as if the window had `pixels` for each point.
pub fn with_pixels<R>(ctx: &Context, pixels: f32, add: impl FnOnce() -> R) -> R {
    let before = ctx.pixels_per_point();
    ctx.input_mut(|i| i.pixels_per_point = pixels);
    let shown = add();
    ctx.input_mut(|i| i.pixels_per_point = before);
    shown
}

fn transform(ctx: &Context, layer: LayerId) -> TSTransform {
    ctx.layer_transform_to_global(layer).unwrap_or_default()
}

/// How much larger than its design sizes `ui` is drawn.
pub fn factor(ui: &Ui) -> f32 {
    transform(ui.ctx(), ui.layer_id()).scaling
}

/// A place of the window (the mouse) in the points of `ui`.
pub fn from_window(ui: &Ui, at: Pos2) -> Pos2 {
    transform(ui.ctx(), ui.layer_id()).inverse() * at
}

/// A place in `ui` in the points of the window.
pub fn in_window(ui: &Ui, rect: Rect) -> Rect {
    transform(ui.ctx(), ui.layer_id()) * rect
}

/// A painter over everything else, in the points of `ui`.
pub fn over(ui: &Ui, name: &str) -> Painter {
    let layer = LayerId::new(Order::Tooltip, Id::new(name));
    let ctx = ui.ctx();
    ctx.set_transform_layer(layer, transform(ctx, ui.layer_id()));
    ctx.layer_painter(layer)
}

/// Every text says for how many pixels it was laid out, and egui warns for
/// each one that is not the window's. Once the layer's transform is applied
/// the letters do fit the window's pixels.
fn say_window_pixels(ctx: &Context) {
    let pixels = natural(ctx);
    let layers: Vec<LayerId> = ctx.memory(|memory| {
        let larger = memory.to_global.iter().filter(|(_, to)| to.scaling != 1.0);
        larger.map(|(layer, _)| *layer).collect()
    });
    ctx.graphics_mut(|graphics| {
        for layer in layers {
            let Some(list) = graphics.get_mut(layer) else {
                continue;
            };
            for at in 0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(at), |clipped| say(&mut clipped.shape, pixels));
            }
        }
    });
}

fn say(shape: &mut Shape, pixels: f32) {
    match shape {
        Shape::Text(text) if text.galley.pixels_per_point != pixels => {
            Arc::make_mut(&mut text.galley).pixels_per_point = pixels;
        }
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|shape| say(shape, pixels)),
        _ => {}
    }
}
