//! Starting WinCraft when the user signs in, and coming back when Windows
//! closes it for an update.
//!
//! Sign-in start is a per-user logon task in Task Scheduler. The registry
//! Run key is only the fallback for when a task cannot be created: on one PC
//! Explorer ran every other Run entry and never attempted WinCraft's.

use std::path::Path;
use std::process::{Command, Stdio};

use std::os::windows::process::CommandExt;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameSamCompatible};
use windows_sys::Win32::System::Recovery::{
    RegisterApplicationRestart, RESTART_NO_CRASH, RESTART_NO_HANG,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::core::app::{app, Name};
use crate::core::session::StartKind;
use crate::core::{decode_console, install, instance, wide};

mod health;
mod never_ran;

pub use health::note_instance_lock;
use health::Queried;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub(crate) static VALUE_NAME: Name = Name::new(|app| app.name.to_string());
pub(crate) static TASK_NAME: Name = Name::new(|app| app.name.to_string());

/// The command line Windows gives WinCraft when it starts it again after an
/// update. The program's own name is not part of it.
pub const RESTARTED_FLAG: &str = "--restarted";

/// The argument the logon task (and the Run key) starts WinCraft with, so a
/// start at sign-in can be told from a start by hand.
pub const FROM_TASK_FLAG: &str = "--from-task";

/// The `<Version>` in the task. A task with another one is made again once.
/// 2: from here on "made again" really makes a new task (`replaced_with`).
const TASK_VERSION: &str = "2";

/// The Run key, or `None` when it is not there: Windows makes it only when the
/// first program asks for a start at sign-in, so a new PC can be without it.
fn open(path: &str) -> Result<Option<HKEY>, String> {
    let mut key: HKEY = std::ptr::null_mut();
    let access = KEY_READ | KEY_WRITE;
    match unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(path).as_ptr(), 0, access, &mut key) } {
        ERROR_SUCCESS => Ok(Some(key)),
        ERROR_FILE_NOT_FOUND => Ok(None),
        status => {
            log::warn!("cannot open the Run registry key (error {status})");
            Err(format!("cannot open the Run registry key (error {status})"))
        }
    }
}

fn open_or_make(path: &str) -> Result<HKEY, String> {
    let mut key: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_WRITE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if status == ERROR_SUCCESS {
        Ok(key)
    } else {
        Err(format!("cannot open the Run registry key (error {status})"))
    }
}

fn write_run_value(exe: &Path) -> Result<(), String> {
    write_run_value_in(RUN_KEY, exe)
}

fn write_run_value_in(path: &str, exe: &Path) -> Result<(), String> {
    let key = open_or_make(path)?;
    let command = wide(&format!("\"{}\" {FROM_TASK_FLAG}", exe.display()));
    let status = unsafe {
        RegSetValueExW(
            key,
            wide(&instance::name(&VALUE_NAME)).as_ptr(),
            0,
            REG_SZ,
            command.as_ptr() as *const u8,
            (command.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!("registry write failed (error {status})"))
    }
}

/// Whether there was a value to remove.
fn remove_run_value() -> Result<bool, String> {
    remove_run_value_in(RUN_KEY)
}

fn remove_run_value_in(path: &str) -> Result<bool, String> {
    let Some(key) = open(path)? else {
        return Ok(false);
    };
    let status = unsafe { RegDeleteValueW(key, wide(&instance::name(&VALUE_NAME)).as_ptr()) };
    unsafe { RegCloseKey(key) };
    match status {
        ERROR_SUCCESS => Ok(true),
        // Already the state the caller asked for.
        ERROR_FILE_NOT_FOUND => Ok(false),
        _ => Err(format!("registry write failed (error {status})")),
    }
}

fn task_name() -> String {
    instance::name(&TASK_NAME)
}

struct Ran {
    code: i32,
    text: String,
}

fn run_schtasks(args: &[&str]) -> Result<Ran, String> {
    let system = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let exe = Path::new(&system).join("System32").join("schtasks.exe");
    let output = Command::new(&exe)
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    let mut bytes = output.stdout;
    bytes.extend(output.stderr);
    Ok(Ran {
        code: output.status.code().unwrap_or(-1),
        text: decode_output(&bytes),
    })
}

/// schtasks writes an XML declaration that says UTF-16 over bytes in the
/// console's code page, but a UTF-16 stream with a byte order mark is
/// handled too.
fn decode_output(bytes: &[u8]) -> String {
    match bytes.strip_prefix(&[0xFF, 0xFE]) {
        Some(rest) => {
            let (units, _) = rest.as_chunks::<2>();
            let units: Vec<u16> = units.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        }
        None => decode_console(bytes),
    }
}

/// The file `schtasks /XML` accepts: UTF-16LE with a byte order mark.
fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The task's definition. The trigger and the principal both name the user:
/// without that a non-admin user gets "Access is denied" for a logon task.
pub(crate) fn task_xml(user: &str, exe: &Path) -> String {
    let app = xml_escape(app().name);
    let user = xml_escape(user);
    let command = xml_escape(&exe.to_string_lossy());
    let folder = exe.parent().map(|dir| xml_escape(&dir.to_string_lossy()));
    let folder = folder.map_or_else(String::new, |dir| {
        format!("<WorkingDirectory>{dir}</WorkingDirectory>")
    });
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Version>{TASK_VERSION}</Version><Description>Starts {app} when you sign in.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId><Delay>PT5S</Delay></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings><Enabled>true</Enabled><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy></Settings>
  <Actions Context="Author"><Exec><Command>{command}</Command><Arguments>{FROM_TASK_FLAG}</Arguments>{folder}</Exec></Actions>
</Task>
"#
    )
}

/// The program a task starts, from the XML `schtasks /Query /XML` prints.
fn command_in_xml(xml: &str) -> Option<String> {
    let rest = xml.split_once("<Command>")?.1;
    let command = xml_unescape(rest.split_once("</Command>")?.0);
    let command = command.trim().trim_matches('"');
    (!command.is_empty()).then(|| command.to_string())
}

fn user_name() -> Result<String, String> {
    let mut buffer = [0u16; 256];
    let mut size = buffer.len() as u32;
    let found = unsafe { GetUserNameExW(NameSamCompatible, buffer.as_mut_ptr(), &mut size) };
    if found && size > 0 {
        return Ok(String::from_utf16_lossy(&buffer[..size as usize]));
    }
    match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        (Ok(domain), Ok(user)) if !user.is_empty() => Ok(format!("{domain}\\{user}")),
        _ => Err("cannot find the user name".to_string()),
    }
}

fn create_task(name: &str, exe: &Path) -> Result<(), String> {
    let xml = task_xml(&user_name()?, exe);
    let file = std::env::temp_dir().join(format!(
        "{}-task-{}-{name}.xml",
        app().id,
        std::process::id()
    ));
    std::fs::write(&file, utf16le_with_bom(&xml))
        .map_err(|e| format!("cannot write {}: {e}", file.display()))?;
    let ran = replaced_with(
        || task_exists(name),
        || delete_task(name),
        || {
            run_schtasks(&[
                "/Create",
                "/TN",
                name,
                "/XML",
                &file.to_string_lossy(),
                "/F",
            ])
        },
    );
    let _ = std::fs::remove_file(&file);
    let ran = ran?;
    if ran.code == 0 {
        Ok(())
    } else {
        Err(format!(
            "schtasks /Create exited with {}: {}",
            ran.code,
            ran.text.trim()
        ))
    }
}

/// Makes a new task, never over an old one. `/Create /F` with the same
/// definition changes nothing at all, so a task that Windows no longer starts
/// at sign-in stayed as it was: Defender puts a task's file and registry keys
/// back behind Task Scheduler's back (seen on 2026-12-25 and 2026-12-29).
/// A program the old task started keeps running.
fn replaced_with<T>(
    exists: impl FnOnce() -> bool,
    delete: impl FnOnce() -> Result<(), String>,
    create: impl FnOnce() -> T,
) -> T {
    if exists() {
        if let Err(err) = delete() {
            log::warn!("cannot delete the old logon task, writing over it: {err}");
        }
    }
    create()
}

fn task_exists(name: &str) -> bool {
    matches!(run_schtasks(&["/Query", "/TN", name]), Ok(ran) if ran.code == 0)
}

/// `None` when the task is missing or its program cannot be read.
fn queried_task(name: &str) -> Option<Queried> {
    let ran = run_schtasks(&["/Query", "/TN", name, "/XML"]).ok()?;
    if ran.code != 0 {
        return None;
    }
    Some(Queried {
        command: command_in_xml(&ran.text)?,
        arguments: health::arguments_in_xml(&ran.text),
        version: health::version_in_xml(&ran.text),
    })
}

fn delete_task(name: &str) -> Result<(), String> {
    let ran = run_schtasks(&["/Delete", "/TN", name, "/F"])?;
    if ran.code == 0 {
        Ok(())
    } else {
        Err(format!(
            "schtasks /Delete exited with {}: {}",
            ran.code,
            ran.text.trim()
        ))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Check {
    Ok,
    Missing,
    MovedFrom(String),
    /// Made by a version before `--from-task`, so it is made again once.
    NoFlag,
    /// Made before `TASK_VERSION`, so it is made again once.
    Older,
}

/// What the task found by a query says about the exe that is running now.
fn check(queried: Option<&Queried>, exe: &Path) -> Check {
    let Some(found) = queried else {
        return Check::Missing;
    };
    if found.command.to_lowercase() != exe.to_string_lossy().to_lowercase() {
        Check::MovedFrom(found.command.clone())
    } else if found.arguments != FROM_TASK_FLAG {
        Check::NoFlag
    } else if found.version != TASK_VERSION {
        Check::Older
    } else {
        Check::Ok
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Installed {
    Task,
    RunKey,
}

/// A task when one can be made, else the Run key. Once the task exists the
/// old Run value goes, or WinCraft would be started twice at sign-in.
fn install_with(
    create: impl FnOnce() -> Result<(), String>,
    write_run: impl FnOnce() -> Result<(), String>,
    remove_run: impl FnOnce() -> bool,
) -> Result<Installed, String> {
    match create() {
        Ok(()) => {
            if remove_run() {
                log::info!("removed the old Run key value, the logon task replaces it");
            }
            Ok(Installed::Task)
        }
        Err(reason) => {
            log::warn!("cannot create the logon task, using the Run key: {reason}");
            write_run()?;
            Ok(Installed::RunKey)
        }
    }
}

/// Why this WinCraft must leave the logon task alone, or None when it may
/// create and repoint it. Only the installed copy owns the task, or any copy
/// when none is installed (a WinCraft that was never put through `--install`).
/// Without this a dev build started while the installed one is closed would
/// repoint the task at itself. Whether the task exists does not matter: a
/// missing task is not created for a dev build either.
fn hands_off_reason(running: &Path, installed: &Path, installed_exists: bool) -> Option<String> {
    if !installed_exists || install::same_path(running, installed) {
        return None;
    }
    let plain = |path: &Path| {
        path.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_string()
    };
    Some(format!(
        "autostart: this is not the installed {app} ({}); the logon task keeps starting {}",
        plain(running),
        plain(installed),
        app = app().name
    ))
}

/// `hands_off_reason` for the program running now. Paths are canonicalized
/// first, so a link or a short name does not make the installed copy look
/// like another one.
pub fn hands_off_note() -> Option<String> {
    let running = std::env::current_exe().ok()?;
    let running = running.canonicalize().unwrap_or(running);
    let installed = install::exe();
    let installed_exists = installed.is_file();
    let installed = installed.canonicalize().unwrap_or(installed);
    hands_off_reason(&running, &installed, installed_exists)
}

fn install() -> Result<Installed, String> {
    let exe = std::env::current_exe().map_err(|e| format!("cannot find own path: {e}"))?;
    point_at(&exe)
}

/// `install`, then a test start of the new task (see `health`). A task
/// Windows cannot start is replaced by the Run key.
fn install_checked() -> Result<Installed, String> {
    let installed = install()?;
    if installed != Installed::Task {
        return Ok(installed);
    }
    let exe = std::env::current_exe().map_err(|e| format!("cannot find own path: {e}"))?;
    let name = task_name();
    let tried = health::try_task(
        health::may_run_task(health::holds_lock(), instance::is_test()),
        run_task,
        || delete_task(&name),
        || write_run_value(&exe),
    )?;
    let line = health::tried_line(&tried);
    match tried {
        health::Tried::FellBack(_) => log::warn!("{line}"),
        _ => log::info!("{line}"),
    }
    Ok(health::installed_after(&tried))
}

/// Makes Windows start `exe` at sign-in: the logon task, or the Run key when
/// no task can be made. `--install` uses it for the copy it just made.
pub fn point_at(exe: &Path) -> Result<Installed, String> {
    let name = task_name();
    install_with(
        || create_task(&name, exe),
        || write_run_value(exe),
        || remove_run_value().unwrap_or(false),
    )
}

/// This instance's logon task: `WinCraft`, or `WinCraft.<suffix>` in a test
/// instance.
pub fn task_label() -> String {
    task_name()
}

pub fn task_exists_now() -> bool {
    task_exists(&task_name())
}

/// Starts the logon task now. Task Scheduler starts WinCraft as it would at
/// sign-in, so it is nobody's child: not the terminal's, not a package's.
pub fn run_task() -> Result<(), String> {
    let name = task_name();
    let ran = run_schtasks(&["/Run", "/TN", &name])?;
    if ran.code == 0 {
        Ok(())
    } else {
        Err(format!(
            "schtasks /Run exited with {}: {}",
            ran.code,
            ran.text.trim()
        ))
    }
}

fn remove() -> Result<(), String> {
    let name = task_name();
    let task = if task_exists(&name) {
        delete_task(&name)
    } else {
        Ok(())
    };
    let run = remove_run_value().map(|_| ());
    task.and(run)
}

/// Turns start-at-sign-in on or off. On, it is the logon task, or the Run
/// key when the task cannot be made; off, both are removed. Another copy than
/// the installed one may do neither.
pub fn set(enabled: bool) -> Result<(), String> {
    set_unless_hands_off(
        hands_off_note(),
        enabled,
        || install_checked().map(|_| ()),
        remove,
    )
}

/// Removes the logon task and the Run value for `--uninstall`, which is an
/// explicit command and so allowed from any copy.
pub fn remove_for_uninstall() -> Result<(), String> {
    remove()
}

fn set_unless_hands_off(
    note: Option<String>,
    enabled: bool,
    on: impl FnOnce() -> Result<(), String>,
    off: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if let Some(note) = note {
        return Err(note);
    }
    if enabled {
        on()
    } else {
        off()
    }
}

/// Makes what Windows will do at sign-in match `start_with_windows`, on its
/// own thread because starting schtasks takes a moment. With the switch on,
/// this repairs a task that was deleted, whose exe was moved, or that a
/// version without tasks never had, and re-creates one that did not start
/// WinCraft at this sign-in (`start`).
pub fn sync_in_background(wanted: bool, start: StartKind) {
    let started = std::thread::Builder::new()
        .name("wincraft-autostart".to_string())
        .spawn(move || sync(wanted, start));
    if let Err(err) = started {
        log::warn!("could not start the autostart thread: {err}");
    }
}

fn sync(wanted: bool, start: StartKind) {
    let name = task_name();
    if !wanted {
        // Only the switch removes the task. A config.json that reads "off"
        // by mistake, such as an old copy in the real profile next to the
        // one a virtualized process wrote, must not silently end autostart.
        if remove_run_value().unwrap_or(false) {
            log::info!("removed the old Run key value, start_with_windows is off");
        }
        if task_exists(&name) {
            log::warn!("the logon task exists but start_with_windows is off; the switch in Settings removes it");
        }
        return;
    }
    if let Some(note) = hands_off_note() {
        log::info!("{note}");
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(err) => {
            log::warn!("cannot find own path: {err}");
            return;
        }
    };
    let repair = health::repair_at_start(wanted, start);
    let why = match check(queried_task(&name).as_ref(), &exe) {
        Check::Ok if repair => {
            log::info!(
                "{app} did not start at sign-in; re-creating the start task",
                app = app().name
            );
            app()
                .words("WinCraft did not start at sign-in")
                .into_owned()
        }
        Check::Ok if never_ran_since_sign_in(&name) => {
            log::info!("the logon task never ran, though Windows signed in after it was made; re-creating it");
            "it never ran at sign-in".to_string()
        }
        Check::Ok => {
            let old = remove_run_value().unwrap_or(false);
            log::info!(
                "logon task ok{}",
                if old {
                    ", removed the old Run key value"
                } else {
                    ""
                }
            );
            return;
        }
        Check::Missing => "it was missing".to_string(),
        Check::MovedFrom(path) => format!("it started {path}"),
        Check::NoFlag => format!("it did not pass {FROM_TASK_FLAG}"),
        Check::Older => "an older version made it".to_string(),
    };
    match install_checked() {
        Ok(Installed::Task) => log::info!("logon task recreated ({why})"),
        Ok(Installed::RunKey) => log::info!("fell back to the Run key"),
        Err(err) => log::error!("could not set up start at sign-in: {err}"),
    }
}

fn never_ran_since_sign_in(name: &str) -> bool {
    let Some(task_age) = never_ran::task_file_age(name) else {
        return false;
    };
    let last = run_schtasks(&["/Query", "/TN", name, "/V", "/FO", "CSV", "/NH"])
        .ok()
        .and_then(|ran| never_ran::last_result_in_csv(&ran.text));
    never_ran::stale(last, task_age, crate::core::session::sign_in_age().0)
}

/// Asks Windows to start WinCraft again when an installer or Windows Update
/// closes it, and after an update restart. Not after a crash or a hang, so a
/// bug can never turn into a restart loop.
pub fn register_restart() {
    let hr = unsafe {
        RegisterApplicationRestart(
            wide(RESTARTED_FLAG).as_ptr(),
            RESTART_NO_CRASH | RESTART_NO_HANG,
        )
    };
    if hr < 0 {
        log::warn!("RegisterApplicationRestart failed (0x{:08X})", hr as u32);
    } else {
        log::info!("registered with Windows to be started again after an update closes it");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::path::PathBuf;

    const EXE: &str = r"C:\Tools\Win & Co\wincraft.exe";

    const INSTALLED: &str = r"C:\Users\Ann\AppData\Local\Programs\WinCraft\wincraft.exe";
    const DEV: &str = r"E:\code\wincraft\target\release\wincraft.exe";

    /// GitHub's clean Windows had no Run key, and `--uninstall` failed there.
    #[test]
    fn a_pc_without_the_run_key_has_nothing_to_remove_and_gets_the_key_when_needed() {
        use windows_sys::Win32::System::Registry::RegDeleteKeyW;

        let path = format!(r"Software\WinCraft-test-run-{}", std::process::id());
        assert_eq!(remove_run_value_in(&path), Ok(false));
        assert_eq!(open(&path), Ok(None), "looking must not make the key");

        assert_eq!(write_run_value_in(&path, Path::new(EXE)), Ok(()));
        assert_eq!(remove_run_value_in(&path), Ok(true));
        assert_eq!(remove_run_value_in(&path), Ok(false));
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(&path).as_ptr()) };
        assert_eq!(open(&path), Ok(None));
    }

    #[test]
    fn another_copy_can_neither_make_nor_remove_the_task() {
        let note = hands_off_reason(Path::new(DEV), Path::new(INSTALLED), true);
        let touched = Cell::new(false);
        for enabled in [true, false] {
            let touch = || {
                touched.set(true);
                Ok(())
            };
            let result = set_unless_hands_off(note.clone(), enabled, touch, touch);
            assert_eq!(result.as_ref().err(), note.as_ref());
        }
        assert!(!touched.get());
        assert_eq!(
            set_unless_hands_off(None, false, || Err("on".into()), || Ok(())),
            Ok(())
        );
        assert_eq!(
            set_unless_hands_off(None, true, || Err("on".into()), || Ok(())),
            Err("on".to_string())
        );
    }

    #[test]
    fn the_installed_copy_manages_the_task() {
        assert_eq!(
            hands_off_reason(Path::new(INSTALLED), Path::new(INSTALLED), true),
            None
        );
    }

    #[test]
    fn another_copy_leaves_the_task_alone_when_a_copy_is_installed() {
        let note = hands_off_reason(Path::new(DEV), Path::new(INSTALLED), true).unwrap();
        assert_eq!(
            note,
            format!("autostart: this is not the installed WinCraft ({DEV}); the logon task keeps starting {INSTALLED}")
        );
    }

    #[test]
    fn with_no_installed_copy_any_copy_manages_the_task() {
        assert_eq!(
            hands_off_reason(Path::new(DEV), Path::new(INSTALLED), false),
            None
        );
    }

    #[test]
    fn a_missing_task_is_not_created_for_another_copy() {
        // The decision takes no task state, so it is the same with the task
        // gone: sync returns before it queries the task at all.
        assert!(hands_off_reason(Path::new(DEV), Path::new(INSTALLED), true).is_some());
    }

    #[test]
    fn case_slashes_and_the_extended_prefix_do_not_make_another_copy() {
        let spelled = r"\\?\c:/users/ann/appdata/local/programs/wincraft/WINCRAFT.EXE";
        assert_eq!(
            hands_off_reason(Path::new(spelled), Path::new(INSTALLED), true),
            None
        );
    }

    #[test]
    fn the_note_shows_paths_without_the_extended_prefix() {
        let running = format!(r"\\?\{DEV}");
        let note = hands_off_reason(Path::new(&running), Path::new(INSTALLED), true).unwrap();
        assert!(note.contains(&format!("({DEV})")), "{note}");
    }

    #[test]
    fn the_task_starts_the_exe_for_the_user_five_seconds_after_sign_in() {
        let xml = task_xml(r"PC\Ann", Path::new(r"C:\Tools\wincraft.exe"));
        assert!(xml.contains(
            r"<Command>C:\Tools\wincraft.exe</Command><Arguments>--from-task</Arguments>"
        ));
        assert_eq!(health::arguments_in_xml(&xml), FROM_TASK_FLAG);
        assert!(xml.contains(r"<WorkingDirectory>C:\Tools</WorkingDirectory>"));
        assert!(xml.contains(r"<Delay>PT5S</Delay>"));
        assert!(xml.contains(r"<LogonTrigger><Enabled>true</Enabled><UserId>PC\Ann</UserId>"));
        assert!(xml.contains(r"<UserId>PC\Ann</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel>"));
    }

    #[test]
    fn characters_that_mean_something_in_xml_are_escaped() {
        let xml = task_xml(r"PC\A<n>&'x", Path::new(EXE));
        assert!(xml.contains(r"<UserId>PC\A&lt;n&gt;&amp;&apos;x</UserId>"));
        assert!(xml.contains(r"<Command>C:\Tools\Win &amp; Co\wincraft.exe</Command>"));
        assert!(xml.contains(r"<WorkingDirectory>C:\Tools\Win &amp; Co</WorkingDirectory>"));
    }

    #[test]
    fn a_test_instance_gets_its_own_task_name() {
        assert_eq!(instance::with_suffix(&TASK_NAME, ""), "WinCraft");
        assert_eq!(
            instance::with_suffix(&TASK_NAME, "rmtest"),
            "WinCraft.rmtest"
        );
    }

    #[test]
    fn the_command_comes_back_out_of_the_xml_unescaped() {
        let xml = task_xml(r"PC\Ann", Path::new(EXE));
        assert_eq!(command_in_xml(&xml).as_deref(), Some(EXE));
        assert_eq!(
            command_in_xml("<Exec>\r\r\n<Command>\"C:\\a b\\x.exe\"</Command></Exec>").as_deref(),
            Some(r"C:\a b\x.exe")
        );
        assert_eq!(command_in_xml("<Task></Task>"), None);
        assert_eq!(command_in_xml("<Command> </Command>"), None);
    }

    #[test]
    fn the_task_file_is_utf16_little_endian_with_a_byte_order_mark() {
        assert_eq!(
            utf16le_with_bom("A\u{436}"),
            [0xFF, 0xFE, 0x41, 0x00, 0x36, 0x04]
        );
    }

    #[test]
    fn schtasks_output_is_read_as_utf16_or_as_the_console_code_page() {
        assert_eq!(decode_output(b"<Task/>\r\r\n"), "<Task/>\r\r\n");
        assert_eq!(
            decode_output(&[0xFF, 0xFE, 0x41, 0x00, 0x36, 0x04]),
            "A\u{436}"
        );
        assert_eq!(decode_output(&[]), "");
    }

    #[test]
    fn a_task_for_another_exe_or_no_task_needs_repair() {
        let exe = PathBuf::from(EXE);
        let task = |command: &str, arguments: &str| Queried {
            command: command.to_string(),
            arguments: arguments.to_string(),
            version: TASK_VERSION.to_string(),
        };
        assert_eq!(check(Some(&task(EXE, FROM_TASK_FLAG)), &exe), Check::Ok);
        assert_eq!(
            check(Some(&task(&EXE.to_uppercase(), FROM_TASK_FLAG)), &exe),
            Check::Ok
        );
        assert_eq!(check(None, &exe), Check::Missing);
        assert_eq!(
            check(Some(&task(r"D:\old\wincraft.exe", FROM_TASK_FLAG)), &exe),
            Check::MovedFrom(r"D:\old\wincraft.exe".to_string())
        );
    }

    #[test]
    fn a_task_made_before_the_from_task_argument_is_made_again() {
        let exe = PathBuf::from(EXE);
        let old = Queried {
            command: EXE.to_string(),
            arguments: String::new(),
            version: String::new(),
        };
        assert_eq!(check(Some(&old), &exe), Check::NoFlag);
    }

    #[test]
    fn a_task_of_before_the_real_repair_is_made_again_once() {
        let made = |xml: &str| Queried {
            command: command_in_xml(xml).unwrap(),
            arguments: health::arguments_in_xml(xml),
            version: health::version_in_xml(xml),
        };
        let now = task_xml(r"PC\Ann", Path::new(EXE));
        let before = now.replace("<Version>2</Version>", "");
        assert_eq!(check(Some(&made(&before)), Path::new(EXE)), Check::Older);
        assert_eq!(check(Some(&made(&now)), Path::new(EXE)), Check::Ok);
    }

    #[test]
    fn an_old_task_is_deleted_before_a_new_one_is_made() {
        let steps = std::cell::RefCell::new(Vec::new());
        let make = |exists: bool, deleted: Result<(), String>| {
            steps.borrow_mut().clear();
            replaced_with(
                || exists,
                || {
                    steps.borrow_mut().push("delete");
                    deleted
                },
                || steps.borrow_mut().push("create"),
            );
            steps.borrow().clone()
        };
        assert_eq!(make(true, Ok(())), ["delete", "create"]);
        assert_eq!(make(false, Ok(())), ["create"]);
        assert_eq!(make(true, Err("denied".into())), ["delete", "create"]);
    }

    #[test]
    fn a_created_task_replaces_the_run_value() {
        let removed = Cell::new(false);
        let wrote = Cell::new(false);
        let result = install_with(
            || Ok(()),
            || {
                wrote.set(true);
                Ok(())
            },
            || {
                removed.set(true);
                true
            },
        );
        assert_eq!(result, Ok(Installed::Task));
        assert!(removed.get());
        assert!(!wrote.get());
    }

    #[test]
    fn a_task_that_cannot_be_created_falls_back_to_the_run_value() {
        let removed = Cell::new(false);
        let wrote = Cell::new(false);
        let result = install_with(
            || Err("Access is denied".to_string()),
            || {
                wrote.set(true);
                Ok(())
            },
            || {
                removed.set(true);
                true
            },
        );
        assert_eq!(result, Ok(Installed::RunKey));
        assert!(wrote.get());
        assert!(!removed.get());
    }

    #[test]
    fn with_no_task_and_no_run_value_the_error_is_the_registry_one() {
        let result = install_with(
            || Err("no schtasks".to_string()),
            || Err("registry write failed".to_string()),
            || false,
        );
        assert_eq!(result, Err("registry write failed".to_string()));
    }

    #[test]
    fn windows_keeps_the_restart_registration_without_crash_and_hang_restarts() {
        use windows_sys::Win32::System::Recovery::GetApplicationRestartSettings;
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        register_restart();
        let mut line = [0u16; 64];
        let mut size = line.len() as u32;
        let mut flags = 0u32;
        let hr = unsafe {
            GetApplicationRestartSettings(
                GetCurrentProcess(),
                line.as_mut_ptr(),
                &mut size,
                &mut flags,
            )
        };
        assert!(hr >= 0, "0x{:08X}", hr as u32);
        let text = String::from_utf16_lossy(&line[..size as usize - 1]);
        assert_eq!(text, RESTARTED_FLAG);
        assert_eq!(flags, RESTART_NO_CRASH | RESTART_NO_HANG);
    }
}
