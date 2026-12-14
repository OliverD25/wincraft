//! Which keys are held right now, read straight from Windows.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_CONTROL, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};

/// True while the key `vk` is held down.
pub fn key_down(vk: impl Into<u32>) -> bool {
    (unsafe { GetAsyncKeyState(vk.into() as i32) } as u16 & 0x8000) != 0
}

/// The modifiers held right now, as `MOD_*` bits.
pub fn modifiers_now() -> u32 {
    let mut modifiers = 0;
    if key_down(VK_LWIN) || key_down(VK_RWIN) {
        modifiers |= MOD_WIN;
    }
    if key_down(VK_MENU) {
        modifiers |= MOD_ALT;
    }
    if key_down(VK_CONTROL) {
        modifiers |= MOD_CONTROL;
    }
    if key_down(VK_SHIFT) {
        modifiers |= MOD_SHIFT;
    }
    modifiers
}
