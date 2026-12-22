//! `wincraft.exe --waiting "<title>"` and `--answered "<title>"`: a Claude
//! Code hook tells the running WinCraft that the session with this title
//! waits for the user's answer, or was answered. The running WinCraft marks
//! the Claude windows with that title (see `attention`). The Claude app
//! flashes a window only when the app is not in front, so a question in one
//! Claude window while the user works in another would go unseen.
//!
//! `--kind approval` after the title says the session waits for a
//! permission prompt, not a question; `--kind question` or no kind is a
//! question, as before. Only ClaudeDeck tells the two apart.
//!
//! The command finds the running WinCraft's host window and hands it the
//! title in one `WM_COPYDATA`, then exits. It returns fast: the hook waits
//! for it. With Fleet and WinCraft both running, both are told, so the marks
//! of each are right whichever exe the hook is.

use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_COPYDATA,
};

pub use deck_engine::chats::Ask;

use crate::core::app::{app, App};
use crate::core::other_app;

/// How long the command waits for the running WinCraft to take the title.
const SEND_TIMEOUT_MS: u32 = 2000;
/// A title longer than this is not a session title; the copy stays small.
const MOST_TITLE_CHARS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Waiting,
    Answered,
}

impl Kind {
    pub fn flag(self) -> &'static str {
        match self {
            Kind::Waiting => "--waiting",
            Kind::Answered => "--answered",
        }
    }

    /// The `dwData` of the `WM_COPYDATA`. Random-looking, so a stray copy
    /// from another program is not taken for one.
    pub fn code(self) -> usize {
        match self {
            Kind::Waiting => 0x5743_0001,
            Kind::Answered => 0x5743_0002,
        }
    }

    pub fn from_code(code: usize) -> Option<Kind> {
        [Kind::Waiting, Kind::Answered]
            .into_iter()
            .find(|kind| kind.code() == code)
    }
}

/// The `dwData` of a waiting copy for a permission prompt. A WinCraft
/// older than this kind does not know the code and takes nothing, so the
/// hook should fall back to a plain `--waiting` when it gets exit code 1.
pub const APPROVAL_CODE: usize = 0x5743_0003;

/// The code a copy of this kind and ask is sent with.
pub fn code_for(kind: Kind, ask: Ask) -> usize {
    match (kind, ask) {
        (Kind::Waiting, Ask::Approval) => APPROVAL_CODE,
        _ => kind.code(),
    }
}

/// Reads the optional `--kind approval|question`. No `--kind` is a
/// question; another word is an error line.
pub fn parse_ask(args: &[String]) -> Result<Ask, String> {
    let Some(at) = args.iter().skip(1).position(|arg| arg == "--kind") else {
        return Ok(Ask::Question);
    };
    match args.get(at + 2).map(|word| word.trim().to_lowercase()).as_deref() {
        Some("approval") => Ok(Ask::Approval),
        Some("question") => Ok(Ask::Question),
        _ => Err(app()
            .words("--kind needs approval or question, for example: wincraft.exe --waiting \"Fix the build\" --kind approval")
            .into_owned()),
    }
}

/// Like `decode`, and also takes the approval code, as a waiting copy.
pub fn decode_ask(code: usize, bytes: &[u8]) -> Option<(Kind, Ask, String)> {
    if code == APPROVAL_CODE {
        let (_, title) = decode(Kind::Waiting.code(), bytes)?;
        return Some((Kind::Waiting, Ask::Approval, title));
    }
    let (kind, title) = decode(code, bytes)?;
    Some((kind, Ask::Question, title))
}

/// Reads `--waiting <title>` or `--answered <title>` from the command line.
/// None when neither flag is there; an error line when the title is missing
/// or empty.
pub fn parse_args(args: &[String]) -> Option<Result<(Kind, String), String>> {
    for kind in [Kind::Waiting, Kind::Answered] {
        let Some(at) = args.iter().skip(1).position(|arg| arg == kind.flag()) else {
            continue;
        };
        let title = args.get(at + 2).map(|title| title.trim()).unwrap_or("");
        if title.is_empty() {
            return Some(Err(format!(
                "{} needs the session title, for example: {} {} \"Fix the build\"",
                kind.flag(),
                app().exe,
                kind.flag()
            )));
        }
        return Some(Ok((kind, title.to_string())));
    }
    None
}

/// The text of the copy: the title in UTF-16, cut to a sane length.
pub fn encode(title: &str) -> Vec<u16> {
    title
        .trim()
        .chars()
        .take(MOST_TITLE_CHARS)
        .collect::<String>()
        .encode_utf16()
        .collect()
}

/// What the host reads from a copy: the kind and the trimmed title. None
/// for a copy that is not ours or has no title.
pub fn decode(code: usize, bytes: &[u8]) -> Option<(Kind, String)> {
    let kind = Kind::from_code(code)?;
    if !bytes.len().is_multiple_of(2) || bytes.len() > MOST_TITLE_CHARS * 4 {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let title = String::from_utf16_lossy(&units).trim().to_string();
    (!title.is_empty()).then_some((kind, title))
}

/// The Claude desktop app, from its program path or its taskbar group:
/// a Store package folder `windowsapps\claude_…` holding `claude.exe`.
pub fn is_claude_app(path_or_group: &str) -> bool {
    let lower = path_or_group.to_lowercase();
    lower.contains(r"windowsapps\claude_") && lower.ends_with(r"\claude.exe")
}

/// A window named by its handle, `hwnd:<number>` (decimal or `0x` hex),
/// instead of a title. A hook that found the window itself (a popped-out
/// window, a renamed one) names it this way.
pub fn window_handle(name: &str) -> Option<isize> {
    let number = name.trim().strip_prefix("hwnd:")?;
    let parsed = match number.strip_prefix("0x") {
        Some(hex) => isize::from_str_radix(hex, 16).ok(),
        None => number.parse().ok(),
    };
    parsed.filter(|hwnd| *hwnd != 0)
}

/// A chat named by its Claude Code session id, `session:<id>`, instead of
/// a title. WinCraft's own hook (`--claude-hook`) names chats this way, and
/// the running WinCraft finds the windows that show the chat itself.
pub fn session_target(name: &str) -> Option<&str> {
    let id = name.trim().strip_prefix("session:")?.trim();
    (!id.is_empty()).then_some(id)
}

/// Whether a window with this program and app title shows the session
/// `wanted`: a Claude window whose title is exactly that, after trimming.
pub fn shows_session(exe_path: &str, window_title: &str, wanted: &str) -> bool {
    let wanted = wanted.trim();
    !wanted.is_empty() && is_claude_app(exe_path) && window_title.trim() == wanted
}

/// What the host answers: how many windows the title matched, plus one, so
/// that 0 still means "not taken".
pub fn reply_for(matched: usize) -> isize {
    matched.min(isize::MAX as usize - 1) as isize + 1
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Taken { kind: Kind, matched: usize },
    NotRunning,
    NoAnswer,
    BadArgs(String),
}

impl Outcome {
    pub fn exit_code(&self) -> i32 {
        match self {
            Outcome::Taken { .. } => 0,
            Outcome::NotRunning | Outcome::NoAnswer => 1,
            Outcome::BadArgs(_) => 2,
        }
    }

    pub fn message(&self, title: &str) -> String {
        let windows = |n: usize| match n {
            1 => "1 Claude window".to_string(),
            n => format!("{n} Claude windows"),
        };
        match self {
            Outcome::Taken {
                kind: Kind::Waiting,
                matched,
            } => format!(
                "{} marked {} titled \"{title}\"",
                app().name,
                windows(*matched)
            ),
            Outcome::Taken {
                kind: Kind::Answered,
                matched,
            } => format!(
                "{} cleared the mark of {} titled \"{title}\"",
                app().name,
                windows(*matched)
            ),
            Outcome::NotRunning => app().words("WinCraft is not running").into_owned(),
            Outcome::NoAnswer => app().words("WinCraft did not answer").into_owned(),
            Outcome::BadArgs(line) => line.clone(),
        }
    }
}

/// Hands the title to every running app of ours, saying what the session
/// waits for.
pub fn run_as(kind: Kind, ask: Ask, title: &str) -> Outcome {
    outcome(kind, &send_to_all(code_for(kind, ask), title))
}

/// What the answers of the running apps (`send`) come to: the best of them.
fn outcome(kind: Kind, answers: &[usize]) -> Outcome {
    match answers.iter().max() {
        None => Outcome::NotRunning,
        Some(0) => Outcome::NoAnswer,
        Some(result) => Outcome::Taken {
            kind,
            matched: result - 1,
        },
    }
}

/// `send` to every running app of ours, at the same time: the hook waits
/// only for the slower one.
fn send_to_all(code: usize, text: &str) -> Vec<usize> {
    let mut running = running().into_iter().map(|(_, hwnd)| hwnd);
    let Some(first) = running.next() else {
        return Vec::new();
    };
    std::thread::scope(|scope| {
        let others: Vec<_> = running
            .map(|hwnd| scope.spawn(move || send(hwnd, code, text)))
            .collect();
        std::iter::once(send(first, code, text))
            .chain(others.into_iter().map(|other| other.join().unwrap_or(0)))
            .collect()
    })
}

/// Hands `text` to the app with this host window in one `WM_COPYDATA` with
/// this code. Gives its answer, 0 when it took nothing or did not answer in
/// time.
pub fn send(hwnd: isize, code: usize, text: &str) -> usize {
    let text = encode(text);
    let data = COPYDATASTRUCT {
        dwData: code,
        cbData: (text.len() * 2) as u32,
        lpData: text.as_ptr() as *mut std::ffi::c_void,
    };
    let mut result = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd as HWND,
            WM_COPYDATA,
            0 as WPARAM,
            &data as *const COPYDATASTRUCT as LPARAM,
            SMTO_ABORTIFHUNG,
            SEND_TIMEOUT_MS,
            &mut result,
        )
    };
    if sent == 0 {
        0
    } else {
        result
    }
}

/// The text of a copy in any code, as `decode` reads it: None for a copy
/// that is too long, odd or empty.
pub fn decode_text(bytes: &[u8]) -> Option<String> {
    decode(Kind::Waiting.code(), bytes).map(|(_, text)| text)
}

/// The apps of ours that run now, of this instance, each with its host
/// window. Fleet comes first: it is the one that holds a question.
pub fn running() -> Vec<(&'static App, isize)> {
    other_app::by_right()
        .map(|app| (app, other_app::host_window(app) as isize))
        .filter(|(_, hwnd)| *hwnd != 0)
        .collect()
}

#[cfg(test)]
mod tests;
