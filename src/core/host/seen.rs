//! "Mark all as seen": clears the orange marks of WindowDeck and tells
//! Windows that these windows stopped flashing, so their taskbar buttons can
//! lose the orange: the marked windows, the ones that flashed in a burst and
//! so got no mark, and every window of the app the strip shows. WinCraft
//! never does it by itself (Principle 1).

use super::*;
use crate::core::app::app;
use crate::core::attention;
use windows_sys::Win32::UI::WindowsAndMessaging::IsWindow;

impl Host {
    /// Ctrl+M in the strip, with the windows of the app it shows, or the
    /// palette command (None). The strip answers on its own screen, so the
    /// palette gets a balloon instead.
    pub(super) fn mark_all_seen(&mut self, strip: Option<&[isize]>) {
        let seen = ATTENTION.with(|attention| {
            attention
                .borrow_mut()
                .mark_all_seen(strip.unwrap_or_default())
        });
        let open = still_open(&seen.windows);
        let stopped = attention::stop_flashing(&open, instance::is_test());
        log::info!(
            "attention: marked {} windows as seen; {} more had flashed in a burst; {stopped} windows told to stop flashing",
            seen.marked.len(),
            seen.quiet
        );
        crate::detailed!(
            "attention: marked as seen: {}; told to stop: {}",
            hex_list(&seen.marked),
            hex_list(&open)
        );
        // A grouped button was once still orange a second after its last
        // window was told to stop, so the same key press tells them twice.
        if stopped > 0 && !self.hwnd.is_null() {
            ATTENTION.with(|attention| attention.borrow_mut().repeat_stop(&open));
            unsafe { SetTimer(self.hwnd, SEEN_TIMER, SEEN_AGAIN_MS, None) };
        }
        marks::changed();
        if !seen.marked.is_empty() || seen.quiet > 0 {
            refresh_arrange();
        }
        if strip.is_some() {
            self.to_ui.send(UiCommand::ArrangeMarked {
                windows: seen.marked,
                stopped,
                undone: false,
            });
        } else {
            let line = attention::marked_line(seen.marked.len(), stopped);
            self.tray
                .balloon(app().name, &format!("{}.", line.trim_end_matches('.')));
        }
    }

    /// Ctrl+Z on that line: the marks come back on the windows that still
    /// exist. The taskbar buttons stay as they are.
    pub(super) fn restore_marks(&mut self, windows: &[isize]) {
        let alive = still_open(windows);
        ATTENTION.with(|attention| attention.borrow_mut().restore(&alive));
        marks::changed();
        log::info!("attention: put the marks back on {} windows", alive.len());
        refresh_arrange();
        self.to_ui.send(UiCommand::ArrangeMarked {
            windows: Vec::new(),
            stopped: 0,
            undone: true,
        });
    }
}

/// The second stop, a second after the key press, for the same windows. A
/// window that flashed again since is not among them.
pub(super) fn stop_again(hwnd: HWND) {
    unsafe { KillTimer(hwnd, SEEN_TIMER) };
    let windows = ATTENTION.with(|attention| attention.borrow_mut().take_stop_again());
    let stopped = attention::stop_flashing(&still_open(&windows), instance::is_test());
    log::info!("attention: {stopped} windows told to stop flashing a second time");
}

fn still_open(windows: &[isize]) -> Vec<isize> {
    windows
        .iter()
        .copied()
        .filter(|hwnd| unsafe { IsWindow(*hwnd as HWND) } != 0)
        .collect()
}

fn hex_list(windows: &[isize]) -> String {
    let names: Vec<String> = windows.iter().map(|hwnd| format!("{hwnd:#x}")).collect();
    names.join(", ")
}
