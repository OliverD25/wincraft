//! The logon task through Task Scheduler's own COM interface, so nothing is
//! started and no file is written for it. Every call here opens the way to
//! the service anew: they are rare, and come from more than one thread.

use std::ffi::c_void;

use windows_sys::core::{IUnknown_Vtbl, BSTR, GUID, HRESULT};
use windows_sys::Win32::Foundation::{
    SysAllocStringLen, SysFreeString, ERROR_FILE_NOT_FOUND, RPC_E_CHANGED_MODE,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::System::Variant::VARIANT;

use crate::core::com::{self, ComPtr};

const CLSID_TASK_SCHEDULER: GUID = GUID::from_u128(0x0f87369f_a4e5_4cfc_bd3e_73e6154572dd);
const IID_TASK_SERVICE: GUID = GUID::from_u128(0x2faba4c7_4da9_4013_9697_20cc3fd40f85);

/// Makes a task only where none has the name.
const TASK_CREATE: i32 = 2;
const TASK_LOGON_INTERACTIVE_TOKEN: i32 = 3;
/// SCHED_S_TASK_HAS_NOT_RUN: a success code, and the last result of a task
/// that never ran.
pub(super) const HAS_NOT_RUN: u32 = 0x0004_1303;
/// HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND): no task has the name.
const NO_SUCH_TASK: HRESULT = (0x8007_0000 | ERROR_FILE_NOT_FOUND) as HRESULT;

type Unused = unsafe extern "system" fn();
type FromName = unsafe extern "system" fn(*mut c_void, BSTR, *mut *mut c_void) -> HRESULT;

#[repr(C)]
struct IDispatchVtbl {
    _base: IUnknown_Vtbl,
    _methods: [Unused; 4],
}

#[repr(C)]
struct ITaskServiceVtbl {
    _base: IDispatchVtbl,
    get_folder: FromName,
    _get_running_tasks: Unused,
    _new_task: Unused,
    connect: unsafe extern "system" fn(*mut c_void, VARIANT, VARIANT, VARIANT, VARIANT) -> HRESULT,
}

#[repr(C)]
struct ITaskFolderVtbl {
    _base: IDispatchVtbl,
    _name_path_folder_folders_create_delete: [Unused; 6],
    get_task: FromName,
    _get_tasks: Unused,
    delete_task: unsafe extern "system" fn(*mut c_void, BSTR, i32) -> HRESULT,
    register_task: unsafe extern "system" fn(
        *mut c_void,
        BSTR,
        BSTR,
        i32,
        VARIANT,
        VARIANT,
        i32,
        VARIANT,
        *mut *mut c_void,
    ) -> HRESULT,
}

#[repr(C)]
struct IRegisteredTaskVtbl {
    _base: IDispatchVtbl,
    _name_path_state_enabled_enable: [Unused; 5],
    run: unsafe extern "system" fn(*mut c_void, VARIANT, *mut *mut c_void) -> HRESULT,
    _run_ex_instances_last_run_time: [Unused; 3],
    last_task_result: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT,
    _missed_runs_next_run_time_definition: [Unused; 3],
    xml: unsafe extern "system" fn(*mut c_void, *mut BSTR) -> HRESULT,
}

/// COM on this thread until it is dropped, which must be after every pointer
/// made under it.
pub(super) struct Com {
    entered: bool,
}

impl Com {
    pub(super) fn enter() -> Result<Self, String> {
        match unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) } {
            // The thread has COM of the other kind, which does as well.
            RPC_E_CHANGED_MODE => Ok(Self { entered: false }),
            hr if com::ok(hr) => Ok(Self { entered: true }),
            hr => Err(failed("start COM", hr)),
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.entered {
            unsafe { CoUninitialize() };
        }
    }
}

struct Text(BSTR);

impl Text {
    fn new(text: &str) -> Self {
        let units: Vec<u16> = text.encode_utf16().collect();
        Self(unsafe { SysAllocStringLen(units.as_ptr(), units.len() as u32) })
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        unsafe { SysFreeString(self.0) };
    }
}

fn failed(what: &str, hr: HRESULT) -> String {
    let words = std::io::Error::from_raw_os_error(hr).to_string();
    // Rust adds "(os error -2147024891)", which nobody can look up.
    let words = words.split(" (os error").next().unwrap_or_default().trim();
    format!(
        "Task Scheduler could not {what}: {words} ({})",
        com::hex(hr)
    )
}

fn empty() -> VARIANT {
    VARIANT::default()
}

/// What a method that hands out an object gave.
fn object(call: impl FnOnce(*mut *mut c_void) -> HRESULT) -> Result<ComPtr, HRESULT> {
    let mut raw = std::ptr::null_mut();
    let hr = call(&mut raw);
    com::check(hr)?;
    ComPtr::from_raw(raw).ok_or(hr)
}

/// Does `work` with the folder that holds this user's logon tasks.
fn in_root<T>(work: impl FnOnce(&ComPtr) -> Result<T, String>) -> Result<T, String> {
    let _com = Com::enter()?;
    let service = ComPtr::create(
        &CLSID_TASK_SCHEDULER,
        &IID_TASK_SERVICE,
        CLSCTX_INPROC_SERVER,
    )
    .map_err(|hr| failed("start", hr))?;
    let table = unsafe { service.vtable::<ITaskServiceVtbl>() };
    let hr = unsafe { (table.connect)(service.as_raw(), empty(), empty(), empty(), empty()) };
    com::check(hr).map_err(|hr| failed("connect", hr))?;
    let path = Text::new("\\");
    let root = object(|out| unsafe { (table.get_folder)(service.as_raw(), path.0, out) })
        .map_err(|hr| failed("open its folder", hr))?;
    work(&root)
}

/// The task of that name; None when there is none.
fn task_in(root: &ComPtr, name: &str) -> Result<Option<ComPtr>, String> {
    let name = Text::new(name);
    let table = unsafe { root.vtable::<ITaskFolderVtbl>() };
    match object(|out| unsafe { (table.get_task)(root.as_raw(), name.0, out) }) {
        Ok(task) => Ok(Some(task)),
        Err(NO_SUCH_TASK) => Ok(None),
        Err(hr) => Err(failed("read the task", hr)),
    }
}

pub(super) fn exists(name: &str) -> Result<bool, String> {
    in_root(|root| Ok(task_in(root, name)?.is_some()))
}

/// Makes a task from its definition; an error when one has the name already.
///
/// Never "create or update" (6): with the same definition it leaves the
/// task as it is, a damaged one too, and reports success (`replaced_with`).
pub(super) fn create(name: &str, xml: &str) -> Result<(), String> {
    in_root(|root| {
        let (name, xml) = (Text::new(name), Text::new(xml));
        let table = unsafe { root.vtable::<ITaskFolderVtbl>() };
        object(|out| unsafe {
            (table.register_task)(
                root.as_raw(),
                name.0,
                xml.0,
                TASK_CREATE,
                empty(),
                empty(),
                TASK_LOGON_INTERACTIVE_TOKEN,
                empty(),
                out,
            )
        })
        .map(drop)
        .map_err(|hr| failed("create the task", hr))
    })
}

pub(super) fn delete(name: &str) -> Result<(), String> {
    in_root(|root| {
        let name = Text::new(name);
        let table = unsafe { root.vtable::<ITaskFolderVtbl>() };
        let hr = unsafe { (table.delete_task)(root.as_raw(), name.0, 0) };
        com::check(hr).map_err(|hr| failed("delete the task", hr))
    })
}

/// Starts the task now, as its trigger would.
pub(super) fn run(name: &str) -> Result<(), String> {
    in_root(|root| {
        let task = task_in(root, name)?.ok_or_else(|| failed("start the task", NO_SUCH_TASK))?;
        let table = unsafe { task.vtable::<IRegisteredTaskVtbl>() };
        object(|out| unsafe { (table.run)(task.as_raw(), empty(), out) })
            .map(drop)
            .map_err(|hr| failed("start the task", hr))
    })
}

/// The task's definition; None when there is no such task.
pub(super) fn xml(name: &str) -> Result<Option<String>, String> {
    in_root(|root| {
        let Some(task) = task_in(root, name)? else {
            return Ok(None);
        };
        let table = unsafe { task.vtable::<IRegisteredTaskVtbl>() };
        let mut text: BSTR = std::ptr::null();
        let hr = unsafe { (table.xml)(task.as_raw(), &mut text) };
        com::check(hr).map_err(|hr| failed("read the task", hr))?;
        Ok(unsafe { com::take_bstr(text) })
    })
}

/// How the task's last run ended, `HAS_NOT_RUN` when it never did; None when
/// there is no such task.
pub(super) fn last_result(name: &str) -> Result<Option<u32>, String> {
    in_root(|root| {
        let Some(task) = task_in(root, name)? else {
            return Ok(None);
        };
        let table = unsafe { task.vtable::<IRegisteredTaskVtbl>() };
        let mut result = 0;
        let hr = unsafe { (table.last_task_result)(task.as_raw(), &mut result) };
        com::check(hr).map_err(|hr| failed("read the task's last result", hr))?;
        Ok(Some(if hr as u32 == HAS_NOT_RUN {
            HAS_NOT_RUN
        } else {
            result as u32
        }))
    })
}

#[cfg(test)]
mod tests {
    use super::super::{create_task, delete_task, queried_task, replace_task, task_exists};
    use super::*;
    use crate::core::autostart::{check, never_ran, task_xml, user_name, Check, FROM_TASK_FLAG};
    use std::path::Path;
    use std::time::{Duration, Instant, SystemTime};

    /// Deletes the test's own task, also when the test fails.
    struct Throwaway(String);

    impl Drop for Throwaway {
        fn drop(&mut self) {
            let _ = delete(&self.0);
        }
    }

    fn written(name: &str) -> SystemTime {
        std::fs::metadata(never_ran::task_file(name))
            .and_then(|file| file.modified())
            .expect("Task Scheduler keeps a file per task")
    }

    /// With the real Task Scheduler, a name of its own and a program of
    /// Windows that ends at once and shows no window.
    #[test]
    fn a_real_task_is_made_read_run_repaired_and_deleted() {
        let task = Throwaway(format!("WinCraft.q38-{}", std::process::id()));
        let name = task.0.as_str();
        let exe = Path::new(r"C:\Windows\System32\dllhost.exe");
        assert_eq!(exists(name), Ok(false));
        assert_eq!(xml(name), Ok(None));
        assert_eq!(last_result(name), Ok(None));
        assert!(run(name).is_err() && delete(name).is_err());

        create_task(name, exe).unwrap();
        assert!(task_exists(name));
        let found = queried_task(name).expect("the task was just made");
        assert_eq!(found.arguments, FROM_TASK_FLAG);
        assert_eq!(check(Some(&found), exe), Check::Ok);
        assert_eq!(last_result(name), Ok(Some(HAS_NOT_RUN)));

        run(name).unwrap();
        let began = Instant::now();
        while last_result(name) != Ok(Some(0)) {
            assert!(
                began.elapsed() < Duration::from_secs(30),
                "last result: {:?}",
                last_result(name)
            );
            std::thread::sleep(Duration::from_millis(50));
        }

        let definition = task_xml(&user_name().unwrap(), exe);
        let taken = create(name, &definition).unwrap_err();
        assert!(taken.contains("0x800700B7"), "already there: {taken}");

        // The same definition must still give a new task.
        let first = written(name);
        std::thread::sleep(Duration::from_millis(50));
        create_task(name, exe).unwrap();
        let second = written(name);
        assert!(second > first);
        assert_eq!(last_result(name), Ok(Some(HAS_NOT_RUN)), "a new task");

        let damaged = definition.replace("dllhost.exe", "gone.exe");
        replace_task(name, &damaged).unwrap();
        let found = queried_task(name);
        assert!(matches!(check(found.as_ref(), exe), Check::MovedFrom(_)));
        let third = written(name);
        std::thread::sleep(Duration::from_millis(50));
        create_task(name, exe).unwrap();
        assert!(written(name) > third);
        assert_eq!(check(queried_task(name).as_ref(), exe), Check::Ok);

        delete_task(name).unwrap();
        assert!(!task_exists(name));
        assert!(!never_ran::task_file(name).exists());
    }

    #[test]
    fn a_definition_windows_cannot_read_is_an_error() {
        let task = Throwaway(format!("WinCraft.q38-bad-{}", std::process::id()));
        let refused = create(&task.0, "<Task>").unwrap_err();
        assert!(refused.contains("could not create the task"), "{refused}");
        assert_eq!(exists(&task.0), Ok(false));
    }

    #[test]
    fn an_error_says_what_failed_in_windows_words_and_its_code() {
        let line = failed("create the task", 0x8007_0005_u32 as HRESULT);
        assert!(line.starts_with("Task Scheduler could not create the task: "));
        assert!(line.ends_with(" (0x80070005)"), "{line}");
        assert!(!line.contains("os error"));
    }
}
