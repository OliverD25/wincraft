use egui::Color32;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetWindowRect,
    PeekMessageW, ShowWindow, HWND_NOTOPMOST, MSG, PM_REMOVE, SWP_NOMOVE, SW_SHOWMINNOACTIVE,
    SW_SHOWNOACTIVATE, WS_EX_NOACTIVATE, WS_OVERLAPPEDWINDOW,
};

use super::*;

const BLUE: Color32 = Color32::from_rgb(0x6c, 0xb2, 0xf2);
const SCREEN: Rect = [0, 0, 1920, 1080];

fn usual() -> Facts {
    Facts {
        exists: true,
        topmost: true,
        visible: true,
        maximized: false,
        snapped: false,
        frame: [100, 100, 900, 700],
        screen: SCREEN,
        work: [0, 0, 1920, 1032],
        scale: 1.0,
    }
}

fn seen(facts: Facts) -> Look {
    match judge(&facts, BLUE) {
        Now::Seen(look) => look,
        other => panic!("no line: {other:?}"),
    }
}

#[test]
fn a_window_on_top_has_a_line_until_it_closes_or_leaves_the_top() {
    let look = seen(usual());
    assert_eq!(
        (look.rect, look.line, look.corner),
        ([100, 100, 900, 700], 2, 8)
    );
    let closed = Facts {
        exists: false,
        ..usual()
    };
    let left = Facts {
        topmost: false,
        ..usual()
    };
    let hidden = Facts {
        visible: false,
        ..usual()
    };
    assert_eq!(judge(&closed, BLUE), Now::Over);
    assert_eq!(judge(&left, BLUE), Now::Over);
    assert_eq!(judge(&hidden, BLUE), Now::Unseen);
}

#[test]
fn a_film_on_the_full_screen_has_no_line_and_a_maximized_window_has_one() {
    let film = Facts {
        frame: SCREEN,
        ..usual()
    };
    assert_eq!(judge(&film, BLUE), Now::Unseen);
    let large = seen(Facts {
        maximized: true,
        frame: [-8, -8, 1928, 1040],
        ..usual()
    });
    assert_eq!((large.rect, large.corner), ([0, 0, 1920, 1032], 0));
    let snapped = seen(Facts {
        snapped: true,
        ..usual()
    });
    assert_eq!(snapped.corner, 0);
}

#[test]
fn the_line_grows_with_the_monitors_scale() {
    let look = seen(Facts {
        scale: 1.75,
        ..usual()
    });
    assert_eq!((look.line, look.corner), (4, 14));
}

#[test]
fn the_strips_go_all_the_way_round_and_do_not_overlap() {
    let look = seen(usual());
    let strips = look.strips().expect("strips");
    assert_eq!(
        strips,
        [
            [100, 100, 900, 108],
            [100, 692, 900, 700],
            [100, 108, 102, 692],
            [898, 108, 900, 692]
        ]
    );
    let tiny = seen(Facts {
        frame: [0, 0, 16, 300],
        ..usual()
    });
    assert!(tiny.strips().is_none());
}

#[test]
fn the_line_is_two_pixels_thick_and_round_at_the_corners() {
    let look = seen(usual());
    let strips = look.strips().expect("strips");
    let alpha = |canvas: &crate::core::canvas::Canvas, x, y| canvas.pixel(x, y) >> 24;
    let top = look.picture(strips[0]);
    assert_eq!(alpha(&top, 400, 0), 255);
    assert_eq!(alpha(&top, 400, 1), 255);
    assert_eq!(alpha(&top, 400, 2), 0, "the window shows through");
    assert_eq!(alpha(&top, 0, 0), 0, "nothing outside the round corner");
    assert_eq!(alpha(&top, 799, 0), 0);
    let bottom = look.picture(strips[1]);
    assert_eq!(alpha(&bottom, 400, 7), 255);
    assert_eq!(alpha(&bottom, 400, 5), 0);
    let side = look.picture(strips[2]);
    assert_eq!((side.width, side.height), (2, 584));
    assert!((0..584).all(|y| alpha(&side, 0, y) == 255 && alpha(&side, 1, y) == 255));
}

#[test]
fn a_move_keeps_the_pictures_and_a_new_size_makes_new_ones() {
    let look = seen(usual());
    let moved = seen(Facts {
        frame: [0, 0, 800, 600],
        ..usual()
    });
    let wider = seen(Facts {
        frame: [100, 100, 901, 700],
        ..usual()
    });
    assert!(moved.only_moved(&look));
    assert!(!wider.only_moved(&look));
    let light = Look {
        colour: Color32::BLACK,
        ..look
    };
    assert!(!light.only_moved(&look));
}

#[test]
fn the_windows_on_top_are_written_down_and_a_broken_file_is_none() {
    let dir = std::env::temp_dir().join(format!("wincraft-on-top-{}", std::process::id()));
    let file = dir.join("quick_actions.on_top.json");
    assert!(kept::load(&file).is_empty());
    kept::save(&file, &[(12, 34), (56, 78)]);
    assert_eq!(kept::load(&file), [(12, 34), (56, 78)]);
    std::fs::write(&file, "{ broken").expect("write");
    assert!(kept::load(&file).is_empty());
    kept::save(&file, &[]);
    assert!(!file.exists(), "no window left, no file");
    let _ = std::fs::remove_dir_all(&dir);
}

fn pump(ms: u64) {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while std::time::Instant::now() < until {
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe { DispatchMessageW(&msg) };
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The strips' places, None for a line that does not show.
fn on_screen() -> Option<Vec<Rect>> {
    LINES.with(|lines| {
        let lines = lines.borrow();
        let framed = lines.all.first()?;
        framed.shown?;
        assert!(framed.is_stacked(), "right above the window");
        Some(
            framed
                .strips
                .iter()
                .map(|strip| {
                    assert_ne!(unsafe { IsWindowVisible(strip.hwnd()) }, 0);
                    let mut at: RECT = unsafe { std::mem::zeroed() };
                    unsafe { GetWindowRect(strip.hwnd(), &mut at) };
                    [at.left, at.top, at.right, at.bottom]
                })
                .collect(),
        )
    })
}

/// On the real screen, with a window of the test's own that never takes the
/// keyboard: `cargo test the_line_follows_a_real_window -- --ignored`.
#[test]
#[ignore]
fn the_line_follows_a_real_window() {
    let front = unsafe { GetForegroundWindow() };
    let window = unsafe {
        CreateWindowExW(
            WS_EX_NOACTIVATE,
            wide("Static").as_ptr(),
            wide("On top test").as_ptr(),
            WS_OVERLAPPEDWINDOW,
            200,
            200,
            600,
            400,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    assert!(!window.is_null());
    let still = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let level = |after| unsafe { SetWindowPos(window, after, 0, 0, 0, 0, still) };
    let round = |rects: &[Rect]| {
        let edge = |at: usize, low: bool| {
            let all = rects.iter().map(|rect| rect[at]);
            if low { all.min() } else { all.max() }.unwrap()
        };
        [edge(0, true), edge(1, true), edge(2, false), edge(3, false)]
    };
    unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    level(HWND_TOPMOST);
    pump(200);
    set(window as isize, true);
    let first = on_screen().expect("a line");
    assert_eq!(Some(round(&first)), frame_of(window));

    unsafe {
        SetWindowPos(
            window,
            std::ptr::null_mut(),
            320,
            260,
            700,
            420,
            SWP_NOACTIVATE,
        )
    };
    level(HWND_TOPMOST);
    pump(300);
    assert_eq!(
        on_screen().map(|all| round(&all)),
        frame_of(window),
        "moved and sized"
    );

    unsafe { ShowWindow(window, SW_SHOWMINNOACTIVE) };
    pump(600);
    assert_eq!(on_screen(), None, "minimised");
    unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    pump(600);
    assert_eq!(on_screen().map(|all| round(&all)), frame_of(window), "back");
    assert_eq!(
        unsafe { GetForegroundWindow() },
        front,
        "the keyboard stayed"
    );

    level(HWND_NOTOPMOST);
    pump(1300);
    assert!(
        LINES.with(|lines| lines.borrow().all.is_empty()),
        "off the top"
    );
    level(HWND_TOPMOST);
    set(window as isize, true);
    assert!(on_screen().is_some());
    unsafe { DestroyWindow(window) };
    pump(1300);
    LINES.with(|lines| {
        let lines = lines.borrow();
        assert!(
            lines.all.is_empty() && lines.timer == 0,
            "closed: nothing runs"
        );
    });
}
