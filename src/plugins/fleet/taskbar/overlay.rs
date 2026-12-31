//! The number of the Inbox on Fleet's taskbar button, as the small picture
//! Windows lays over a button's icon (`SetOverlayIcon`).
//!
//! Windows forgets it with the button: when the window hides, or when
//! Explorer starts again. It tells a window that its button is there with
//! the message "TaskbarButtonCreated", so the number is sent then, and after
//! that only when it changed. All of this is on the window's thread.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;

use windows_sys::core::{w, IUnknown_Vtbl, GUID, HRESULT, PCWSTR};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    RegisterWindowMessageW, HICON, WM_NCDESTROY, WM_SHOWWINDOW,
};

use deck_engine::view::inbox::Counts;

use crate::core::com;
use crate::core::plugin_tray::{self, badge, Badge, Place};
use crate::core::wide;

use super::super::full_screen::shell;
use super::super::inbox::icons;

const IID_ITASKBAR_LIST3: GUID = GUID::from_u128(0xea1afb91_9e28_4b86_90e9_9e9f8a5eefaf);
const SUBCLASS_ID: usize = 0x5743_4F56;

#[repr(C)]
struct ITaskbarList3Vtbl {
    _base: IUnknown_Vtbl,
    /// From `HrInit` to `ThumbBarSetImageList`.
    _others: [usize; 15],
    set_overlay_icon: unsafe extern "system" fn(*mut c_void, HWND, HICON, PCWSTR) -> HRESULT,
}

/// The button of a window; `made` differs when Windows made it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Button {
    window: isize,
    made: u32,
}

thread_local! {
    static CREATED: Cell<u32> = const { Cell::new(0) };
    static MADE: Cell<u32> = const { Cell::new(0) };
    static BUTTON: Cell<Option<Button>> = const { Cell::new(None) };
    static OVERLAY: RefCell<Overlay> = const { RefCell::new(Overlay::new()) };
}

/// Listens for the window's button from now on. Call it before the window
/// shows, on its own thread; a second call does nothing new.
pub fn watch(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    CREATED.set(unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) });
    if unsafe { SetWindowSubclass(hwnd as HWND, Some(proc), SUBCLASS_ID, 0) } == 0 {
        log::warn!("Fleet: its taskbar button gets no number");
    }
}

unsafe extern "system" fn proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let gone = || {
        if BUTTON.get().is_some_and(|b| b.window == hwnd as isize) {
            BUTTON.set(None);
        }
    };
    match message {
        WM_SHOWWINDOW if wparam == 0 => gone(),
        WM_NCDESTROY => {
            gone();
            unsafe { RemoveWindowSubclass(hwnd, Some(proc), SUBCLASS_ID) };
        }
        _ if message != 0 && message == CREATED.get() => {
            let made = MADE.get().wrapping_add(1);
            MADE.set(made);
            BUTTON.set(Some(Button {
                window: hwnd as isize,
                made,
            }));
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

/// Shows the number on the button, when there is one. Windows may call back
/// into this thread meanwhile, so no Fleet lock may be held.
pub fn show(counts: Counts) {
    OVERLAY.with(|overlay| {
        if let Ok(mut overlay) = overlay.try_borrow_mut() {
            let size = plugin_tray::tray_size();
            overlay.show(BUTTON.get(), counts, size, &mut Windows);
        }
    });
}

/// The one call to Windows, so a test can stand in for it.
trait Taskbar {
    /// A null icon takes the number away.
    fn set(&mut self, window: isize, icon: HICON, words: &str) -> Result<(), HRESULT>;
}

struct Windows;

impl Taskbar for Windows {
    fn set(&mut self, window: isize, icon: HICON, words: &str) -> Result<(), HRESULT> {
        let list = shell::taskbar_list(&IID_ITASKBAR_LIST3)?;
        let vtable = unsafe { list.vtable::<ITaskbarList3Vtbl>() };
        let words = wide(words);
        com::check(unsafe {
            (vtable.set_overlay_icon)(list.as_raw(), window as HWND, icon, words.as_ptr())
        })
    }
}

/// An icon that is freed when it goes.
struct Icon(HICON);

impl Drop for Icon {
    fn drop(&mut self) {
        plugin_tray::free(self.0);
    }
}

fn picture(badge: Badge, size: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    badge::draw(&mut pixels, size, badge, Place::Whole);
    pixels
}

/// What a button shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sent {
    button: Button,
    badge: Option<Badge>,
    size: u32,
}

struct Overlay {
    sent: Option<Sent>,
    icon: Option<Icon>,
    /// The last call failed, and the log says so.
    refused: bool,
}

impl Overlay {
    const fn new() -> Self {
        Self {
            sent: None,
            icon: None,
            refused: false,
        }
    }

    fn show(
        &mut self,
        button: Option<Button>,
        counts: Counts,
        size: u32,
        taskbar: &mut impl Taskbar,
    ) {
        let Some(button) = button else {
            self.sent = None;
            self.icon = None;
            return;
        };
        let badge = icons::badge(counts);
        let now = Sent {
            button,
            badge,
            size,
        };
        if self.sent == Some(now) {
            return;
        }
        let before = self.sent.replace(now).filter(|was| was.button == button);
        if badge.is_none() && before.is_none_or(|was| was.badge.is_none()) {
            // A new button has no number yet.
            self.icon = None;
            return;
        }
        let icon = badge.map(|badge| Icon(plugin_tray::icon_of(&picture(badge, size), size)));
        let words = badge.map(|_| icons::badge_words(counts));
        let handle = icon.as_ref().map_or(std::ptr::null_mut(), |icon| icon.0);
        let said = taskbar.set(button.window, handle, &words.unwrap_or_default());
        self.icon = icon;
        if let Err(hr) = said {
            if !self.refused {
                log::warn!(
                    "Fleet: its taskbar button did not take the number ({})",
                    com::hex(hr)
                );
            }
        }
        self.refused = said.is_err();
    }
}

#[cfg(test)]
mod tests;
