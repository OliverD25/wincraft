//! The hover panel (design section 8): resting the mouse on a chat shows
//! its full name, status and time, its project and branch, how full its
//! context is (design section 15), its share of the tokens while the
//! token mark is on ("12% of the last 7 days", design section 16), the full
//! question or last result, the user's note on the chat after the project
//! line (design section 17), and "No open window" when a click would do
//! nothing. Painted on the tooltip layer, inside Fleet's window.

use std::sync::Arc;

use egui::epaint::Shadow;
use egui::{pos2, vec2, Color32, Galley, Painter, Rect, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::context;
use super::icons::draw as icon_draw;
use super::icons::Slot;
use super::labels::{status_words, time_label, NO_WINDOW};
use super::marks;
use super::model::{group_name, Chat, NO_PROJECT};
use super::rows::Look;
use super::MarkStyle;

/// The mouse rests this long before the panel shows, in seconds.
pub const DELAY: f32 = 0.5;
const WIDTH: f32 = 300.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 10.0;
const RADIUS: u8 = 8;
/// From the row: the panel's left edge in, and its gap below.
const IN_FROM_LEFT: f32 = 60.0;
const BELOW: f32 = 6.0;
/// The panel keeps this far from the window's edges.
const MARGIN: f32 = 6.0;
const HEAD_SIZE: f32 = 12.0;
const BODY_SIZE: f32 = 13.0;
const BODY_LINE: f32 = 13.0 * 1.45;
const GAP: f32 = 6.0;
/// The note's tint: its padding, and where its text starts.
const NOTE_PAD_X: f32 = 6.0;
const NOTE_PAD_Y: f32 = 3.0;
const NOTE_INSET: f32 = NOTE_PAD_X + super::note::ICON + 5.0 + NOTE_PAD_X;

/// The panel's first line: "WinCraft design · asks you · 4 min".
pub fn head_line(chat: &Chat, now: u64) -> String {
    let status = match (chat.mark, &chat.job_on) {
        (super::model::Mark::ServerJob(_), Some(on)) => format!("job on {on}"),
        _ => status_words(chat.mark).to_string(),
    };
    format!(
        "{} \u{b7} {status} \u{b7} {}",
        chat.title,
        time_label(chat.since, now)
    )
}

/// The project, the server and the branch, as far as they are known.
pub fn place_line(chat: &Chat) -> String {
    if let Some(place) = &chat.terminal {
        let line = if chat.only_a_window() || chat.parent.is_some() {
            format!("Fork in a terminal \u{b7} {place}")
        } else {
            format!("In a terminal \u{b7} {place}")
        };
        return match &chat.branch {
            Some(branch) => format!("{line} \u{b7} {branch}"),
            None => line,
        };
    }
    let project = chat
        .folder
        .as_deref()
        .map_or_else(|| NO_PROJECT.to_string(), group_name);
    let parts = [Some(&project), chat.server.as_ref(), chat.branch.as_ref()];
    let parts: Vec<&str> = parts.into_iter().flatten().map(String::as_str).collect();
    parts.join(" \u{b7} ")
}

/// The project line, with "Always kept · archived in the Claude app"
/// under it for a kept chat the app archived (or no longer has).
pub fn with_away(place: String, chat: &Chat) -> String {
    match chat.away {
        Some(away) => format!("{place}\n{}", super::keep::hover_line(away)),
        None => place,
    }
}

fn wrapped(painter: &Painter, words: &str, size: f32, colour: Color32, width: f32) -> Arc<Galley> {
    let line = (size == BODY_SIZE).then_some(BODY_LINE);
    let mut job = text::job(words, theme::regular(size), colour, line);
    job.wrap.max_width = width.max(0.0);
    painter.layout_job(job)
}

/// The panel's laid-out text, ready to paint.
pub struct Panel {
    head: Arc<Galley>,
    place: Arc<Galley>,
    note: Option<Arc<Galley>>,
    context: Arc<Galley>,
    token: Option<Arc<Galley>>,
    body: Option<Arc<Galley>>,
    no_window: Option<Arc<Galley>>,
    /// That the user hid it, and how it comes back; on a folded chat what
    /// goes on in its sub-sessions.
    hidden: Option<Arc<Galley>>,
    /// The chat's emoji before the name (mini mode).
    icon: Slot,
    pub size: egui::Vec2,
}

impl Panel {
    /// The panel with one more line at its end.
    pub fn with_hidden(mut self, painter: &Painter, words: &str, tokens: &Tokens) -> Panel {
        let width = self.size.x - 2.0 * PAD_X;
        let words = wrapped(painter, words, HEAD_SIZE, tokens.text_primary, width);
        self.size.y += GAP + words.size().y;
        self.hidden = Some(words);
        self
    }

    /// The panel with the chat's emoji before the name, as mini mode's
    /// panel shows it; the first line is laid out again, narrower.
    pub fn with_icon(mut self, painter: &Painter, icon: &Slot) -> Panel {
        if icon.emoji().is_none() {
            return self;
        }
        let mut job = (*self.head.job).clone();
        job.wrap.max_width -= icon_draw::EM + GAP;
        let before = self.head.size().y.max(marks::SIZE);
        self.head = painter.layout_job(job);
        self.size.y += self.head.size().y.max(marks::SIZE) - before;
        self.icon = icon.clone();
        self
    }
}

/// Lays the panel out at `width`, with the chat's note when it has one.
pub fn layout(
    painter: &Painter,
    chat: &Chat,
    look: &Look,
    width: f32,
    note: Option<&str>,
) -> Panel {
    let tokens: &Tokens = look.tokens;
    let inner = width - 2.0 * PAD_X;
    let head = wrapped(
        painter,
        &head_line(chat, look.now),
        HEAD_SIZE,
        tokens.text_secondary,
        inner - marks::SIZE - GAP,
    );
    let place = wrapped(
        painter,
        &with_away(place_line(chat), chat),
        HEAD_SIZE,
        tokens.text_secondary,
        inner,
    );
    let note = note.map(|words| {
        wrapped(
            painter,
            words,
            HEAD_SIZE,
            tokens.text_primary,
            inner - NOTE_INSET,
        )
    });
    let context = wrapped(
        painter,
        &context::hover_text(chat.context),
        HEAD_SIZE,
        tokens.text_secondary,
        inner - context::SIZE - GAP,
    );
    let token = super::token_mark::tip_line(look, &chat.id)
        .map(|words| wrapped(painter, &words, HEAD_SIZE, tokens.text_secondary, inner));
    let body = chat
        .full
        .as_deref()
        .map(|words| wrapped(painter, words, BODY_SIZE, tokens.text_primary, inner));
    let no_window = chat
        .window
        .is_none()
        .then(|| wrapped(painter, NO_WINDOW, HEAD_SIZE, tokens.text_disabled, inner));
    let mut height = PAD_Y * 2.0 + head.size().y.max(marks::SIZE) + GAP + place.size().y;
    if let Some(note) = &note {
        height += GAP + note.size().y + 2.0 * NOTE_PAD_Y;
    }
    height += GAP + context.size().y.max(context::SIZE);
    for part in token.iter().chain(body.iter()).chain(no_window.iter()) {
        height += GAP + part.size().y;
    }
    Panel {
        head,
        place,
        note,
        context,
        token,
        body,
        no_window,
        hidden: None,
        icon: Slot::Off,
        size: vec2(width, height),
    }
}

/// Paints the panel for `chat`, hovered in `row`, inside `area` (the list):
/// with its note, and with the words on a hidden one.
pub fn show(
    ui: &Ui,
    row: Rect,
    area: Rect,
    chat: &Chat,
    look: &Look,
    (note, hidden): (Option<&str>, Option<&str>),
) {
    let painter = super::scale::over(ui, "fleet-hover");
    let width = WIDTH.min(area.width() - 2.0 * MARGIN).max(80.0);
    let mut panel = layout(&painter, chat, look, width, note);
    if let Some(words) = hidden {
        panel = panel.with_hidden(&painter, words, look.tokens);
    }
    let height = panel.size.y;
    let left = (row.left() + IN_FROM_LEFT)
        .min(area.right() - MARGIN - width)
        .max(area.left() + MARGIN);
    let mut top = row.bottom() + BELOW;
    if top + height > area.bottom() - MARGIN {
        top = (row.top() - BELOW - height).max(area.top() + MARGIN);
    }
    let rect = Rect::from_min_size(pos2(left, top), vec2(width, height));
    if look.tokens.shadows {
        let shadow = Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: look.tokens.palette_shadow,
        };
        painter.add(shadow.as_shape(rect, RADIUS));
    }
    paint(&painter, rect, RADIUS, panel, chat, look);
}

/// The panel's width when it has a window of its own (mini mode).
pub const OWN_WIDTH: f32 = WIDTH;

/// Paints a laid-out panel in `rect`.
pub fn paint(painter: &Painter, rect: Rect, radius: u8, panel: Panel, chat: &Chat, look: &Look) {
    let tokens: &Tokens = look.tokens;
    let Panel {
        head,
        place,
        note,
        context,
        token,
        body,
        no_window,
        hidden,
        icon,
        ..
    } = panel;
    painter.rect(
        rect,
        radius,
        tokens.elevated_bg,
        Stroke::new(1.0, tokens.border),
        egui::StrokeKind::Inside,
    );
    let x = rect.left() + PAD_X;
    let mut y = rect.top() + PAD_Y;
    marks::paint(
        painter,
        pos2(x, y),
        chat.mark,
        MarkStyle::Shapes,
        tokens,
        look.clock,
    );
    let head_height = head.size().y.max(marks::SIZE);
    let mut head_x = x + marks::SIZE + GAP;
    if icon.emoji().is_some() {
        let middle = y + marks::SIZE / 2.0;
        icon_draw::at(
            painter,
            pos2(head_x, middle - icon_draw::EM / 2.0),
            &icon,
            tokens,
        );
        head_x += icon_draw::EM + GAP;
    }
    painter.galley(pos2(head_x, y), head, Color32::PLACEHOLDER);
    y += head_height + GAP;
    let place_height = place.size().y;
    painter.galley(pos2(x, y), place, Color32::PLACEHOLDER);
    y += place_height + GAP;
    if let Some(note) = note {
        let tint = Rect::from_min_size(
            pos2(x, y),
            vec2(rect.width() - 2.0 * PAD_X, note.size().y + 2.0 * NOTE_PAD_Y),
        );
        painter.rect_filled(tint, 4.0, tokens.accent.gamma_multiply(0.14));
        super::note::icon(
            painter,
            pos2(
                x + NOTE_PAD_X,
                y + NOTE_PAD_Y + super::note::ICON / 2.0 + 1.0,
            ),
            tokens.accent,
        );
        let note_height = note.size().y;
        painter.galley(
            pos2(x + NOTE_INSET - NOTE_PAD_X, y + NOTE_PAD_Y),
            note,
            Color32::PLACEHOLDER,
        );
        y += note_height + 2.0 * NOTE_PAD_Y + GAP;
    }
    let context_height = context.size().y.max(context::SIZE);
    let ring = Rect::from_min_size(
        pos2(x, y + (context_height - context::SIZE) / 2.0),
        vec2(context::SIZE, context::SIZE),
    );
    context::paint(painter, ring, chat.context, tokens);
    painter.galley(
        pos2(x + context::SIZE + GAP, y),
        context,
        Color32::PLACEHOLDER,
    );
    y += context_height;
    for part in token.into_iter().chain(body).chain(no_window).chain(hidden) {
        y += GAP;
        let part_height = part.size().y;
        painter.galley(pos2(x, y), part, Color32::PLACEHOLDER);
        y += part_height;
    }
}
