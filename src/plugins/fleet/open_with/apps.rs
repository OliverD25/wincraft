//! The apps Windows offers for a file type, as in "Open with" of File
//! Explorer, and what starts one of them. Everything here asks Windows and
//! can take long, so it runs on a background thread or in the terminal's
//! own process, never on the window's thread.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows_sys::core::{IUnknown_Vtbl, GUID, HRESULT, PCWSTR, PWSTR};
use windows_sys::Win32::Foundation::ERROR_CANCELLED;
use windows_sys::Win32::Storage::Packaging::Appx::{
    ClosePackageInfo, GetPackageApplicationIds, OpenPackageInfoByFullName,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::UI::Shell::{
    SHAssocEnumHandlers, SHCreateItemFromParsingName, SHOpenWithDialog, ASSOC_FILTER_RECOMMENDED,
    OAIF_EXEC, OAIF_HIDE_REGISTRATION, OPENASINFO,
};

use super::{App, MOST};
use crate::core::com::{self, ComPtr};
use crate::core::{expand_env, from_wide_ptr, live_windows, shell_open, wide};
use crate::search::icons::{self, Pixels};
use crate::search::IconRef;
use crate::ui::widgets::field;

const IID_ISHELL_ITEM: GUID = GUID::from_u128(0x43826d1e_e718_42ee_bc55_a1e261c37bfe);
const IID_IDATA_OBJECT: GUID = GUID::from_u128(0x0000010e_0000_0000_c000_000000000046);
const BHID_DATA_OBJECT: GUID = GUID::from_u128(0xb8c0bd9f_ed24_455c_83e6_d5390c4fe8c4);
/// `Next` returns S_OK for an app and S_FALSE at the end.
const S_OK: HRESULT = 0;
/// A list of Windows that never ends is cut here.
const LONGEST_LIST: usize = 64;

#[repr(C)]
struct IShellItemVtbl {
    _base: IUnknown_Vtbl,
    bind_to_handler: unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
}

#[repr(C)]
struct IEnumAssocHandlersVtbl {
    _base: IUnknown_Vtbl,
    next: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut u32) -> HRESULT,
}

type Says = unsafe extern "system" fn(*mut c_void, *mut PWSTR) -> HRESULT;

#[repr(C)]
struct IAssocHandlerVtbl {
    _base: IUnknown_Vtbl,
    get_name: Says,
    get_ui_name: Says,
    get_icon_location: unsafe extern "system" fn(*mut c_void, *mut PWSTR, *mut i32) -> HRESULT,
    _is_recommended: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    _make_default: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
    invoke: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
}

/// COM on this thread for one job. A thread of the pool may have it from an
/// earlier job in another mode; then it is used as it is.
struct Com {
    started: bool,
}

impl Com {
    fn start() -> Self {
        let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        Self {
            started: com::ok(hr),
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.started {
            unsafe { CoUninitialize() };
        }
    }
}

/// An app of the menu with its picture.
pub struct Found {
    pub app: App,
    pub icon: Option<Pixels>,
}

/// One app as Windows offers it.
struct Handler {
    com: ComPtr,
    app: App,
}

/// The apps for files that end with `ending`, those of the user first.
pub fn find(ending: &str, chosen: &[App]) -> Vec<Found> {
    let _com = Com::start();
    let offered = handlers(ending);
    let names = offered.iter().map(|one| one.app.clone()).collect();
    let apps = merge(chosen, names, &is_program);
    apps.into_iter()
        .map(|app| {
            let handler = offered.iter().find(|one| one.app.is(&app));
            let icon = handler.and_then(Handler::icon);
            let icon = icon.or_else(|| program_icon(&app));
            Found { app, icon }
        })
        .collect()
}

/// Every app Windows names, in its order.
#[cfg(test)]
pub(super) fn all(ending: &str) -> Vec<App> {
    let _com = Com::start();
    handlers(ending).into_iter().map(|one| one.app).collect()
}

/// The same without the pictures.
pub fn names(ending: &str, chosen: &[App]) -> Vec<App> {
    let _com = Com::start();
    let offered = handlers(ending).into_iter().map(|one| one.app).collect();
    merge(chosen, offered, &is_program)
}

/// The rows of the menu: the user's own apps, then what Windows offers, none
/// twice. An own app that Windows does not list must still be on the disk; an
/// app from the Store has its version in its path, so after an update it is
/// known by its name.
pub(super) fn merge(chosen: &[App], offered: Vec<App>, there: &dyn Fn(&str) -> bool) -> Vec<App> {
    let own = chosen.iter().filter_map(|app| {
        let listed = offered.iter().find(|one| one.is(app));
        let own = listed.or_else(|| there(&app.id).then_some(app));
        own.or_else(|| offered.iter().find(|one| one.name == app.name))
            .cloned()
    });
    let own: Vec<App> = own.collect();
    let mut apps: Vec<App> = Vec::new();
    for app in own.into_iter().chain(offered) {
        let twice = |one: &App| one.is(&app) || one.name.eq_ignore_ascii_case(&app.name);
        if !app.name.trim().is_empty() && !apps.iter().any(twice) {
            apps.push(app);
        }
    }
    apps.truncate(MOST);
    apps
}

fn is_program(id: &str) -> bool {
    let path = Path::new(id);
    let is_exe = path
        .extension()
        .is_some_and(|ending| ending.eq_ignore_ascii_case("exe"));
    is_exe && path.is_absolute() && path.is_file()
}

/// Asks Windows. A file with no ending has no type, so it has no apps.
fn handlers(ending: &str) -> Vec<Handler> {
    if ending.is_empty() {
        return Vec::new();
    }
    let mut raw = std::ptr::null_mut();
    let dotted = wide(&format!(".{ending}"));
    let hr = unsafe { SHAssocEnumHandlers(dotted.as_ptr(), ASSOC_FILTER_RECOMMENDED, &mut raw) };
    let Some(list) = com::ok(hr).then(|| ComPtr::from_raw(raw)).flatten() else {
        log::warn!(
            "Fleet: Windows names no apps for .{ending} ({})",
            com::hex(hr)
        );
        return Vec::new();
    };
    let next = || {
        let (mut one, mut count) = (std::ptr::null_mut(), 0);
        let hr = unsafe {
            (list.vtable::<IEnumAssocHandlersVtbl>().next)(list.as_raw(), 1, &mut one, &mut count)
        };
        ComPtr::from_raw(one).filter(|_| hr == S_OK)
    };
    std::iter::from_fn(next)
        .take(LONGEST_LIST)
        .filter_map(Handler::of)
        .collect()
}

/// Takes a text over that COM made.
fn taken(text: PWSTR) -> Option<String> {
    if text.is_null() {
        return None;
    }
    let words = unsafe { from_wide_ptr(text) };
    unsafe { CoTaskMemFree(text as *const c_void) };
    Some(words).filter(|words| !words.is_empty())
}

impl Handler {
    fn of(com: ComPtr) -> Option<Self> {
        let says = |says: fn(&IAssocHandlerVtbl) -> Says| {
            let mut text = std::ptr::null_mut();
            let hr = unsafe { says(com.vtable())(com.as_raw(), &mut text) };
            taken(text).filter(|_| com::ok(hr))
        };
        let app = App {
            id: says(|table| table.get_name)?,
            name: says(|table| table.get_ui_name)?,
        };
        Some(Self { com, app })
    }

    fn icon(&self) -> Option<Pixels> {
        let (mut text, mut index) = (std::ptr::null_mut(), 0);
        let table = unsafe { self.com.vtable::<IAssocHandlerVtbl>() };
        let hr = unsafe { (table.get_icon_location)(self.com.as_raw(), &mut text, &mut index) };
        let file = taken(text).filter(|_| com::ok(hr))?;
        let Some(package) = package_of(&file) else {
            return icons::from_file(&expand_env(&file), index);
        };
        let id = app_of_package(package)?;
        icons::load(&IconRef::Path(format!(r"shell:AppsFolder\{id}").into()))
    }

    fn open(&self, file: &Path) -> Result<(), HRESULT> {
        let mut raw = std::ptr::null_mut();
        let name = wide(&file.to_string_lossy());
        com::check(unsafe {
            SHCreateItemFromParsingName(
                name.as_ptr(),
                std::ptr::null_mut(),
                &IID_ISHELL_ITEM,
                &mut raw,
            )
        })?;
        let item = ComPtr::from_raw(raw).ok_or(-1)?;
        let mut raw = std::ptr::null_mut();
        com::check(unsafe {
            (item.vtable::<IShellItemVtbl>().bind_to_handler)(
                item.as_raw(),
                std::ptr::null_mut(),
                &BHID_DATA_OBJECT,
                &IID_IDATA_OBJECT,
                &mut raw,
            )
        })?;
        let data = ComPtr::from_raw(raw).ok_or(-1)?;
        com::check(unsafe {
            (self.com.vtable::<IAssocHandlerVtbl>().invoke)(self.com.as_raw(), data.as_raw())
        })
    }
}

/// An app from the Store names a picture in its package, which is no icon
/// file: "@{Shop.Player_1.2_x64__8wek?ms-resource://...}". The package.
pub(super) fn package_of(icon: &str) -> Option<&str> {
    let package = icon.strip_prefix("@{")?.split(['?', '}']).next()?;
    package.contains('_').then_some(package)
}

/// The id of the first app of an installed package, "Shop.Player_8wek!App".
fn app_of_package(package: &str) -> Option<String> {
    let mut info = std::ptr::null_mut();
    if unsafe { OpenPackageInfoByFullName(wide(package).as_ptr(), 0, &mut info) } != 0 {
        return None;
    }
    let (mut bytes, mut count) = (0, 0);
    unsafe { GetPackageApplicationIds(info, &mut bytes, std::ptr::null_mut(), &mut count) };
    // It holds pointers to texts that stand after them.
    let mut room = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
    let to = room.as_mut_ptr();
    let read = unsafe { GetPackageApplicationIds(info, &mut bytes, to.cast(), &mut count) };
    unsafe { ClosePackageInfo(info) };
    let first = room.first().filter(|_| read == 0 && count > 0)?;
    Some(unsafe { from_wide_ptr(*first as *const u16) })
}

fn program_icon(app: &App) -> Option<Pixels> {
    let icon = || icons::load(&IconRef::Path(PathBuf::from(&app.id)));
    is_program(&app.id).then(icon)?
}

/// Opens the file with the app. Only an app that Windows lists for the file,
/// or a program the user added here, starts.
pub fn start(app: &App, ending: &str, file: &Path) -> Result<(), String> {
    if cfg!(test) {
        return Ok(());
    }
    let _com = Com::start();
    let handler = handlers(ending).into_iter().find(|one| one.app.is(app));
    if let Some(handler) = handler {
        return handler.open(file).map_err(com::hex);
    }
    if !is_program(&app.id) {
        return Err("the app is not there any more".to_string());
    }
    let file = format!("\"{}\"", file.display());
    shell_open::open(&app.id, Some(&file)).map_err(|code| format!("code {code}"))
}

/// Windows' own window "Open with" for the file. It says nothing about the
/// app that was picked there. The choice "always use this app" is hidden, so
/// the default app stays as it is.
pub fn ask_windows(file: &Path, owner: isize) {
    if cfg!(test) {
        return;
    }
    let _com = Com::start();
    let name = wide(&file.to_string_lossy());
    let info = OPENASINFO {
        pcszFile: name.as_ptr(),
        pcszClass: std::ptr::null(),
        oaifInFlags: OAIF_EXEC | OAIF_HIDE_REGISTRATION,
    };
    let hr = unsafe { SHOpenWithDialog(owner as _, &info) };
    let cancelled = (ERROR_CANCELLED | 0x8007_0000) as i32;
    if !com::ok(hr) && hr != cancelled {
        log::warn!(
            "Fleet: Windows did not show its \"Open with\" window ({})",
            com::hex(hr)
        );
    }
}

/// Lets the user pick a program file; None when they did not.
pub fn pick_program(owner: isize) -> Option<App> {
    if cfg!(test) {
        return None;
    }
    let _com = Com::start();
    let path = field::browse_for_file(owner, "Apps\0*.exe\0")?;
    if !is_program(&path) {
        log::warn!("Fleet: {path} is no program file");
        return None;
    }
    let stem = Path::new(&path).file_stem()?.to_string_lossy().into_owned();
    let name = live_windows::file_description(&path).unwrap_or(stem);
    Some(App { id: path, name })
}
