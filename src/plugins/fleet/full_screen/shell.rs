//! Tells the taskbar that the window covers its monitor. Windows mostly sees
//! that by itself, but not surely for a window with no taskbar button, so it
//! is said outright.

use std::ffi::c_void;

use windows_sys::core::{IUnknown_Vtbl, GUID, HRESULT};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::CLSCTX_INPROC_SERVER;

use crate::core::com::{self, ComPtr};

const CLSID_TASKBAR_LIST: GUID = GUID::from_u128(0x56fdf344_fd6d_11d0_958a_006097c9a090);
const IID_ITASKBAR_LIST2: GUID = GUID::from_u128(0x602d4995_b13a_429b_a66e_1935e44f4317);

#[repr(C)]
struct ITaskbarList2Vtbl {
    _base: IUnknown_Vtbl,
    hr_init: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    _tabs: [usize; 4],
    mark_fullscreen_window: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT,
}

/// The taskbar's object as the interface `iid`, one of those that begin
/// as `ITaskbarList2` does. Call it on the thread that owns the window.
pub(in crate::plugins::fleet) fn taskbar_list(iid: &GUID) -> Result<ComPtr, HRESULT> {
    let list = ComPtr::create(&CLSID_TASKBAR_LIST, iid, CLSCTX_INPROC_SERVER)?;
    let vtable = unsafe { list.vtable::<ITaskbarList2Vtbl>() };
    com::check(unsafe { (vtable.hr_init)(list.as_raw()) })?;
    Ok(list)
}

pub(super) fn mark(window: isize, full: bool) {
    let said = taskbar_list(&IID_ITASKBAR_LIST2).and_then(|list| {
        let vtable = unsafe { list.vtable::<ITaskbarList2Vtbl>() };
        let hwnd = window as HWND;
        com::check(unsafe { (vtable.mark_fullscreen_window)(list.as_raw(), hwnd, i32::from(full)) })
    });
    if let Err(hr) = said {
        log::warn!("Fleet: the taskbar was not told ({})", com::hex(hr));
    }
}
