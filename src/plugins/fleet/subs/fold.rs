//! The arrow that folds the sub-sessions of a chat, and the key Space: in the
//! list before the chat's name, and at the right at the start of the line
//! above them. Each side folds on its own (`deck_engine::list::folded`). Only
//! the user folds, and a folded chat still says what goes on inside.

use egui::{pos2, Color32, CursorIcon, Key, Painter, Rect, Response, Rgba, Sense, Ui};

use deck_engine::list::folded::{Folds, Inside};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::inbox::icons::REPLIES;
use super::super::marks;
use super::super::model::{ChatLine, Line, Mark};
use super::super::news::Tab;
use super::super::page;
use super::super::rows::{self, chevron, put, Look, CHEVRON};
use super::super::scale::Tips;
use super::super::window::{DeckUi, Pick};
use super::lay::PAD;
use super::view::Side;
use super::{has_keys, main_of, picked_id, words};

const SMALL: f32 = 12.0;
/// The words at the right can be clicked up to here after their end.
const AFTER: f32 = 6.0;
/// What small letters need to be read.
const READABLE: f32 = 4.5;

pub(in crate::plugins::fleet) fn is_folded(state: &DeckUi, side: Side, main: &str) -> bool {
    let folds = Folds::of(&state.saved, main);
    match side {
        Side::List => folds.list,
        Side::Right => folds.right,
    }
}

/// Folds or unfolds the sub-sessions of this main chat on one side.
pub(in crate::plugins::fleet) fn set(state: &mut DeckUi, side: Side, main: &str, folded: bool) {
    let mut folds = Folds::of(&state.saved, main);
    match side {
        Side::List => folds.list = folded,
        Side::Right => folds.right = folded,
    }
    folds.save(&mut state.saved, main);
    // The line "2 hidden by you" goes with the others. A picked sub-session
    // stays picked: its chat is marked for it.
    let hidden_line = Pick::HiddenSubs(main.to_string());
    if side == Side::List && folded && state.selected.as_ref() == Some(&hidden_line) {
        state.selected = Some(Pick::Chat(main.to_string()));
    }
}

/// Space, when no text field has it. A key held down counts once.
pub(super) fn pressed(ui: &Ui) -> bool {
    !ui.ctx().text_edit_focused()
        && ui.input(|i| {
            i.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key: Key::Space, pressed: true, repeat: false, modifiers, .. }
                    if modifiers.is_none())
            })
        })
}

/// Space in the list, on a chat with sub-sessions or on one of them. False
/// where there is nothing to fold. `mini`: the list is the column of marks.
pub(in crate::plugins::fleet) fn by_key(
    ui: &Ui,
    state: &mut DeckUi,
    lines: &[Line],
    mini: bool,
) -> bool {
    // A button that Tab went to has the Space, and an option of an answer
    // card is ticked with it.
    let taken = state.answer_focus.is_some() || ui.memory(|memory| memory.focused().is_some());
    if taken || !pressed(ui) {
        return false;
    }
    let Some(id) = picked_id(state) else {
        return false;
    };
    let main = main_of(state, id).unwrap_or(id).to_string();
    let row = lines.iter().find_map(|line| match line {
        Line::Chat(row) if row.depth == 0 && row.subs.count > 0 && row.chat.id == *main => {
            Some(row)
        }
        _ => None,
    });
    let Some(row) = row else {
        return false;
    };
    // Unfolded, a stand-in has no mark in the column.
    let inside = row.subs.folded.as_ref().and_then(|subs| subs.first());
    let first = inside.filter(|_| mini && row.stand_in && id == main);
    let first = first.map(|sub| Pick::Chat(sub.id.clone()));
    let folded = !is_folded(state, Side::List, &main);
    set(state, Side::List, &main, folded);
    if folded {
        state.selected = Some(Pick::Chat(main));
    } else if first.is_some() {
        state.selected = first;
    }
    state.scroll_to_selected = true;
    true
}

/// Whether the menu of the row folds (false) or unfolds (true). None for a
/// chat with no sub-sessions, and in a search, which folds nothing.
pub(in crate::plugins::fleet) fn for_menu(line: &ChatLine, look: &Look) -> Option<bool> {
    rows::has_arrow(line, look).then_some(line.subs.folded.is_some())
}

/// The arrow of a chat's row, which `rows::chat` painted: what a click does.
/// It takes a drag too, so none of the row begins on it. The arrow, so that a
/// right-click on it opens the menu of the row.
pub(in crate::plugins::fleet) fn in_row(
    ui: &Ui,
    painter: &Painter,
    row: Rect,
    line: &ChatLine,
    look: &Look,
    state: &mut DeckUi,
) -> Option<Response> {
    let folded = for_menu(line, look)?;
    let main = line.chat.id.key();
    let id = ui.id().with(("fleet-fold-subs", main));
    let arrow = ui
        .interact(rows::arrow_hit(row, line), id, Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    if arrow.hovered() {
        let at = rows::arrow_at(row, line);
        chevron(painter, at, folded, look.tokens.text_primary);
    }
    if arrow.clicked() {
        set(state, Side::List, main, !folded);
    }
    tip(arrow.clone(), line.subs.count, line.subs.inside, folded);
    Some(arrow)
}

fn tip(response: Response, count: usize, inside: Inside, folded: bool) {
    let does = if folded {
        words::UNFOLD_TIP
    } else {
        words::FOLD_TIP
    };
    response.tip(match words::inside(inside) {
        Some(inside) if folded => format!("{does}\n{}: {inside}", words::folded(count)),
        _ => does.to_string(),
    });
}

/// At the right: the arrow and, while there is such a line, the words
/// "Sub-sessions 3" after it. `head` is that line, or the first line of
/// buttons.
pub(super) fn at_right(
    ui: &Ui,
    head: Rect,
    (main, count, inside): (&str, usize, Inside),
    as_line: bool,
    look: &Look,
    state: &mut DeckUi,
) {
    let folded = is_folded(state, Side::Right, main);
    let painter = ui.painter().with_clip_rect(head);
    let words = as_line.then(|| {
        let grey = look.tokens.text_secondary;
        let number = folded.then_some(inside);
        let number = number.and_then(|inside| colour(inside, look.tokens));
        let mut job = text::job(words::HEADING, theme::regular(SMALL), grey, None);
        let count = text::job(
            &format!(" {count}"),
            theme::regular(SMALL),
            number.unwrap_or(grey),
            None,
        );
        for section in count.sections {
            job.append(&count.text, 0.0, section.format);
        }
        painter.layout_job(job)
    });
    let wide = words
        .as_ref()
        .map_or(0.0, |words| words.size().x.ceil() + AFTER);
    let hit = head.with_max_x(head.left() + PAD + wide);
    let id = ui.id().with(("fleet-fold-subs-right", main));
    let response = ui
        .interact(hit, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let arrow = match response.hovered() {
        true => look.tokens.text_primary,
        false => look.tokens.text_secondary,
    };
    let middle = head.center().y;
    let at = pos2(head.left() + (PAD - CHEVRON) / 2.0, middle - CHEVRON / 2.0);
    chevron(&painter, at, folded, arrow);
    if let Some(words) = words {
        put(&painter, head.left() + PAD, middle, words);
    }
    if response.clicked() {
        if has_keys(state) {
            page::keys::go(ui, state, false);
        }
        set(state, Side::Right, main, !folded);
    }
    tip(response, count, inside, folded);
}

/// Space at the right: folded there, and the keyboard goes back to the chat
/// in the list.
pub(super) fn by_key_at_right(ui: &Ui, state: &mut DeckUi, main: &str) {
    set(state, Side::Right, main, true);
    super::leave(ui, state);
}

/// The line on the hover panel of a folded chat in the list.
pub(in crate::plugins::fleet) fn on_panel(state: &DeckUi, id: &str) -> Option<String> {
    if state.news.tab != Tab::Chats || state.find.active() {
        return None;
    }
    state.cache.lines.iter().find_map(|line| match line {
        Line::Chat(row) if row.chat.id == *id => words::below(row),
        _ => None,
    })
}

/// The colour that tells of something inside: that of the mark Asks you, or
/// the blue that says new reply on the tray icon. None for neither.
pub(in crate::plugins::fleet) fn colour(inside: Inside, tokens: &Tokens) -> Option<Color32> {
    if inside.waits() {
        Some(readable(marks::colour(Mark::AsksYou, tokens), tokens))
    } else {
        let [red, green, blue] = REPLIES;
        let blue = Color32::from_rgb(red, green, blue);
        (inside.new > 0).then(|| readable(blue, tokens))
    }
}

/// The colour, darker or lighter as far as a small number needs on a row that
/// is picked or under the mouse.
fn readable(colour: Color32, tokens: &Tokens) -> Color32 {
    let row = tokens.window_bg;
    let grounds = [
        row,
        row.blend(tokens.hover_bg),
        row.blend(tokens.selection_bg),
    ];
    let reads = |colour: Color32| {
        let least = grounds.iter().map(|ground| contrast(colour, *ground));
        least.fold(f32::MAX, f32::min) >= READABLE
    };
    let steps = (0..=10).map(|step| theme::mix(colour, tokens.text_primary, step as f32 / 10.0));
    let mut steps = steps.skip_while(|colour| !reads(*colour));
    steps.next().unwrap_or(tokens.text_primary)
}

fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |colour: Color32| {
        let [red, green, blue, _] = Rgba::from(colour).to_array();
        0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}
