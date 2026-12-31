//! The pure rules of "Live in the tray": the menu of Fleet's tray
//! icon, its tooltip and badge, when a click hides the window, and the
//! window style that keeps it out of the taskbar and Alt+Tab.

use deck_engine::view::inbox::Counts;
use windows_sys::Win32::UI::WindowsAndMessaging::{WS_EX_APPWINDOW, WS_EX_TOOLWINDOW};

use crate::core::off_taskbar;

use super::super::inbox;
use crate::core::app::app;
use crate::core::plugin_tray::Badge;
use crate::core::tray::MenuItem;

/// The ids of the tray icon's menu entries, apart from the hotkey and
/// tray action ids (1 and 2) that `on_tray_action` also hears.
pub const MENU_SHOW: u32 = 11;
pub const MENU_HIDE: u32 = 12;
pub const MENU_MINI: u32 = 13;
pub const MENU_QUICK: u32 = 14;
pub const MENU_SETTINGS: u32 = 15;
pub const MENU_INBOX: u32 = 16;

pub const SHOW_LABEL: &str = "Show Fleet";
pub const HIDE_LABEL: &str = "Hide Fleet";
pub const MINI_LABEL: &str = "Mini mode";
pub const QUICK_LABEL: &str = "Quick settings\u{2026}";
pub const SETTINGS_LABEL: &str = "All settings\u{2026}";

/// The right-click menu: Show or Hide, Inbox, Mini mode with its tick, a line,
/// Quick settings and All settings. Quit stays on WinCraft's own icon. Where
/// the deck is the whole app (`alone`) the host adds Settings, the update
/// check and Quit below, and All settings is left out: it would be a second
/// entry for the same window.
pub fn menu(shown: bool, mini: bool, alone: bool) -> Vec<MenuItem> {
    let entry = |id: u32, label: &str, checked: bool| MenuItem::Entry {
        id,
        label: app().list_words(label),
        checked,
    };
    let mut items = vec![
        if shown {
            entry(MENU_HIDE, HIDE_LABEL, false)
        } else {
            entry(MENU_SHOW, SHOW_LABEL, false)
        },
        MenuItem::Entry {
            id: MENU_INBOX,
            label: inbox::TAB.to_string(),
            checked: false,
        },
        entry(MENU_MINI, MINI_LABEL, mini),
        MenuItem::Separator,
        entry(MENU_QUICK, QUICK_LABEL, false),
    ];
    if !alone {
        items.push(entry(MENU_SETTINGS, SETTINGS_LABEL, false));
    }
    items
}

/// The tooltip of Fleet's icon: "Fleet — 2 chats ask you, 11 with new
/// replies" while the count is on and there is something to say, else the
/// plain name.
pub fn tip(count_on: bool, count: Option<Counts>) -> String {
    inbox::icons::tray_tip(count_on, count.unwrap_or_default())
        .map(|text| text.replacen(app().name, app().list_name, 1))
        .unwrap_or_else(|| app().list_name.to_string())
}

/// The number on the icon, while the count is on.
pub fn badge(count_on: bool, count: Option<Counts>) -> Option<Badge> {
    count.filter(|_| count_on).and_then(inbox::icons::badge)
}

/// Whether Fleet counts as in front for the show-or-hide toggle. A
/// click on the tray icon puts the taskbar in front first, so there the
/// window the list saw in front last counts.
pub fn in_front(
    deck: isize,
    front: isize,
    front_is_taskbar: bool,
    seen_last: Option<isize>,
    from_tray: bool,
) -> bool {
    deck != 0 && (front == deck || (from_tray && front_is_taskbar && seen_last == Some(deck)))
}

/// The same rule as the hotkey: a shown window in front hides (or closes
/// with "Live in the tray" off); anything else brings it forward. A
/// command that only shows it never hides it.
pub fn hides(shown: bool, in_front: bool, keep_open: bool) -> bool {
    shown && in_front && !keep_open
}

/// The window's extended style: a tool window has no taskbar button and no
/// Alt+Tab entry, and `WS_EX_APPWINDOW` would put both back.
pub fn ex_style(current: u32, live_in_tray: bool) -> u32 {
    if live_in_tray {
        off_taskbar::without_button(current)
    } else {
        (current & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW
    }
}

/// What `keep_style` does on one frame of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StylePlan {
    /// The real style differs from what the setting asks: set it again.
    pub set: bool,
    /// The setting or the window is new: give or take the taskbar button.
    pub taskbar: bool,
    /// The style was right once and was lost since (winit writes its own
    /// style on any change of its window flags, such as the pin).
    pub lost: bool,
}

/// Decides from the window's real extended style, not only from what was
/// done before: `styled` is the window and setting styled last.
pub fn style_plan(
    styled: Option<(isize, bool)>,
    hwnd: isize,
    live: bool,
    current: u32,
) -> StylePlan {
    let set = ex_style(current, live) != current;
    let changed = styled != Some((hwnd, live));
    StylePlan {
        set,
        taskbar: changed,
        lost: set && !changed,
    }
}
