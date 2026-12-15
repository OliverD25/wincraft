//! The install folder on the user's PATH, so `wincraft` works in any new
//! terminal. Only the user's own `Path` value is touched, never the
//! machine-wide one, and only the one entry that is ours.

use std::path::Path;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_READ, KEY_WRITE, REG_EXPAND_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

use crate::core::wide;

const ENVIRONMENT_KEY: &str = "Environment";
const VALUE: &str = "Path";
const BROADCAST_TIMEOUT_MS: u32 = 500;

/// Where the user's PATH lives, so a test uses a string in memory instead of
/// the registry.
pub trait PathStore {
    fn read(&self) -> Result<String, String>;
    fn write(&mut self, value: &str) -> Result<(), String>;
    /// Tells running programs the environment changed.
    fn broadcast(&mut self);
}

pub(crate) fn same_entry(entry: &str, dir: &str) -> bool {
    let clean = |text: &str| text.trim().trim_end_matches(['\\', '/']).to_lowercase();
    !entry.trim().is_empty() && clean(entry) == clean(dir)
}

/// True when the entry was added; false when it was there already.
pub fn add(store: &mut dyn PathStore, dir: &Path) -> Result<bool, String> {
    let dir = dir.to_string_lossy();
    let current = store.read()?;
    if current.split(';').any(|entry| same_entry(entry, &dir)) {
        return Ok(false);
    }
    let next = if current.trim().is_empty() {
        dir.to_string()
    } else {
        format!("{};{dir}", current.trim_end_matches(';'))
    };
    store.write(&next)?;
    store.broadcast();
    log::info!("added {dir} to the user PATH");
    Ok(true)
}

/// True when the entry was removed. Every other entry stays as it was.
pub fn remove(store: &mut dyn PathStore, dir: &Path) -> Result<bool, String> {
    let dir = dir.to_string_lossy();
    let current = store.read()?;
    let kept: Vec<&str> = current
        .split(';')
        .filter(|entry| !same_entry(entry, &dir))
        .collect();
    if kept.len() == current.split(';').count() {
        return Ok(false);
    }
    store.write(&kept.join(";"))?;
    store.broadcast();
    log::info!("removed {dir} from the user PATH");
    Ok(true)
}

/// HKCU\Environment, the real thing.
pub struct UserEnvironment;

impl UserEnvironment {
    fn open(write: bool) -> Result<HKEY, String> {
        let access = if write {
            KEY_READ | KEY_WRITE
        } else {
            KEY_READ
        };
        let mut key: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                wide(ENVIRONMENT_KEY).as_ptr(),
                0,
                access,
                &mut key,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(key)
        } else {
            Err(format!("cannot open the user environment (error {status})"))
        }
    }
}

impl PathStore for UserEnvironment {
    fn read(&self) -> Result<String, String> {
        let key = Self::open(false)?;
        let name = wide(VALUE);
        let mut size = 0u32;
        let mut kind = 0u32;
        let status = unsafe {
            RegQueryValueExW(
                key,
                name.as_ptr(),
                std::ptr::null(),
                &mut kind,
                std::ptr::null_mut(),
                &mut size,
            )
        };
        // ERROR_FILE_NOT_FOUND: the user has no Path value yet.
        if status == 2 {
            unsafe { RegCloseKey(key) };
            return Ok(String::new());
        }
        if status != ERROR_SUCCESS {
            unsafe { RegCloseKey(key) };
            return Err(format!("cannot read the user PATH (error {status})"));
        }
        let mut buffer = vec![0u16; (size as usize).div_ceil(2) + 1];
        let mut size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegQueryValueExW(
                key,
                name.as_ptr(),
                std::ptr::null(),
                &mut kind,
                buffer.as_mut_ptr() as *mut u8,
                &mut size,
            )
        };
        unsafe { RegCloseKey(key) };
        if status != ERROR_SUCCESS {
            return Err(format!("cannot read the user PATH (error {status})"));
        }
        let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Ok(String::from_utf16_lossy(&buffer[..len]))
    }

    fn write(&mut self, value: &str) -> Result<(), String> {
        let key = Self::open(true)?;
        let data = wide(value);
        let status = unsafe {
            RegSetValueExW(
                key,
                wide(VALUE).as_ptr(),
                0,
                REG_EXPAND_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            )
        };
        unsafe { RegCloseKey(key) };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("cannot write the user PATH (error {status})"))
        }
    }

    fn broadcast(&mut self) {
        let text = wide("Environment");
        let mut result = 0usize;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                text.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                BROADCAST_TIMEOUT_MS,
                &mut result,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Memory {
        value: String,
        writes: usize,
        broadcasts: usize,
    }

    impl PathStore for Memory {
        fn read(&self) -> Result<String, String> {
            Ok(self.value.clone())
        }
        fn write(&mut self, value: &str) -> Result<(), String> {
            self.value = value.to_string();
            self.writes += 1;
            Ok(())
        }
        fn broadcast(&mut self) {
            self.broadcasts += 1;
        }
    }

    const DIR: &str = r"C:\Users\Ann\AppData\Local\Programs\WinCraft";

    #[test]
    fn the_folder_is_added_once_and_the_others_stay() {
        let mut store = Memory {
            value: r"C:\Tools;%USERPROFILE%\bin".to_string(),
            ..Memory::default()
        };
        assert_eq!(add(&mut store, Path::new(DIR)), Ok(true));
        assert_eq!(add(&mut store, Path::new(DIR)), Ok(false));
        assert_eq!(store.value, format!(r"C:\Tools;%USERPROFILE%\bin;{DIR}"));
        assert_eq!((store.writes, store.broadcasts), (1, 1));
    }

    #[test]
    fn an_entry_that_differs_by_case_or_trailing_backslash_counts_as_there() {
        let mut store = Memory {
            value: format!(r"{}\;C:\Tools", DIR.to_uppercase()),
            ..Memory::default()
        };
        assert_eq!(add(&mut store, Path::new(DIR)), Ok(false));
        assert_eq!(store.writes, 0);
    }

    #[test]
    fn an_empty_path_gets_just_the_folder() {
        let mut store = Memory::default();
        assert_eq!(add(&mut store, Path::new(DIR)), Ok(true));
        assert_eq!(store.value, DIR);
    }

    #[test]
    fn removing_takes_out_only_our_entry() {
        let mut store = Memory {
            value: format!(r"C:\Tools;{DIR}\;C:\Other"),
            ..Memory::default()
        };
        assert_eq!(remove(&mut store, Path::new(DIR)), Ok(true));
        assert_eq!(store.value, r"C:\Tools;C:\Other");
        assert_eq!(remove(&mut store, Path::new(DIR)), Ok(false));
        assert_eq!(store.writes, 1);
    }

    #[test]
    fn a_folder_that_only_starts_the_same_is_not_ours() {
        let mut store = Memory {
            value: format!(r"{DIR}2;C:\Tools"),
            ..Memory::default()
        };
        assert_eq!(remove(&mut store, Path::new(DIR)), Ok(false));
        assert_eq!(add(&mut store, Path::new(DIR)), Ok(true));
    }
}
