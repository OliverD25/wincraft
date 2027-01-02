//! The search drawn: the magnifier at the right of the tabs, the box
//! under them, the marked letters, and the lines shown when nothing
//! matches. Sizes are the design page's (section 19): a 26 × 24 icon, a
//! 30 px box with 6 px above, 4 px below and 8 px at each side.

use egui::text::LayoutJob;
use egui::{
    pos2, vec2, Color32, CursorIcon, FontId, Key, Modifiers, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui,
};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::enter::{self, Enter};
use super::super::model::Line;
use super::super::open_app::open_chat;
use super::super::parts;
use super::super::projects;
use super::super::scale::Tips;
use super::super::window::{DeckUi, Pick};
use super::{count_text, matches, no_match_line, ranges, CLEAR_TIP, ESC_CLEARS, KEEP_KEYS};
use super::{NOT_SEARCHED, PLACEHOLDER, TIP};

const ICON: egui::Vec2 = egui::Vec2::new(26.0, 24.0);
const ICON_RIGHT: f32 = 6.0;
/// What the icon takes of the tab strip.
pub const ICON_ROOM: f32 = ICON.x + ICON_RIGHT;
const LOUPE: f32 = 14.0;
const ABOVE: f32 = 6.0;
const BOX: f32 = 30.0;
const BELOW: f32 = 4.0;
const SIDE: f32 = 8.0;
const PAD: f32 = 8.0;
const GAP: f32 = 7.0;
const CROSS: f32 = 12.0;
const SIZE: f32 = 13.0;
const SMALL: f32 = 12.0;
/// The amber behind the icon while the box is open.
const LIT: f32 = 0.18;
/// The amber behind a marked letter.
const MARK: f32 = 0.32;
const NONE_TOP: f32 = 22.0;
const NONE_LINE: f32 = 18.0;
const NONE_GAP: f32 = 4.0;

/// The height the open box takes under the tabs.
pub const ROOM: f32 = ABOVE + BOX + BELOW;

/// The text laid out with the letters that match `needle` on amber.
pub fn marked(
    words: &str,
    font: FontId,
    colour: Color32,
    needle: &str,
    tokens: &Tokens,
) -> LayoutJob {
    let found = ranges(words, needle);
    if found.is_empty() {
        return text::job(words, font, colour, None);
    }
    let plain = text::format(font, colour, None);
    let mut lit = plain.clone();
    lit.background = tokens.accent.gamma_multiply(MARK);
    let mut job = LayoutJob::default();
    let mut at = 0;
    for range in found {
        if range.start > at {
            job.append(&words[at..range.start], 0.0, plain.clone());
        }
        job.append(&words[range.clone()], 0.0, lit.clone());
        at = range.end;
    }
    if at < words.len() {
        job.append(&words[at..], 0.0, plain);
    }
    job
}

/// The magnifier, 14 px, with its middle at `at`.
pub fn loupe(painter: &Painter, at: Pos2, colour: Color32) {
    let scale = LOUPE / 16.0;
    let point = |x: f32, y: f32| pos2(at.x + (x - 8.0) * scale, at.y + (y - 8.0) * scale);
    let stroke = Stroke::new(1.6, colour);
    painter.circle_stroke(point(7.0, 7.0), 4.5 * scale, stroke);
    painter.line_segment([point(10.5, 10.5), point(14.0, 14.0)], stroke);
}

fn cross(painter: &Painter, rect: Rect, colour: Color32) {
    let r = rect.shrink(3.0);
    let stroke = Stroke::new(1.5, colour);
    painter.line_segment([r.left_top(), r.right_bottom()], stroke);
    painter.line_segment([r.right_top(), r.left_bottom()], stroke);
}

/// The magnifier at the right end of the tab strip. A click opens the
/// box, or closes it as Esc does.
pub fn icon(ui: &mut Ui, strip: Rect, state: &mut DeckUi, tokens: &Tokens) {
    let rect = Rect::from_min_size(
        pos2(
            strip.right() - ICON_RIGHT - ICON.x,
            strip.center().y - ICON.y / 2.0,
        ),
        ICON,
    );
    let response = ui
        .interact(rect, ui.id().with("cd-find-icon"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let painter = ui.painter_at(rect);
    if state.find.open {
        painter.rect_filled(rect, 4.0, tokens.accent.gamma_multiply(LIT));
    } else if response.hovered() {
        painter.rect_filled(rect, 4.0, tokens.hover_bg);
    }
    loupe(&painter, rect.center(), tokens.text_secondary);
    let clicked = response.clicked();
    response.tip(TIP);
    if clicked {
        if state.find.open {
            close(state);
        } else {
            state.find.start("", false);
        }
    }
}

/// Esc or the ×: clears and closes the box. The picked chat stays picked.
fn close(state: &mut DeckUi) {
    state.find.back_to_mini = state.find.close();
    state.scroll_to_selected = true;
}

/// The keys of the box, read before its text field so the field never
/// gets them: Up and Down move over the matches, the Enter keys act on the
/// picked chat as in the list (`enter`), Esc clears and closes.
fn box_keys(ui: &Ui, lines: &[Line], state: &mut DeckUi, to_host: &HostChannel) {
    // With the keyboard in the right part its keys are not the box's.
    if state.page.focused {
        return;
    }
    let repeat = enter::repeats(ui);
    let moves = ui.ctx().input_mut(|i| {
        let held = |key| i.consume_key(Modifiers::ALT, key);
        [Key::ArrowUp, Key::ArrowDown].map(held)
    });
    if moves.contains(&true) {
        super::super::group_order::step_found(state, lines, moves[0]);
    }
    let (up, down, entered, esc) = ui.ctx().input_mut(|i| {
        let ctrl_shift = Modifiers::COMMAND.plus(Modifiers::SHIFT);
        // Most keys held first: a pattern also matches with keys it lacks.
        let entered = [
            (ctrl_shift, Enter::InApp),
            (Modifiers::COMMAND, Enter::Open),
            (Modifiers::NONE, Enter::Part),
        ]
        .into_iter()
        .find(|(held, _)| i.consume_key(*held, Key::Enter))
        .map(|(_, asked)| asked);
        (
            i.consume_key(Modifiers::NONE, Key::ArrowUp),
            i.consume_key(Modifiers::NONE, Key::ArrowDown),
            entered,
            i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    if esc {
        close(state);
        return;
    }
    let picks = matches(lines);
    if up || down {
        if let Some(next) = super::super::keys::step(&picks, state.selected.as_ref(), up) {
            state.selected = Some(next);
            state.scroll_to_selected = true;
        }
    }
    let Some(entered) = entered else {
        return;
    };
    let picked = state.selected.clone().filter(|pick| picks.contains(pick));
    if let Some(Pick::Space(key)) = &picked {
        if entered == Enter::InApp {
            return;
        }
        if entered == Enter::Part && !state.find.from_mini && enter::has_room(ui, state) {
            parts::to_part(ui, state, (true, repeat));
            return;
        }
        projects::pressed(state, key, (true, false));
        if state.find.from_mini {
            close(state);
        }
        return;
    }
    let Some(Pick::Chat(id)) = picked else {
        return;
    };
    let line = lines.iter().find_map(|line| match line {
        Line::Chat(chat) if chat.chat.id == id => Some(chat),
        _ => None,
    });
    if let Some(line) = line {
        match entered {
            Enter::Part if enter::has_part(ui, state, &id, state.find.from_mini) => {
                // The key is taken already, so `to_part` cannot see it.
                parts::to_part(ui, state, (true, repeat));
                return;
            }
            Enter::InApp => enter::show_in_app(state, &id),
            _ => open_chat(
                line.chat.window.map(isize::from),
                &line.chat.id,
                &line.chat.title,
                to_host,
            ),
        }
        if state.find.from_mini {
            close(state);
        }
    }
}

/// The open box in the room under the tabs (`ROOM` high).
pub fn field(ui: &mut Ui, room: Rect, lines: &[Line], state: &mut DeckUi, to_host: &HostChannel) {
    let tokens = Tokens::get(ui.ctx());
    let busy =
        state.renaming.is_some() || state.noting.is_some() || egui::Popup::is_any_open(ui.ctx());
    if !busy {
        box_keys(ui, lines, state, to_host);
    }
    if !state.find.open {
        return;
    }
    let rect = Rect::from_min_max(
        pos2(room.left() + SIDE, room.top() + ABOVE),
        pos2(room.right() - SIDE, room.top() + ABOVE + BOX),
    );
    let painter = ui.painter_at(rect.expand(1.0));
    painter.rect_filled(rect, 4.0, tokens.panel_bg);
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, tokens.border),
        StrokeKind::Inside,
    );
    let middle = rect.center().y;
    loupe(
        &painter,
        pos2(rect.left() + PAD + LOUPE / 2.0, middle),
        tokens.text_secondary,
    );
    let mut right = rect.right() - PAD;
    let empty = state.find.text.trim().is_empty();
    if !empty {
        let at = Rect::from_center_size(pos2(right - CROSS / 2.0, middle), vec2(CROSS, CROSS));
        let response = ui
            .interact(
                at.expand(3.0),
                ui.id().with("cd-find-clear"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        cross(&painter, at, tokens.text_secondary);
        let clicked = response.clicked();
        response.tip(CLEAR_TIP);
        if clicked {
            close(state);
            return;
        }
        right -= CROSS + GAP;
    }
    let hint = if empty {
        KEEP_KEYS.to_string()
    } else {
        let (matched, total) = state.find.counts();
        count_text(matched, total)
    };
    let hint = painter.layout_job(text::job(
        &hint,
        theme::regular(SMALL),
        tokens.text_secondary,
        None,
    ));
    right -= hint.size().x;
    painter.galley(
        pos2(right, middle - hint.size().y / 2.0),
        hint,
        Color32::PLACEHOLDER,
    );
    let left = rect.left() + PAD + LOUPE + GAP;
    let boxed = Rect::from_min_max(pos2(left, rect.top()), pos2(right - GAP, rect.bottom()));
    let placeholder = egui::RichText::new(PLACEHOLDER)
        .font(theme::regular(SIZE))
        .color(tokens.text_disabled);
    let edit = egui::TextEdit::singleline(&mut state.find.text)
        .id_salt("cd-find-text")
        .font(theme::regular(SIZE))
        .text_color(tokens.text_primary)
        .hint_text(placeholder)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .vertical_align(egui::Align::Center)
        .desired_width(boxed.width().max(0.0));
    let response = ui.put(boxed, edit);
    // With the keyboard in the right part its keys must not come here.
    if !busy && !state.page.focused && !response.has_focus() {
        response.request_focus();
    }
    let focus = std::mem::take(&mut state.find.focus);
    let select_all = std::mem::take(&mut state.find.select_all);
    if focus || select_all {
        if let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), response.id) {
            let end = egui::text::CCursor::new(state.find.text.chars().count());
            let start = if select_all {
                egui::text::CCursor::new(0)
            } else {
                end
            };
            edit.cursor
                .set_char_range(Some(egui::text::CCursorRange::two(start, end)));
            edit.store(ui.ctx(), response.id);
        } else {
            // The field has no state before its first frame; try again.
            state.find.focus = focus;
            state.find.select_all = select_all;
        }
    }
    if response.has_focus() {
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
        painter.rect_filled(line, 0.0, tokens.accent);
    }
}

/// The lines shown in place of the list when nothing matches.
pub fn no_match(ui: &mut Ui, text: &str, tokens: &Tokens) {
    let area = ui.max_rect();
    let painter = ui.painter();
    let width = (area.width() - 32.0).max(0.0);
    let line = no_match_line(text);
    let quoted = line.find('\u{201c}').unwrap_or(line.len());
    let mut job = text::job(
        &line[..quoted],
        theme::regular(SIZE),
        tokens.text_secondary,
        None,
    );
    let end = line.rfind('.').unwrap_or(line.len());
    job.append(
        &line[quoted..end],
        0.0,
        text::format(theme::semibold(SIZE), tokens.text_primary, None),
    );
    job.append(
        &line[end..],
        0.0,
        text::format(theme::regular(SIZE), tokens.text_secondary, None),
    );
    let mut y = area.top() + NONE_TOP;
    for (job, step) in [
        (job, NONE_LINE),
        (
            text::job(
                ESC_CLEARS,
                theme::regular(SIZE),
                tokens.text_secondary,
                None,
            ),
            NONE_LINE + NONE_GAP,
        ),
        (
            text::job(
                NOT_SEARCHED,
                theme::regular(SMALL),
                tokens.text_secondary,
                None,
            ),
            NONE_LINE,
        ),
    ] {
        let mut job = job;
        job.halign = egui::Align::Center;
        job.wrap.max_width = width;
        let galley = painter.layout_job(job);
        let height = galley.size().y;
        painter.galley(pos2(area.center().x, y), galley, Color32::PLACEHOLDER);
        y += step.max(height);
    }
}
