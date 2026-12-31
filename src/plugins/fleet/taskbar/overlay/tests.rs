use windows_sys::Win32::Graphics::Gdi::DeleteObject;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetIconInfo, SendMessageW, ICONINFO, WS_OVERLAPPEDWINDOW,
};

use super::*;

/// Keeps what the taskbar would have been told.
#[derive(Default)]
struct Fake {
    calls: Vec<(isize, HICON, String)>,
    refuses: bool,
}

impl Taskbar for Fake {
    fn set(&mut self, window: isize, icon: HICON, words: &str) -> Result<(), HRESULT> {
        assert!(icon.is_null() || is_alive(icon), "an icon that is gone");
        self.calls.push((window, icon, words.to_string()));
        if self.refuses {
            return Err(-1);
        }
        Ok(())
    }
}

fn is_alive(icon: HICON) -> bool {
    let mut info: ICONINFO = unsafe { std::mem::zeroed() };
    let alive = unsafe { GetIconInfo(icon, &mut info) } != 0;
    if alive {
        unsafe {
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
        }
    }
    alive
}

fn of(asks: usize, replies: usize) -> Counts {
    Counts { asks, replies }
}

fn button(made: u32) -> Option<Button> {
    Some(Button { window: 7, made })
}

#[test]
fn the_button_is_told_only_what_changed() {
    let (mut overlay, mut fake) = (Overlay::new(), Fake::default());
    let mut show = |button, counts, size| {
        fake.calls.clear();
        overlay.show(button, counts, size, &mut fake);
        let calls = fake.calls.iter();
        calls
            .map(|(_, icon, words)| (!icon.is_null(), words.clone()))
            .collect::<Vec<_>>()
    };
    let number = |words: &str| vec![(true, words.to_string())];
    assert_eq!(show(None, of(2, 0), 16), [], "no button, no number");
    assert_eq!(show(button(1), of(0, 0), 16), [], "a new button is bare");
    assert_eq!(show(button(1), of(2, 0), 16), number("2 chats ask you"));
    assert_eq!(show(button(1), of(2, 0), 16), [], "not twice");
    assert_eq!(show(button(1), of(2, 9), 16), [], "still 2 in orange");
    assert_eq!(show(button(1), of(2, 9), 24), number("2 chats ask you"));
    assert_eq!(
        show(button(1), of(0, 2), 24),
        number("2 chats with new replies"),
        "the same number in blue"
    );
    assert_eq!(
        show(button(2), of(0, 2), 24),
        number("2 chats with new replies"),
        "Windows made the button again"
    );
    let none = vec![(false, String::new())];
    assert_eq!(show(button(2), of(0, 0), 24), none, "taken away");
    assert_eq!(show(button(2), of(0, 0), 24), [], "once");
    assert_eq!(show(None, of(1, 0), 24), []);
    assert_eq!(show(button(3), of(1, 0), 24), number("1 chat asks you"));
}

#[test]
fn an_icon_is_freed_after_the_next_one_took_its_place() {
    let (mut overlay, mut fake) = (Overlay::new(), Fake::default());
    for asks in 1..=5 {
        overlay.show(button(1), of(asks, 0), 16, &mut fake);
    }
    let icons: Vec<HICON> = fake.calls.iter().map(|(_, icon, _)| *icon).collect();
    let alive = || icons.iter().map(|icon| is_alive(*icon)).collect::<Vec<_>>();
    assert_eq!(alive(), [false, false, false, false, true]);
    overlay.show(button(1), of(0, 0), 16, &mut fake);
    assert_eq!(alive(), [false; 5], "none is kept for no number");
    overlay.show(button(1), of(3, 0), 16, &mut fake);
    let last = fake.calls.last().unwrap().1;
    assert!(is_alive(last));
    overlay.show(None, of(3, 0), 16, &mut fake);
    assert!(!is_alive(last), "the button is gone");
}

#[test]
fn a_refusal_is_not_tried_again_until_something_changes() {
    let (mut overlay, mut fake) = (Overlay::new(), Fake::default());
    fake.refuses = true;
    overlay.show(button(1), of(1, 0), 16, &mut fake);
    overlay.show(button(1), of(1, 0), 16, &mut fake);
    assert_eq!(fake.calls.len(), 1);
    assert!(overlay.refused, "said in the log");
    fake.refuses = false;
    overlay.show(button(2), of(1, 0), 16, &mut fake);
    assert_eq!(fake.calls.len(), 2);
    assert!(!overlay.refused);
}

#[test]
fn the_window_hears_of_its_button_and_forgets_it_when_it_hides() {
    let none = std::ptr::null_mut();
    let window = unsafe {
        CreateWindowExW(
            0,
            w!("STATIC"),
            w!("a test"),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            none,
            none,
            none,
            std::ptr::null(),
        )
    };
    assert!(!window.is_null());
    watch(window as isize);
    watch(window as isize);
    assert_eq!(BUTTON.get(), None, "it never showed");
    let made = || {
        unsafe { SendMessageW(window, CREATED.get(), 0, 0) };
        BUTTON.get().expect("a button")
    };
    let first = made();
    assert_eq!(first.window, window as isize);
    let second = made();
    assert_eq!(second.made, first.made + 1, "Explorer started again; once");
    unsafe { SendMessageW(window, WM_SHOWWINDOW, 0, 0) };
    assert_eq!(BUTTON.get(), None);
    made();
    unsafe { DestroyWindow(window) };
    assert_eq!(BUTTON.get(), None);
}

/// The tray icon and the overlay with their numbers, to look at:
/// `cargo test icon_number_pictures -- --ignored`, in `target/shots/icons`.
#[test]
#[ignore = "writes pictures to look at"]
fn icon_number_pictures() {
    use crate::core::app::tests::as_app;
    const ZOOM: usize = 6;
    const COUNTS: [Counts; 7] = [
        Counts {
            asks: 2,
            replies: 0,
        },
        Counts {
            asks: 0,
            replies: 11,
        },
        Counts {
            asks: 99,
            replies: 0,
        },
        Counts {
            asks: 0,
            replies: 8,
        },
        Counts {
            asks: 36,
            replies: 0,
        },
        Counts {
            asks: 0,
            replies: 57,
        },
        Counts {
            asks: 120,
            replies: 0,
        },
    ];
    for (name, app, whole) in [
        ("tray-fleet", &crate::FLEET, false),
        ("tray-wincraft-chats", &crate::WINCRAFT, false),
        ("overlay", &crate::FLEET, true),
    ] {
        let (cell, row) = (32 * (ZOOM + 1) + 24, 32 * ZOOM + 16);
        let (width, height) = (cell * COUNTS.len(), row * 8);
        let mut sheet = vec![0u32; width * height];
        for (line, (size, dark)) in [16, 24, 28, 32]
            .into_iter()
            .flat_map(|size| [(size, true), (size, false)])
            .enumerate()
        {
            let back = if dark { [0x1c; 3] } else { [0xee; 3] };
            let rgb = |c: [u8; 3]| u32::from_be_bytes([255, c[0], c[1], c[2]]);
            sheet[line * row * width..(line + 1) * row * width].fill(rgb(back));
            for (at, counts) in COUNTS.into_iter().enumerate() {
                let badge = icons::badge(counts);
                let pixels = if whole {
                    picture(badge.unwrap(), size)
                } else {
                    as_app(app, || {
                        let whole = super::super::sized_icon(size);
                        plugin_tray::picture(&whole, size, badge)
                    })
                };
                let side = size as usize;
                let (left, top) = (at * cell + 8, line * row + 8);
                for (zoom, left) in [(1, left), (ZOOM, left + 40)] {
                    for y in 0..side * zoom {
                        for x in 0..side * zoom {
                            let from = (y / zoom * side + x / zoom) * 4;
                            let alpha = u32::from(pixels[from + 3]);
                            let mix = |c: usize| {
                                let (over, under) =
                                    (u32::from(pixels[from + c]), u32::from(back[c]));
                                ((over * alpha + under * (255 - alpha)) / 255) as u8
                            };
                            sheet[(top + y) * width + left + x] = rgb([mix(0), mix(1), mix(2)]);
                        }
                    }
                }
            }
        }
        let file = format!("target/shots/icons/{name}.png");
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let image = crate::core::layered::Image {
            width: width as i32,
            height: height as i32,
            pixels: sheet,
        };
        crate::plugins::fleet::tests::canvas::save_card(&file, &image, egui::Color32::BLACK);
    }
}
