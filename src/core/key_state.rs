//! Which keys are held right now, read straight from Windows.

use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, GetThreadDesktop, GetUserObjectInformationW, OpenInputDesktop,
    DESKTOP_READOBJECTS, HDESK, UOI_NAME,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_CONTROL, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};

/// True while the key `vk` is held down.
pub fn key_down(vk: impl Into<u32>) -> bool {
    (unsafe { GetAsyncKeyState(vk.into() as i32) } as u16 & 0x8000) != 0
}

/// Whether the keyboard belongs to the desktop of this program. While the PC
/// is locked, or Windows asks for an administrator's yes, it does not, and
/// every key looks let go. Ask it after the keys: then a desktop that comes
/// in between is seen too.
pub fn is_ours() -> bool {
    let name = |desktop: HDESK| {
        let mut name = [0u16; 64];
        let size = std::mem::size_of_val(&name) as u32;
        let to = name.as_mut_ptr().cast();
        let got =
            unsafe { GetUserObjectInformationW(desktop, UOI_NAME, to, size, std::ptr::null_mut()) };
        (got != 0).then_some(name)
    };
    let input = unsafe { OpenInputDesktop(0, 0, DESKTOP_READOBJECTS) };
    if input.is_null() {
        return false;
    }
    let same = name(input) == name(unsafe { GetThreadDesktop(GetCurrentThreadId()) });
    unsafe { CloseDesktop(input) };
    same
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

/// The key of a top-row digit.
pub fn digit_key(digit: impl Into<u32>) -> egui::Key {
    use egui::Key;
    [
        Key::Num0,
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
        Key::Num9,
    ][digit.into().min(9) as usize]
}
