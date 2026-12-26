//! Lets Windows open a link, a file or a program with the app that takes it.
//!
//! The action is left out on purpose. A caller that names "open" itself
//! never gets 13 handles and a few hundred KB back for each opening: Fleet
//! opens a chat this way many times an hour and grew by some 10 MB an hour
//! (measured on 2026-12-26). With no action Windows takes the default one,
//! as a double-click does, and nothing stays.

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::core::wide;

/// ShellExecute reports success as any value above 32.
const WORKED: usize = 32;

/// Opens `target`, or says with which code Windows refused.
pub fn open(target: &str, parameters: Option<&str>) -> Result<(), usize> {
    let target = wide(target);
    let parameters = parameters.map(wide);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            target.as_ptr(),
            parameters
                .as_ref()
                .map_or(std::ptr::null(), |text| text.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as usize;
    if result > WORKED {
        Ok(())
    } else {
        Err(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};

    fn handles() -> u32 {
        let mut count = 0;
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count) };
        count
    }

    /// A link type of the test's own, which starts a program that ends at
    /// once and shows nothing.
    struct Link(&'static str);

    impl Link {
        fn new(name: &'static str) -> Self {
            let key = format!(r"HKCU\Software\Classes\{name}");
            let reg = |args: &[&str]| {
                let done = std::process::Command::new("reg.exe").args(args).output();
                assert!(done.expect("reg.exe").status.success());
            };
            reg(&["add", &key, "/v", "URL Protocol", "/d", "", "/f"]);
            let command = format!(r"{key}\shell\open\command");
            let program = r"C:\Windows\System32\rundll32.exe";
            reg(&["add", &command, "/ve", "/d", program, "/f"]);
            Self(name)
        }
    }

    impl Drop for Link {
        fn drop(&mut self) {
            let key = format!(r"HKCU\Software\Classes\{}", self.0);
            let _ = std::process::Command::new("reg.exe")
                .args(["delete", &key, "/f"])
                .output();
        }
    }

    /// Alone in its process, because the other tests open handles too:
    /// `cargo test opening_a_link -- --ignored`.
    #[test]
    #[ignore]
    fn opening_a_link_again_and_again_keeps_nothing() {
        let _link = Link::new("wincraft-test-link");
        let open_some = |times: usize| {
            for _ in 0..times {
                assert_eq!(open("wincraft-test-link://x", None), Ok(()));
            }
            std::thread::sleep(std::time::Duration::from_secs(2));
            handles()
        };
        let before = open_some(4);
        let after = open_some(20);
        assert!(after < before + 20, "{before} handles, then {after}");
    }

    #[test]
    #[ignore]
    fn a_file_that_is_not_there_is_an_error() {
        assert_eq!(open(r"C:\no\such\file.txt", None), Err(2));
    }
}
