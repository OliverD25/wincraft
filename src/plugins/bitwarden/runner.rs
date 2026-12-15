//! Running the Bitwarden CLI, `bw`, which the user installs and signs in to
//! themselves; WinCraft never installs it and never runs `bw login`. Every
//! run is a child process with no console window, never on the UI or host
//! thread, and ends after a timeout. Secrets go to the child only through
//! its own environment, never as an argument and never into WinCraft's.

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

/// What a finished run printed.
pub struct Output {
    /// The exit code was 0.
    pub ok: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    NotFound,
    TimedOut,
    Failed(String),
}

/// The seam between the plugin and `bw`, so tests never run the real one.
pub trait Bw: Send + Sync {
    /// Runs `bw` with `args`, with `env` set on the child only, and waits
    /// at most `timeout`.
    fn run(
        &self,
        args: &[&str],
        env: &[(&str, &str)],
        timeout: Duration,
    ) -> Result<Output, RunError>;

    /// Starts `bw` with `args` and does not wait, for `bw lock` while
    /// WinCraft quits.
    fn start(&self, args: &[&str]) -> Result<(), RunError>;
}

/// The real CLI at a path found with `find`.
pub struct Cli {
    pub path: PathBuf,
}

/// Stops `bw` from waiting for typed input it can never get.
const NO_QUESTIONS: &str = "--nointeraction";
const POLL: Duration = Duration::from_millis(40);

impl Cli {
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.path);
        command
            .args(args)
            .arg(NO_QUESTIONS)
            .stdin(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        command
    }
}

fn spawn_error(error: std::io::Error) -> RunError {
    match error.kind() {
        std::io::ErrorKind::NotFound => RunError::NotFound,
        _ => RunError::Failed(error.to_string()),
    }
}

fn read_all(source: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut source) = source {
            let _ = source.read_to_end(&mut buffer);
        }
        buffer
    })
}

impl Bw for Cli {
    fn run(
        &self,
        args: &[&str],
        env: &[(&str, &str)],
        timeout: Duration,
    ) -> Result<Output, RunError> {
        let mut command = self.command(args);
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        for (name, value) in env {
            command.env(name, value);
        }
        let mut child = command.spawn().map_err(spawn_error)?;
        let stdout = read_all(child.stdout.take());
        let stderr = read_all(child.stderr.take());
        let deadline = Instant::now() + timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(RunError::TimedOut);
                }
                Ok(None) => std::thread::sleep(POLL),
                Err(error) => return Err(RunError::Failed(error.to_string())),
            }
        };
        Ok(Output {
            ok: status.success(),
            stdout: stdout.join().unwrap_or_default(),
            stderr: String::from_utf8_lossy(&stderr.join().unwrap_or_default()).into_owned(),
        })
    }

    fn start(&self, args: &[&str]) -> Result<(), RunError> {
        self.command(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
            .map_err(spawn_error)
    }
}

/// The names `bw` has: the exe from winget, Scoop or Chocolatey, the
/// script npm makes.
const NAMES: [&str; 2] = ["bw.exe", "bw.cmd"];

/// Where to look for `bw`, in order: the setting when it is filled in,
/// else every folder of PATH, then the usual install places.
pub fn candidates(setting: &str, path: Option<&str>, homes: &Homes) -> Vec<PathBuf> {
    let setting = setting.trim().trim_matches('"');
    if !setting.is_empty() {
        return vec![PathBuf::from(setting)];
    }
    let mut folders: Vec<PathBuf> = path
        .unwrap_or_default()
        .split(';')
        .map(|folder| folder.trim().trim_matches('"'))
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .collect();
    let under = |base: &Option<PathBuf>, rest: &str| base.as_ref().map(|base| base.join(rest));
    folders.extend(
        [
            under(&homes.appdata, "npm"),
            under(&homes.local_appdata, r"Microsoft\WinGet\Links"),
            under(&homes.user_profile, r"scoop\shims"),
            under(&homes.program_data, r"chocolatey\bin"),
        ]
        .into_iter()
        .flatten(),
    );
    folders
        .iter()
        .flat_map(|folder| NAMES.iter().map(move |name| folder.join(name)))
        .collect()
}

/// The folders `candidates` looks under, read from the environment.
#[derive(Default)]
pub struct Homes {
    pub appdata: Option<PathBuf>,
    pub local_appdata: Option<PathBuf>,
    pub user_profile: Option<PathBuf>,
    pub program_data: Option<PathBuf>,
}

impl Homes {
    fn read() -> Self {
        let var = |name| std::env::var_os(name).map(PathBuf::from);
        Self {
            appdata: var("APPDATA"),
            local_appdata: var("LOCALAPPDATA"),
            user_profile: var("USERPROFILE"),
            program_data: var("ProgramData"),
        }
    }
}

/// winget without its Links folder keeps the exe in a package folder
/// whose name ends in a publisher hash.
fn winget_package(local_appdata: &Path) -> Option<PathBuf> {
    std::fs::read_dir(local_appdata.join(r"Microsoft\WinGet\Packages"))
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("Bitwarden.CLI")
        })
        .map(|entry| entry.path().join("bw.exe"))
        .find(|path| path.is_file())
}

/// The `bw` to run: the setting's path, or the first one found.
pub fn find(setting: &str) -> Option<PathBuf> {
    let homes = Homes::read();
    let path = std::env::var("PATH").ok();
    candidates(setting, path.as_deref(), &homes)
        .into_iter()
        .find(|candidate| candidate.is_file())
        .or_else(|| {
            let none_set = setting.trim().is_empty();
            none_set
                .then(|| homes.local_appdata.as_deref().and_then(winget_package))
                .flatten()
        })
}

/// A short line for a notice from what `bw` printed on failure: its first
/// line, cut to 120 characters, with every secret in `secrets` blanked.
pub fn short_error(printed: &str, secrets: &[&str]) -> String {
    let mut line = printed
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("no answer")
        .to_string();
    for secret in secrets.iter().filter(|secret| secret.len() >= 4) {
        line = line.replace(secret, "(hidden)");
    }
    if line.chars().count() > 120 {
        line = line.chars().take(119).collect::<String>() + "\u{2026}";
    }
    line
}
