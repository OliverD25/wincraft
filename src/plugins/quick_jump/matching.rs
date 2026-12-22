//! Which open window a pin stands for, and what each slot shows. The open
//! windows come in as plain data, so the rules are tested without Windows.

use crate::core::renamed;
use crate::core::window_identity::{bare_title, exe_key, program_name, title_contains};

use super::pins::{key_of_slot, Pin, Slots, SLOTS};

/// One open app window, as read for matching and for the screens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Live {
    pub hwnd: isize,
    /// The program's full path.
    pub exe: String,
    pub app_id: Option<String>,
    /// The app's own title, which pins are matched by.
    pub title: String,
    /// What the user reads, a WindowNamer name among them.
    pub shown: String,
    /// The desktop's number from 1, in Task View order; None with one
    /// desktop or for a window shown on all of them.
    pub desktop: Option<usize>,
    /// The window is on a desktop other than the one on screen.
    pub other_desktop: bool,
    /// "Left", "Centre" or "Right"; None with one monitor.
    pub monitor: Option<String>,
    pub minimized: bool,
    /// The Claude chat a window of the Claude app shows (its `local_`
    /// sessionId), when the session files tell.
    pub chat: Option<String>,
}

impl Live {
    /// "Claude" for claude.exe.
    pub fn app_name(&self) -> String {
        program_name(&exe_key(&self.exe))
    }

    /// "Desktop 2 · Centre", leaving out what there is only one of.
    pub fn place(&self) -> String {
        place(self.desktop, self.monitor.as_deref())
    }

    /// A pin for this window, which matches it by its chat and its title
    /// for now.
    pub fn to_pin(&self) -> Pin {
        Pin {
            exe: self.exe.clone(),
            app_id: self.app_id.clone(),
            app_name: self.app_name(),
            title: bare_title(&self.title).to_string(),
            label: None,
            start: true,
            claude_session: self.chat.clone(),
            title_auto: true,
            hwnd: Some(self.hwnd),
            sure: true,
        }
    }
}

pub fn place(desktop: Option<usize>, monitor: Option<&str>) -> String {
    let desktop = desktop.map(|number| format!("Desktop {number}"));
    [desktop.as_deref(), monitor]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// Whether the window belongs to the pin's app: the same program file and,
/// when both have one, the same AppUserModelID, which keeps a browser's
/// web apps apart from the browser.
pub fn same_app(pin: &Pin, live: &Live) -> bool {
    exe_key(&pin.exe) == exe_key(&live.exe)
        && match (&pin.app_id, &live.app_id) {
            (Some(pinned), Some(open)) => renamed::group(pinned) == renamed::group(open),
            _ => true,
        }
}

/// The app's windows whose title holds the pin's text, in the order given
/// (top of the z-order first).
pub fn candidates<'a>(pin: &Pin, live: &'a [Live]) -> Vec<&'a Live> {
    live.iter()
        .filter(|window| same_app(pin, window))
        .filter(|window| {
            title_contains(&window.title, &pin.title) || title_contains(&window.shown, &pin.title)
        })
        .collect()
}

/// How `find_how` found a pin's window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// The window shows the pin's Claude chat.
    Chat,
    /// The window the pin had while it lives.
    Handle,
    /// Its title holds the pin's text.
    Title,
    /// The app's only window.
    Only,
}

/// The pin's window: the one that shows its Claude chat, else the one it
/// had while that lives, else the first of the app's windows whose title
/// holds the pin's text, else the app's only window.
///
/// A pin of a chat never takes a window that shows another chat, and once
/// the app's windows are known by their chats it skips the title rules,
/// so a window whose title holds the old chat name is not taken for it.
pub fn find_how<'a>(pin: &Pin, live: &'a [Live]) -> Option<(&'a Live, How)> {
    let app: Vec<&Live> = live.iter().filter(|window| same_app(pin, window)).collect();
    if let Some(chat) = pin.claude_session.as_deref() {
        if let Some(window) = app
            .iter()
            .find(|window| window.chat.as_deref() == Some(chat))
        {
            return Some((window, How::Chat));
        }
    }
    if let Some(hwnd) = pin.hwnd {
        if let Some(window) = app.iter().find(|window| window.hwnd == hwnd) {
            let other_chat = pin.claude_session.is_some() && window.chat.is_some();
            if !other_chat {
                return Some((window, How::Handle));
            }
        }
    }
    if pin.claude_session.is_some() {
        if app.iter().any(|window| window.chat.is_some()) {
            return None;
        }
        // Not known yet (the files are still being read): the title, but
        // never the app's only window, which is mostly its main window.
        return candidates(pin, live)
            .first()
            .map(|window| (*window, How::Title));
    }
    if let Some(first) = candidates(pin, live).first() {
        return Some((first, How::Title));
    }
    match app.as_slice() {
        [only] => Some((only, How::Only)),
        _ => None,
    }
}

pub fn find<'a>(pin: &Pin, live: &'a [Live]) -> Option<&'a Live> {
    find_how(pin, live).map(|(window, _)| window)
}

/// What the line under "Title contains" says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckTone {
    Success,
    Warning,
    Quiet,
}

pub fn check_line(count: usize) -> (String, CheckTone) {
    match count {
        0 => ("No open window matches".to_string(), CheckTone::Quiet),
        1 => ("Matches 1 open window".to_string(), CheckTone::Success),
        many => (
            format!("Matches {many} windows, the first one is used"),
            CheckTone::Warning,
        ),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    NotOpen,
    Open,
    /// The pin's window is the one in front.
    InFront,
}

/// One pin as the tip, the Quick access window and the palette show it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotView {
    pub slot: usize,
    /// The key that reaches the place: '1' to '0', or 'A' to 'Z'.
    pub key: char,
    pub state: State,
    /// The label, else the app's name.
    pub name: String,
    pub app_name: String,
    /// The open window's title, else the pin's title text.
    pub title: String,
    pub exe: String,
    pub app_id: Option<String>,
    /// "Desktop 2 · Centre" for an open window.
    pub place: String,
    pub hwnd: Option<isize>,
    /// "D3" when the window is on another desktop.
    pub badge: Option<String>,
    /// Not open, and a jump opens the pin's Claude chat by its link.
    pub opens_chat: bool,
}

impl SlotView {
    /// What a card that is not open says after the app's name, and the
    /// palette row under it.
    pub fn closed_note(&self) -> &'static str {
        if self.opens_chat {
            "opens the chat"
        } else {
            "not open"
        }
    }

    /// What the tip and Quick access call the pin: its label, else the
    /// window's title, else the app's name.
    pub fn title_line(&self) -> &str {
        if self.name != self.app_name {
            &self.name
        } else if !self.title.trim().is_empty() {
            &self.title
        } else {
            &self.app_name
        }
    }
}

/// Every pin, in order, with the window each one stands for now.
pub fn slot_views(slots: &Slots, live: &[Live], front: isize) -> Vec<SlotView> {
    slots
        .iter()
        .map(|(slot, pin)| {
            let key = key_of_slot(slot);
            let found = find(pin, live);
            let state = match found {
                Some(window) if window.hwnd == front => State::InFront,
                Some(_) => State::Open,
                None => State::NotOpen,
            };
            SlotView {
                slot,
                key,
                state,
                name: pin.name().to_string(),
                app_name: pin.app_name.clone(),
                title: found.map_or_else(|| pin.title.clone(), |window| window.shown.clone()),
                exe: pin.exe.clone(),
                app_id: pin.app_id.clone(),
                place: found.map(Live::place).unwrap_or_default(),
                hwnd: found.map(|window| window.hwnd),
                badge: found
                    .filter(|window| window.other_desktop)
                    .and_then(|window| window.desktop)
                    .map(|number| format!("D{number}")),
                opens_chat: found.is_none() && super::follow::opens_chat(pin),
            }
        })
        .collect()
}

/// "7 of 10 pinned"; "12 pinned" once a letter is used, as the letters
/// are not out of ten.
pub fn pinned_line(views: &[SlotView]) -> String {
    match views.iter().any(|view| super::pins::is_letter(view.slot)) {
        false => format!("{} of {SLOTS} pinned", views.len()),
        true => format!("{} pinned", views.len()),
    }
}

/// "3 of 10 windows", under "Open quick access" in the palette; "12
/// windows" once a letter is used.
pub fn windows_line(views: &[SlotView]) -> String {
    match views.iter().any(|view| super::pins::is_letter(view.slot)) {
        false => format!("{} of {SLOTS} windows", views.len()),
        true => format!("{} windows", views.len()),
    }
}

#[cfg(test)]
pub mod tests {
    use super::super::pins::tests::pin;
    use super::*;

    pub fn window(hwnd: isize, app: &str, title: &str) -> Live {
        Live {
            hwnd,
            exe: format!(r"C:\Apps\{app}.exe"),
            app_id: None,
            title: title.to_string(),
            shown: title.to_string(),
            desktop: None,
            other_desktop: false,
            monitor: None,
            minimized: false,
            chat: None,
        }
    }

    #[test]
    fn the_live_handle_wins_then_the_title_then_the_only_window() {
        let live = vec![
            window(1, "Chrome", "Mail - Google Chrome"),
            window(2, "Chrome", "Docs - Google Chrome"),
            window(3, "Claude", "Claude"),
        ];
        let mut docs = pin("Chrome", Some(2));
        docs.title = "Mail".to_string();
        assert_eq!(find(&docs, &live).map(|w| w.hwnd), Some(2), "handle");
        docs.hwnd = Some(99);
        assert_eq!(find(&docs, &live).map(|w| w.hwnd), Some(1), "title");
        docs.title = "Sheets".to_string();
        assert_eq!(find(&docs, &live), None, "two windows, none matches");
        let mut claude = pin("Claude", None);
        claude.title = "Something else".to_string();
        assert_eq!(find(&claude, &live).map(|w| w.hwnd), Some(3), "only one");
        assert_eq!(find(&pin("Code", None), &live), None);
    }

    #[test]
    fn a_web_app_is_not_its_browser() {
        let mut gemini = window(1, "Chrome", "Gemini");
        gemini.app_id = Some("Chrome._crx_gemini".to_string());
        let mut browser = window(2, "Chrome", "Gemini - Google Chrome");
        browser.app_id = Some("Chrome".to_string());
        let mut pinned = pin("Chrome", None);
        pinned.app_id = Some("Chrome._crx_gemini".to_string());
        pinned.title = "Gemini".to_string();
        let live = vec![browser, gemini];
        assert_eq!(find(&pinned, &live).map(|w| w.hwnd), Some(1));
    }

    #[test]
    fn a_renamed_window_matches_by_its_name_too() {
        let mut named = window(4, "Chrome", "Inbox - Google Chrome");
        named.shown = "Work mail".to_string();
        let mut pinned = pin("Chrome", None);
        pinned.title = "work mail".to_string();
        assert_eq!(candidates(&pinned, &[named]).len(), 1);
    }

    #[test]
    fn a_new_pin_drops_the_browser_name_from_the_title() {
        let mut live = window(5, "chrome", "Inbox - Gmail - Google Chrome");
        live.app_id = Some("Chrome".to_string());
        let made = live.to_pin();
        assert_eq!(made.title, "Inbox - Gmail");
        assert_eq!(made.app_name, "Chrome");
        assert_eq!(made.hwnd, Some(5));
        assert!(made.start);
    }

    #[test]
    fn the_check_line_says_how_many_windows_match() {
        assert_eq!(check_line(0).1, CheckTone::Quiet);
        assert_eq!(check_line(1).0, "Matches 1 open window");
        assert_eq!(
            check_line(3),
            (
                "Matches 3 windows, the first one is used".to_string(),
                CheckTone::Warning
            )
        );
    }

    #[test]
    fn each_pin_knows_whether_it_is_open_in_front_or_closed() {
        let mut slots = Slots::default();
        slots.add(pin("Claude", None));
        slots.add(pin("Chrome", None));
        slots.add(pin("Code", None));
        let mut far = window(2, "Chrome", "Docs");
        far.desktop = Some(3);
        far.other_desktop = true;
        far.monitor = Some("Left".to_string());
        let live = vec![window(1, "Claude", "Claude"), far];
        let views = slot_views(&slots, &live, 1);
        assert_eq!(views.len(), 3);
        assert_eq!(views[0].state, State::InFront);
        assert_eq!(views[1].state, State::Open);
        assert_eq!(views[1].badge.as_deref(), Some("D3"));
        assert_eq!(views[1].place, "Desktop 3 \u{b7} Left");
        assert_eq!(views[2].state, State::NotOpen);
        assert_eq!(views[2].hwnd, None);
        assert_eq!(views[2].key, '3');
        assert_eq!(views[0].badge, None, "this desktop needs no badge");
    }

    #[test]
    fn the_place_leaves_out_what_there_is_one_of() {
        assert_eq!(place(None, None), "");
        assert_eq!(place(Some(2), None), "Desktop 2");
        assert_eq!(place(None, Some("Centre")), "Centre");
        let at = |slot| SlotView {
            slot,
            ..SlotView::default()
        };
        let numbers: Vec<SlotView> = (0..7).map(at).collect();
        assert_eq!(pinned_line(&numbers), "7 of 10 pinned");
        assert_eq!(windows_line(&numbers), "7 of 10 windows");
        let mut both = numbers;
        both.push(at(12));
        assert_eq!(pinned_line(&both), "8 pinned");
        assert_eq!(windows_line(&both), "8 windows");
    }
}
