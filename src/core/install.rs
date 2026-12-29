//! `wincraft.exe --install`: the one-time move into a per-user Programs
//! folder, `%LOCALAPPDATA%\Programs\WinCraft`. It is the only copy the
//! in-app updater replaces, so a build in a repo or a download folder is
//! never overwritten. `--uninstall` takes the Start menu shortcut and the
//! logon task away again and leaves the settings and the program alone.

use std::ffi::{c_void, OsString};
use std::fs;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use windows_sys::core::{IUnknown_Vtbl, BOOL, GUID, HRESULT, PCWSTR};
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows_sys::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW};

use crate::core::app::{app, App, Name};
use crate::core::autostart::{self, Installed};
use crate::core::com::{self, ComPtr};
use crate::core::config::{self, Config};
use crate::core::{install_path, instance, logging, old_copy, package, quit, wide};

pub static EXE_NAME: Name = Name::new(|app| app.exe.to_string());
/// A test instance's install folder, so a live test of `--install` or of an
/// update never touches the real one. Ignored without `WINCRAFT_INSTANCE`.
pub static DIR_ENV: Name = Name::new(|app| app.env("INSTALL_DIR"));
/// The copy waits here until the running WinCraft has closed, so a failed
/// copy changes nothing.
pub(crate) static STAGED: Name = Name::new(|app| app.file("install.tmp"));

/// Exit codes of `--install` and `--uninstall`.
pub const DONE: i32 = 0;
pub const FAILED: i32 = 1;
pub const REFUSED: i32 = 2;

const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
const IID_ISHELL_LINK_W: GUID = GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
const IID_IPERSIST_FILE: GUID = GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);

#[repr(C)]
struct IShellLinkWVtbl {
    _base: IUnknown_Vtbl,
    _get_path: unsafe extern "system" fn(),
    _get_id_list: unsafe extern "system" fn(),
    _set_id_list: unsafe extern "system" fn(),
    _get_description: unsafe extern "system" fn(),
    set_description: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
    _get_working_directory: unsafe extern "system" fn(),
    set_working_directory: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
    _get_arguments: unsafe extern "system" fn(),
    _set_arguments: unsafe extern "system" fn(),
    _get_hotkey: unsafe extern "system" fn(),
    _set_hotkey: unsafe extern "system" fn(),
    _get_show_cmd: unsafe extern "system" fn(),
    _set_show_cmd: unsafe extern "system" fn(),
    _get_icon_location: unsafe extern "system" fn(),
    _set_icon_location: unsafe extern "system" fn(),
    _set_relative_path: unsafe extern "system" fn(),
    _resolve: unsafe extern "system" fn(),
    set_path: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
}

#[repr(C)]
struct IPersistFileVtbl {
    _base: IUnknown_Vtbl,
    _get_class_id: unsafe extern "system" fn(),
    _is_dirty: unsafe extern "system" fn(),
    _load: unsafe extern "system" fn(),
    save: unsafe extern "system" fn(*mut c_void, PCWSTR, BOOL) -> HRESULT,
}

pub fn dir() -> PathBuf {
    dir_from(
        std::env::var_os("LOCALAPPDATA"),
        std::env::var_os(&*DIR_ENV),
        instance::is_test(),
    )
}

fn dir_from(local: Option<OsString>, test_dir: Option<OsString>, test: bool) -> PathBuf {
    if let Some(dir) = test_dir.filter(|dir| test && !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    local
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Programs")
        .join(app().install_folder)
}

pub fn exe() -> PathBuf {
    dir().join(&*EXE_NAME)
}

/// Where the installed copy of any app of ours is, or would be.
pub fn exe_of(of: &App) -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Programs")
        .join(of.install_folder)
        .join(of.exe)
}

/// Whether `exe` is the installed copy, the only one the updater replaces.
pub fn is_installed_copy(exe: &Path) -> bool {
    same_path(exe, &self::exe())
}

/// Windows paths compare without case, and `current_exe` may carry the
/// `\\?\` prefix or forward slashes from whoever started the program.
pub fn same_path(a: &Path, b: &Path) -> bool {
    let plain = |path: &Path| {
        let text = path.to_string_lossy().replace('/', "\\");
        text.trim_start_matches(r"\\?\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    plain(a) == plain(b)
}

/// `%APPDATA%\Microsoft\Windows\Start Menu\Programs\WinCraft.lnk`; a test
/// instance's carries its suffix, so it can never replace the real one.
pub fn shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA").filter(|dir| !dir.is_empty())?;
    Some(shortcut_in(
        Path::new(&appdata),
        &instance::name(app().name),
    ))
}

fn shortcut_in(appdata: &Path, name: &str) -> PathBuf {
    appdata
        .join(r"Microsoft\Windows\Start Menu\Programs")
        .join(format!("{name}.lnk"))
}

/// Starts `exe` outside the job object this process may belong to, so it is
/// not ended together with that job; where breaking away is not allowed, as
/// a plain child.
pub fn start_detached(exe: &Path, args: &[String]) -> std::io::Result<Child> {
    let mut command = Command::new(exe);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    // WinCraft has no console, so this changes nothing for it; the tests
    // start cmd and ping here, and without it each opened a terminal window
    // that stayed for 30 s whenever a crashed run never killed its ping.
    match command
        .creation_flags(CREATE_BREAKAWAY_FROM_JOB | CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(child) => Ok(child),
        Err(_) => command.creation_flags(CREATE_NO_WINDOW).spawn(),
    }
}

/// Replaces `to` with `from` in one step. std::fs::rename asks for POSIX
/// semantics first, which some filesystems refuse even inside one folder.
pub fn replace_file(from: &Path, to: &Path) -> Result<(), String> {
    let moved = unsafe {
        MoveFileExW(
            wide(&from.to_string_lossy()).as_ptr(),
            wide(&to.to_string_lossy()).as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        ) != 0
    };
    if moved {
        Ok(())
    } else {
        Err(format!(
            "cannot move {} to {}: {}",
            from.display(),
            to.display(),
            std::io::Error::last_os_error()
        ))
    }
}

pub fn write_shortcut(link: &Path, target: &Path) -> Result<(), String> {
    if let Some(dir) = link.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let shell_link = ComPtr::create(&CLSID_SHELL_LINK, &IID_ISHELL_LINK_W, CLSCTX_INPROC_SERVER)
        .map_err(|hr| format!("cannot create a shell link ({})", com::hex(hr)))?;
    let calls = unsafe { shell_link.vtable::<IShellLinkWVtbl>() };
    let set = |what: &str,
               call: unsafe extern "system" fn(*mut c_void, PCWSTR) -> HRESULT,
               value: &str| {
        let value = wide(value);
        com::check(unsafe { call(shell_link.as_raw(), value.as_ptr()) })
            .map_err(|hr| format!("cannot set the shortcut's {what} ({})", com::hex(hr)))
    };
    set("target", calls.set_path, &target.to_string_lossy())?;
    if let Some(dir) = target.parent() {
        set(
            "folder",
            calls.set_working_directory,
            &dir.to_string_lossy(),
        )?;
    }
    set("description", calls.set_description, app().shortcut_note)?;
    let file = shell_link
        .query(&IID_IPERSIST_FILE)
        .ok_or_else(|| "the shell link cannot be saved".to_string())?;
    let path = wide(&link.to_string_lossy());
    let saved =
        unsafe { (file.vtable::<IPersistFileVtbl>().save)(file.as_raw(), path.as_ptr(), 1) };
    com::check(saved).map_err(|hr| format!("cannot save {} ({})", link.display(), com::hex(hr)))
}

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Refused(String),
    Failed(String),
}

/// What `--install` and `--uninstall` do besides copying the exe, so a test
/// can run them on temp folders without touching Windows.
trait System {
    /// The Windows package this process runs inside, if any.
    fn package(&self) -> Option<String>;
    fn quit_running(&mut self) -> quit::Outcome;
    /// Writes the Start menu shortcut and says where.
    fn shortcut(&mut self, target: &Path) -> Result<PathBuf, String>;
    /// Points start at sign-in at `exe` when the user wants it; None when
    /// they do not.
    fn logon_task(&mut self, exe: &Path) -> Result<Option<Installed>, String>;
    /// Starts the installed copy and says how.
    fn start(&mut self, exe: &Path, by_task: bool) -> Result<String, String>;
    /// No start at sign-in any more; `say` takes a warning.
    fn stop_at_sign_in(&mut self, say: &mut dyn FnMut(&str)) -> Result<(), String>;
    /// Deletes the Start menu shortcut and says which file it was; None when
    /// there was none.
    fn remove_shortcut(&mut self) -> Result<Option<PathBuf>, String>;
    /// Takes `dir` off the user's PATH; true when it was there.
    fn leave_path(&mut self, dir: &Path) -> Result<bool, String>;
}

fn refusal(package: &str) -> String {
    format!(
        "--install refused: this terminal runs inside {package}, which redirects the files it \
         writes, so Windows would never see the copy or the shortcut. Run it from a terminal \
         that was not started from {package}, such as Windows Terminal opened from the Start menu."
    )
}

fn install_with(
    source: &Path,
    dir: &Path,
    system: &mut dyn System,
    say: &mut dyn FnMut(&str),
) -> Result<(), Failure> {
    if let Some(package) = system.package() {
        return Err(Failure::Refused(refusal(&package)));
    }
    let target = dir.join(&*EXE_NAME);
    let staged = dir.join(&*STAGED);
    let copy = !same_path(source, &target);
    if copy {
        fs::create_dir_all(dir)
            .map_err(|e| Failure::Failed(format!("cannot create {}: {e}", dir.display())))?;
        fs::copy(source, &staged).map_err(|e| {
            Failure::Failed(format!(
                "cannot copy {} to {}: {e}",
                source.display(),
                staged.display()
            ))
        })?;
    } else {
        say(&format!(
            "already running from {}, nothing to copy",
            dir.display()
        ));
    }

    match system.quit_running() {
        quit::Outcome::Closed => say(&app().words("closed the running WinCraft")),
        quit::Outcome::NotRunning => say(&app().words("no WinCraft was running")),
        quit::Outcome::StillRunning => {
            let _ = fs::remove_file(&staged);
            return Err(Failure::Failed(
                app().words("the running WinCraft did not close within 10 seconds, so nothing was changed")
                    .to_string(),
            ));
        }
    }

    if copy {
        replace_file(&staged, &target).map_err(|err| {
            let _ = fs::remove_file(&staged);
            Failure::Failed(format!(
                "{err}; {app} is closed, start it again from {}",
                source.display(),
                app = app().name
            ))
        })?;
        say(&format!(
            "copied {} to {}",
            source.display(),
            target.display()
        ));
    }

    match system.shortcut(&target) {
        Ok(link) => say(&format!("Start menu shortcut: {}", link.display())),
        Err(err) => say(&format!("warning: no Start menu shortcut: {err}")),
    }

    let by_task = match system.logon_task(&target) {
        Ok(Some(Installed::Task)) => {
            say(&format!(
                "logon task {} now starts {}",
                autostart::task_label(),
                target.display()
            ));
            true
        }
        Ok(Some(Installed::RunKey)) => {
            say("no logon task could be made; the Run registry value starts it at sign-in");
            false
        }
        Ok(None) => {
            say("Start with Windows is off, so no logon task was made");
            false
        }
        Err(err) => {
            say(&format!("warning: start at sign-in not changed: {err}"));
            false
        }
    };

    let how = system
        .start(&target, by_task)
        .map_err(|err| Failure::Failed(format!("installed, but it did not start: {err}")))?;
    say(&how);
    say(&format!(
        "done: {app} is installed in {}",
        dir.display(),
        app = app().name
    ));
    Ok(())
}

/// The real thing: Windows' package check, `--quit`, a shell link, Task
/// Scheduler.
struct Windows;

impl Windows {
    /// A file written through `%LOCALAPPDATA%` and where it really landed is
    /// the only sign of a package's redirection: the process has no package
    /// identity of its own.
    fn package_probe() -> Option<String> {
        let probe = config::data_dir().join("install-probe.tmp");
        fs::create_dir_all(config::data_dir()).ok()?;
        fs::write(&probe, b"probe").ok()?;
        let found = package::current(&probe);
        let _ = fs::remove_file(&probe);
        found
    }
}

impl System for Windows {
    fn package(&self) -> Option<String> {
        Self::package_probe()
    }

    fn quit_running(&mut self) -> quit::Outcome {
        quit::run(quit::TIMEOUT)
    }

    fn shortcut(&mut self, target: &Path) -> Result<PathBuf, String> {
        let link = shortcut_path().ok_or_else(|| "APPDATA is not set".to_string())?;
        write_shortcut(&link, target)?;
        Ok(link)
    }

    fn logon_task(&mut self, exe: &Path) -> Result<Option<Installed>, String> {
        if !Config::load().start_with_windows && !autostart::task_exists_now() {
            return Ok(None);
        }
        autostart::point_at(exe).map(Some)
    }

    fn start(&mut self, exe: &Path, by_task: bool) -> Result<String, String> {
        // Before it starts and looks whether it is an old copy.
        old_copy::installed();
        // The task starts WinCraft without this process's environment, so a
        // test instance would come up as the user's own WinCraft.
        if by_task && !instance::is_test() {
            autostart::run_task()?;
            return Ok(app()
                .words("started WinCraft through the logon task")
                .into_owned());
        }
        start_detached(exe, &[]).map_err(|e| format!("cannot start {}: {e}", exe.display()))?;
        Ok(format!("started {}", exe.display()))
    }

    fn stop_at_sign_in(&mut self, say: &mut dyn FnMut(&str)) -> Result<(), String> {
        // The user may delete the program next, and WinCraft says nothing then.
        old_copy::uninstalled();
        // Off in config.json too, or the next start would make the task again.
        let mut config = Config::load();
        if config.start_with_windows {
            config.start_with_windows = false;
            if let Err(err) = config.save() {
                say(&format!("warning: {err}"));
            }
        }
        autostart::remove_for_uninstall()
    }

    fn remove_shortcut(&mut self) -> Result<Option<PathBuf>, String> {
        let Some(link) = shortcut_path().filter(|link| link.exists()) else {
            return Ok(None);
        };
        fs::remove_file(&link)
            .map(|()| Some(link.clone()))
            .map_err(|err| format!("{}: {err}", link.display()))
    }

    fn leave_path(&mut self, dir: &Path) -> Result<bool, String> {
        if instance::is_test() {
            return Ok(false);
        }
        install_path::remove(&mut install_path::UserEnvironment, dir)
    }
}

fn print(line: &str) {
    // Nobody may be reading: a closed pipe must not turn into a panic.
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// Prints each step and writes it to `install.log` next to the settings.
fn reporter() -> impl FnMut(&str) {
    logging::init_to(&config::data_dir().join("install.log"));
    |line: &str| {
        log::info!("{line}");
        print(line);
    }
}

/// Inside a package even the log would land in the hidden copy, so the
/// refusal is only printed.
fn refused_inside_package(flag: &str) -> bool {
    match Windows::package_probe() {
        Some(package) => {
            print(&format!("{app} {} {flag}", app().version, app = app().name));
            print(&refusal(&package).replace("--install", flag));
            true
        }
        None => false,
    }
}

struct ComApartment(bool);

impl ComApartment {
    fn start() -> Self {
        let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
        Self(hr >= 0)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn finish(result: Result<(), Failure>, say: &mut dyn FnMut(&str)) -> i32 {
    match result {
        Ok(()) => DONE,
        Err(Failure::Refused(text)) => {
            say(&text);
            REFUSED
        }
        Err(Failure::Failed(text)) => {
            say(&format!("--install failed: {text}"));
            FAILED
        }
    }
}

/// `wincraft.exe --install`. Safe to run again: from the installed copy
/// it only repairs the shortcut and the task and starts it.
pub fn run() -> i32 {
    if refused_inside_package("--install") {
        return REFUSED;
    }
    let mut say = reporter();
    say(&format!(
        "{app} {} --install",
        app().version,
        app = app().name
    ));
    let source = match std::env::current_exe() {
        Ok(path) => path,
        Err(err) => {
            say(&format!("--install failed: cannot find own path: {err}"));
            return FAILED;
        }
    };
    let _com = ComApartment::start();
    let result = install_with(&source, &dir(), &mut Windows, &mut say);
    finish(result, &mut say)
}

/// `wincraft.exe --uninstall`: closes WinCraft, switches start at sign-in
/// off and removes the shortcut. The program and the settings stay.
pub fn uninstall() -> i32 {
    if refused_inside_package("--uninstall") {
        return REFUSED;
    }
    let mut say = reporter();
    say(&format!(
        "{app} {} --uninstall",
        app().version,
        app = app().name
    ));
    uninstall_with(&dir(), &mut Windows, &mut say)
}

/// Takes away what `install_with` and Settings put into Windows, each under
/// this app's own name, so another app of this code keeps all of its own.
fn uninstall_with(dir: &Path, system: &mut dyn System, say: &mut dyn FnMut(&str)) -> i32 {
    match system.quit_running() {
        quit::Outcome::StillRunning => {
            say(&app()
                .words("--uninstall failed: the running WinCraft did not close within 10 seconds"));
            return FAILED;
        }
        outcome => say(&outcome.message()),
    }
    let mut failed = false;
    match system.stop_at_sign_in(say) {
        Ok(()) => say("start at sign-in removed"),
        Err(err) => {
            say(&format!("could not remove start at sign-in: {err}"));
            failed = true;
        }
    }
    match system.remove_shortcut() {
        Ok(Some(link)) => say(&format!("removed {}", link.display())),
        Ok(None) => {}
        Err(err) => {
            say(&format!("could not remove {err}"));
            failed = true;
        }
    }
    match system.leave_path(dir) {
        Ok(true) => say("removed the install folder from your PATH"),
        Ok(false) => {}
        Err(err) => {
            say(&format!("could not change your PATH: {err}"));
            failed = true;
        }
    }
    say(&format!(
        "left in place: the program in {} and the settings in {}",
        dir.display(),
        config::data_dir().display()
    ));
    if failed {
        FAILED
    } else {
        DONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("wincraft-install-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[derive(Default)]
    struct Fake {
        package: Option<String>,
        quit: Option<quit::Outcome>,
        task: Option<Installed>,
        shortcuts: Vec<PathBuf>,
        tasks: Vec<PathBuf>,
        started: Vec<(PathBuf, bool)>,
    }

    impl System for Fake {
        fn package(&self) -> Option<String> {
            self.package.clone()
        }

        fn quit_running(&mut self) -> quit::Outcome {
            self.quit.unwrap_or(quit::Outcome::Closed)
        }

        fn shortcut(&mut self, target: &Path) -> Result<PathBuf, String> {
            self.shortcuts.push(target.to_path_buf());
            Ok(PathBuf::from("WinCraft.lnk"))
        }

        fn logon_task(&mut self, exe: &Path) -> Result<Option<Installed>, String> {
            self.tasks.push(exe.to_path_buf());
            Ok(self.task.take())
        }

        fn start(&mut self, exe: &Path, by_task: bool) -> Result<String, String> {
            self.started.push((exe.to_path_buf(), by_task));
            Ok("started".to_string())
        }

        fn stop_at_sign_in(&mut self, _say: &mut dyn FnMut(&str)) -> Result<(), String> {
            unreachable!("an install never does this")
        }

        fn remove_shortcut(&mut self) -> Result<Option<PathBuf>, String> {
            unreachable!("an install never does this")
        }

        fn leave_path(&mut self, _dir: &Path) -> Result<bool, String> {
            unreachable!("an install never does this")
        }
    }

    #[test]
    fn the_install_folder_is_under_local_app_data_programs() {
        let local = Some(OsString::from(r"C:\Users\Ann\AppData\Local"));
        assert_eq!(
            dir_from(local.clone(), None, false),
            PathBuf::from(r"C:\Users\Ann\AppData\Local\Programs\WinCraft")
        );
        assert_eq!(
            dir_from(local.clone(), Some(OsString::from(r"D:\scratch")), true),
            PathBuf::from(r"D:\scratch")
        );
        // Only a test instance may point it elsewhere.
        assert_eq!(
            dir_from(local.clone(), Some(OsString::from(r"D:\scratch")), false),
            PathBuf::from(r"C:\Users\Ann\AppData\Local\Programs\WinCraft")
        );
        assert_eq!(
            dir_from(local, Some(OsString::new()), true),
            PathBuf::from(r"C:\Users\Ann\AppData\Local\Programs\WinCraft")
        );
    }

    #[test]
    fn paths_match_without_case_prefix_or_slash_style() {
        let installed = Path::new(r"C:\Users\Ann\AppData\Local\Programs\WinCraft\wincraft.exe");
        assert!(same_path(
            Path::new(r"\\?\c:\users\ann\appdata\local\programs\wincraft\WinCraft.exe"),
            installed
        ));
        assert!(same_path(
            Path::new("C:/Users/Ann/AppData/Local/Programs/WinCraft/wincraft.exe"),
            installed
        ));
        assert!(!same_path(
            Path::new(r"E:\code\wincraft\target\release\wincraft.exe"),
            installed
        ));
    }

    #[test]
    fn a_test_instance_shortcut_never_has_the_real_name() {
        let appdata = Path::new(r"C:\Users\Ann\AppData\Roaming");
        assert_eq!(
            shortcut_in(appdata, &instance::with_suffix("WinCraft", "")),
            PathBuf::from(
                r"C:\Users\Ann\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\WinCraft.lnk"
            )
        );
        assert!(
            shortcut_in(appdata, &instance::with_suffix("WinCraft", "t1"))
                .ends_with(r"Programs\WinCraft.t1.lnk")
        );
    }

    #[test]
    fn install_copies_the_exe_and_running_it_again_changes_nothing() {
        let root = scratch("twice");
        let source = root.join("repo").join(&*EXE_NAME);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, b"build 1").unwrap();
        let dir = root.join("Programs").join("WinCraft");
        let mut lines = Vec::new();

        let mut first = Fake {
            task: Some(Installed::Task),
            ..Fake::default()
        };
        let result = install_with(&source, &dir, &mut first, &mut |line| {
            lines.push(line.to_string())
        });
        assert_eq!(result, Ok(()));
        let target = dir.join(&*EXE_NAME);
        assert_eq!(fs::read(&target).unwrap(), b"build 1");
        assert!(!dir.join(&*STAGED).exists());
        assert_eq!(first.shortcuts, std::slice::from_ref(&target));
        assert_eq!(first.tasks, std::slice::from_ref(&target));
        assert_eq!(first.started, [(target.clone(), true)]);

        // Again from the same build: same files, same shortcut and task.
        let mut again = Fake {
            task: Some(Installed::Task),
            ..Fake::default()
        };
        assert_eq!(install_with(&source, &dir, &mut again, &mut |_| {}), Ok(()));
        assert_eq!(fs::read(&target).unwrap(), b"build 1");
        assert_eq!(again.started, [(target.clone(), true)]);

        // From the installed copy itself: nothing to copy, the rest repaired.
        let mut from_installed = Fake::default();
        lines.clear();
        assert_eq!(
            install_with(&target, &dir, &mut from_installed, &mut |line| {
                lines.push(line.to_string())
            }),
            Ok(())
        );
        assert_eq!(fs::read(&target).unwrap(), b"build 1");
        assert!(lines[0].starts_with("already running from"), "{lines:?}");
        assert_eq!(from_installed.started, [(target.clone(), false)]);
        assert_eq!(
            fs::read_dir(&dir).unwrap().count(),
            1,
            "only wincraft.exe is left in the folder"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_newer_build_replaces_the_installed_copy() {
        let root = scratch("newer");
        let source = root.join(&*EXE_NAME);
        let dir = root.join("Programs");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(&*EXE_NAME), b"old").unwrap();
        fs::write(&source, b"new").unwrap();
        assert_eq!(
            install_with(&source, &dir, &mut Fake::default(), &mut |_| {}),
            Ok(())
        );
        assert_eq!(fs::read(dir.join(&*EXE_NAME)).unwrap(), b"new");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn inside_a_package_install_refuses_and_touches_nothing() {
        let root = scratch("package");
        let source = root.join(&*EXE_NAME);
        fs::write(&source, b"build").unwrap();
        let dir = root.join("Programs");
        let mut system = Fake {
            package: Some("Claude".to_string()),
            ..Fake::default()
        };
        let result = install_with(&source, &dir, &mut system, &mut |_| {});
        let Err(Failure::Refused(text)) = result else {
            panic!("expected a refusal, got {result:?}");
        };
        assert!(text.contains("runs inside Claude"), "{text}");
        assert!(!dir.exists());
        assert!(system.shortcuts.is_empty() && system.tasks.is_empty());
        assert!(system.started.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_wincraft_that_will_not_close_leaves_the_install_as_it_was() {
        let root = scratch("busy");
        let source = root.join(&*EXE_NAME);
        fs::write(&source, b"new").unwrap();
        let dir = root.join("Programs");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(&*EXE_NAME), b"old").unwrap();
        let mut system = Fake {
            quit: Some(quit::Outcome::StillRunning),
            ..Fake::default()
        };
        let result = install_with(&source, &dir, &mut system, &mut |_| {});
        assert!(matches!(result, Err(Failure::Failed(_))), "{result:?}");
        assert_eq!(fs::read(dir.join(&*EXE_NAME)).unwrap(), b"old");
        assert!(!dir.join(&*STAGED).exists());
        assert!(system.started.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_shortcut_is_written_where_it_is_asked_for() {
        let root = scratch("lnk");
        let _com = ComApartment::start();
        let link = root.join("Start Menu").join("WinCraft.test.lnk");
        let target = Path::new(r"C:\Tools\wincraft.exe");
        write_shortcut(&link, target).unwrap();
        let bytes = fs::read(&link).unwrap();
        // A shell link starts with its header size, 0x4C.
        assert_eq!(bytes[..4], [0x4C, 0, 0, 0]);
        let _ = fs::remove_dir_all(&root);
    }

    /// A system whose every step can be made to fail.
    struct Flaky {
        shortcut: Result<PathBuf, String>,
        /// Some(true) is a logon task, Some(false) the Run registry value.
        task: Result<Option<bool>, String>,
        start: Result<String, String>,
    }

    impl System for Flaky {
        fn package(&self) -> Option<String> {
            None
        }

        fn quit_running(&mut self) -> quit::Outcome {
            quit::Outcome::NotRunning
        }

        fn shortcut(&mut self, _target: &Path) -> Result<PathBuf, String> {
            self.shortcut.clone()
        }

        fn logon_task(&mut self, _exe: &Path) -> Result<Option<Installed>, String> {
            self.task.clone().map(|kind| {
                kind.map(|task| {
                    if task {
                        Installed::Task
                    } else {
                        Installed::RunKey
                    }
                })
            })
        }

        fn start(&mut self, _exe: &Path, _by_task: bool) -> Result<String, String> {
            self.start.clone()
        }

        fn stop_at_sign_in(&mut self, _say: &mut dyn FnMut(&str)) -> Result<(), String> {
            Err("denied".to_string())
        }

        fn remove_shortcut(&mut self) -> Result<Option<PathBuf>, String> {
            self.shortcut.clone().map(Some)
        }

        fn leave_path(&mut self, _dir: &Path) -> Result<bool, String> {
            Err("locked".to_string())
        }
    }

    fn install_lines(system: &mut Flaky, name: &str) -> (Result<(), Failure>, Vec<String>) {
        let root = scratch(name);
        let source = root.join(&*EXE_NAME);
        fs::write(&source, b"build").unwrap();
        let mut lines = Vec::new();
        let result = install_with(&source, &root.join("Programs"), system, &mut |line| {
            lines.push(line.to_string())
        });
        let _ = fs::remove_dir_all(&root);
        (result, lines)
    }

    #[test]
    fn a_missing_shortcut_or_task_is_a_warning_and_the_install_goes_on() {
        let mut system = Flaky {
            shortcut: Err("no folder".to_string()),
            task: Err("denied".to_string()),
            start: Ok("started it".to_string()),
        };
        let (result, lines) = install_lines(&mut system, "warn");
        assert_eq!(result, Ok(()));
        assert!(
            lines.contains(&"no WinCraft was running".to_string()),
            "{lines:?}"
        );
        assert!(lines.contains(&"warning: no Start menu shortcut: no folder".to_string()));
        assert!(lines.contains(&"warning: start at sign-in not changed: denied".to_string()));
        assert!(lines.contains(&"started it".to_string()));
        assert!(lines
            .last()
            .unwrap()
            .starts_with("done: WinCraft is installed in "));
    }

    #[test]
    fn the_install_says_how_start_at_sign_in_was_set_up() {
        let said = |task| {
            let mut system = Flaky {
                shortcut: Ok(PathBuf::from("WinCraft.lnk")),
                task,
                start: Ok("started".to_string()),
            };
            install_lines(&mut system, "how").1
        };
        let task = said(Ok(Some(true)));
        assert!(
            task.iter().any(|line| line.starts_with("logon task ")),
            "{task:?}"
        );
        assert!(task.contains(&"Start menu shortcut: WinCraft.lnk".to_string()));
        let run_key = said(Ok(Some(false)));
        assert!(run_key
            .iter()
            .any(|line| line.contains("Run registry value")));
        let off = said(Ok(None));
        assert!(off
            .iter()
            .any(|line| line.contains("Start with Windows is off")));
    }

    #[test]
    fn a_copy_that_started_wrong_is_reported_as_installed_but_not_started() {
        let mut system = Flaky {
            shortcut: Ok(PathBuf::from("WinCraft.lnk")),
            task: Ok(None),
            start: Err("no desktop".to_string()),
        };
        let (result, _) = install_lines(&mut system, "nostart");
        assert_eq!(
            result,
            Err(Failure::Failed(
                "installed, but it did not start: no desktop".to_string()
            ))
        );
    }

    #[test]
    fn a_source_that_cannot_be_copied_stops_the_install_with_both_paths_named() {
        let root = scratch("nosource");
        let source = root.join("missing").join(&*EXE_NAME);
        let dir = root.join("Programs");
        let result = install_with(&source, &dir, &mut Fake::default(), &mut |_| {});
        let Err(Failure::Failed(text)) = result else {
            panic!("expected a failure, got {result:?}");
        };
        assert!(text.starts_with("cannot copy "), "{text}");
        assert!(text.contains(&*STAGED), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    /// One made-up Windows both apps are installed in: a real folder for the
    /// exes and shortcuts, and the names of tasks and PATH entries in memory.
    struct SharedPc {
        root: PathBuf,
        tasks: Vec<String>,
        path: String,
        /// The host windows that are open, by class name.
        running: Vec<String>,
    }

    impl install_path::PathStore for SharedPc {
        fn read(&self) -> Result<String, String> {
            Ok(self.path.clone())
        }

        fn write(&mut self, value: &str) -> Result<(), String> {
            self.path = value.to_string();
            Ok(())
        }

        fn broadcast(&mut self) {}
    }

    impl SharedPc {
        fn link(&self) -> PathBuf {
            shortcut_in(&self.root.join("Roaming"), &instance::name(app().name))
        }

        fn dir(&self) -> PathBuf {
            dir_from(Some(self.root.clone().into_os_string()), None, false)
        }

        /// Every file under the root with its bytes.
        fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
            fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
                for entry in fs::read_dir(dir).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        walk(&path, out);
                    } else {
                        out.push((path.clone(), fs::read(&path).unwrap()));
                    }
                }
            }
            let mut out = Vec::new();
            walk(&self.root, &mut out);
            out.sort();
            out
        }
    }

    impl System for SharedPc {
        fn package(&self) -> Option<String> {
            None
        }

        fn quit_running(&mut self) -> quit::Outcome {
            let own = instance::name(crate::core::host::CLASS_NAME);
            let before = self.running.len();
            self.running.retain(|class| *class != own);
            if self.running.len() < before {
                quit::Outcome::Closed
            } else {
                quit::Outcome::NotRunning
            }
        }

        fn shortcut(&mut self, target: &Path) -> Result<PathBuf, String> {
            write_shortcut(&self.link(), target)?;
            Ok(self.link())
        }

        fn logon_task(&mut self, _exe: &Path) -> Result<Option<Installed>, String> {
            self.tasks.push(autostart::task_label());
            Ok(Some(Installed::Task))
        }

        fn start(&mut self, _exe: &Path, _by_task: bool) -> Result<String, String> {
            self.running
                .push(instance::name(crate::core::host::CLASS_NAME));
            Ok("started".to_string())
        }

        fn stop_at_sign_in(&mut self, _say: &mut dyn FnMut(&str)) -> Result<(), String> {
            self.tasks.retain(|task| *task != autostart::task_label());
            Ok(())
        }

        fn remove_shortcut(&mut self) -> Result<Option<PathBuf>, String> {
            let link = self.link();
            fs::remove_file(&link).map_err(|err| err.to_string())?;
            Ok(Some(link))
        }

        fn leave_path(&mut self, dir: &Path) -> Result<bool, String> {
            install_path::remove(self, dir)
        }
    }

    /// Installs the app this test runs as, with the PATH entry of Settings.
    fn install_on(pc: &mut SharedPc, build: &[u8]) {
        let source = pc.root.join("Downloads").join(&*EXE_NAME);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(&source, build).unwrap();
        let dir = pc.dir();
        install_with(&source, &dir, pc, &mut |_| {}).unwrap();
        install_path::add(pc, &dir).unwrap();
    }

    #[test]
    fn with_both_apps_installed_removing_one_leaves_the_other_whole() {
        let _com = ComApartment::start();
        for (stays, goes) in [
            (&crate::WINCRAFT, &crate::FLEET),
            (&crate::FLEET, &crate::WINCRAFT),
        ] {
            let mut pc = SharedPc {
                root: scratch(&format!("both-{}", goes.id)),
                tasks: Vec::new(),
                path: r"C:\Tools".to_string(),
                running: Vec::new(),
            };
            as_app(stays, || install_on(&mut pc, b"the one that stays"));
            let state = |pc: &SharedPc| (pc.tasks.clone(), pc.path.clone(), pc.running.clone());
            let (files, alone) = (pc.files(), state(&pc));

            as_app(goes, || install_on(&mut pc, b"the one that goes"));
            assert_eq!((pc.tasks.len(), pc.running.len()), (2, 2));
            for file in &files {
                assert!(pc.files().contains(file), "{} changed", file.0.display());
            }

            as_app(goes, || {
                let dir = pc.dir();
                assert_eq!(uninstall_with(&dir, &mut pc, &mut |_| {}), DONE);
            });
            assert_eq!(state(&pc), alone);
            for file in &files {
                assert!(pc.files().contains(file), "{} changed", file.0.display());
            }
            let link = as_app(goes, || pc.link());
            assert!(!link.exists());
            let _ = fs::remove_dir_all(&pc.root);
        }
    }

    #[test]
    fn what_cannot_be_removed_is_said_and_the_exit_code_tells() {
        let mut system = Flaky {
            shortcut: Err(r"C:\Menu\Fleet.lnk: in use".to_string()),
            task: Ok(None),
            start: Ok(String::new()),
        };
        let mut lines = Vec::new();
        let code = as_app(&crate::FLEET, || {
            uninstall_with(Path::new(r"C:\Programs\Fleet"), &mut system, &mut |line| {
                lines.push(line.to_string())
            })
        });
        assert_eq!(code, FAILED);
        assert_eq!(
            lines[..4],
            [
                "Fleet is not running",
                "could not remove start at sign-in: denied",
                r"could not remove C:\Menu\Fleet.lnk: in use",
                "could not change your PATH: locked",
            ]
        );
        assert!(lines[4].starts_with(r"left in place: the program in C:\Programs\Fleet"));
    }

    #[test]
    fn the_exit_code_and_the_last_line_follow_the_result() {
        let mut lines = Vec::new();
        assert_eq!(
            finish(Ok(()), &mut |line| lines.push(line.to_string())),
            DONE
        );
        assert!(lines.is_empty());
        let refused = finish(Err(Failure::Refused("not here".to_string())), &mut |line| {
            lines.push(line.to_string())
        });
        assert_eq!(refused, REFUSED);
        let failed = finish(Err(Failure::Failed("broke".to_string())), &mut |line| {
            lines.push(line.to_string())
        });
        assert_eq!(failed, FAILED);
        assert_eq!(lines, ["not here", "--install failed: broke"]);
        assert!(refusal("Claude").contains("runs inside Claude"));
    }
}
