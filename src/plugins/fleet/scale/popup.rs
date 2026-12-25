//! The menus and tooltips of a part, at the part's size (`scale`). egui
//! draws them on layers of their own, which have the transform of no other
//! layer, so each gets one here: larger by the part's factor, and placed
//! where the window has room for it.

use egui::containers::Tooltip;
use egui::emath::TSTransform;
use egui::{
    pos2, AreaState, Context, Id, InnerResponse, Label, LayerId, Order, Popup, Pos2, Rect,
    RectAlign, Response, Ui, WidgetText,
};

use super::{natural, transform, with_pixels};

/// egui's space between a widget and its tooltip.
const TIP_GAP: f32 = 4.0;

/// Shows `popup`, a menu of a widget on `parent`, next to `anchor`, both in
/// the part's points.
pub fn menu<R>(
    popup: Popup<'_>,
    parent: LayerId,
    anchor: Rect,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let ctx = popup.ctx().clone();
    let id = popup.get_id();
    let layer = LayerId::new(Order::Foreground, id);
    if !popup.is_open() {
        // Its first frame is not seen: egui only measures it.
        return popup.show(content);
    }
    let part = transform(&ctx, parent);
    if part.scaling == 1.0 {
        ctx.set_transform_layer(layer, TSTransform::IDENTITY);
        return popup.show(content);
    }
    let factor = fits(&ctx, id, part.scaling);
    let at = place(&ctx, id, part * anchor, 0.0, factor);
    ctx.set_transform_layer(layer, TSTransform::from_scaling(factor));
    with_pixels(&ctx, natural(&ctx) * factor, || {
        popup
            .at_position(at)
            .gap(0.0)
            .align(RectAlign::BOTTOM_START)
            .align_alternatives(&[])
            .show(content)
    })
}

/// egui's context menu of `response`: a right-click opens it at the mouse.
pub fn context_menu<R>(
    response: &Response,
    content: impl FnOnce(&mut Ui) -> R,
) -> Option<InnerResponse<R>> {
    let popup = Popup::context_menu(response);
    let key = popup.get_id().with("fleet-opened-at");
    if response.secondary_clicked() {
        let at = response.interact_pointer_pos().or(response.hover_pos());
        let at = at.unwrap_or(response.rect.left_bottom());
        response.ctx.data_mut(|data| data.insert_temp(key, at));
    }
    let at = response.ctx.data(|data| data.get_temp::<Pos2>(key));
    let anchor = Rect::from_pos(at.unwrap_or(response.rect.left_bottom()));
    menu(popup, response.layer_id, anchor, content)
}

/// egui's hover tooltips at the size of the part the widget is in.
pub trait Tips {
    fn tip(self, words: impl Into<WidgetText>) -> Self;
    fn tip_ui(self, add: impl FnOnce(&mut Ui)) -> Self;
}

impl Tips for Response {
    fn tip(self, words: impl Into<WidgetText>) -> Self {
        self.tip_ui(|ui| {
            // As egui's `on_hover_text`: a tooltip never shrinks.
            ui.set_max_width(ui.spacing().tooltip_width);
            ui.add(Label::new(words));
        })
    }

    fn tip_ui(self, add: impl FnOnce(&mut Ui)) -> Self {
        let ctx = &self.ctx;
        let part = transform(ctx, self.layer_id);
        if !self.hovered() {
            // egui keeps an open tooltip while the mouse is over the widget,
            // but looks for the mouse where the widget is in its part, not
            // in the window. So a tooltip stayed when the mouse went on.
            let mouse = ctx.input(|i| i.pointer.hover_pos());
            let over = mouse.is_some_and(|at| (part * self.rect).contains(at));
            if part != TSTransform::IDENTITY && !over {
                return self;
            }
            return self.on_hover_ui(add);
        }
        let id = Tooltip::next_tooltip_id(ctx, self.id);
        let layer = LayerId::new(Order::Tooltip, id);
        if part.scaling == 1.0 {
            ctx.set_transform_layer(layer, TSTransform::IDENTITY);
            return self.on_hover_ui(add);
        }
        let mut tip = Tooltip::for_enabled(&self);
        if tip.popup.is_open() {
            let factor = fits(ctx, id, part.scaling);
            let gap = TIP_GAP * factor;
            let at = place(ctx, id, part * self.interact_rect, gap, factor);
            ctx.set_transform_layer(layer, TSTransform::from_scaling(factor));
            tip.popup = tip
                .popup
                .at_position(at)
                .gap(0.0)
                .align(RectAlign::BOTTOM_START)
                .align_alternatives(&[]);
            with_pixels(ctx, natural(ctx) * factor, || tip.show(add));
        }
        self
    }
}

/// The size the popup had last, in its own points.
fn size_of(ctx: &Context, id: Id) -> egui::Vec2 {
    let state = AreaState::load(ctx, id);
    state.and_then(|state| state.size).unwrap_or_default()
}

/// The part's factor, or less where the window has no room for the popup at
/// that size; never less than the design size.
fn fits(ctx: &Context, id: Id, factor: f32) -> f32 {
    let size = size_of(ctx, id);
    let room = ctx.content_rect().size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return factor;
    }
    factor.min(room.x / size.x).min(room.y / size.y).max(1.0)
}

/// Where the popup goes, in its own points: next to `anchor`, a place in the
/// window, on the side with room, and inside the window.
fn place(ctx: &Context, id: Id, anchor: Rect, gap: f32, factor: f32) -> Pos2 {
    let size = size_of(ctx, id) * factor;
    let room = ctx.content_rect();
    let first = RectAlign::BOTTOM_START;
    let sides = std::iter::once(first)
        .chain(first.symmetries())
        .chain(RectAlign::MENU_ALIGNS.iter().copied());
    let side = RectAlign::find_best_align(sides, room, anchor, gap, size).unwrap_or(first);
    let wanted = side.align_rect(&anchor, size, gap).min;
    let most = room.max - size;
    let at = pos2(
        wanted.x.min(most.x).max(room.left()),
        wanted.y.min(most.y).max(room.top()),
    );
    at / factor
}
