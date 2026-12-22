//! The command line's side of the agent door: a hidden message-only window
//! that sends the request to the running WinCraft and hears its reply.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use serde_json::Value;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    FindWindowW, MsgWaitForMultipleObjects, PeekMessageW, RegisterClassW, SendMessageTimeoutW,
    TranslateMessage, HWND_MESSAGE, MSG, MSGFLT_ALLOW, PM_REMOVE, QS_ALLINPUT, SMTO_ABORTIFHUNG,
    WM_COPYDATA, WNDCLASSW,
};

use super::{Envelope, Request, MAX_BYTES, REPLY_CODE, TAKEN};
use crate::core::app::{app, App, Name};
use crate::core::{host, instance, wide};

/// How long the host may take to take the request.
const SEND_TIMEOUT_MS: u32 = 5_000;
/// How long the caller waits for the reply after that: enabling a plugin
/// that reads every window can take a few seconds.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) static CLASS_NAME: Name = Name::new(|app| app.class("AgentClient"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendError {
    NotRunning,
    /// The running WinCraft is older than the door and took nothing.
    TooOld,
    /// It did not take the request, or did not answer in time.
    NoAnswer,
    /// The hidden window could not be made.
    Window(String),
}

impl SendError {
    pub fn message(&self) -> String {
        self.message_of(app())
    }

    /// `message` for a request that went to `asked`.
    pub fn message_of(&self, asked: &App) -> String {
        match self {
            SendError::NotRunning => format!("{} is not running", asked.name),
            SendError::TooOld => format!("the running {} has no agent door", asked.name),
            SendError::NoAnswer => format!(
                "{} did not answer within {} seconds",
                asked.name,
                REPLY_TIMEOUT.as_secs()
            ),
            SendError::Window(reason) => format!("could not make the reply window: {reason}"),
        }
    }

    /// What to do about it; `agent_door::failed` puts the app's name in.
    pub fn hint(&self) -> &'static str {
        match self {
            SendError::NotRunning => "WinCraft is not running: start it from the Start menu",
            SendError::TooOld if !app().has_palette => {
                "update WinCraft: Settings, About, Check for updates"
            }
            SendError::TooOld => {
                "update WinCraft: press Alt+Space, type update, pick Update WinCraft"
            }
            SendError::NoAnswer => "WinCraft may be busy; try again in a moment",
            SendError::Window(_) => "try again; if it keeps failing, restart WinCraft",
        }
    }
}

thread_local! {
    static REPLY: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// Whether a WinCraft of this instance runs now.
pub fn host_window() -> HWND {
    let class = wide(&instance::name(host::CLASS_NAME));
    unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) }
}

/// Sends one request and waits for the reply.
pub fn send(request: &Request) -> Result<Value, SendError> {
    send_to(host_window(), request)
}

/// `send` to the app with this host window; null when it does not run.
pub fn send_to(host: HWND, request: &Request) -> Result<Value, SendError> {
    if host.is_null() {
        return Err(SendError::NotRunning);
    }
    let window = ReplyWindow::new().map_err(SendError::Window)?;
    REPLY.with(|reply| reply.borrow_mut().take());
    let bytes = super::encode(&Envelope {
        reply_to: window.0 as isize,
        request: request.clone(),
    });
    let data = COPYDATASTRUCT {
        dwData: super::AGENT_CODE,
        cbData: bytes.len() as u32,
        lpData: bytes.as_ptr() as *mut std::ffi::c_void,
    };
    let mut result = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            host,
            WM_COPYDATA,
            window.0 as WPARAM,
            &data as *const COPYDATASTRUCT as LPARAM,
            SMTO_ABORTIFHUNG,
            SEND_TIMEOUT_MS,
            &mut result,
        )
    };
    if sent == 0 {
        return Err(SendError::NoAnswer);
    }
    if result as isize != TAKEN {
        return Err(SendError::TooOld);
    }
    let bytes = wait_for_reply(REPLY_TIMEOUT).ok_or(SendError::NoAnswer)?;
    serde_json::from_slice(&bytes).map_err(|_| SendError::NoAnswer)
}

/// Pumps this thread's messages, which is when Windows hands the host's
/// reply to the hidden window, until the reply came or the time is up.
fn wait_for_reply(timeout: Duration) -> Option<Vec<u8>> {
    let start = Instant::now();
    loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        while unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if let Some(bytes) = REPLY.with(|reply| reply.borrow_mut().take()) {
            return Some(bytes);
        }
        let left = timeout.checked_sub(start.elapsed())?;
        unsafe {
            MsgWaitForMultipleObjects(
                0,
                std::ptr::null(),
                0,
                left.as_millis().max(1) as u32,
                QS_ALLINPUT,
            )
        };
    }
}

struct ReplyWindow(HWND);

impl ReplyWindow {
    fn new() -> Result<Self, String> {
        let hinstance = unsafe { GetModuleHandleW(std::ptr::null()) };
        let name = wide(&CLASS_NAME);
        let mut class: WNDCLASSW = unsafe { std::mem::zeroed() };
        class.lpfnWndProc = Some(reply_proc);
        class.hInstance = hinstance;
        class.lpszClassName = name.as_ptr();
        unsafe { RegisterClassW(&class) };
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            return Err("CreateWindowExW failed".to_string());
        }
        // A caller started as administrator still hears a WinCraft that
        // is not.
        unsafe {
            ChangeWindowMessageFilterEx(hwnd, WM_COPYDATA, MSGFLT_ALLOW, std::ptr::null_mut())
        };
        Ok(Self(hwnd))
    }
}

impl Drop for ReplyWindow {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

unsafe extern "system" fn reply_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_COPYDATA {
        if let Some(data) = unsafe { (lparam as *const COPYDATASTRUCT).as_ref() } {
            if data.dwData == REPLY_CODE
                && !data.lpData.is_null()
                && (data.cbData as usize) <= MAX_BYTES
            {
                let bytes = unsafe {
                    std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize)
                }
                .to_vec();
                REPLY.with(|reply| *reply.borrow_mut() = Some(bytes));
                return 1;
            }
        }
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_says_what_to_do() {
        for error in [
            SendError::NotRunning,
            SendError::TooOld,
            SendError::NoAnswer,
            SendError::Window("x".into()),
        ] {
            assert!(!error.message().is_empty());
            assert!(!error.hint().is_empty());
        }
        assert_eq!(
            SendError::NotRunning.hint(),
            "WinCraft is not running: start it from the Start menu"
        );
    }
}
