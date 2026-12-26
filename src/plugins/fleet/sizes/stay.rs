//! What must not move while a part changes its size: the place under the
//! mouse, and the framed step or the picked row. At another size the lines
//! wrap elsewhere, so a place is not only a number of points: it is a part
//! of the widget the mouse is on. The part is drawn at the new size, the
//! widget is looked up, the scroll is set right, and egui draws the frame
//! once more, so the user sees one step and no jump.

use egui::containers::scroll_area::{ScrollAreaOutput, State};
use egui::{pos2, Context, Id, LayerId, Pos2, Rangef, Rect, Ui};

use super::super::scale;

/// A scroll area, as it was drawn last.
#[derive(Clone, Copy)]
struct Scrolled {
    id: Id,
    layer: LayerId,
    /// Its inside, in the points of its part.
    inner: Rect,
    content: f32,
    pass: u64,
}

/// The framed step or picked row of a part, as it was drawn last.
#[derive(Clone, Copy)]
struct Kept {
    layer: LayerId,
    rect: Rect,
    in_view: bool,
    /// It stays in view also while the mouse is on another place.
    framed: bool,
    pass: u64,
}

fn note<T: Clone + Send + Sync + 'static>(ctx: &Context, what: T, old: impl Fn(&T) -> bool) {
    ctx.data_mut(|data| {
        let all: &mut Vec<T> = data.get_temp_mut_or_default(Id::NULL);
        all.retain(|one| !old(one));
        all.push(what);
    });
}

fn noted<T: Clone + Send + Sync + 'static>(ctx: &Context) -> Vec<T> {
    let all = ctx.data(|data| data.get_temp::<Vec<T>>(Id::NULL));
    all.unwrap_or_default()
}

/// Notes a scroll area of a part, so a change of size can set its scroll.
pub fn scrolled<R>(ui: &Ui, out: ScrollAreaOutput<R>) -> R {
    let pass = ui.ctx().cumulative_pass_nr();
    let area = Scrolled {
        id: out.id,
        layer: ui.layer_id(),
        inner: out.inner_rect,
        content: out.content_size.y,
        pass,
    };
    note(ui.ctx(), area, |one: &Scrolled| {
        one.id == area.id || one.pass + 1 < pass
    });
    out.inner
}

/// The picked row of a list: the keys change the size around it, and it is
/// scrolled into view when that was `asked`.
pub fn picked(ui: &Ui, rect: Rect, is_picked: bool, asked: &mut bool) {
    if !is_picked {
        return;
    }
    keep(ui, rect, false);
    if std::mem::take(asked) {
        ui.scroll_to_rect(rect, None);
    }
}

/// Notes the framed step: in view before the size changes, it is in view
/// after it.
pub fn framed(ui: &Ui, rect: Rect) {
    keep(ui, rect, true);
}

fn keep(ui: &Ui, rect: Rect, framed: bool) {
    let pass = ui.ctx().cumulative_pass_nr();
    let view = ui.clip_rect().y_range();
    let kept = Kept {
        layer: ui.layer_id(),
        rect,
        in_view: rect.bottom() > view.min && rect.top() < view.max,
        framed,
        pass,
    };
    note(ui.ctx(), kept, |one: &Kept| {
        one.layer == kept.layer || one.pass + 1 < pass
    });
}

/// A place told by the widget it is on or close to.
#[derive(Clone, Copy)]
struct Near {
    id: Id,
    /// How far down in the widget, 0 to 1, and how far above (less than 0)
    /// or under it.
    down: f32,
    beside: f32,
}

impl Near {
    fn new(id: Id, rect: Rect, y: f32) -> Self {
        let on = y.clamp(rect.top(), rect.bottom());
        Self {
            id,
            down: (on - rect.top()) / rect.height(),
            beside: y - on,
        }
    }

    fn in_rect(self, rect: Rect) -> f32 {
        rect.top() + self.down * rect.height() + self.beside
    }
}

/// Small widgets come before what holds them: in the space between two
/// lines the nearest line says more than the whole step.
fn far(rect: Rect, place: Pos2) -> f32 {
    let beside = rect.distance_to_pos(pos2(place.x, rect.center().y));
    let above = (rect.top() - place.y).max(place.y - rect.bottom()).max(0.0);
    above + beside / 10.0 + rect.height() / 4.0
}

pub struct Stay {
    /// The part at its new size.
    part: Rect,
    to: f32,
    layer: LayerId,
    area: Id,
    /// Where in the window the place is.
    at: Pos2,
    /// The widget there or near it.
    widget: Option<Near>,
    /// The framed step has to stay in view too.
    keep: bool,
}

impl Stay {
    /// Before the part is drawn at its new size. With no `pointer` the
    /// place is the framed step's or the picked row's, else the middle.
    /// `was` and `part` are where the part is before and after the change.
    pub fn new(
        ui: &Ui,
        name: &str,
        (was, part): (Rect, Rect),
        (from, to): (f32, f32),
        pointer: Option<Pos2>,
    ) -> Option<Self> {
        let ctx = ui.ctx();
        let layer = scale::layer(ui, name);
        let old = scale::to_window(ctx, was, from);
        let new = scale::to_window(ctx, part, to);
        let kept = noted::<Kept>(ctx).into_iter().find(|kept| {
            kept.layer == layer && kept.in_view && kept.pass + 1 >= ctx.cumulative_pass_nr()
        });
        let areas = noted::<Scrolled>(ctx);
        let mut areas = areas.iter().filter(|area| area.layer == layer);
        let over = |at: &Pos2| {
            let place = old.inverse() * *at;
            areas.clone().any(|area| area.inner.contains(place))
        };
        // Over the tabs or the names of the pages it is on nothing that
        // scrolls.
        let pointer = pointer.filter(over);
        let area = match pointer {
            Some(at) => areas.find(|area| area.inner.contains(old.inverse() * at)),
            None => areas.max_by(|a, b| a.inner.area().total_cmp(&b.inner.area())),
        }?;
        let at = pointer.unwrap_or_else(|| {
            let middle = area.inner.center();
            let row = kept.map(|kept| kept.rect.y_range().intersection(area.inner.y_range()));
            let y = row.filter(|row| row.span() > 0.0);
            old * pos2(middle.x, y.map_or(middle.y, Rangef::center))
        });
        let place = old.inverse() * at;
        let widget = ctx.viewport(|viewport| {
            let widgets = viewport.prev_pass.widgets.get_layer(layer);
            widgets
                .filter(|widget| {
                    let rect = widget.rect;
                    let shown = rect.is_finite() && rect.intersects(area.inner);
                    shown && rect.is_positive()
                })
                .min_by(|a, b| far(a.rect, place).total_cmp(&far(b.rect, place)))
                .map(|widget| Near::new(widget.id, widget.rect, place.y))
        });
        // As long as nothing wraps elsewhere this is all. It also brings
        // the widget into the rows that are drawn.
        let above = area.inner.top() - (old.inverse() * was.min).y;
        let top = (new.inverse() * part.min).y + above;
        let shift = (place.y - area.inner.top()) - ((new.inverse() * at).y - top);
        if let Some(mut state) = State::load(ctx, area.id) {
            state.offset.y = (state.offset.y + shift).max(0.0);
            state.store(ctx, area.id);
        }
        Some(Self {
            part,
            to,
            layer,
            area: area.id,
            at,
            widget,
            // With the mouse on the step, its place there is what stays.
            keep: kept.is_some_and(|kept| kept.framed && !kept.rect.contains(place)),
        })
    }

    /// After the part was drawn at its new size.
    pub fn put_back(self, ctx: &Context) {
        let pass = ctx.cumulative_pass_nr();
        let areas = noted::<Scrolled>(ctx);
        let area = areas.iter().find(|a| a.id == self.area && a.pass == pass);
        let (Some(area), Some(mut state)) = (area, State::load(ctx, self.area)) else {
            return;
        };
        let place = scale::to_window(ctx, self.part, self.to).inverse() * self.at;
        let widget = self.widget.and_then(|near| {
            let rect = ctx.viewport(|viewport| viewport.this_pass.widgets.get(near.id).copied());
            let rect = rect.filter(|widget| widget.layer_id == self.layer)?.rect;
            Some(near.in_rect(rect))
        });
        let mut shift = widget.map_or(0.0, |now| now - place.y);
        let kept = noted::<Kept>(ctx).into_iter();
        let mut kept = kept.filter(|kept| kept.layer == self.layer && kept.pass == pass);
        if let Some(kept) = kept.next().filter(|_| self.keep) {
            // Its top wins when it is taller than the view.
            shift = shift.max(kept.rect.bottom() - area.inner.bottom());
            shift = shift.min(kept.rect.top() - area.inner.top());
        }
        let most = (area.content - area.inner.height()).max(0.0);
        let offset = (state.offset.y + shift).clamp(0.0, most);
        if (offset - state.offset.y).abs() > 0.1 {
            state.offset.y = offset;
            state.store(ctx, self.area);
            ctx.request_discard("the scroll at another text size");
        }
    }
}
