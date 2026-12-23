//! Puts the cursor into the text box of the chat that was just opened, so
//! the user can paste at once. It only moves the keyboard focus, with UI
//! Automation: no click, no key and no text. It waits a short while for the
//! chat's window to come to the front and for its page, and it stops as
//! soon as the user goes to another window.
//!
//! The box is found by what it is, not by its name, which changes with the
//! app's version and language: an edit box of the class `ProseMirror` that
//! is not inside a pane. The reply box of a thread at the side is the same
//! kind of box, but in a pane (seen in the Claude app 19.39161).

use std::time::{Duration, Instant};

use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::on_com_thread;
use crate::core::com::ComPtr;
use crate::core::instance;
use crate::core::uia::{self, Automation};

const BOX_CLASS: &str = "ProseMirror";
/// How long the window and its page get. A page that was not there yet
/// takes a second or two.
const WAIT: Duration = Duration::from_secs(5);
const STEP: Duration = Duration::from_millis(200);
/// After its link the main window may still show the chat from before.
const LINK_WAIT: Duration = Duration::from_millis(600);
/// How far up from a box a pane is looked for.
const UP: usize = 30;

/// Where the opened chat shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Its own window.
    Window(isize),
    /// The app's main window, once a link shows this chat there.
    Main(String),
}

impl Place {
    fn window(&self) -> Option<isize> {
        match self {
            Place::Window(window) => Some(*window),
            Place::Main(id) => super::link::home_chat()
                .filter(|(window, shown)| *window != 0 && shown == id)
                .map(|(window, _)| window),
        }
    }
}

/// What is known about an edit box of the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Facts {
    class: String,
    in_pane: bool,
}

/// The chat's own box: the only one of its kind outside a pane. None when
/// there is none, or when it is not clear which one it is.
fn choose(boxes: &[Facts]) -> Option<usize> {
    let mut own = boxes
        .iter()
        .enumerate()
        .filter(|(_, facts)| facts.class.contains(BOX_CLASS) && !facts.in_pane);
    let (at, _) = own.next()?;
    own.next().is_none().then_some(at)
}

/// What to do at one look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// The window is not in front yet, or its box is not there.
    Wait,
    /// Look for the box and give it the focus.
    Find,
    Stop,
}

/// The window's story over the looks.
#[derive(Default)]
struct Watch {
    was_in_front: bool,
}

impl Watch {
    /// `in_front`: the chat's window has the foreground. `alive`: the box
    /// that got the focus is still on the page; None before that.
    fn next(&mut self, in_front: bool, alive: Option<bool>) -> Next {
        if !in_front {
            // The user went somewhere else.
            return if self.was_in_front {
                Next::Stop
            } else {
                Next::Wait
            };
        }
        self.was_in_front = true;
        match alive {
            // From here on the focus is the user's.
            Some(true) => Next::Wait,
            // A new page came with a new box.
            Some(false) | None => Next::Find,
        }
    }
}

fn is_in_pane(automation: &Automation, element: &ComPtr) -> bool {
    let mut at = automation.parent(element);
    for _ in 0..UP {
        let Some(here) = at else {
            return false;
        };
        match uia::control_type(&here) {
            Some(uia::CONTROL_PANE) => return true,
            Some(uia::CONTROL_DOCUMENT) => return false,
            _ => at = automation.parent(&here),
        }
    }
    false
}

fn find(automation: &Automation, window: isize) -> Option<ComPtr> {
    let root = automation.element_from_handle(window as _).ok()?;
    let mut boxes = automation.find_type(&root, uia::CONTROL_EDIT);
    let facts: Vec<Facts> = boxes
        .iter()
        .map(|found| {
            let class = uia::class_name(found).unwrap_or_default();
            Facts {
                in_pane: class.contains(BOX_CLASS) && is_in_pane(automation, found),
                class,
            }
        })
        .collect();
    choose(&facts).map(|at| boxes.swap_remove(at))
}

/// Looks until the wait is over; true when the box got the focus.
fn follow(automation: &Automation, place: &Place) -> bool {
    let started = Instant::now();
    let mut watch = Watch::default();
    let mut given: Option<ComPtr> = None;
    while started.elapsed() < WAIT {
        let window = place.window();
        let front = unsafe { GetForegroundWindow() } as isize;
        let in_front = window == Some(front);
        // A box that left the page no longer answers.
        let alive = given.as_ref().map(|given| uia::has_focus(given).is_some());
        match watch.next(in_front, alive) {
            Next::Stop => break,
            Next::Wait => {}
            Next::Find => {
                if let Some(found) = find(automation, front) {
                    // The look took a moment: is the window still in front?
                    if unsafe { GetForegroundWindow() } as isize != front {
                        break;
                    }
                    match uia::set_focus(&found) {
                        Ok(()) => given = Some(found),
                        Err(reason) => log::info!("Fleet: the chat's text box: {reason}"),
                    }
                }
            }
        }
        // In its own window the page does not change any more.
        let settled = matches!(place, Place::Window(_))
            && given.as_ref().and_then(uia::has_focus) == Some(true);
        if settled {
            break;
        }
        std::thread::sleep(STEP);
    }
    given.is_some()
}

/// Puts the cursor into the text box of the chat at `place`, on a thread of
/// its own. When the box is not found nothing happens. A test copy of the
/// app only reads, and unit tests start nothing.
pub fn focus(place: Place) {
    if cfg!(test) || instance::is_test() {
        return;
    }
    on_com_thread(
        String::new(),
        String::new(),
        |_| {},
        move |_| {
            if matches!(place, Place::Main(_)) {
                std::thread::sleep(LINK_WAIT);
            }
            match Automation::new() {
                Ok(automation) => {
                    let found = follow(&automation, &place);
                    log::info!("Fleet: the cursor in the chat's text box: {found}");
                }
                Err(reason) => log::warn!("Fleet: the chat's text box: {reason}"),
            }
            Ok(None)
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(class: &str, in_pane: bool) -> Facts {
        Facts {
            class: class.to_string(),
            in_pane,
        }
    }

    #[test]
    fn the_chats_own_box_is_the_one_outside_a_pane() {
        let prompt = facts("tiptap ProseMirror", false);
        let reply = facts("tiptap ProseMirror", true);
        let question = facts("cds-reset cds-question-field", false);
        let search = facts("cds-input cds-reset", true);
        assert_eq!(choose(std::slice::from_ref(&prompt)), Some(0));
        let all = [question.clone(), search, reply.clone(), prompt.clone()];
        assert_eq!(choose(&all), Some(3));
        assert_eq!(choose(&[question, reply]), None);
        assert_eq!(choose(&[]), None);
    }

    #[test]
    fn two_boxes_that_fit_get_no_focus() {
        let prompt = facts("tiptap ProseMirror", false);
        assert_eq!(choose(&[prompt.clone(), prompt]), None);
    }

    #[test]
    fn it_waits_for_the_window_and_stops_when_the_user_leaves() {
        let mut watch = Watch::default();
        assert_eq!(watch.next(false, None), Next::Wait);
        assert_eq!(watch.next(true, None), Next::Find);
        assert_eq!(watch.next(false, None), Next::Stop);
    }

    #[test]
    fn a_box_that_got_the_focus_is_left_alone_until_its_page_goes() {
        let mut watch = Watch::default();
        assert_eq!(watch.next(true, None), Next::Find);
        assert_eq!(watch.next(true, Some(true)), Next::Wait);
        assert_eq!(watch.next(true, Some(false)), Next::Find);
        assert_eq!(watch.next(false, Some(true)), Next::Stop);
    }

    #[test]
    fn a_chat_in_the_main_window_waits_for_its_link() {
        let place = Place::Main("local_no-link-showed-this".to_string());
        assert_eq!(place.window(), None);
        assert_eq!(Place::Window(7).window(), Some(7));
    }

    /// `PROMPT_WINDOW=<hwnd>`: looks for the box and changes nothing.
    #[test]
    #[ignore = "reads a real window of the Claude app"]
    fn finds_the_box_of_a_real_window() {
        let window = std::env::var("PROMPT_WINDOW").unwrap().parse().unwrap();
        unsafe {
            windows_sys::Win32::System::Com::CoInitializeEx(
                std::ptr::null(),
                windows_sys::Win32::System::Com::COINIT_MULTITHREADED as u32,
            )
        };
        let automation = Automation::new().unwrap();
        let started = Instant::now();
        let found = find(&automation, window);
        println!(
            "found {} in {} ms, name {:?}",
            found.is_some(),
            started.elapsed().as_millis(),
            found.as_ref().and_then(uia::name)
        );
        assert!(found.is_some());
    }

    /// `PROMPT_WINDOW=<hwnd>`: brings the window to the front, moves the
    /// focus to a button (which is not pressed), then to the box, reads it
    /// back, and brings the window that was in front before back.
    #[test]
    #[ignore = "moves the focus in a real window of the Claude app"]
    fn focuses_the_box_of_a_real_window() {
        let window = std::env::var("PROMPT_WINDOW").unwrap().parse().unwrap();
        unsafe {
            windows_sys::Win32::System::Com::CoInitializeEx(
                std::ptr::null(),
                windows_sys::Win32::System::Com::COINIT_MULTITHREADED as u32,
            )
        };
        struct Back(isize);
        impl Drop for Back {
            fn drop(&mut self) {
                crate::core::window_actions::activate(self.0 as _);
            }
        }
        let _back = Back(unsafe { GetForegroundWindow() } as isize);
        crate::core::window_actions::activate(window as _);
        std::thread::sleep(3 * STEP);
        assert_eq!(unsafe { GetForegroundWindow() } as isize, window);
        let automation = Automation::new().unwrap();
        let root = automation.element_from_handle(window as _).unwrap();
        let away = automation
            .find_type(&root, uia::CONTROL_BUTTON)
            .into_iter()
            .take(10)
            .any(|button| {
                uia::set_focus(&button).is_ok() && {
                    std::thread::sleep(STEP);
                    uia::has_focus(&button) == Some(true)
                }
            });
        let before = find(&automation, window).unwrap();
        println!("moved away: {away}, box: {:?}", uia::has_focus(&before));
        assert_eq!(uia::has_focus(&before), Some(false));
        assert!(follow(&automation, &Place::Window(window)));
        std::thread::sleep(STEP);
        let found = find(&automation, window).unwrap();
        println!("the box has the focus: {:?}", uia::has_focus(&found));
        assert_eq!(uia::has_focus(&found), Some(true));
    }
}
