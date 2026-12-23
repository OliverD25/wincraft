//! The Quick access places between two processes: QuickJump runs in
//! WinCraft, and the chat list may run in the Fleet app. Each side sends
//! the other's host window a `WM_COPYDATA` with JSON: WinCraft the whole
//! list each time it changes (`LIST_CODE`), Fleet what it asks
//! (`WORD_CODE`). In one process nothing of this is used.
//!
//! Nothing looks for the other app on a timer. WinCraft's list tells Fleet
//! that WinCraft started, Fleet asks for the list when it starts itself
//! (`Word::Tell`), and a wait on WinCraft's process tells when it ended.
//!
//! Every send waits on a thread of its own, and a receiver only stores or
//! queues what came, so the two apps never wait for each other. A version
//! that does not know a code answers 0; then nothing shows.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_COPYDATA,
};

use super::{Ask, Held, PLACES};
use crate::core::app::{app, App};
use crate::core::{host, other_app};

/// The `dwData` of WinCraft's list. Kept apart from the agent door's codes.
pub const LIST_CODE: usize = 0x5743_0A70;
/// The `dwData` of what Fleet asks.
pub const WORD_CODE: usize = 0x5743_0A71;
/// The answer of a version that knows these codes and took the copy.
const TAKEN: LRESULT = 0x0A70;

const QUICK_JUMP: &str = "quick_jump";
const CHAT_LIST: &str = "fleet";

/// What a copy may hold; more is refused.
const MOST_BYTES: usize = 1024 * 1024;
const MOST_CHATS: usize = 500;
const MOST_TEXT: usize = 200;

const SEND_TIMEOUT_MS: u32 = 2_000;
/// An app that is still starting answers a moment later. Every ask can be
/// sent twice: the second one changes nothing.
const TRIES: u32 = 3;
const TRY_AGAIN: Duration = Duration::from_secs(1);

/// What QuickJump holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    /// None while QuickJump is off.
    pub held: Option<Vec<Held>>,
    pub jump_keys: String,
}

/// What Fleet says to WinCraft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Word {
    /// "Send me the list": Fleet started.
    Tell,
    Ask(Ask),
}

fn cut(text: &mut String) {
    if let Some((at, _)) = text.char_indices().nth(MOST_TEXT) {
        text.truncate(at);
    }
}

fn text_fits(text: &str) -> bool {
    text.chars().count() <= MOST_TEXT
}

fn id_fits(id: &str) -> bool {
    !id.trim().is_empty() && text_fits(id)
}

impl List {
    fn cut(mut self) -> Self {
        for held in self.held.iter_mut().flatten() {
            cut(&mut held.name);
        }
        cut(&mut self.jump_keys);
        self
    }

    fn fits(&self) -> bool {
        let held = self.held.as_deref().unwrap_or_default();
        held.len() <= PLACES
            && text_fits(&self.jump_keys)
            && held.iter().all(|held| {
                held.slot < PLACES
                    && text_fits(&held.name)
                    && held.session.as_deref().is_none_or(id_fits)
            })
    }
}

impl Ask {
    fn cut(mut self) -> Self {
        match &mut self {
            Ask::Put { name, .. } => cut(name),
            Ask::Favorites { chats, dropped } => {
                chats.truncate(MOST_CHATS);
                dropped.truncate(MOST_CHATS);
                chats.iter_mut().for_each(|chat| cut(&mut chat.name));
            }
            _ => {}
        }
        self
    }

    fn fits(&self) -> bool {
        match self {
            Ask::Put {
                session, name, at, ..
            } => id_fits(session) && text_fits(name) && at.is_none_or(|at| at < PLACES),
            Ask::Remove { session } => id_fits(session),
            Ask::Move { from, to } => *from < PLACES && *to < PLACES,
            Ask::Window { to, .. } => *to < PLACES,
            Ask::Clear { at } => *at < PLACES,
            Ask::Favorites { chats, dropped } => {
                chats.len() <= MOST_CHATS
                    && dropped.len() <= MOST_CHATS
                    && dropped.iter().all(|id| id_fits(id))
                    && chats
                        .iter()
                        .all(|chat| id_fits(&chat.session) && text_fits(&chat.name))
            }
        }
    }
}

fn encode(what: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(what).unwrap_or_default()
}

fn decode<T: for<'a> Deserialize<'a>>(
    bytes: &[u8],
    fits: impl Fn(&T) -> bool,
) -> Result<T, String> {
    if bytes.len() > MOST_BYTES {
        return Err(format!("it has {} bytes", bytes.len()));
    }
    let what = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
    if fits(&what) {
        Ok(what)
    } else {
        Err("a place or a length is out of range".to_string())
    }
}

/// The app at the other end: Fleet for the one that has QuickJump, and
/// that one for Fleet.
pub fn partner() -> Option<&'static App> {
    if app().has_plugin(QUICK_JUMP) {
        other_app::alone(CHAT_LIST)
    } else {
        other_app::with_tool(QUICK_JUMP)
    }
}

// ------------------------------------------------------------------ sending

enum Out {
    /// The list as it is when its turn comes. `again`: also when Fleet has
    /// this one already.
    List {
        again: bool,
    },
    Word(Word),
}

static OUT: Mutex<Option<Sender<Out>>> = Mutex::new(None);

/// Leaves it to the sending thread, which starts with the first one.
fn send(what: Out) {
    if cfg!(test) || !partner().is_some_and(other_app::runs) {
        return;
    }
    let Ok(mut out) = OUT.lock() else {
        return;
    };
    let sender = out.get_or_insert_with(|| {
        let (sender, waiting) = std::sync::mpsc::channel();
        let thread = std::thread::Builder::new().name("quick-link".to_string());
        if let Err(err) = thread.spawn(move || send_all(&waiting)) {
            log::error!("cannot send the Quick access places: {err}");
        }
        sender
    });
    let _ = sender.send(what);
}

fn send_all(waiting: &Receiver<Out>) {
    let mut told = Told::default();
    for what in waiting {
        let Some(partner) = partner() else {
            continue;
        };
        let window = other_app::host_window(partner);
        let process = other_app::pid_of(window);
        if process == 0 {
            continue;
        }
        match what {
            Out::List { again } => {
                let bytes = encode(&super::list_now().cut());
                if told.needs(process, &bytes, again)
                    && !deliver(partner, window, LIST_CODE, &bytes)
                {
                    told = Told::default();
                }
            }
            Out::Word(word) => {
                let bytes = encode(&word);
                deliver(partner, window, WORD_CODE, &bytes);
            }
        }
    }
}

/// The list the other app got last.
#[derive(Default)]
struct Told {
    process: u32,
    bytes: Vec<u8>,
}

impl Told {
    fn needs(&mut self, process: u32, bytes: &[u8], again: bool) -> bool {
        if !again && self.process == process && self.bytes == bytes {
            return false;
        }
        *self = Told {
            process,
            bytes: bytes.to_vec(),
        };
        true
    }
}

/// False when the other app did not answer at all.
fn deliver(partner: &App, window: HWND, code: usize, bytes: &[u8]) -> bool {
    for tried in 1..=TRIES {
        let data = COPYDATASTRUCT {
            dwData: code,
            cbData: bytes.len() as u32,
            lpData: bytes.as_ptr() as *mut std::ffi::c_void,
        };
        let mut answer = 0usize;
        let sent = unsafe {
            SendMessageTimeoutW(
                window,
                WM_COPYDATA,
                host::own_window() as WPARAM,
                &data as *const COPYDATASTRUCT as LPARAM,
                SMTO_ABORTIFHUNG,
                SEND_TIMEOUT_MS,
                &mut answer,
            )
        };
        if sent != 0 {
            if answer as LRESULT != TAKEN {
                log::info!(
                    "{} did not take the Quick access places; it may be older",
                    partner.name
                );
            }
            return true;
        }
        if tried < TRIES {
            std::thread::sleep(TRY_AGAIN);
        }
    }
    log::warn!(
        "{} did not answer about the Quick access places",
        partner.name
    );
    false
}

/// QuickJump's places, its keys or its being on changed.
pub(super) fn changed() {
    if app().has_plugin(QUICK_JUMP) {
        send(Out::List { again: false });
    }
}

/// Hands Fleet's ask to WinCraft.
pub(super) fn ask(ask: Ask) {
    send(Out::Word(Word::Ask(ask.cut())));
}

/// At the end of an app's start. WinCraft needs none: its QuickJump sends
/// the list when it comes on.
pub fn say_hello() {
    if !app().has_plugin(QUICK_JUMP) {
        send(Out::Word(Word::Tell));
    }
}

// ---------------------------------------------------------------- receiving

/// The process the list came from; 0 for none.
static FROM: Mutex<u32> = Mutex::new(0);

pub fn is_ours(code: usize) -> bool {
    matches!(code, LIST_CODE | WORD_CODE)
}

/// Whether the copy names a window of the other app as its sender, so no
/// other program changes the pins by mistake.
fn is_from(sender: u32, partner: u32) -> bool {
    sender != 0 && sender == partner
}

/// Takes one `WM_COPYDATA` of ours. It never waits: the list is stored, an
/// ask goes to QuickJump's queue.
pub fn take(sender: WPARAM, data: &COPYDATASTRUCT) -> LRESULT {
    let Some(partner) = partner() else {
        return 0;
    };
    let window = other_app::host_window(partner);
    let process = other_app::pid_of(window);
    if !is_from(other_app::pid_of(sender as HWND), process) {
        log::warn!("Quick access places from an unknown sender are refused");
        return 0;
    }
    let length = data.cbData as usize;
    let bytes = if data.lpData.is_null() || length > MOST_BYTES {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(data.lpData as *const u8, length) }
    };
    let taken = if app().has_plugin(QUICK_JUMP) {
        read_word(data.dwData, bytes).map(hear)
    } else {
        read_list(data.dwData, bytes).map(|list| {
            // The first list of an app whose QuickJump is off is empty.
            let come = list.held.is_some() && super::held().is_none();
            if hold(&FROM, process, || super::store(list)) {
                wait_for_end(process, window as isize);
            }
            if come {
                log::info!("{}'s Quick access places are here", partner.name);
            }
            host::post_plugin_changed();
        })
    };
    match taken {
        Ok(()) => TAKEN,
        Err(err) => {
            log::warn!("{} sent Quick access places: {err}", partner.name);
            0
        }
    }
}

fn read_word(code: usize, bytes: &[u8]) -> Result<Word, String> {
    if code != WORD_CODE {
        return Err("only WinCraft has the list".to_string());
    }
    decode(bytes, |word| match word {
        Word::Tell => true,
        Word::Ask(ask) => ask.fits(),
    })
}

fn read_list(code: usize, bytes: &[u8]) -> Result<List, String> {
    if code != LIST_CODE {
        return Err("only WinCraft can be asked".to_string());
    }
    decode(bytes, List::fits)
}

fn hear(word: Word) {
    match word {
        Word::Tell => send(Out::List { again: true }),
        Word::Ask(ask) => super::ask(ask),
    }
}

/// Keeps the list of `process`. True when that process is a new one, so
/// its end is not waited for yet.
fn hold(from: &Mutex<u32>, process: u32, store: impl FnOnce()) -> bool {
    let Ok(mut from) = from.lock() else {
        return false;
    };
    store();
    std::mem::replace(&mut *from, process) != process
}

/// The process ended: its list goes, unless a new one sent its own.
fn let_go(from: &Mutex<u32>, process: u32, clear: impl FnOnce()) -> bool {
    let Ok(mut from) = from.lock() else {
        return false;
    };
    if *from != process {
        return false;
    }
    *from = 0;
    clear();
    true
}

fn wait_for_end(process: u32, window: isize) {
    let clear = || super::store(List::default());
    let thread = std::thread::Builder::new().name("quick-link-end".to_string());
    let started = thread.spawn(move || {
        other_app::wait_for_end(process, window);
        if let_go(&FROM, process, clear) {
            log::info!("the Quick access places are gone with their app");
            host::post_plugin_changed();
        }
    });
    if let Err(err) = started {
        log::error!("cannot wait for the other app to end: {err}");
        let_go(&FROM, process, clear);
    }
}

#[cfg(test)]
mod tests;
