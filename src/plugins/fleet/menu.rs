//! The right-click menus of Fleet: one for a chat, one for a group.
//! The Menu key and Shift+F10 open them for the selected line. Every item
//! changes only Fleet's own list, except the Quick access number and
//! letter items, which ask QuickJump to change its pins; none closes, archives or
//! renames a real chat. A note is Fleet's own too.

use egui::{Color32, Response, Ui};

use crate::core::app::app;
use crate::core::quick_pins;

use super::keep;
use super::menu_keys;
use super::model::ChatLine;
use super::side_menu;
use super::store::Colour;
use super::subs;

pub const OPEN: &str = "Open the chat";
/// A project of the Claude app, or its thread.
pub const OPEN_IN_APP: &str = "Open in the Claude app";
pub const SHOW_IN_APP: &str = "Show in the Claude app";
/// A server chat's menu only: a chat of this PC is a favorite instead.
pub const PIN: &str = "Pin to the top";
pub const UNPIN: &str = "Unpin";
pub const ADD_NOTE: &str = "Add a note\u{2026}";
pub const EDIT_NOTE: &str = "Edit the note\u{2026}";
pub const REMOVE_NOTE: &str = "Remove the note";
pub const GIVE_NUMBER: &str = "Give a Quick access number";
pub const FIRST_FREE: &str = "First free number";
pub const REMOVE_NUMBER: &str = "Remove the Quick access number";
/// Followed by the chat's digit: "Quick access number 3".
pub const HAS_NUMBER: &str = "Quick access number";
pub const GIVE_LETTER: &str = "Give a Quick access letter";
pub const REMOVE_LETTER: &str = "Remove the Quick access letter";
/// Followed by the chat's letter: "Quick access letter C".
pub const HAS_LETTER: &str = "Quick access letter";
pub const HIDE: &str = "Hide this chat";
pub const SHOW: &str = "Show this chat";
pub const COPY: &str = "Copy the name";
pub const FORK: &str = "Fork in a terminal";
/// Shown greyed out: the Claude app has no link that forks a chat, and
/// WinCraft does not click in other apps (decided 2026-12-16).
pub const FORK_IN_APP: &str = "Fork in the Claude app";
pub const FORK_IN_APP_WHY: &str = "Not possible yet. The Claude app has no link that forks a chat, and WinCraft does not click in other apps. Use the fork button in the Claude app, or Fork in a terminal.";
pub const RENAME_CHAT: &str = "Rename the chat…";
pub const MOVE_TO: &str = "Move to group";
pub const NEW_WITH: &str = "New group with this chat";
pub const RENAME: &str = "Rename the group";
pub const FOLD_GROUP: &str = "Fold the group";
pub const UNFOLD_GROUP: &str = "Unfold the group";
pub const FOLD_ALL: &str = "Fold all groups";
pub const UNFOLD_ALL: &str = "Unfold all groups";
pub const COLOUR: &str = "Colour";
pub const NO_COLOUR: &str = "No colour";
pub const NEW_GROUP: &str = "New group";
pub const MOVE_UP: &str = "Move up";
pub const MOVE_DOWN: &str = "Move down";
pub const UNGROUP: &str = "Ungroup (chats go to All chats)";

/// A line of a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Open,
    OpenInApp,
    ShowInApp,
    /// "Add to favorites" (true) or "Remove from favorites".
    Favorite(bool),
    /// "Always keep", or "Stop keeping" on a kept chat.
    Keep(bool),
    /// "Set an icon…" and "Remove the icon" (`icons`).
    SetIcon,
    RemoveIcon,
    AddNote,
    EditNote,
    RemoveNote,
    /// QuickJump's number of the chat: its place, None for no place.
    Quick(Option<usize>),
    RemoveQuick,
    /// QuickJump's letter of the chat: its place, None for no place.
    QuickLetter(Option<usize>),
    RemoveQuickLetter,
    Hide,
    Show,
    /// "Show in the list" or "Hide from the list" on a
    /// sub-session: the one that changes something (`subs`).
    Sub(subs::Choice),
    /// On a chat with sub-sessions: "Unfold its sub-sessions" (true, they are
    /// folded now) or "Fold its sub-sessions".
    FoldSubs(bool),
    Copy,
    RenameChat,
    Fork,
    /// A greyed-out placeholder that explains why it cannot be done.
    ForkInApp,
    MoveTo,
    NewWith,
    Rename,
    FoldGroup,
    UnfoldGroup,
    FoldAll,
    UnfoldAll,
    Colour,
    SetGroupIcon,
    RemoveGroupIcon,
    NewGroup,
    MoveUp,
    MoveDown,
    Ungroup,
    Separator,
}

/// What the user picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    /// The Claude app's main window shows the chat.
    ShowInApp,
    /// Make the chat a favorite (true), or stop.
    Favorite(bool),
    /// Keep the chat always listed (true), or stop keeping it.
    Keep(bool),
    /// Open the icon window for the chat, or for the group.
    Icon,
    RemoveIcon,
    GroupIcon,
    RemoveGroupIcon,
    /// Open the note box on the row (to add or to edit).
    Note,
    RemoveNote,
    /// Give the chat this Quick access number or letter (a place from 0),
    /// or the first free number when None.
    QuickAt(Option<usize>),
    RemoveQuick,
    Hide(bool),
    Sub(subs::Choice),
    /// Fold the sub-sessions of the chat in the list (true), or unfold them.
    FoldSubs(bool),
    Copy,
    /// The chat's name, changed in the Claude app too.
    RenameChat,
    /// A fork of the chat in a new terminal.
    Fork,
    MoveTo(String),
    NewWith,
    Rename,
    FoldGroup,
    FoldAll(bool),
    Colour(Option<Colour>),
    NewGroup,
    /// Up when true.
    Step(bool),
    Ungroup,
}

/// A chat of the Claude app on this PC whose id the app has a link for.
/// A chat in a terminal has no such id; a stand-in line is not a chat.
pub fn can_show_in_app(line: &ChatLine) -> bool {
    !line.stand_in
        && line.chat.terminal.is_none()
        && line.chat.away.is_none()
        && crate::core::agents::chat_link(&line.chat.id).is_some()
}

/// The menu of a chat row. `in_group` is false for the rows under the lines
/// at the end. Favorites and moving belong to the chat at the top of
/// a family; a fork stays under its chat. A favorite keeps "Move to group":
/// it picks the group the chat goes back to when it is removed.
pub fn chat_items(line: &ChatLine, in_group: bool) -> Vec<Item> {
    // A terminal window with no session its agent tells about: only bring it
    // forward or copy its name.
    if line.chat.only_a_window() {
        return vec![Item::Open, Item::Copy];
    }
    let mut items = Vec::new();
    if !line.stand_in {
        items.push(Item::Open);
        if can_show_in_app(line) {
            items.push(Item::ShowInApp);
        }
    }
    if line.hidden {
        items.push(Item::Show);
        items.extend(keep_item(line));
        if !line.stand_in {
            items.extend(copy_rename(line));
            items.extend(fork_item(line));
        }
        return items;
    }
    let top = line.depth == 0 && in_group;
    if super::favorites::can_be(line, in_group) {
        items.push(Item::Favorite(!line.favorite));
    }
    items.extend(super::icons::chat_items(line));
    items.extend(keep_item(line));
    if super::note::can_note(line) {
        if line.note.is_some() {
            items.extend([Item::EditNote, Item::RemoveNote]);
        } else {
            items.push(Item::AddNote);
        }
    }
    items.push(Item::Hide);
    if !line.stand_in {
        items.extend(copy_rename(line));
        items.extend(fork_item(line));
    }
    let mut more = Vec::new();
    if top {
        more.push(Item::MoveTo);
        if !line.favorite {
            more.push(Item::NewWith);
        }
    }
    if !more.is_empty() {
        items.push(Item::Separator);
        items.extend(more);
    }
    items
}

/// For a sub-session: "Show in the list" or "Hide from the list" at the end,
/// whichever changes something, in place of "Hide this chat". None for a chat
/// that is no sub-session. One under a hidden chat has only "Show this chat".
pub fn with_choice(mut items: Vec<Item>, choice: Option<subs::Choice>) -> Vec<Item> {
    let Some(choice) = choice.filter(|_| !items.contains(&Item::Show)) else {
        return items;
    };
    items.retain(|item| *item != Item::Hide);
    items.extend([Item::Separator, Item::Sub(choice)]);
    items
}

/// For a chat with sub-sessions: fold or unfold them, at the end.
pub fn with_fold(mut items: Vec<Item>, folded: Option<bool>) -> Vec<Item> {
    let fold = folded.map(|folded| [Item::Separator, Item::FoldSubs(folded)]);
    items.extend(fold.into_iter().flatten());
    items
}

/// Adds the Quick access items after the favorites and the note items (or
/// after Show in the Claude app for a chat that has neither) when `number`
/// says QuickJump is on: Some(the chat's place, if any). A chat with no
/// place gets both "Give" items; a chat holds one place, so one with a
/// number gets only the number items and one with a letter only the
/// letter items. Only a chat of the Claude app on this PC has a link a
/// Quick access pin can open. A favorite has none: its place in Favorites
/// gives its number.
pub fn with_quick(
    mut items: Vec<Item>,
    line: &ChatLine,
    number: Option<Option<usize>>,
) -> Vec<Item> {
    let Some(number) = number.filter(|_| can_show_in_app(line) && !line.favorite) else {
        return items;
    };
    let after = items
        .iter()
        .rposition(|item| {
            matches!(
                item,
                Item::Favorite(_)
                    | Item::Keep(_)
                    | Item::AddNote
                    | Item::EditNote
                    | Item::RemoveNote
            )
        })
        .or_else(|| items.iter().position(|item| *item == Item::ShowInApp));
    let Some(after) = after else {
        return items;
    };
    let quick = match number {
        None => vec![Item::Quick(None), Item::QuickLetter(None)],
        Some(slot) if quick_pins::is_letter(slot) => {
            vec![Item::QuickLetter(Some(slot)), Item::RemoveQuickLetter]
        }
        Some(slot) => vec![Item::Quick(Some(slot)), Item::RemoveQuick],
    };
    items.splice(after + 1..after + 1, quick);
    items
}

/// "Quick access number 3".
pub fn has_number(slot: usize) -> String {
    format!("{HAS_NUMBER} {}", quick_pins::digit_of_slot(slot))
}

/// "Quick access letter C".
pub fn has_letter(slot: usize) -> String {
    format!("{HAS_LETTER} {}", quick_pins::key_of_slot(slot))
}

/// The letter grid, A to Z, each with what holds it; the chat's own
/// letter has the accent frame.
fn letters(ui: &mut Ui, own: Option<usize>) -> Option<Choice> {
    let held = quick_pins::held().unwrap_or_default();
    let cells = quick_pins::letter_cells(&held, own);
    quick_pins::letter_grid(ui, GIVE_LETTER, &cells).map(|slot| Choice::QuickAt(Some(slot)))
}

/// The numbers 1-9 and 0, each with what holds it; a chat with no number
/// gets "First free number" on top while one is free.
fn numbers(ui: &mut Ui, own: Option<usize>) -> Option<Choice> {
    let held = quick_pins::held().unwrap_or_default();
    let mut pick = None;
    if own.is_none() && quick_pins::first_free(&held).is_some() && ui.button(FIRST_FREE).clicked() {
        pick = Some(Choice::QuickAt(None));
    }
    if own.is_none() {
        ui.separator();
    }
    for slot in 0..quick_pins::SLOTS {
        let can = quick_pins::can_pick(slot, quick_pins::numbers_held(&held), own);
        let line = quick_pins::menu_line(slot, &held);
        if ui.add_enabled(can, egui::Button::new(line)).clicked() {
            pick = Some(Choice::QuickAt(Some(slot)));
        }
    }
    pick
}

/// The chat is in no app that could rename or fork it.
fn outside_app(line: &ChatLine) -> bool {
    line.chat.terminal.is_some() || !crate::core::agents::in_an_app(&line.chat.id)
}

/// Copy, and Rename for a chat the app still lists: a session in a
/// terminal is in no app that could rename it.
fn copy_rename(line: &ChatLine) -> Vec<Item> {
    match line.chat.away {
        _ if outside_app(line) => vec![Item::Copy],
        None => vec![Item::Copy, Item::RenameChat],
        Some(_) => vec![Item::Copy],
    }
}

fn keep_item(line: &ChatLine) -> Option<Item> {
    super::keep::can_keep(line).then_some(Item::Keep(!line.kept))
}

fn fork_item(line: &ChatLine) -> Vec<Item> {
    match line.chat.fork {
        Some(_) if outside_app(line) => vec![Item::Fork],
        Some(_) => vec![Item::Fork, Item::ForkInApp],
        None => Vec::new(),
    }
}

/// The menu of a group header. `has_icon`: the group has an emoji, so
/// "Remove the group icon" is there too.
pub fn group_items(folded: bool, has_icon: bool) -> Vec<Item> {
    let mut items = vec![
        Item::Rename,
        if folded {
            Item::UnfoldGroup
        } else {
            Item::FoldGroup
        },
        Item::FoldAll,
        Item::UnfoldAll,
        Item::Colour,
    ];
    items.extend(super::icons::group_items(has_icon));
    items.extend([
        Item::Separator,
        Item::NewGroup,
        Item::MoveUp,
        Item::MoveDown,
        Item::Separator,
        Item::Ungroup,
    ]);
    items
}

/// The menu of the Favorites group's header: only folding. Its name, its
/// place at the top and its lack of colour are fixed.
pub fn favorites_items(folded: bool) -> Vec<Item> {
    vec![
        if folded {
            Item::UnfoldGroup
        } else {
            Item::FoldGroup
        },
        Item::FoldAll,
        Item::UnfoldAll,
    ]
}

/// What the menu needs besides its items.
pub struct Context<'a> {
    /// The other groups a chat can move to: id and name.
    pub groups: &'a [(String, String)],
    /// Whether the chat has a window to open.
    pub can_open: bool,
    /// The colour of each choice of "Colour", by the theme.
    pub colour: &'a dyn Fn(Colour) -> Color32,
}

fn button(ui: &mut Ui, label: &str, keys: &str) -> Response {
    let mut button = egui::Button::new(label);
    if !keys.is_empty() {
        button = button.shortcut_text(keys);
    }
    ui.add(button)
}

fn plain(ui: &mut Ui, label: &str, keys: &str, choice: Choice) -> (Response, Choice) {
    (button(ui, label, keys), choice)
}

/// Draws a menu and returns what was picked; a pick closes it. The arrow
/// keys move between its rows (`menu_keys`).
pub fn show(ui: &mut Ui, items: &[Item], context: &Context) -> Option<Choice> {
    let mut chosen = None;
    let mut rows = Vec::new();
    for item in items {
        let shown = match item {
            Item::Open => {
                let row = ui.add_enabled(
                    context.can_open,
                    egui::Button::new(OPEN).shortcut_text("Ctrl+Enter"),
                );
                Some((row, Choice::Open))
            }
            Item::OpenInApp => Some(plain(ui, OPEN_IN_APP, "Ctrl+Enter", Choice::Open)),
            Item::ShowInApp => Some(plain(
                ui,
                SHOW_IN_APP,
                "Ctrl+Shift+Enter",
                Choice::ShowInApp,
            )),
            Item::Favorite(true) => {
                Some(plain(ui, super::favorites::ADD, "", Choice::Favorite(true)))
            }
            Item::Favorite(false) => Some(plain(
                ui,
                super::favorites::REMOVE,
                "",
                Choice::Favorite(false),
            )),
            Item::Keep(on) => {
                let label = if *on { keep::KEEP } else { keep::STOP };
                Some(plain(ui, label, "K", Choice::Keep(*on)))
            }
            Item::SetIcon => Some(plain(ui, super::icons::SET, "", Choice::Icon)),
            Item::RemoveIcon => Some(plain(ui, super::icons::REMOVE, "", Choice::RemoveIcon)),
            Item::SetGroupIcon => Some(plain(ui, super::icons::SET_GROUP, "", Choice::GroupIcon)),
            Item::RemoveGroupIcon => Some(plain(
                ui,
                super::icons::REMOVE_GROUP,
                "",
                Choice::RemoveGroupIcon,
            )),
            Item::AddNote => Some(plain(ui, ADD_NOTE, "N", Choice::Note)),
            Item::EditNote => Some(plain(ui, EDIT_NOTE, "N", Choice::Note)),
            Item::RemoveNote => Some(plain(ui, REMOVE_NOTE, "", Choice::RemoveNote)),
            Item::Quick(own) => {
                let title = own.map_or_else(|| GIVE_NUMBER.to_string(), has_number);
                let (pick, row) = side_menu::show(ui, &title, |ui| numbers(ui, *own));
                rows.push(row);
                chosen = pick.or(chosen);
                None
            }
            Item::RemoveQuick => Some(plain(ui, REMOVE_NUMBER, "", Choice::RemoveQuick)),
            Item::QuickLetter(own) => {
                let title = own.map_or_else(|| GIVE_LETTER.to_string(), has_letter);
                let (pick, row) = side_menu::show(ui, &title, |ui| letters(ui, *own));
                // A submenu window opened by the mouse leaves the keyboard
                // with the menu, so a letter key is read here too.
                let key = side_menu::is_open(ui, &row)
                    .then(|| quick_pins::pressed_letter(ui.ctx()))
                    .flatten()
                    .filter(|&slot| Some(slot) != *own);
                rows.push(row);
                chosen = pick
                    .or(key.map(|slot| Choice::QuickAt(Some(slot))))
                    .or(chosen);
                None
            }
            Item::RemoveQuickLetter => Some(plain(ui, REMOVE_LETTER, "", Choice::RemoveQuick)),
            Item::Hide => Some(plain(ui, HIDE, "", Choice::Hide(true))),
            Item::Show => Some(plain(ui, SHOW, "", Choice::Hide(false))),
            Item::Sub(choice) => {
                let label = match choice {
                    subs::Choice::Show => subs::words::SHOW,
                    subs::Choice::Hide => subs::words::HIDE,
                };
                Some(plain(ui, label, "H", Choice::Sub(*choice)))
            }
            Item::FoldSubs(folded) => {
                let label = match folded {
                    true => subs::words::UNFOLD,
                    false => subs::words::FOLD,
                };
                Some(plain(ui, label, "Space", Choice::FoldSubs(!folded)))
            }
            Item::Copy => Some(plain(ui, COPY, "Ctrl+C", Choice::Copy)),
            Item::RenameChat => Some(plain(ui, RENAME_CHAT, "F2", Choice::RenameChat)),
            Item::Fork => Some(plain(ui, FORK, "", Choice::Fork)),
            Item::ForkInApp => {
                ui.add_enabled(false, egui::Button::new(FORK_IN_APP))
                    .on_disabled_hover_text(app().words(FORK_IN_APP_WHY));
                None
            }
            Item::MoveTo => {
                let (pick, row) = ui
                    .add_enabled_ui(!context.groups.is_empty(), |ui| {
                        side_menu::show(ui, MOVE_TO, |ui| {
                            let mut pick = None;
                            for (id, name) in context.groups {
                                if ui.button(name).clicked() {
                                    pick = Some(Choice::MoveTo(id.clone()));
                                }
                            }
                            pick
                        })
                    })
                    .inner;
                rows.push(row);
                chosen = pick.or(chosen);
                None
            }
            Item::NewWith => Some(plain(ui, NEW_WITH, "", Choice::NewWith)),
            Item::Rename => Some(plain(ui, RENAME, "F2", Choice::Rename)),
            Item::FoldGroup => Some(plain(ui, FOLD_GROUP, "", Choice::FoldGroup)),
            Item::UnfoldGroup => Some(plain(ui, UNFOLD_GROUP, "", Choice::FoldGroup)),
            Item::FoldAll => Some(plain(ui, FOLD_ALL, "", Choice::FoldAll(true))),
            Item::UnfoldAll => Some(plain(ui, UNFOLD_ALL, "", Choice::FoldAll(false))),
            Item::Colour => {
                let (pick, row) = side_menu::show(ui, COLOUR, |ui| colours(ui, context));
                rows.push(row);
                chosen = pick.or(chosen);
                None
            }
            Item::NewGroup => Some(plain(ui, NEW_GROUP, "", Choice::NewGroup)),
            Item::MoveUp => Some(plain(ui, MOVE_UP, "Alt+Up", Choice::Step(true))),
            Item::MoveDown => Some(plain(ui, MOVE_DOWN, "Alt+Down", Choice::Step(false))),
            Item::Ungroup => Some(plain(ui, UNGROUP, "", Choice::Ungroup)),
            Item::Separator => {
                ui.separator();
                None
            }
        };
        if let Some((row, choice)) = shown {
            if row.clicked() {
                chosen = Some(choice);
            }
            rows.push(row);
        }
    }
    menu_keys::walk(ui, &rows);
    if chosen.is_some() {
        ui.close();
    }
    chosen
}

/// The items of "Colour": no colour, then each colour with its dot.
fn colours(ui: &mut Ui, context: &Context) -> Option<Choice> {
    let mut pick = None;
    if ui.button(NO_COLOUR).clicked() {
        pick = Some(Choice::Colour(None));
    }
    for colour in Colour::ALL {
        // The shortcut space holds the colour's dot.
        let button = egui::Button::new(colour.name()).shortcut_text("    ");
        let response = ui.add(button);
        let dot = egui::Rect::from_center_size(
            egui::pos2(response.rect.right() - 14.0, response.rect.center().y),
            egui::vec2(8.0, 8.0),
        );
        ui.painter().rect_filled(dot, 2.0, (context.colour)(colour));
        if response.clicked() {
            pick = Some(Choice::Colour(Some(colour)));
        }
    }
    pick
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_choice: Choice {
        Choice::Open | Choice::ShowInApp => to::row("chats.open"),
        Choice::Favorite(true) => to::row("chats.favorite-add"),
        Choice::Favorite(false) => to::row("chats.favorite-remove"),
        Choice::Keep(_) => to::row("chats.keep"),
        Choice::Icon | Choice::RemoveIcon => to::row("chats.icon"),
        Choice::GroupIcon | Choice::RemoveGroupIcon => to::row("groups.icon"),
        Choice::Note | Choice::RemoveNote => to::row("chats.note"),
        Choice::QuickAt(_) => to::row("pins.put"),
        Choice::RemoveQuick => to::row("pins.remove"),
        Choice::Hide(_) => to::row("chats.hide"),
        Choice::Sub(_) => to::row("chats.sub"),
        Choice::FoldSubs(true) => to::row("chats.fold"),
        Choice::FoldSubs(false) => to::row("chats.unfold"),
        Choice::Copy => to::no(to::COPIES),
        Choice::RenameChat => to::row("chats.rename"),
        Choice::Fork => to::row("chats.fork"),
        Choice::FoldGroup | Choice::FoldAll(_) => to::no(to::LOOKS),
        Choice::MoveTo(_) => to::row("chats.move"),
        Choice::NewWith | Choice::NewGroup => to::row("chats.move-to-group"),
        Choice::Rename => to::row("groups.rename"),
        Choice::Colour(_) => to::row("groups.colour"),
        Choice::Step(_) => to::row("groups.move"),
        Choice::Ungroup => to::row("groups.ungroup"),
    }
}
