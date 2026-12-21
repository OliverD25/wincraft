//! Keeps the attention marks in their file (`attention::saved`). Runs
//! without the Host borrow, like the shell hook, because the marks live
//! outside Host.

use super::*;
use crate::core::attention::saved::{self, Flashes};
use crate::core::write_later;

thread_local! {
    /// What the file holds.
    static ON_DISK: RefCell<Flashes> = RefCell::new(Flashes::default());
    static TIMER_ON: Cell<bool> = const { Cell::new(false) };
    static OFF: Cell<bool> = const { Cell::new(false) };
}

/// A test scene marked a window: this run saves nothing, so the mark is not
/// there in the next scene.
pub(super) fn save_nothing() {
    OFF.with(|off| off.set(true));
}

/// At start: the marks of the last run whose windows are still there. A
/// missing or broken file means no marks.
pub(super) fn load() {
    let Ok(text) = std::fs::read_to_string(saved::path()) else {
        return;
    };
    let foreground = unsafe { GetForegroundWindow() } as isize;
    match saved::surviving(&text, foreground, saved::owner) {
        Ok(flashes) => {
            log::info!(
                "attention: {} marks and {} windows that flashed in a burst kept from the last run",
                flashes.marked.len(),
                flashes.quiet.len()
            );
            ATTENTION.with(|attention| attention.borrow_mut().bring_back(&flashes));
            let kept = saved::to_json(&flashes, saved::owner);
            if kept != text {
                write_later::write_later(saved::path(), kept, "the attention marks");
            }
            ON_DISK.with(|on_disk| *on_disk.borrow_mut() = flashes);
        }
        Err(err) => log::warn!("the attention marks of the last run could not be read: {err}"),
    }
}

/// The marks may have changed: they are saved `MARKS_SAVE_MS` later, once
/// for all changes until then, so a storm of flashes is a few writes.
pub(super) fn changed() {
    let hwnd = HOST_WINDOW.with(Cell::get);
    if hwnd.is_null() || OFF.with(Cell::get) || TIMER_ON.with(Cell::get) || unsaved().is_none() {
        return;
    }
    let started = unsafe { SetTimer(hwnd, MARKS_TIMER, MARKS_SAVE_MS, None) } != 0;
    TIMER_ON.with(|on| on.set(started));
}

pub(super) fn on_timer(hwnd: HWND) {
    unsafe { KillTimer(hwnd, MARKS_TIMER) };
    TIMER_ON.with(|on| on.set(false));
    if let Some(flashes) = unsaved() {
        let text = saved::to_json(&flashes, saved::owner);
        write_later::write_later(saved::path(), text, "the attention marks");
        ON_DISK.with(|on_disk| *on_disk.borrow_mut() = flashes);
    }
}

/// WinCraft ends, or may be ended by Windows: the file is right before this
/// returns, so a new version started after it reads the newest marks.
pub(super) fn save_now() {
    if HOST_WINDOW.with(Cell::get).is_null() || OFF.with(Cell::get) {
        return;
    }
    let result = match unsaved() {
        Some(flashes) => {
            let text = saved::to_json(&flashes, saved::owner);
            let result = write_later::write_now(&saved::path(), &text);
            ON_DISK.with(|on_disk| *on_disk.borrow_mut() = flashes);
            result
        }
        None => write_later::finish(&saved::path()),
    };
    if let Err(err) = result {
        log::error!("could not save the attention marks: {err}");
    }
}

/// The marks now, when the file does not hold them yet.
fn unsaved() -> Option<Flashes> {
    let flashes = ATTENTION.with(|attention| attention.borrow().flashes());
    ON_DISK.with(|on_disk| (*on_disk.borrow() != flashes).then_some(flashes))
}
