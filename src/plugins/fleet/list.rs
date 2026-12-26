//! The list in Fleet's window: each line drawn, what a click, a
//! double-click, a drag or a right-click on it does, the rename field of a
//! group, a chat's note, and the hover panel. Every change goes to the saved arrangement
//! of Fleet's own list; no real chat is ever changed.

mod drag;
pub(super) mod hold;
mod pick;

use std::time::Duration;

use egui::{pos2, vec2, Key, Painter, Rect, Sense, Ui};

use crate::core::theme;
use crate::core::ui_bridge::HostChannel;

use super::drop::{kinds, Placed};
use super::edit;
use super::family;
use super::favorites;
use super::hover;
use super::keep;
use super::menu::{self, Context};
use super::model::{Chat, ChatLine, Fold, GroupLine, Line};
use super::note;
use super::projects;
use super::quick_number;
use super::rows::{self, GroupState, Look};
use super::sections;
use super::sizes;
use super::window::{DeckUi, Pick, Rename};
use drag::dragging;
use pick::{apply, popup, Act};

pub(super) const LIST_TOP_PAD: f32 = 4.0;
pub(super) const LIST_BOTTOM_PAD: f32 = 6.0;
const RENAME_LIMIT: usize = 60;

/// What drawing a line needs besides the line.
struct Draw<'a> {
    painter: &'a Painter,
    look: &'a Look<'a>,
    menu: &'a Context<'a>,
}

/// One frame of the list.
pub(super) fn show(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let waits_tab = state.news.tab == super::news::Tab::Waits;
    // Server chats are not searched.
    let servers = !waits_tab && !state.find.active() && state.servers.is_on();
    let under = if servers { 0.0 } else { LIST_BOTTOM_PAD };
    let shown = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let top = ui.max_rect().top();
            if servers {
                // Their line follows the last one at once.
                ui.spacing_mut().item_spacing.y = 0.0;
            }
            let pads = (LIST_TOP_PAD, under);
            let mut menu_found = rows_of(ui, lines, look, state, to_host, pads).0;
            if waits_tab {
                menu_found |= super::handled_rows::show(ui, look, state, to_host);
            } else if servers || !state.find.active() {
                super::servers::draw::section(ui, look, state);
            }
            // A menu the keys asked for on a line no longer listed is dropped.
            if !menu_found {
                state.menu_for = None;
            }
            top
        });
    hold::put_back(ui, &shown, state);
    sizes::scrolled(ui, shown);
}

/// Draws `lines` below what the list drew so far, with `pads` above and
/// below them. Returns whether the line the keys asked a menu for is among
/// them, and each line's place.
pub(super) fn rows_of(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
    (top_pad, bottom_pad): (f32, f32),
) -> (bool, Vec<Rect>) {
    let kinds = kinds(lines);
    // Waits for you: a flat list that cannot be dragged, with each chat's
    // own group for its menu.
    let waits_tab = state.news.tab == super::news::Tab::Waits;
    let groups: Vec<(String, String)> = state
        .saved
        .groups
        .iter()
        .filter(|group| group.id != projects::GROUP_ID)
        .map(|group| (group.id.clone(), group.name.clone()))
        .collect();
    let width = ui.available_width();
    let noting = state.noting.as_ref().map(|n| n.id.clone());
    let height_of = |at: usize, line: &Line| {
        if rows::beside_cold(lines, at, width) {
            return 0.0;
        }
        rows::height(line, at == 0, look.settings.two_lines())
            + note::extra(line, noting.as_deref())
    };
    let total: f32 = lines
        .iter()
        .enumerate()
        .map(|(at, line)| height_of(at, line))
        .sum::<f32>()
        + top_pad
        + bottom_pad;
    let (area, _) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
    let painter = ui.painter_at(area);
    let mut top = area.top() + top_pad;
    let mut placed = Vec::with_capacity(lines.len());
    let mut rects = Vec::with_capacity(lines.len());
    let mut resting: Option<(Rect, &Chat, Option<&str>)> = None;
    let mut acts: Vec<Act> = Vec::new();
    let mut group: Option<&str> = None;
    let mut family: Option<&str> = None;
    let mut cold = false;
    let mut menu_found = false;
    let mut right_half = Rect::NOTHING;
    for (at, (line, kind)) in lines.iter().zip(&kinds).enumerate() {
        let height = height_of(at, line);
        let whole = Rect::from_min_size(pos2(area.left(), top), vec2(width, height));
        top += height;
        // The two buttons of one line, at its left and at its right.
        let own = rows::body(line, whole);
        let (rect, beside) = match (line, lines.get(at + 1)) {
            (Line::Cold(_), Some(Line::Add(add))) if rows::beside_cold(lines, at + 1, width) => {
                let (cold, add) = sections::halves(&painter, own, add, look.tokens);
                right_half = add;
                (cold, false)
            }
            _ if rows::beside_cold(lines, at, width) => (right_half, true),
            _ => (own, false),
        };
        rects.push(rect);
        placed.push(Placed {
            kind: kind.clone(),
            top: rect.top(),
            bottom: rect.bottom(),
        });
        match line {
            Line::Group(g) => {
                group = Some(&g.key);
                family = None;
                cold = false;
            }
            Line::Cold(_) | Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => {
                group = None;
                family = None;
                cold = matches!(line, Line::Cold(_));
            }
            Line::Chat(c) if c.depth == 0 => family = Some(&c.chat.id),
            Line::Chat(_) | Line::Space(_) | Line::Outside(_) | Line::Sub(_) => {}
        }
        let pick = match line {
            Line::Group(g) => Some(Pick::Group(g.key.clone())),
            Line::Chat(c) => Some(Pick::Chat(c.chat.id.to_string())),
            Line::Space(space) => projects::pick_of(space),
            Line::Sub(_) => family::pick_of(line),
            _ => None,
        };
        menu_found |= pick.is_some() && pick == state.menu_for;
        if let Some(pick) = &pick {
            hold::picked(ui, rect, pick, look.settings.two_lines(), state);
        }
        if let Line::Cold(cold) = line {
            if cold.open {
                let bottom = sections::cold_bottom(lines, at, top, &height_of);
                sections::shelf(&painter, own, bottom, look.tokens);
            }
            if at > 0 {
                sections::group_rule(&painter, own, look.tokens);
            }
        }
        if matches!(line, Line::Forgotten(_)) && at > 0 {
            sections::group_rule(&painter, own, look.tokens);
        }
        if !ui.is_rect_visible(rect) {
            end_hidden_rename(line, state);
            note::end_hidden(line, state);
            continue;
        }
        match line {
            Line::Group(g) => {
                let menu = Context {
                    groups: &groups,
                    can_open: false,
                    colour: &|colour| rows::colour_of(colour, look.tokens),
                };
                let draw = Draw {
                    painter: &painter,
                    look,
                    menu: &menu,
                };
                group_line(ui, &draw, rect, g, state, &mut acts);
                if at > 0 {
                    sections::group_rule(&painter, rect, look.tokens);
                }
            }
            Line::Cold(cold) => sections::cold_line(ui, &painter, rect, cold, look, state),
            Line::Hidden(hidden) => {
                let response = ui.interact(rect, ui.id().with("cd-hidden"), Sense::click());
                rows::hidden(&painter, rect, hidden, look, response.hovered());
                if response.clicked() {
                    state.hidden_open = !state.hidden_open;
                }
            }
            Line::Add(add) if beside => sections::add_beside(ui, &painter, rect, add, look, state),
            Line::Add(add) => sections::add_line(ui, &painter, rect, add, look, state),
            Line::Outside(line) => family::outside(ui, &painter, rect, line, look, state),
            Line::Forgotten(line) => family::forgotten(ui, &painter, rect, line, look, state),
            Line::Sub(sub) => {
                let (response, rests) = family::sub(ui, &painter, rect, sub, look, state);
                let menu = Context {
                    groups: &[],
                    can_open: true,
                    colour: &|colour| rows::colour_of(colour, look.tokens),
                };
                if let Some(pick) = pick {
                    let choice = popup(&response, state, &pick, &family::ITEMS, &menu);
                    choice
                        .iter()
                        .for_each(|choice| family::chosen(state, sub, choice, to_host));
                }
                if rests {
                    resting = Some((rect, &sub.line.chat, None));
                }
            }
            Line::Space(space) => {
                let response = projects::draw::row(ui, &painter, rect, space, look, state);
                let menu = Context {
                    groups: &[],
                    can_open: true,
                    colour: &|colour| rows::colour_of(colour, look.tokens),
                };
                if let Some((response, pick)) = response.zip(pick) {
                    let choice = popup(&response, state, &pick, &projects::ITEMS, &menu);
                    choice
                        .iter()
                        .for_each(|choice| projects::chosen(state, space, choice));
                }
            }
            Line::Chat(c) => {
                let home = waits_tab
                    .then(|| state.waits.groups.get(c.chat.id.key()).cloned())
                    .flatten();
                let group = home.as_deref().or(group);
                // A favorite's "Move to group" leaves out the group it goes
                // back to, as a chat's leaves out the group it is in.
                let back = (c.favorite && group == Some(favorites::GROUP_ID))
                    .then(|| edit::find(&state.saved, &c.chat.id))
                    .flatten()
                    .map(|(g, _)| state.saved.groups[g].id.clone());
                let own = back.as_deref().or(group);
                let others: Vec<(String, String)> = groups
                    .iter()
                    .filter(|(id, _)| Some(id.as_str()) != own)
                    .cloned()
                    .collect();
                let menu = Context {
                    groups: &others,
                    can_open: c.chat.window.is_some(),
                    colour: &|colour| rows::colour_of(colour, look.tokens),
                };
                let row = Row {
                    rect,
                    line: c,
                    group,
                    family: family.filter(|_| !waits_tab),
                    cold,
                };
                let draw = Draw {
                    painter: &painter,
                    look,
                    menu: &menu,
                };
                if chat_line(ui, &draw, &row, state, &mut acts, to_host) {
                    resting = Some((rect, &c.chat, c.note.as_deref()));
                }
            }
        }
    }
    dragging(ui, area, lines, &placed, look, state);
    // The hover panel never covers a menu: with a menu open it stays away.
    let menu_open = state.menu_for.is_some() || egui::Popup::is_any_open(ui.ctx());
    let resting = resting.filter(|_| state.drag.is_none() && !menu_open);
    if let Some((row, chat, words)) = resting.filter(|_| state.noting.is_none()) {
        let still = ui.ctx().input(|i| i.pointer.time_since_last_movement());
        if still >= hover::DELAY {
            hover::show(ui, row, ui.clip_rect(), chat, look, words);
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(hover::DELAY - still));
        }
    }
    for act in acts {
        apply(act, state, to_host);
    }
    (menu_found, rects)
}

fn group_line(
    ui: &mut Ui,
    draw: &Draw,
    rect: Rect,
    line: &GroupLine,
    state: &mut DeckUi,
    acts: &mut Vec<Act>,
) {
    let look = draw.look;
    let pick = Pick::Group(line.key.clone());
    let response = ui.interact(
        rect,
        ui.id().with(("cd-group", &line.key)),
        Sense::click_and_drag(),
    );
    let renaming = state.renaming.as_ref().is_some_and(|r| r.id == line.key);
    let looks = GroupState {
        hovered: response.hovered(),
        selected: state.selected.as_ref() == Some(&pick),
        renaming,
    };
    let room = rows::group(draw.painter, rect, line, look, looks);
    if renaming {
        rename_field(ui, room, state, look);
        return;
    }
    sizes::picked(ui, rect, looks.selected, &mut state.scroll_to_selected);
    if response.clicked() {
        edit::fold_group(&mut state.saved, &line.key);
        state.selected = Some(pick.clone());
    }
    // The Favorites group keeps its name and its place at the top.
    let fixed = line.key == favorites::GROUP_ID;
    let own_name = !fixed && line.key != projects::GROUP_ID;
    if response.double_clicked() && own_name {
        start_rename(state, &line.key, &line.name);
    }
    if response.drag_started_by(egui::PointerButton::Primary) && !fixed {
        state.drag = Some(pick.clone());
    }
    let items = if line.key == favorites::GROUP_ID {
        menu::favorites_items(line.folded)
    } else if line.key == projects::GROUP_ID {
        projects::group_items(line.folded)
    } else {
        menu::group_items(line.folded, line.icon.is_some())
    };
    if let Some(choice) = popup(&response, state, &pick, &items, draw.menu) {
        acts.push(Act {
            choice,
            pick,
            window: None,
            title: line.name.clone(),
            away: None,
            fork: None,
            group: Some(line.key.clone()),
        });
    }
}

pub(super) fn start_rename(state: &mut DeckUi, id: &str, name: &str) {
    state.renaming = Some(Rename {
        id: id.to_string(),
        text: name.to_string(),
        fresh: true,
        focused: false,
    });
}

/// A group being renamed was scrolled out of view: its name is saved and
/// the rename ends, so the list's keys work again.
fn end_hidden_rename(line: &Line, state: &mut DeckUi) {
    let Line::Group(group) = line else {
        return;
    };
    if let Some(rename) = state.renaming.take_if(|r| r.id == group.key) {
        edit::rename(&mut state.saved, &rename.id, &rename.text);
    }
}

/// The name of a group being renamed: Enter or a click elsewhere saves,
/// Esc puts the old name back.
fn rename_field(ui: &mut Ui, room: Rect, state: &mut DeckUi, look: &Look) {
    let Some(rename) = state.renaming.as_mut() else {
        return;
    };
    let edit = egui::TextEdit::singleline(&mut rename.text)
        .id_salt(("cd-rename", rename.id.as_str()))
        .font(theme::semibold(sections::GROUP_NAME))
        .text_color(look.tokens.text_primary)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(4, 0))
        .vertical_align(egui::Align::Center)
        .char_limit(RENAME_LIMIT)
        .desired_width(room.width() - 8.0);
    let response = ui.put(room, edit);
    let has_focus = response.has_focus();
    if !rename.focused && !has_focus {
        response.request_focus();
    }
    if std::mem::take(&mut rename.fresh) {
        if let Some(mut text) = egui::TextEdit::load_state(ui.ctx(), response.id) {
            let end = egui::text::CCursor::new(rename.text.chars().count());
            text.cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    end,
                )));
            text.store(ui.ctx(), response.id);
        }
    }
    let (enter, esc) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
    let was_focused = rename.focused;
    rename.focused |= has_focus;
    if esc {
        state.renaming = None;
        state.renamed = true;
    } else if enter || (was_focused && !has_focus) {
        state.renamed = true;
        let (id, text) = (rename.id.clone(), rename.text.clone());
        edit::rename(&mut state.saved, &id, &text);
        state.renaming = None;
    }
}

/// A chat row and where it is.
struct Row<'a> {
    rect: Rect,
    line: &'a ChatLine,
    /// The group it is in; None under the cold and hidden lines.
    group: Option<&'a str>,
    /// The chat at the top of its family. A drag that starts on a fork
    /// moves this chat with all its forks.
    family: Option<&'a str>,
    /// Under the cold line: no group, but it can still be dragged into one.
    cold: bool,
}

/// One chat row. True when the mouse rests on it, for the hover panel.
fn chat_line(
    ui: &mut Ui,
    draw: &Draw,
    row: &Row,
    state: &mut DeckUi,
    acts: &mut Vec<Act>,
    to_host: &HostChannel,
) -> bool {
    let line = row.line;
    let look = draw.look;
    let pick = Pick::Chat(line.chat.id.to_string());
    let lead = row
        .family
        .filter(|_| (row.group.is_some() || row.cold) && !line.hidden);
    let draggable = lead.is_some();
    let sense = if draggable {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let id = ui.id().with(("cd-chat", &line.chat.id, line.hidden));
    let response = ui.interact(row.rect, id, sense);
    let hovered = response.hovered();
    let selected = state.selected.as_ref() == Some(&pick);
    let mut row_painter = draw.painter.clone();
    if state.drag.as_ref() == Some(&pick) {
        row_painter.multiply_opacity(0.4);
    }
    let room = rows::note_room(row.rect, line, look.settings);
    let noting = state.noting.as_ref().is_some_and(|n| n.id == line.chat.id);
    let without_note;
    let painted = if noting && line.note.is_some() {
        without_note = ChatLine {
            note: None,
            ..line.clone()
        };
        &without_note
    } else {
        line
    };
    let cold_tokens;
    let cold_look;
    let row_look = if row.cold {
        cold_tokens = sections::cold_tokens(look.tokens);
        cold_look = Look {
            tokens: &cold_tokens,
            ..*look
        };
        &cold_look
    } else {
        look
    };
    let quick_box = rows::chat(&row_painter, row.rect, painted, row_look, hovered, selected);
    if noting {
        note::field(ui, room, state, look);
    }
    let chip = line
        .note
        .as_deref()
        .filter(|_| !noting)
        .map(|words| note::hit(draw.painter, room, words, look.tokens, hovered));
    let pointer = response.interact_pointer_pos();
    let on_chip = chip.is_some_and(|chip| pointer.is_some_and(|at| chip.rect.contains(at)));
    let on_cross = chip
        .and_then(|chip| chip.cross)
        .is_some_and(|cross| pointer.is_some_and(|at| cross.contains(at)));
    sizes::picked(ui, row.rect, selected, &mut state.scroll_to_selected);
    if let Some(lead) = lead.filter(|_| response.drag_started_by(egui::PointerButton::Primary)) {
        state.drag = Some(Pick::Chat(lead.to_string()));
        state.selected = Some(pick.clone());
    }
    if response.middle_clicked() && !line.stand_in {
        super::chat_tabs::open_to_stay(state, &line.chat.id);
    }
    if response.clicked() && on_cross {
        note::remove(&mut state.saved, &line.chat.id);
    } else if response.double_clicked() && on_chip {
        note::start(state, &line.chat.id);
    } else if response.clicked() && on_chip {
        // A click on the note only picks the row, so a double-click can
        // edit it without bringing the chat forward first.
        state.selected = Some(pick.clone());
    } else if response.clicked() {
        let on_arrow = line.fold != Fold::None
            && response.interact_pointer_pos().is_some_and(|at| {
                let row = favorites::draw::shifted(row.rect, line);
                rows::chevron_rect(row, line.depth).contains(at)
            });
        if on_arrow || line.stand_in {
            edit::fold_chat(&mut state.saved, &line.chat.id);
        } else if line.adding {
            state.selected = Some(pick.clone());
            keep::set(&mut state.saved, &line.chat.id, &line.chat.title, true);
        } else {
            state.selected = Some(pick.clone());
            if super::parts::click_opens(ui, &response, look.settings) {
                keep::open(&line.chat, to_host);
            }
        }
    }
    quick_number::tip(&response, quick_box, &line.chat.id);
    keep::tip(&response, line);
    super::window_sign::tip(&response, line);
    let items = menu::chat_items(line, row.group.is_some());
    let items = menu::with_quick(items, line, quick_number::state(&line.chat.id));
    if let Some(choice) = popup(&response, state, &pick, &items, draw.menu) {
        acts.push(Act {
            choice,
            pick,
            window: line.chat.window.map(isize::from),
            title: line.chat.title.clone(),
            away: line.chat.away,
            fork: line.chat.fork.clone(),
            group: row.group.map(str::to_string),
        });
    }
    hovered && !line.stand_in
}
