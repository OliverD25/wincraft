use egui::{
    pos2, vec2, Align, Color32, CornerRadius, CursorIcon, Layout, Rect, Response, Sense, Shape,
    StrokeKind, TextWrapMode, Ui, UiBuilder,
};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::{focus, text};

pub struct RowText<'a> {
    pub label: &'a str,
    pub desc: Option<(&'a str, Color32)>,
}

impl<'a> RowText<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, desc: None }
    }

    pub fn desc(mut self, desc: &'a str, colour: Color32) -> Self {
        if !desc.is_empty() {
            self.desc = Some((desc, colour));
        }
        self
    }
}

const PADDING: f32 = 10.0;
const GAP: f32 = 24.0;
const CONTROL_GAP: f32 = 8.0;
const CONTROL_HEIGHT: f32 = 32.0;
const NARROW: f32 = 420.0;

#[derive(Clone, Copy, Default, PartialEq)]
struct Measured {
    controls_width: f32,
    left_height: f32,
}

fn left_column(ui: &mut Ui, row: &RowText) {
    let tokens = Tokens::get(ui.ctx());
    ui.spacing_mut().item_spacing.y = 2.0;
    let job = text::job(
        row.label,
        theme::regular(14.0),
        tokens.text_primary,
        Some(20.0),
    );
    text::wrapped(ui, job);
    if let Some((desc, colour)) = row.desc {
        let desc = one_paragraph(desc);
        let shown = text::secondary(ui, &desc, colour);
        #[cfg(test)]
        ui.data_mut(|data| data.insert_temp(egui::Id::new("row-desc"), shown.rect));
        #[cfg(not(test))]
        let _ = shown;
    }
}

/// The help text as one paragraph: a run of spaces or tabs is one space,
/// so a long string split in the source never leaves a wide gap that
/// wraps like a second column. Line breaks stay.
fn one_paragraph(text: &str) -> String {
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The width the label and the help text wrap within: the row less the
/// controls and the gap before them.
fn text_width(row_width: f32, controls_width: f32) -> f32 {
    (row_width - controls_width - GAP).max(80.0)
}

/// A settings row: label and optional description on the left,
/// controls on the right in the order they are added, at least 52 high, with
/// a 1 px rule under it. egui lays out in one pass, so the controls' width
/// and the text height are measured and remembered, and a change in either
/// redoes the frame before anything is shown.
pub fn settings_row(
    ui: &mut Ui,
    id_salt: &str,
    row: RowText,
    clickable: bool,
    controls: impl FnOnce(&mut Ui),
) -> Response {
    settings_row_ruled(ui, id_salt, row, clickable, true, controls)
}

/// `settings_row` that can leave out the rule under it, for a row whose
/// block goes on below it and draws the one rule itself.
///
/// The controls never wrap: buttons, links and values keep one line, and
/// the text on the left gives way instead.
pub fn settings_row_ruled(
    ui: &mut Ui,
    id_salt: &str,
    row: RowText,
    clickable: bool,
    rule: bool,
    controls: impl FnOnce(&mut Ui),
) -> Response {
    let controls = |ui: &mut Ui| {
        ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
        controls(ui);
    };
    let tokens = Tokens::get(ui.ctx());
    let id = ui.id().with(("settings-row", id_salt));
    let width = ui.available_width();
    let remembered: Measured = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let background = ui.painter().add(Shape::Noop);

    let scoped = ui.scope_builder(UiBuilder::new().id_salt(id).sense(sense), |ui| {
        ui.spacing_mut().item_spacing = vec2(CONTROL_GAP, 0.0);
        ui.set_width(width);
        ui.add_space(PADDING);
        let top = ui.cursor().min;
        let mut measured = remembered;

        if width < NARROW {
            ui.scope(|ui| left_column(ui, &row));
            ui.add_space(8.0);
            ui.horizontal(controls);
        } else {
            let left_width = text_width(width, remembered.controls_width);
            let content_height = remembered.left_height.max(CONTROL_HEIGHT);
            let left_top = top.y + (content_height - remembered.left_height) / 2.0;
            let left = ui.scope_builder(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        pos2(top.x, left_top),
                        vec2(left_width, f32::INFINITY),
                    ))
                    .layout(Layout::top_down(Align::Min)),
                |ui| left_column(ui, &row),
            );
            measured.left_height = left.response.rect.height();

            let controls_rect = Rect::from_min_size(
                pos2(top.x + width - remembered.controls_width, top.y),
                vec2(remembered.controls_width.max(1.0), content_height),
            );
            let placed = ui.scope_builder(
                UiBuilder::new()
                    .max_rect(controls_rect)
                    .layout(Layout::left_to_right(Align::Center)),
                controls,
            );
            measured.controls_width = placed.response.rect.width();
            ui.advance_cursor_after_rect(Rect::from_min_size(top, vec2(width, content_height)));
        }

        if (measured.controls_width - remembered.controls_width).abs() > 0.5
            || (measured.left_height - remembered.left_height).abs() > 0.5
        {
            ui.data_mut(|data| data.insert_temp(id, measured));
            ui.ctx()
                .request_discard("a settings row measured its contents");
        }
        ui.add_space(PADDING);
    });

    let response = scoped.response;
    let rect = response.rect;
    super::row_flash::paint(ui, id_salt, rect, background);
    if rule {
        let line = theme::line(ui.ctx(), tokens.border);
        ui.painter()
            .hline(rect.x_range(), rect.bottom() - line.width / 2.0, line);
    }
    if clickable {
        let hover = ui
            .ctx()
            .animate_bool_with_time(id.with("hover"), response.hovered(), 0.08);
        ui.painter().set(
            background,
            egui::epaint::RectShape::filled(rect, 0, tokens.hover_bg.gamma_multiply(hover)),
        );
        focus::ring(ui, &response, 0.0);
        return response.on_hover_cursor(CursorIcon::PointingHand);
    }
    response
}

/// Selection is drawn from state, never from hover: the selection tint plus
/// the theme's accent rule inset on the left edge, or in High contrast an
/// accent outline.
pub fn paint_selection(ui: &Ui, rect: Rect) {
    let tokens = Tokens::get(ui.ctx());
    let painter = ui.painter();
    painter.rect_filled(rect, tokens.radius_row, tokens.selection_bg);
    if tokens.selection_ring {
        painter.rect_stroke(
            rect,
            tokens.radius_row,
            theme::stroke(ui.ctx(), 2.0, tokens.accent),
            StrokeKind::Inside,
        );
    }
    if tokens.pill_width <= 0.0 {
        return;
    }
    let rule = theme::snap(tokens.pill_width, ui.ctx().pixels_per_point());
    let height = tokens
        .pill_height
        .unwrap_or(rect.height())
        .min(rect.height());
    let top = rect.center().y - height / 2.0;
    painter.rect_filled(
        Rect::from_min_max(
            pos2(rect.left(), top),
            pos2(rect.left() + rule, top + height),
        ),
        if tokens.pill_height.is_some() {
            CornerRadius::same(tokens.pill_radius)
        } else {
            CornerRadius {
                nw: tokens.pill_radius,
                sw: tokens.pill_radius,
                ne: 0,
                se: 0,
            }
        },
        tokens.accent,
    );
}

/// A navigation item: 36 high, 10 px from the left, accent text when
/// selected, the panel colour on hover.
pub fn nav_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let tokens = Tokens::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hover =
            ui.ctx()
                .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.08);
        if selected {
            paint_selection(ui, rect);
        } else if hover > 0.0 {
            ui.painter().rect_filled(
                rect,
                tokens.radius_row,
                tokens.panel_bg.gamma_multiply(hover),
            );
        }
        let colour = if selected {
            tokens.accent
        } else {
            tokens.text_primary
        };
        ui.painter().text(
            pos2(rect.left() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::regular(14.0),
            colour,
        );
        focus::ring(ui, &response, f32::from(tokens.radius_row));
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::{ThemeChoice, ThemeName};
    use crate::ui::widgets::button::{self, Kind};

    /// Draws one row `frames` times at `width` and returns the boxes of the
    /// description and of the two controls.
    fn lay_out(width: f32, desc: &str) -> (Rect, Rect, Rect) {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx, ThemeName::Classic, ThemeChoice::Dark);
        let mut boxes = (Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 600.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let mut link = Rect::NOTHING;
                let mut action = Rect::NOTHING;
                let row = settings_row(
                    ui,
                    "test",
                    RowText::new("Title").desc(desc, Color32::WHITE),
                    false,
                    |ui| {
                        link = ui.label("Release page").rect;
                        action = button::button(ui, "Check for updates", Kind::Secondary).rect;
                    },
                );
                boxes = (row.rect, link, action);
            });
            output.textures_delta.clear();
        }
        boxes
    }

    /// The help text's box after a row with a switch is drawn at `width`,
    /// with the row's box.
    fn help_beside_a_switch(width: f32, desc: &str) -> (Rect, Rect, Rect) {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx, ThemeName::Classic, ThemeChoice::Dark);
        let mut boxes = (Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 600.0))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let mut switch = Rect::NOTHING;
                let row = settings_row(
                    ui,
                    "switch",
                    RowText::new("Download updates ahead").desc(desc, Color32::WHITE),
                    false,
                    |ui| {
                        let mut on = true;
                        switch = crate::ui::widgets::toggle::toggle(ui, &mut on).rect;
                    },
                );
                let help = ui.data(|data| data.get_temp::<Rect>(egui::Id::new("row-desc")));
                boxes = (row.rect, help.unwrap_or(Rect::NOTHING), switch);
            });
            output.textures_delta.clear();
        }
        boxes
    }

    #[test]
    fn help_text_wraps_as_one_block_left_of_the_switch() {
        // The About text as it was in 0.20.66: a long gap in the middle.
        let gapped = "Downloads and checks a new version in the background, so Update takes a                      few seconds. It never installs on its own.";
        let clean = "Downloads and checks a new version in the background, so Update takes a few seconds. It never installs on its own.";
        assert_eq!(one_paragraph(gapped), clean);
        assert_eq!(one_paragraph("one\ntwo  three"), "one\ntwo three");
        for width in [480.0, 640.0, 820.0] {
            let (row, help, switch) = help_beside_a_switch(width, gapped);
            let (_, clean_help, _) = help_beside_a_switch(width, clean);
            assert_eq!(help, clean_help, "{width}: the gap changed the wrap");
            let room = text_width(row.width(), switch.width());
            assert!(
                help.width() <= room + 0.5,
                "{width}: {help:?} wider than {room}"
            );
            assert!(
                help.right() + GAP <= switch.left() + 0.5,
                "{width}: {help:?} {switch:?}"
            );
            assert!(help.left() >= row.left(), "{width}");
        }
        assert_eq!(text_width(640.0, 40.0), 640.0 - 40.0 - GAP);
        assert_eq!(text_width(100.0, 90.0), 80.0, "never narrower than 80");
    }

    #[test]
    fn controls_keep_one_line_and_the_description_gives_way() {
        let long = "A long description that has to wrap onto several lines because \
                    the controls beside it are wide and may not shrink at all.";
        let (row, link, action) = lay_out(640.0, long);
        assert!(link.height() < 22.0, "the link wrapped: {link:?}");
        assert!(action.height() <= CONTROL_HEIGHT + 0.5, "{action:?}");
        assert!(action.right() <= row.right() + 0.5, "{action:?} in {row:?}");
        assert!(link.right() <= action.left(), "no overlap");
        // The description gave way: the row is taller than one line of text.
        assert!(row.height() > 2.0 * PADDING + CONTROL_HEIGHT, "{row:?}");
    }
}
