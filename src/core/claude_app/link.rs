//! The link that makes the Claude app's main window show a chat of the Claude
//! app on this PC: `claude://code/continue?session=<id>`. The id is the
//! session file's `local_` id. The app opens an empty new chat for any other
//! id, so only a `local_` id gets a link.

use std::sync::Mutex;
use std::time::Duration;

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub use deck_engine::claude::chat_link;

use super::{app_windows, poll, HOME_TITLE};
use crate::core::{instance, wide, window_actions, windows_list};

/// How long the home window gets to show before it is brought forward.
const FORWARD_WAIT: Duration = Duration::from_secs(3);
const FORWARD_STEP: Duration = Duration::from_millis(150);

/// The chat a link last showed in the main window, and that window once it
/// was found. The main window's title stays "Claude Home" whatever chat it
/// shows, so this is the only way to know which chat it holds; a chat the
/// user picks inside the app later is not seen.
static HOME_CHAT: Mutex<Option<(isize, String)>> = Mutex::new(None);

/// The main window and the chat a link last showed in it. The window is 0
/// until it was found.
pub fn home_chat() -> Option<(isize, String)> {
    HOME_CHAT.lock().ok().and_then(|home| home.clone())
}

/// Notes the chat a link shows; a window of 0 keeps the one found before,
/// which still is the main window when the app stayed open.
fn note_home(hwnd: isize, id: &str) {
    if let Ok(mut home) = HOME_CHAT.lock() {
        let hwnd = match home.as_ref() {
            Some((before, _)) if hwnd == 0 => *before,
            _ => hwnd,
        };
        *home = Some((hwnd, id.to_string()));
    }
}

/// Makes the app's main window show this chat. Returns false when the id has
/// no link or Windows could not open it. A test copy of WinCraft only reads,
/// so it opens nothing; unit tests start nothing.
pub fn show_chat(id: &str) -> bool {
    show_chat_then(id, || {})
}

/// `show_chat`, and `finished` runs once the home window was brought
/// forward (or its wait is over), or at once when nothing was opened.
pub fn show_chat_then(id: &str, finished: impl FnOnce() + Send + 'static) -> bool {
    let Some(link) = chat_link(id) else {
        log::warn!("Fleet: \"{id}\" is not an id the Claude app can open");
        finished();
        return false;
    };
    show_link_then(&link, id, finished)
}

/// The same for a page of the app that is no chat, by its own link. The
/// main window then shows none of the chats a link showed there before.
pub fn show_page_then(link: &str, finished: impl FnOnce() + Send + 'static) -> bool {
    if !link.starts_with("claude://") {
        log::warn!("Fleet: a link that is not the Claude app's was not opened");
        finished();
        return false;
    }
    show_link_then(link, "", finished)
}

fn show_link_then(link: &str, id: &str, finished: impl FnOnce() + Send + 'static) -> bool {
    if cfg!(test) || instance::is_test() {
        open_link(link);
        finished();
        return true;
    }
    if !open_link(link) {
        finished();
        return false;
    }
    note_home(0, id);
    let id = id.to_string();
    let spawned = std::thread::Builder::new()
        .name("claude-home-forward".into())
        .spawn(move || {
            bring_home_forward(&id);
            finished();
        });
    if let Err(err) = spawned {
        log::warn!("could not start the claude-home-forward thread: {err}");
    }
    true
}

/// Lets Windows open a link with the app that takes it: a chat's, or a web
/// page's in the browser. False when it
/// could not. A test copy of WinCraft only reads, so it opens nothing; unit
/// tests start nothing.
pub fn open_link(link: &str) -> bool {
    if cfg!(test) {
        return true;
    }
    if instance::is_test() {
        log::info!("read-only test instance: opening {link} skipped");
        return true;
    }
    log::info!("Fleet: opening {link}");
    let verb = wide("open");
    let target = wide(link);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as usize <= 32 {
        log::warn!(
            "Fleet: Windows could not open {link} (code {})",
            result as usize
        );
        return false;
    }
    true
}

/// Brings the window titled "Claude Home" forward once it shows, and notes
/// it as the window that shows chat `id`.
fn bring_home_forward(id: &str) {
    let home = poll(FORWARD_WAIT, FORWARD_STEP, || {
        app_windows()
            .into_iter()
            .find(|hwnd| windows_list::window_text(*hwnd) == HOME_TITLE)
    });
    if let Some(hwnd) = home {
        note_home(hwnd as isize, id);
        window_actions::activate(hwnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_link_of_the_claude_app_is_opened_and_the_wait_always_ends() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let ended = Arc::new(AtomicUsize::new(0));
        let opens = |link: &str| {
            let ended = Arc::clone(&ended);
            show_page_then(link, move || {
                ended.fetch_add(1, Ordering::SeqCst);
            })
        };
        assert!(opens("claude://code/project/garden"));
        assert!(!opens("file:///c:/windows/notepad.exe"));
        assert!(!opens(""));
        assert_eq!(ended.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn a_new_link_keeps_the_main_window_found_before() {
        note_home(0, "local_a");
        note_home(42, "local_a");
        note_home(0, "local_b");
        assert_eq!(home_chat(), Some((42, "local_b".to_string())));
        note_home(43, "local_c");
        assert_eq!(home_chat(), Some((43, "local_c".to_string())));
    }
}
