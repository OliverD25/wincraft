//! One Quick access card: the picture box, the app icon, the title and app
//! line, and the keycap under it; or, when the screen is short, one line
//! with the key, the icon and the title.

use egui::{pos2, vec2, Align2, Painter, Rect, Stroke, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::icons::{self, Icon};

use super::super::matching::{SlotView, State};
use super::fit::{Shape, CAP, CAP_GAP, CARD_PAD, ICON, LINE, TEXT_GAP};
use super::{app_icon, name_card, ListUi, NOT_OPEN};

/// The light outline of a card's picture box, when no live picture fills it.
fn frame_box(painter: &Painter, picture: Rect, tokens: &Tokens) {
    painter.rect_stroke(
        picture,
        4,
        Stroke::new(1.0, theme::with_alpha(tokens.text_primary, 0.08)),
        StrokeKind::Inside,
    );
}

/// A card that is not open names its window in the quieter colour.
pub(super) fn title_colour(state: State, tokens: &Tokens) -> egui::Color32 {
    if state == State::NotOpen {
        tokens.text_secondary
    } else {
        tokens.text_primary
    }
}

/// How one card is drawn.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) selected: bool,
    pub(super) hovered: bool,
    /// Whether its live picture may show.
    pub(super) live: bool,
    /// How much of the card shows, for one that fades out.
    pub(super) alpha: f32,
    pub(super) shape: Shape,
}

/// The line under the title: the app, and where the window is or why it
/// is not open.
pub(super) fn second_line(card: &SlotView) -> String {
    match card.state {
        State::NotOpen => format!("{} \u{b7} {}", card.app_name, card.closed_note()),
        _ if card.place.is_empty() => card.app_name.clone(),
        _ => format!("{} \u{b7} {}", card.app_name, card.place),
    }
}

/// The hover tip of a card whose title is cut or that has one line: the
/// whole title and the line under it.
pub(super) fn tooltip(card: &SlotView) -> String {
    format!("{}\n{}", card.title_line(), second_line(card))
}

/// Draws the card; returns whether its title had to be cut.
pub(super) fn draw_card(
    ui: &Ui,
    painter: &Painter,
    rect: Rect,
    card: &SlotView,
    look: Look,
    state: &mut ListUi,
) -> bool {
    let tokens = Tokens::get(ui.ctx());
    let Look {
        selected, hovered, ..
    } = look;
    let (fill, edge) = if selected {
        (theme::with_alpha(tokens.accent, 0.10), tokens.accent)
    } else if hovered {
        (tokens.hover_bg, theme::with_alpha(tokens.text_primary, 0.0))
    } else {
        (
            theme::with_alpha(tokens.text_primary, 0.04),
            theme::with_alpha(tokens.text_primary, 0.0),
        )
    };
    painter.rect(rect, 6, fill, Stroke::new(1.5, edge), StrokeKind::Inside);
    if look.shape.one_line() {
        return one_line(ui, painter, rect, card, look, state);
    }
    let inner = rect.shrink(CARD_PAD);
    let picture = Rect::from_min_size(inner.min, vec2(inner.width(), look.shape.picture_h));
    let pixels_per_point = ui.ctx().pixels_per_point();
    match (card.state, card.hwnd) {
        (State::Open | State::InFront, Some(hwnd)) => {
            let scale = state.picture_scale;
            let shown = look.live.then(|| {
                state
                    .pictures
                    .show_faded(hwnd, picture, pixels_per_point, scale, look.alpha)
            });
            match shown.flatten() {
                // A frame that hugs the picture, so its width shows.
                Some(shown) => {
                    painter.rect_filled(shown.expand(1.0), 3, tokens.panel_bg);
                    painter.rect_stroke(
                        shown.expand(1.0),
                        3,
                        Stroke::new(1.0, theme::with_alpha(tokens.text_primary, 0.12)),
                        StrokeKind::Outside,
                    );
                }
                None => {
                    painter.rect_filled(picture, 4, tokens.panel_bg);
                    name_card(painter, picture, card.title_line(), &tokens, 1.0);
                    frame_box(painter, picture, &tokens);
                }
            }
        }
        _ => {
            painter.rect_filled(picture, 4, theme::with_alpha(tokens.panel_bg, NOT_OPEN));
            let side = (picture.height() - 8.0).clamp(16.0, 32.0);
            let _ = app_icon(
                ui,
                painter,
                state,
                card,
                Rect::from_center_size(picture.center(), vec2(side, side)),
                NOT_OPEN,
            );
            frame_box(painter, picture, &tokens);
        }
    }
    let title_y = picture.bottom() + TEXT_GAP + LINE / 2.0;
    let grip = if selected || hovered { ICON } else { 0.0 };
    if grip > 0.0 {
        // A card can be dragged to another place.
        icons::paint(
            painter,
            Rect::from_center_size(pos2(inner.right() - ICON / 2.0, title_y), vec2(ICON, ICON)),
            Icon::Grip,
            tokens.text_secondary,
        );
    }
    let icon = Rect::from_center_size(
        pos2(inner.left() + 1.0 + ICON / 2.0, title_y),
        vec2(ICON, ICON),
    );
    card_icon(ui, painter, state, card, icon, &tokens);
    let text_left = icon.right() + 6.0;
    let width = inner.right() - text_left;
    let title = super::clip_text(
        painter,
        card.title_line(),
        theme::regular(12.0),
        width - grip,
    );
    let cut = title != card.title_line();
    painter.text(
        pos2(text_left, title_y),
        Align2::LEFT_CENTER,
        title,
        theme::regular(12.0),
        title_colour(card.state, &tokens),
    );
    let second = super::clip_text(painter, &second_line(card), theme::regular(12.0), width);
    painter.text(
        pos2(text_left, title_y + LINE),
        Align2::LEFT_CENTER,
        second,
        theme::regular(12.0),
        tokens.text_secondary,
    );
    let cap = Rect::from_center_size(
        pos2(rect.center().x, rect.bottom() + CAP_GAP + CAP / 2.0),
        vec2(CAP, CAP),
    );
    keycap(painter, cap, card.key, selected, &tokens);
    cut
}

/// A card with no picture (design "When it is very full"): the key box,
/// the app icon and the title on one line.
fn one_line(
    ui: &Ui,
    painter: &Painter,
    rect: Rect,
    card: &SlotView,
    look: Look,
    state: &mut ListUi,
) -> bool {
    let tokens = Tokens::get(ui.ctx());
    let middle = rect.center().y;
    let cap = Rect::from_center_size(pos2(rect.left() + 6.0 + CAP / 2.0, middle), vec2(CAP, CAP));
    keycap(painter, cap, card.key, look.selected, &tokens);
    let icon = Rect::from_center_size(
        pos2(cap.right() + 6.0 + ICON / 2.0, middle),
        vec2(ICON, ICON),
    );
    card_icon(ui, painter, state, card, icon, &tokens);
    let text_left = icon.right() + 6.0;
    let title = super::clip_text(
        painter,
        card.title_line(),
        theme::regular(12.0),
        rect.right() - 6.0 - text_left,
    );
    let cut = title != card.title_line();
    painter.text(
        pos2(text_left, middle),
        Align2::LEFT_CENTER,
        title,
        theme::regular(12.0),
        title_colour(card.state, &tokens),
    );
    cut
}

/// The app's icon, else its first letter, faded for a window not open.
fn card_icon(
    ui: &Ui,
    painter: &Painter,
    state: &mut ListUi,
    card: &SlotView,
    rect: Rect,
    tokens: &Tokens,
) {
    let alpha = icon_alpha(card.state);
    if !app_icon(ui, painter, state, card, rect, alpha) {
        letter_icon(painter, rect, &card.app_name, tokens, alpha);
    }
}

/// The key that reaches the card, in a small keycap; the picked card's is
/// in the accent colour.
fn keycap(painter: &Painter, cap: Rect, key: char, selected: bool, tokens: &Tokens) {
    let (cap_edge, cap_text) = if selected {
        (tokens.accent, tokens.accent)
    } else {
        (
            theme::with_alpha(tokens.text_primary, 0.2),
            tokens.text_primary,
        )
    };
    painter.rect(
        cap,
        4,
        theme::with_alpha(tokens.text_primary, 0.05),
        Stroke::new(1.0, cap_edge),
        StrokeKind::Inside,
    );
    painter.hline(
        cap.x_range().shrink(2.0),
        cap.bottom() - 1.0,
        Stroke::new(2.0, cap_edge),
    );
    painter.text(
        cap.center() - vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        key.to_string(),
        theme::semibold(12.0),
        cap_text,
    );
}

/// A closed window's icon is faded like the rest of its card.
pub(super) fn icon_alpha(state: State) -> f32 {
    match state {
        State::Open | State::InFront => 1.0,
        _ => NOT_OPEN,
    }
}

/// The first letter of the app, for an app whose exe gave no icon.
pub(super) fn first_letter(app: &str) -> String {
    app.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".to_owned())
}

fn letter_icon(painter: &Painter, rect: Rect, app: &str, tokens: &Tokens, alpha: f32) {
    painter.rect_filled(
        rect,
        4,
        theme::with_alpha(tokens.text_primary, 0.10 * alpha),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        first_letter(app),
        theme::semibold(12.0),
        tokens.text_secondary.gamma_multiply(alpha),
    );
}
