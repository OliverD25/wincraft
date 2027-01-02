//! The list in Fleet's window: each line drawn, what a click, a
//! double-click, a drag or a right-click on it does, the rename field of a
//! group, a chat's note, and the hover panel. Every change goes to the saved arrangement
//! of Fleet's own list; no real chat is ever changed.

mod card;
mod drag;
pub(super) mod hold;
mod pick;
mod place;

use std::time::Duration;

use egui::{vec2, Key, Painter, Rect, Sense, Ui};

use deck_engine::list::subs::is_hidden;

use crate::core::theme;
use crate::core::ui_bridge::HostChannel;

use super::drop::{kinds, Placed};
use super::edit;
use super::family;
use super::favorites;
use super::hover;
use super::keep;
use super::menu::{self, Context};
use super::model::{Chat, ChatLine, GroupLine, Line};
use super::note;
use super::order::{ALL_ID, ALL_NAME};
use super::projects;
use super::quick_number;
use super::rows::{self, GroupState, Look};
use super::scale::Tips;
use super::sections;
use super::sizes;
use super::subs;
use super::subs::view::View;
use super::window::{DeckUi, Pick, Rename};
use super::Settings;
use drag::dragging;
use pick::{apply, popup, Act};
use place::places;

pub(super) const LIST_TOP_PAD: f32 = 4.0;
pub(super) const LIST_BOTTOM_PAD: f32 = 6.0;
const RENAME_LIMIT: usize = 60;

/// What drawing a line needs besides the line.
struct Draw<'a> {
    painter: &'a Painter,
    look: &'a Look<'a>,
    menu: &'a Context<'a>,
    /// The main chat marked for a picked sub-session that has no line.
    marked: Option<&'a str>,
}

/// One frame of the list.
pub(super) fn show(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    // A button has no room to show why a search found it.
    let searched;
    let settings = if look.find.is_empty() {
        look.settings
    } else {
        searched = Settings {
            subs_list: View::One,
            ..look.settings.clone()
        };
        &searched
    };
    let look = &Look { settings, ..*look };
    // Server chats are not searched.
    let servers = !state.find.active() && state.servers.is_on();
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
            let menu_found = rows_of(ui, lines, look, state, to_host, pads).0;
            if servers || !state.find.active() {
                super::servers::draw::section(ui, look, state);
            }
            // A menu the keys asked for on a line no longer listed is dropped.
            if !menu_found && !subs::has_keys(state) {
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
    // The Inbox: a flat list that cannot be dragged, with each chat's own
    // group for its menu.
    let inbox = state.news.tab == super::news::Tab::Inbox;
    let groups: Vec<(String, String)> = state
        .saved
        .groups
        .iter()
        .map(|group| (group.id.clone(), group.name.clone()))
        .chain([(ALL_ID.to_string(), ALL_NAME.to_string())])
        .collect();
    let width = ui.available_width();
    // While the sub-sessions at the right have the keyboard, a note or a menu
    // belongs to a row there.
    let own_keys = !subs::has_keys(state);
    let marked = subs::marked_main(state, lines).filter(|_| !inbox);
    let noting = state.noting.as_ref().filter(|_| own_keys);
    let noting = noting.map(|n| n.id.clone());
    let (places, high) = places(ui.painter(), lines, width, noting.as_deref(), look);
    let total = high + top_pad + bottom_pad;
    let (area, _) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
    let painter = ui.painter_at(area);
    let from = area.min.to_vec2() + vec2(0.0, top_pad);
    state.subs.thin.clear();
    let mut placed = Vec::with_capacity(lines.len());
    let mut rects = Vec::with_capacity(lines.len());
    let mut resting: Option<(Rect, &Chat, Option<&str>)> = None;
    let mut acts: Vec<Act> = Vec::new();
    let mut group: Option<&str> = None;
    let mut family: Option<&str> = None;
    let mut menu_found = false;
    for (at, ((line, kind), place)) in lines.iter().zip(&kinds).zip(&places).enumerate() {
        let rect = rows::body(line, place.rect.translate(from));
        rects.push(rect);
        placed.push(Placed {
            kind: kind.clone(),
            top: rect.top(),
            bottom: place.bottom + from.y,
        });
        match line {
            Line::Group(g) => {
                group = Some(&g.key);
                family = None;
            }
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => {
                group = None;
                family = None;
            }
            Line::Chat(c) if c.depth == 0 => family = Some(&c.chat.id),
            Line::Chat(_) | Line::Space(_) | Line::HiddenSubs(_) | Line::Sub(_) => {}
        }
        let pick = match line {
            Line::Group(g) => Some(Pick::Group(g.key.clone())),
            Line::Chat(c) => Some(Pick::Chat(c.chat.id.to_string())),
            Line::Space(space) => Some(projects::pick_of(space)),
            Line::Sub(_) => family::pick_of(line),
            Line::HiddenSubs(line) => Some(subs::hidden::pick_of(line)),
            _ => None,
        };
        menu_found |= own_keys && pick.is_some() && pick == state.menu_for;
        if let Some(pick) = &pick {
            hold::picked(ui, rect, pick, look.settings.shape(), state);
            if let Some(block) = place.block {
                state.subs.thin.push((pick.clone(), rect, block));
            }
        }
        if matches!(line, Line::Forgotten(_)) && at > 0 {
            sections::group_rule(&painter, rect, look.tokens);
        }
        if !ui.is_rect_visible(rect) {
            end_hidden_rename(ui, rect, line, state);
            if own_keys {
                note::end_hidden(ui, rect, line, state);
            }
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
                    marked: marked.as_deref(),
                };
                group_line(ui, &draw, rect, g, state, &mut acts);
                if at > 0 {
                    sections::group_rule(&painter, rect, look.tokens);
                }
            }
            Line::Hidden(hidden) => {
                let response = ui.interact(rect, ui.id().with("cd-hidden"), Sense::click());
                rows::hidden(&painter, rect, hidden, look, response.hovered());
                if response.clicked() {
                    state.hidden_open = !state.hidden_open;
                }
            }
            Line::Add(add) => sections::add_line(ui, &painter, rect, add, look, state),
            Line::HiddenSubs(line) => {
                let line = (line, place.block.is_some());
                subs::hidden::show(ui, &painter, rect, line, look, state);
            }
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
                if let Some(pick) = pick {
                    let choice = popup(&response, state, &pick, &projects::ITEMS, &menu);
                    choice
                        .iter()
                        .for_each(|choice| projects::chosen(state, space, choice));
                }
            }
            Line::Chat(c) => {
                let home = inbox
                    .then(|| state.waits.groups.get(c.chat.id.key()).cloned())
                    .flatten();
                let group = home.as_deref().or(group);
                // A favorite's "Move to group" leaves out the group it goes
                // back to, as a chat's leaves out the group it is in.
                let back = (c.favorite && group == Some(favorites::GROUP_ID))
                    .then(|| edit::group_of(&state.saved, &c.chat.id));
                let own = back.or(group);
                let others: Vec<(String, String)> = groups
                    .iter()
                    .filter(|(id, _)| Some(id.as_str()) != own)
                    .cloned()
                    .collect();
                let menu = Context {
                    groups: &others,
                    can_open: c.chat.window.is_some() || subs::is_sub(c),
                    colour: &|colour| rows::colour_of(colour, look.tokens),
                };
                let row = Row {
                    rect,
                    line: c,
                    group,
                    family: family.filter(|_| !inbox),
                    note: place.note.map(|note| note.translate(from)),
                };
                let draw = Draw {
                    painter: &painter,
                    look,
                    menu: &menu,
                    marked: marked.as_deref(),
                };
                if chat_line(ui, &draw, &row, state, &mut acts, to_host) {
                    resting = Some((rect, &c.chat, c.note.as_deref()));
                }
            }
        }
    }
    dragging(ui, area, lines, &placed, look, state);
    hover_panel(ui, resting, ui.clip_rect(), look, state);
    for act in acts {
        apply(act, state, to_host);
    }
    (menu_found, rects)
}

/// The panel of a chat the mouse rests on, inside `area`.
pub(super) fn hover_panel(
    ui: &Ui,
    resting: Option<(Rect, &Chat, Option<&str>)>,
    area: Rect,
    look: &Look,
    state: &DeckUi,
) {
    // It never covers a menu: with a menu open it stays away.
    let menu_open = state.menu_for.is_some() || egui::Popup::is_any_open(ui.ctx());
    let quiet = state.drag.is_none() && !menu_open && state.noting.is_none();
    if let Some((row, chat, words)) = resting.filter(|_| quiet) {
        let still = ui.ctx().input(|i| i.pointer.time_since_last_movement());
        if still >= hover::DELAY {
            let hidden = is_hidden(&state.saved, chat).then(|| subs::words::HIDDEN.to_string());
            let more = hidden.or_else(|| subs::fold::on_panel(state, chat.id.key()));
            hover::show(ui, row, area, chat, look, (words, more.as_deref()));
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(hover::DELAY - still));
        }
    }
}

/// One chat's row outside the list: a sub-session's at the right, with the
/// box of the note that is written on a button. True when the mouse rests on
/// it.
pub(super) fn single(
    ui: &mut Ui,
    painter: &Painter,
    (rect, note): (Rect, Option<Rect>),
    line: &ChatLine,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) -> bool {
    let menu = Context {
        groups: &[],
        can_open: true,
        colour: &|colour| rows::colour_of(colour, look.tokens),
    };
    let draw = Draw {
        painter,
        look,
        menu: &menu,
        marked: None,
    };
    let row = Row {
        rect,
        line,
        group: None,
        family: None,
        note,
    };
    let mut acts = Vec::new();
    let rests = chat_line(ui, &draw, &row, state, &mut acts, to_host);
    for act in acts {
        apply(act, state, to_host);
    }
    rests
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
    // The projects a search found: nothing to fold, name or move.
    if line.key == projects::GROUP_ID {
        return;
    }
    // Favorites and "All chats" keep their names and their places.
    let fixed = [favorites::GROUP_ID, ALL_ID].contains(&line.key.as_str());
    if response.double_clicked() && !fixed {
        start_rename(state, &line.key, &line.name);
    }
    if response.drag_started_by(egui::PointerButton::Primary) && !fixed {
        state.drag = Some(pick.clone());
    }
    let items = if fixed {
        menu::favorites_items(line.folded)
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
/// the rename ends, so the list's keys work again. One that only begins
/// scrolls into view: a new group can be under the end of the window.
fn end_hidden_rename(ui: &Ui, rect: Rect, line: &Line, state: &mut DeckUi) {
    let Line::Group(group) = line else {
        return;
    };
    let begins = |rename: &Rename| rename.id == group.key && !rename.focused;
    if state.renaming.as_ref().is_some_and(begins) {
        state.edit_missed = 0;
        ui.scroll_to_rect_animation(rect, None, egui::style::ScrollAnimation::none());
        return;
    }
    if let Some(rename) = state.renaming.take_if(|r| r.id == group.key) {
        edit::rename(&mut state.saved, &rename.id, &rename.text);
    }
}

/// The name of a group being renamed: Enter or a click elsewhere saves,
/// Esc puts the old name back.
fn rename_field(ui: &mut Ui, room: Rect, state: &mut DeckUi, look: &Look) {
    state.edit_missed = 0;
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
    /// The group it is in; None under the lines at the end.
    group: Option<&'a str>,
    /// The chat at the top of its family. A drag that starts on a fork
    /// moves this chat with all its forks.
    family: Option<&'a str>,
    /// Under a line of buttons: the box of the note that is written.
    note: Option<Rect>,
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
    let lead = row.family.filter(|_| row.group.is_some() && !line.hidden);
    let draggable = lead.is_some();
    let sense = if draggable {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let id = ui.id().with(("cd-chat", &line.chat.id, line.hidden));
    let response = ui.interact(row.rect, id, sense);
    let hovered = response.hovered();
    // The same sub-session can stand here and at the right: the one where the
    // keyboard is has the frame, the note box and the menu of a key.
    let has_keys = line.subs.eye.is_some() == subs::has_keys(state);
    let is_button = subs::view::of(line, look.settings) == Some(View::Buttons);
    let picked = state.selected.as_ref() == Some(&pick);
    let selected = has_keys && picked;
    // Picked at the right: here it, or its main chat, has the quiet mark.
    let at_right = !has_keys && line.subs.eye.is_none() && picked;
    let marked = at_right || draw.marked == Some(line.chat.id.key());
    let mut row_painter = draw.painter.clone();
    if state.drag.as_ref() == Some(&pick) {
        row_painter.multiply_opacity(0.4);
    }
    let under = || rows::note_room(row.rect, line, look.settings);
    let room = row.note.unwrap_or_else(under);
    let noting = state.noting.as_ref().filter(|_| has_keys);
    let noting = noting.is_some_and(|n| n.id == line.chat.id);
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
    let quick_box = if is_button {
        let looks = subs::buttons::Looks {
            hovered,
            selected,
            quiet: !selected && (picked || marked),
        };
        subs::buttons::chat(&row_painter, row.rect, line, look, looks);
        None
    } else {
        if marked && !hovered {
            row_painter.rect_filled(row.rect, 0.0, look.tokens.selection_bg);
        }
        rows::chat(&row_painter, row.rect, painted, look, hovered, selected)
    };
    if noting {
        note::field(ui, room, state, look);
    }
    let chip = line
        .note
        .as_deref()
        .filter(|_| !noting && !is_button)
        .map(|words| note::hit(draw.painter, room, words, look.tokens, hovered));
    let pointer = response.interact_pointer_pos();
    let on_chip = chip.is_some_and(|chip| pointer.is_some_and(|at| chip.rect.contains(at)));
    let on_cross = chip
        .and_then(|chip| chip.cross)
        .is_some_and(|cross| pointer.is_some_and(|at| cross.contains(at)));
    let here = selected || (marked && !subs::has_keys(state));
    let seen = row.note.map_or(row.rect, |note| row.rect.union(note));
    sizes::picked(ui, seen, here, &mut state.scroll_to_selected);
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
        if line.stand_in {
            state.selected = Some(pick.clone());
        } else if line.adding {
            state.selected = Some(pick.clone());
            keep::set(&mut state.saved, &line.chat.id, &line.chat.title, true);
        } else {
            state.selected = Some(pick.clone());
            if super::parts::click_opens(ui, &response, look.settings) {
                keep::open(&line.chat, to_host);
                super::inbox::opened(state, &line.chat.id);
            }
        }
    }
    quick_number::tip(&response, quick_box, &line.chat.id);
    keep::tip(&response, line);
    if !is_button {
        super::window_sign::tip(&response, line);
    }
    let items = menu::chat_items(line, row.group.is_some());
    let items = menu::with_quick(items, line, quick_number::state(&line.chat.id));
    let items = menu::with_choice(items, subs::choice_of(state, line));
    let items = menu::with_fold(items, subs::fold::for_menu(line, look));
    let for_other = state.menu_for.take_if(|_| !has_keys);
    let arrow = subs::fold::in_row(ui, &row_painter, row.rect, line, look, state);
    let opens = match arrow.filter(|arrow| arrow.secondary_clicked()) {
        Some(arrow) => response.union(arrow),
        None => response,
    };
    let choice = popup(&opens, state, &pick, &items, draw.menu);
    state.menu_for = for_other.or(state.menu_for.take());
    if let Some(looks) = line.subs.eye.filter(|_| !is_button) {
        let rect = rows::eye_rect(row.rect, look.settings);
        let eye = ui.interact(rect, id.with("eye"), Sense::click());
        if eye.clicked() {
            subs::flip(state, line.chat.id.key());
        }
        eye.on_hover_cursor(egui::CursorIcon::PointingHand)
            .tip(subs::words::eye_tip(looks));
    }
    if let Some(choice) = choice {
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
