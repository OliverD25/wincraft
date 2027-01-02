//! The keyboard in Fleet's list (design section 9). Up and Down pick a
//! chat or a group, Home and End the first and the last, 0 to 9 the chat
//! that holds that Quick access number (the one `` Win+` `` and the digit
//! opens), Left and Right fold and unfold a group; on a chat Right goes to
//! its sub-sessions at the right, and on the line of a sub-session Left goes
//! to its chat (`subs`). Enter goes to the chat in the
//! right part, Ctrl+Enter opens the chat and Ctrl+Shift+Enter shows it in
//! the Claude app's main window (`enter`). Enter folds a group or
//! the "Add a chat…" line (Space does that too, and on a chat or a
//! sub-session it folds the chat's sub-sessions, `subs::fold`); on a chat under
//! that line Enter keeps it instead. Alt+Up and
//! Alt+Down move the picked group, the picked favorite inside Favorites, or the
//! picked chat inside its group (`group_order`),
//! F2 renames the picked group, N opens the picked chat's note box, K
//! keeps the picked chat always listed (or stops keeping it), T opens it in
//! a tab of the right part that stays (`chat_tabs`), H shows a sub-session
//! in the list or hides it from there,
//! Ctrl+C copies the picked chat's name, and
//! the Menu key or Shift+F10 opens its menu. Ctrl+M switches mini mode,
//! Ctrl+, opens the quick settings, Ctrl+T switches Stay on top, Ctrl+E
//! shows or hides the right part, Ctrl+Right and Ctrl+Left go to it and back
//! (`parts`), Ctrl+L switches One line for each chat and Ctrl+Shift+L the
//! view of the sub-sessions (`subs::view`). The keys of the tabs are in `tab_keys`.
//! Esc gives the keyboard back to the window that had it before the hotkey.
//! The arrow keys also reach the server lines and rows after the PC chats;
//! Enter on one opens a terminal there, unless the right part has its page.
//! On the line of the sub-sessions the user hid, Enter and Space bring them
//! back (`subs::hidden`). On that of the forgotten ones they open and fold it,
//! and on one of them Enter or K adds it (`family`).

use std::time::{Duration, Instant};

use egui::{Key, Modifiers, Ui};
use windows_sys::Win32::Foundation::HWND;

use crate::core::clipboard;
use crate::core::quick_pins;
use crate::core::ui_bridge::HostChannel;

use super::chat_tabs;
use super::edit;
use super::enter::{self, Enter};
use super::family;
use super::group_order;
use super::inbox;
use super::keep;
use super::list::start_rename;
use super::menu;
use super::model::Line;
use super::note;
use super::open_app;
use super::page::Page;
use super::projects;
use super::select::NUMBER_KEYS;
use super::servers;
use super::subs;
use super::window::{DeckUi, Pick};
use super::Settings;

/// The keys pressed this frame that the list acts on.
#[derive(Default)]
struct Pressed {
    down: bool,
    up: bool,
    enter: bool,
    space: bool,
    open: bool,
    show_in_app: bool,
    alt: bool,
    rename: bool,
    note: bool,
    keep: bool,
    tab: bool,
    show_hide: bool,
    copy: bool,
    menu: bool,
    home: bool,
    end: bool,
    left: bool,
    right: bool,
    digit: Option<usize>,
    esc: bool,
    mini: bool,
    quick: bool,
}

impl Pressed {
    /// A key that picks a line: the keyboard is then in use. A digit counts
    /// only once it names a shown chat (see `quick_chat`).
    fn picks(&self, by_digit: bool) -> bool {
        self.up || self.down || self.home || self.end || by_digit
    }
}

/// What the window does after the keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// Esc: give the keyboard back.
    pub give_back: bool,
    /// Ctrl+M: switch mini mode.
    pub mini: bool,
    /// Ctrl+,: open the quick settings.
    pub quick: bool,
    /// Ctrl+W: what the minimise button does (hide to the tray, or
    /// minimise with "Live in the tray" off).
    pub hide: bool,
}

/// Ctrl and `wanted` were pressed this frame, not with Shift or Alt.
fn ctrl_pressed(events: &[egui::Event], wanted: Key) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key, pressed: true, modifiers, .. }
            if *key == wanted && modifiers.command && !modifiers.shift && !modifiers.alt)
    })
}

/// The same, but a key held down counts once.
fn ctrl_pressed_once(events: &[egui::Event], wanted: Key) -> bool {
    events.iter().any(|event| {
        matches!(event, egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. }
            if *key == wanted && modifiers.command && !modifiers.shift && !modifiers.alt)
    })
}

/// Ctrl+W was pressed this frame (not with Shift or Alt). It is read
/// before the tabs, so it works on every tab and in mini mode. While a chat
/// has a tab over the right part, it closes that instead (`chat_tabs`).
pub fn hide_pressed(events: &[egui::Event]) -> bool {
    ctrl_pressed(events, Key::W)
}

/// Ctrl+T was pressed this frame (not with Shift or Alt): Stay on top.
/// Like Ctrl+W it is read before the tabs, so it works on every tab, in
/// mini mode and in the search box.
pub fn pin_pressed(events: &[egui::Event]) -> bool {
    ctrl_pressed(events, Key::T)
}

/// A menu, a rename, a note box, an answer, a note about a task's step, a
/// drag, the list of Ctrl+Tab or a box over the window has the keys.
pub fn busy(ui: &Ui, state: &DeckUi, menu_was_open: bool) -> bool {
    menu_was_open
        || egui::Popup::is_any_open(ui.ctx())
        || state.renaming.is_some()
        || state.noting.is_some()
        || state.answer_typing
        || state.page.walk.typing()
        || state.drag.is_some()
        || state.chat_tabs.holds_keys()
        || state.over.is_open()
}

/// Ctrl+T this frame, unless something else has the keys.
pub fn pin_asked(ui: &Ui, state: &DeckUi, menu_was_open: bool) -> bool {
    !busy(ui, state, menu_was_open) && ui.ctx().input(|i| pin_pressed(&i.events))
}

/// Ctrl+E this frame, read the same way: show or hide the right part. The
/// keys of its pages show it too.
pub fn right_part_asked(ui: &Ui, state: &DeckUi, menu_was_open: bool) -> bool {
    !busy(ui, state, menu_was_open) && ui.ctx().input(|i| ctrl_pressed(&i.events, Key::E))
        || !state.page.shown && page_asked(ui, state, menu_was_open).is_some()
        || state.tab_keys.wants_right
}

/// Ctrl and a digit from 1 to 4 this frame: a page of the right part. Not while a field
/// has the keyboard, and a key held down counts once.
pub fn page_asked(ui: &Ui, state: &DeckUi, menu_was_open: bool) -> Option<Page> {
    if busy(ui, state, menu_was_open) || ui.ctx().text_edit_focused() {
        return None;
    }
    let pressed = |wanted: Key| ui.ctx().input(|i| ctrl_pressed_once(&i.events, wanted));
    let pages = [
        (Key::Num1, Page::Stats),
        (Key::Num2, Page::Tasks),
        (Key::Num3, Page::Sessions),
        (Key::Num4, Page::Roadmap),
    ];
    pages
        .into_iter()
        .find(|(key, _)| pressed(*key))
        .map(|(_, page)| page)
}

/// Ctrl+Right (true) or Ctrl+Left (false) this frame, and whether the key was
/// held down for it: the part of the window that gets the keyboard. None in a
/// text field, where these keys go one word on.
pub fn part_asked(ui: &Ui) -> Option<(bool, bool)> {
    if ui.ctx().text_edit_focused() {
        return None;
    }
    ui.ctx().input(|i| {
        i.events.iter().find_map(|event| match event {
            egui::Event::Key {
                key: key @ (Key::ArrowRight | Key::ArrowLeft),
                pressed: true,
                repeat,
                modifiers,
                ..
            } if modifiers.command && !modifiers.shift && !modifiers.alt => {
                Some((*key == Key::ArrowRight, *repeat))
            }
            _ => None,
        })
    })
}

/// Ctrl+L this frame, read the same way: "One line for each chat" on or off.
/// Not while its switch is grey, and not in mini mode, which has no rows, so
/// nothing would show that the setting changed.
pub fn one_line_asked(ui: &Ui, state: &DeckUi, settings: &Settings, menu_was_open: bool) -> bool {
    !settings.mini && !busy(ui, state, menu_was_open) && one_line_pressed(ui, settings)
}

/// Ctrl+L in this window or menu. It is taken, so a menu and its submenu
/// that share the keys do not both act on it.
pub fn one_line_pressed(ui: &Ui, settings: &Settings) -> bool {
    settings.text
        && ui.input_mut(|i| {
            ctrl_pressed_once(&i.events, Key::L) && i.consume_key(Modifiers::COMMAND, Key::L)
        })
}

/// Ctrl+U this frame, read the same way: install the newer version.
pub fn update_asked(ui: &Ui, state: &DeckUi, menu_was_open: bool) -> bool {
    !busy(ui, state, menu_was_open) && ui.ctx().input(|i| ctrl_pressed(&i.events, Key::U))
}

/// The lines that can be picked, top to bottom.
pub fn picks(lines: &[Line]) -> Vec<Pick> {
    lines
        .iter()
        .filter_map(|line| match line {
            Line::Group(group) => Some(Pick::Group(group.key.clone())),
            Line::Chat(chat) => Some(Pick::Chat(chat.chat.id.to_string())),
            Line::Add(_) => Some(Pick::Add),
            Line::Space(space) => Some(projects::pick_of(space)),
            Line::HiddenSubs(line) => Some(subs::hidden::pick_of(line)),
            Line::Forgotten(_) | Line::Sub(_) => family::pick_of(line),
            Line::Hidden(_) => None,
        })
        .collect()
}

/// The shown chat that holds Quick access number `digit` (0 to 9), the one
/// `` Win+` `` and that digit opens. None when no chat holds it, or when
/// its chat is not among the `picks` (a hidden chat, or one inside a
/// folded group): nothing unfolds by itself.
pub fn quick_chat(digit: usize, held: &[quick_pins::Held], picks: &[Pick]) -> Option<Pick> {
    let session = quick_session(digit, held)?;
    picks
        .iter()
        .find(|pick| matches!(pick, Pick::Chat(id) if id == session))
        .cloned()
}

/// The chat that holds this Quick access number.
pub fn quick_session(digit: usize, held: &[quick_pins::Held]) -> Option<&str> {
    let slot = quick_pins::slot_of_key(&digit.to_string())?;
    held.iter().find(|h| h.slot == slot)?.session.as_deref()
}

/// The pick after (or before, `up`) the current one; the first or the last
/// when nothing is picked.
pub fn step<T: PartialEq + Clone>(picks: &[T], current: Option<&T>, up: bool) -> Option<T> {
    if picks.is_empty() {
        return None;
    }
    let at = current.and_then(|pick| picks.iter().position(|p| p == pick));
    let next = match (up, at) {
        (false, Some(at)) => (at + 1).min(picks.len() - 1),
        (false, None) => 0,
        (true, Some(at)) => at.saturating_sub(1),
        (true, None) => picks.len() - 1,
    };
    picks.get(next).cloned()
}

/// The one after `current`, or before it (`back`), round at the ends. None
/// when `current` is not among them.
pub fn step_round<T: PartialEq + Copy>(all: &[T], current: T, back: bool) -> Option<T> {
    let at = all.iter().position(|one| *one == current)?;
    let next = if back { at + all.len() - 1 } else { at + 1 };
    all.get(next % all.len()).copied()
}

/// The Menu key or Shift+F10 was pressed this frame.
pub fn menu_pressed(ui: &Ui, state: &mut DeckUi) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_APPS};
    // egui has no Menu key, so its state is read from Windows. It is the
    // state of this thread's keys, so only a focused window acts on it.
    let menu_down = unsafe { GetKeyState(i32::from(VK_APPS)) } < 0;
    let menu_pressed = menu_down && !state.menu_key_down;
    state.menu_key_down = menu_down;
    ui.ctx().input(|i| {
        let shift_f10 = i.events.iter().any(|event| {
            matches!(event, egui::Event::Key { key: Key::F10, pressed: true, modifiers, .. } if modifiers.shift)
        });
        (menu_pressed && i.focused) || shift_f10
    })
}

fn read(ui: &Ui, state: &mut DeckUi) -> Pressed {
    let menu = menu_pressed(ui, state);
    let entered = enter::pressed(ui);
    // A button that Tab went to has the Space.
    let on_a_button = ui.memory(|memory| memory.focused().is_some());
    ui.ctx().input(|i| Pressed {
        down: i.key_pressed(Key::ArrowDown),
        up: i.key_pressed(Key::ArrowUp),
        enter: entered == Some(Enter::Part),
        space: i.key_pressed(Key::Space) && !i.modifiers.any() && !on_a_button,
        open: entered == Some(Enter::Open),
        show_in_app: entered == Some(Enter::InApp),
        alt: i.modifiers.alt,
        rename: i.key_pressed(Key::F2),
        note: i.key_pressed(Key::N) && !i.modifiers.any(),
        keep: i.key_pressed(Key::K) && !i.modifiers.any(),
        tab: i.key_pressed(Key::T) && !i.modifiers.any(),
        show_hide: i.key_pressed(Key::H) && !i.modifiers.any(),
        copy: i.events.iter().any(|e| matches!(e, egui::Event::Copy)),
        menu,
        home: i.key_pressed(Key::Home),
        end: i.key_pressed(Key::End),
        left: i.key_pressed(Key::ArrowLeft),
        right: i.key_pressed(Key::ArrowRight),
        digit: (!i.modifiers.any())
            .then(|| NUMBER_KEYS.iter().position(|key| i.key_pressed(*key)))
            .flatten(),
        esc: i.key_pressed(Key::Escape),
        mini: i.modifiers.command && i.key_pressed(Key::M),
        quick: i.modifiers.command && i.key_pressed(Key::Comma),
    })
}

/// The keys of one frame. `menu_was_open`: a menu was open when the frame
/// began, so an Esc that closed it is not the list's.
pub fn keys(
    ui: &Ui,
    lines: &[Line],
    state: &mut DeckUi,
    to_host: &HostChannel,
    menu_was_open: bool,
    mini: bool,
) -> Asked {
    // A menu, a rename, a note box or a drag has the keys while it is on.
    let renamed = std::mem::take(&mut state.renamed);
    let busy = menu_was_open
        || egui::Popup::is_any_open(ui.ctx())
        || state.renaming.is_some()
        || state.noting.is_some()
        || state.answer_typing
        || renamed;
    if busy || state.drag.is_some() {
        return Asked::default();
    }
    let pressed = read(ui, state);
    let asked = Asked {
        give_back: pressed.esc,
        mini: pressed.mini,
        quick: pressed.quick,
        hide: false,
    };
    let mut picks = picks(lines);
    // The sub-sessions at the right are a list of their own.
    let at_right = subs::has_keys(state);
    if !at_right {
        picks.extend(state.servers.keyed.iter().map(|(pick, _)| pick.clone()));
    }
    let by_digit = pressed
        .digit
        .and_then(|n| subs::quick_pick(state, n, &quick_pins::held()?, &picks));
    if pressed.picks(by_digit.is_some()) {
        state.keyboard = true;
    }
    if pressed.alt && (pressed.up || pressed.down) {
        // Server lines and rows keep the server's order.
        let on_server = state
            .selected
            .as_ref()
            .is_some_and(|pick| state.servers.target(pick).is_some());
        // The Inbox keeps its own order.
        let inbox = state.news.tab == super::news::Tab::Inbox;
        if !on_server && !inbox {
            move_picked(state, lines, pressed.up);
        }
        return asked;
    }
    let next = if pressed.up || pressed.down {
        let marked = subs::marked_main(state, lines).map(Pick::Chat);
        let from = marked.as_ref().or(state.selected.as_ref());
        subs::between_lines(state, &picks, from, pressed.up)
            .or_else(|| step(&picks, from, pressed.up))
    } else if pressed.home {
        picks.first().cloned()
    } else if pressed.end {
        picks.last().cloned()
    } else {
        by_digit
    };
    if let Some(next) = next {
        state.selected = Some(next);
        state.scroll_to_selected = true;
    }
    if pressed.tab {
        chat_tabs::stay_picked(state);
    }
    if pressed.show_hide {
        subs::flip_picked(state);
    }
    if !at_right && subs::fold::by_key(ui, state, lines, mini) {
        return asked;
    }
    let Some(picked) = state.selected.clone().filter(|pick| picks.contains(pick)) else {
        if (pressed.left || pressed.right) && !at_right && ui.input(|i| i.modifiers.is_none()) {
            subs::from_the_list(ui, state, lines, pressed.right, mini);
        }
        open_the_tab(ui, state, &pressed, to_host, mini);
        return asked;
    };
    if pressed.left || pressed.right {
        let plain = ui.input(|i| i.modifiers.is_none());
        match &picked {
            Pick::Chat(id) | Pick::HiddenSubs(id) if plain && !at_right => {
                if let Some(next) = subs::buttons::beside(&state.subs.thin, &picked, pressed.right)
                {
                    state.selected = Some(next);
                    state.scroll_to_selected = true;
                    return asked;
                }
                if pressed.right {
                    subs::enter(ui, state, id, mini);
                    return asked;
                }
                let main = match &picked {
                    Pick::HiddenSubs(main) => Some(main.as_str()),
                    _ => subs::main_of(state, id),
                };
                let main = main.map(|main| Pick::Chat(main.to_string()));
                if let Some(main) = main.filter(|main| picks.contains(main)) {
                    state.selected = Some(main);
                    state.scroll_to_selected = true;
                    return asked;
                }
            }
            _ => fold_picked(lines, state, &picked, pressed.right),
        }
    }
    // The line of the hidden ones has no menu.
    if pressed.menu && !matches!(picked, Pick::HiddenSubs(_)) {
        state.menu_for = Some(picked.clone());
        state.scroll_to_selected = true;
    }
    if let Some(target) = state.servers.target(&picked).cloned() {
        // Enter opens the server's card on the Servers tab, or a terminal
        // in a chat's folder; Ctrl+C copies the name.
        if picked == servers::server_pick(&target.server) {
            if pressed.enter {
                servers::draw::open_card(state, &target.server);
            }
        } else if pressed.enter || pressed.open {
            let part = pressed.enter
                && matches!(&picked, Pick::Chat(id) if enter::has_part(ui, state, id, mini));
            if part {
                enter::to_part(ui, state);
            } else {
                servers::open_terminal(&target.server, target.folder.as_deref());
                if let Pick::Chat(id) = &picked {
                    inbox::opened(state, id);
                }
            }
        }
        if pressed.copy {
            let _ = clipboard::put_text(state.window as HWND, &target.title);
        }
        if let (true, Pick::Chat(id)) = (pressed.keep, &picked) {
            keep::toggle(&mut state.saved, id, &target.title);
        }
        return asked;
    }
    let own = family::Pressed {
        enter: pressed.enter,
        space: pressed.space,
        keep: pressed.keep,
        copy: pressed.copy,
    };
    if family::pressed(lines, state, &picked, &own, to_host) {
        return asked;
    }
    match picked {
        Pick::HiddenSubs(main) => {
            if pressed.enter || pressed.space {
                subs::hidden::bring_back(state, &main);
            }
        }
        Pick::Forgotten | Pick::Sub { .. } => {}
        Pick::Add => {
            if pressed.enter || pressed.space {
                state.add_open = !state.add_open;
            }
        }
        Pick::Space(key) => {
            let part = pressed.enter && !mini && enter::has_room(ui, state);
            if part {
                enter::to_part(ui, state);
            }
            let opens = pressed.open || pressed.enter && !part;
            projects::pressed(state, &key, (opens, pressed.copy));
        }
        Pick::Group(id) => {
            if pressed.enter || pressed.space {
                edit::fold_group(&mut state.saved, &id);
            }
            if pressed.rename {
                let name = state.saved.groups.iter().find(|g| g.id == id);
                if let Some(name) = name.map(|g| g.name.clone()) {
                    start_rename(state, &id, &name);
                }
            }
        }
        Pick::Chat(id) => {
            let line = lines.iter().find_map(|line| match line {
                Line::Chat(chat) if chat.chat.id == id => Some(chat),
                _ => None,
            });
            let Some(line) = line else {
                return asked;
            };
            if line.adding {
                // A chat under "Add a chat…" is kept, never opened.
                if pressed.enter || pressed.open || pressed.keep {
                    keep::set(&mut state.saved, &id, &line.chat.title, true);
                }
                return asked;
            }
            // A control of an answer card with the keyboard has its own Enter.
            let entered = pressed.enter && state.answer_focus.is_none();
            if line.stand_in {
                if entered || pressed.open {
                    subs::enter(ui, state, &id, mini);
                }
            } else if entered && enter::has_part(ui, state, &id, mini) {
                enter::to_part(ui, state);
            } else if entered || pressed.open {
                keep::open(&line.chat, to_host);
                inbox::opened(state, &id);
            }
            if pressed.show_in_app && menu::can_show_in_app(line) {
                open_app::show_in_app(&line.chat.id, &line.chat.title);
            }
            let app_chat =
                !line.stand_in && line.chat.terminal.is_none() && line.chat.away.is_none();
            if pressed.rename && app_chat {
                open_app::ask_rename(
                    &line.chat.id,
                    &line.chat.title,
                    line.chat.window.map(isize::from),
                );
            }
            if pressed.keep && keep::can_keep(line) {
                keep::toggle(&mut state.saved, &id, &line.chat.title);
            }
            if pressed.note && note::can_note(line) {
                note::start(state, &id);
            }
            if pressed.copy && !line.stand_in {
                let _ = clipboard::put_text(state.window as HWND, &line.chat.title);
            }
        }
    }
    asked
}

/// The picked line is not shown, but the right part shows it: the Enter keys
/// are for that tab.
fn open_the_tab(ui: &Ui, state: &mut DeckUi, pressed: &Pressed, to_host: &HostChannel, mini: bool) {
    if !(pressed.enter || pressed.open || pressed.show_in_app) {
        return;
    }
    let Some(of) = chat_tabs::picked_tab(state) else {
        return;
    };
    let chat = match &of {
        chat_tabs::Of::Chat(id) => Some(id.clone()),
        chat_tabs::Of::Space(_) => None,
    };
    if pressed.show_in_app {
        if let Some(id) = chat {
            enter::show_in_app(state, &id);
        }
    } else if pressed.enter && chat.is_some_and(|id| enter::has_part(ui, state, &id, mini)) {
        enter::to_part(ui, state);
    } else {
        chat_tabs::open_in_app(state, &of, to_host);
    }
}

/// Left folds the picked group, Right unfolds it; a line already that way
/// stays.
fn fold_picked(lines: &[Line], state: &mut DeckUi, picked: &Pick, open: bool) {
    if family::fold(state, picked, open) {
        return;
    }
    for line in lines {
        match (line, picked) {
            (Line::Group(g), Pick::Group(id)) if &g.key == id && g.folded == open => {
                edit::fold_group(&mut state.saved, id);
            }
            (Line::Add(_), Pick::Add) => state.add_open = open,
            _ => {}
        }
    }
}

/// The answer to `Alt+Up` and `Alt+Down` on a chat in "All chats".
pub const STAYS: &str = "In All chats the chat with the newest message stands on top. Move the chat into a group of your own to choose its place.";
/// The same answer does not come again sooner, while the key is held.
const STAYS_EVERY: Duration = Duration::from_secs(10);

/// Alt+Up or Alt+Down: a picked favorite moves one place inside Favorites,
/// and the numbers follow; a chat moves one place in its group, and a picked
/// group among the groups. In "All chats" the newest message decides.
pub(super) fn move_picked(state: &mut DeckUi, lines: &[Line], up: bool) {
    match state.selected.clone() {
        Some(Pick::Chat(key)) => {
            if group_order::step(state, lines, &key, up) == group_order::Stepped::Sorted {
                let told = state.stays_told;
                if told.is_none_or(|at| at.elapsed() >= STAYS_EVERY) {
                    state.stays_told = Some(Instant::now());
                    open_app::say(STAYS.to_string());
                }
                return;
            }
        }
        Some(Pick::Group(id)) => edit::step_group(&mut state.saved, &id, up),
        Some(Pick::Add | Pick::Space(_)) | None => {}
        Some(Pick::HiddenSubs(_) | Pick::Forgotten | Pick::Sub { .. }) => {}
    }
    state.scroll_to_selected = true;
}
