//! Where a notice or a card stands: at the bottom right of the work area,
//! above every other notice and card that is there, WinCraft's and Fleet's.
//! The middle of the lower edge is where chat apps have their text box, so
//! nothing that shows by itself stands there.

use windows_sys::core::{w, PCWSTR};
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetGUIThreadInfo, GetPropW, GetWindowRect, IsWindowVisible, RemovePropW, SetPropW,
    GUITHREADINFO,
};

/// Every notice and card has this property, so the other app finds it too.
const MARK: PCWSTR = w!("WinCraft.SmallWindow");

/// Tells the notices that come later that this one is there.
pub fn mark(hwnd: HWND) {
    unsafe { SetPropW(hwnd, MARK, 1 as _) };
}

/// Windows wants the property gone before the window.
pub fn unmark(hwnd: HWND) {
    if !hwnd.is_null() {
        unsafe { RemovePropW(hwnd, MARK) };
    }
}

/// The places of the notices and cards on the screen now.
pub fn others() -> Vec<RECT> {
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> i32 {
        let found = unsafe { &mut *(found as *mut Vec<RECT>) };
        let mut rect: RECT = unsafe { std::mem::zeroed() };
        if unsafe {
            !GetPropW(hwnd, MARK).is_null()
                && IsWindowVisible(hwnd) != 0
                && GetWindowRect(hwnd, &mut rect) != 0
        } {
            found.push(rect);
        }
        1
    }
    let mut found: Vec<RECT> = Vec::new();
    unsafe { EnumWindows(Some(each), &mut found as *mut Vec<RECT> as LPARAM) };
    found
}

/// The text cursor of the window with the keyboard. Many browsers have none
/// that Windows knows.
pub fn caret() -> Option<RECT> {
    let mut info: GUITHREADINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
    let known = unsafe { GetGUIThreadInfo(0, &mut info) } != 0 && !info.hwndCaret.is_null();
    let caret = info.rcCaret;
    if !known || caret.bottom <= caret.top {
        return None;
    }
    let mut at = POINT {
        x: caret.left,
        y: caret.top,
    };
    if unsafe { ClientToScreen(info.hwndCaret, &mut at) } == 0 {
        return None;
    }
    Some(RECT {
        left: at.x,
        top: at.y,
        right: at.x + (caret.right - caret.left).max(1),
        bottom: at.y + caret.bottom - caret.top,
    })
}

/// Where a picture `size` big goes in `work`: `inset` from its lower right
/// corner, or as far up as the `others` need. With no room there, or with
/// the text cursor under it, it goes to the upper right corner. `shadow` is
/// the empty edge of a picture; two of them may lie over each other.
pub fn place(
    work: [i32; 4],
    size: (i32, i32),
    (inset, shadow): (i32, i32),
    others: &[RECT],
    caret: Option<RECT>,
) -> POINT {
    let x = work[2] - size.0 - inset;
    let touches = |y: i32, other: &RECT, edge: i32| {
        x + edge < other.right
            && other.left + edge < x + size.0
            && y + edge < other.bottom
            && other.top + edge < y + size.1
    };
    let mut y = work[3] - size.1 - inset;
    while let Some(other) = others.iter().find(|other| touches(y, other, shadow)) {
        y = other.top + shadow - size.1;
    }
    let on_caret = caret.is_some_and(|caret| touches(y, &caret, 0));
    if y < work[1] || on_caret {
        y = work[1] + inset;
    }
    POINT { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHADOW: i32 = 16;
    const INSET: i32 = 8;
    const NOTICE: (i32, i32) = (532, 100);
    const CARD: (i32, i32) = (420, 200);

    fn put(work: [i32; 4], size: (i32, i32), others: &[RECT], caret: Option<RECT>) -> RECT {
        let at = place(work, size, (INSET, SHADOW), others, caret);
        RECT {
            left: at.x,
            top: at.y,
            right: at.x + size.0,
            bottom: at.y + size.1,
        }
    }

    #[test]
    fn a_notice_leaves_the_middle_of_the_lower_edge_free() {
        for work in [
            [0, 0, 1920, 1032],
            [-1440, -300, 0, 2212],
            [0, 0, 2560, 2832],
        ] {
            let at = put(work, NOTICE, &[], None);
            assert!(at.left > (work[0] + work[2]) / 2, "{work:?}");
            assert_eq!((at.right, at.bottom), (work[2] - INSET, work[3] - INSET));
        }
    }

    #[test]
    fn one_stands_above_another_and_only_their_shadows_meet() {
        let work = [0, 0, 1920, 1032];
        let card = put(work, CARD, &[], None);
        let notice = put(work, NOTICE, &[card], None);
        assert_eq!(notice.bottom - SHADOW, card.top);
        let third = put(work, CARD, &[notice, card], None);
        assert_eq!(third.bottom - SHADOW, notice.top);
        let far = RECT {
            left: 0,
            top: 900,
            right: 532,
            bottom: 1000,
        };
        assert_eq!(put(work, NOTICE, &[far], None).bottom, work[3] - INSET);
    }

    /// Shows a window of 4 x 4 pixels far outside every monitor.
    #[test]
    #[ignore]
    fn a_marked_window_is_found_while_it_shows() {
        use crate::core::layered::{Image, Layered};
        let far = -20_000;
        let here = || others().iter().any(|rect| rect.left == far);
        let mut window = Layered::create("WinCraftCornerTest").unwrap();
        let image = Image {
            width: 4,
            height: 4,
            pixels: vec![0; 16],
        };
        assert!(window.present(&image, POINT { x: far, y: far }));
        mark(window.hwnd());
        assert!(!here(), "it does not show yet");
        window.show();
        assert!(here());
        unmark(window.hwnd());
        assert!(!here());
        window.destroy();
    }

    #[test]
    fn with_no_room_or_on_the_text_cursor_it_goes_to_the_top() {
        let work = [0, 0, 1920, 1032];
        let tall = put(work, (420, 980), &[], None);
        assert_eq!(put(work, NOTICE, &[tall], None).top, INSET);
        let caret = |x: i32| RECT {
            left: x,
            top: 960,
            right: x + 1,
            bottom: 980,
        };
        assert_eq!(put(work, NOTICE, &[], Some(caret(1600))).top, INSET);
        assert_eq!(
            put(work, NOTICE, &[], Some(caret(900))).bottom,
            work[3] - INSET
        );
    }
}
