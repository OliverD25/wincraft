//! The notice "Claude's questions do not reach Fleet": Claude Code's
//! settings name a program for the hook, and that program is gone from its
//! folder (an antivirus program took it away on 2026-12-25, and the cards
//! stopped with no word). Its button repairs the connection as **Connect to
//! Claude Code** does, and only that click changes the file (Principle 1).
//!
//! A look reads one small file, once a minute. A program that is gone at one
//! look only can be an update that puts the new one in its place.

use std::path::Path;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer, WM_TIMER};

use crate::core::app::{app, Name};
use crate::core::claude_hook::settings;
use crate::core::notice::listen::{Heard, Listener};
use crate::core::notice::{quiet, Glyph, Message, Notice};
use crate::core::{host, instance};

use super::{demo, hook_link, Fleet};

const TIMER_ID: usize = 0xC1A0_DEC8;
const POST_ID: usize = 0xC1A0_DEC8;
const EVERY_MS: u32 = 60_000;
/// The first look after a start, and the second one at a program that is gone.
const SOON_MS: u32 = 10_000;
const REPAIR: &str = "Repair";
pub(crate) static LISTEN_CLASS: Name = Name::new(|app| app.class("FleetLinkListen"));
pub(crate) static NOTICE_CLASS: Name = Name::new(|app| app.class("FleetLinkNotice"));

/// What a look asks for.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    /// Gone for the first time: look again soon.
    Again,
    Show(String),
    /// The program is back, or the connection is another one.
    Close,
}

#[derive(Default)]
struct Rules {
    /// The program that was gone at the last look.
    gone: Option<String>,
    /// The one the user was told of. Told once, until it is repaired.
    told: Option<String>,
}

impl Rules {
    /// `gone` is the program the hook names and that is not there.
    fn step(&mut self, gone: Option<String>, quiet: impl FnOnce() -> bool) -> Step {
        let before = std::mem::replace(&mut self.gone, gone.clone());
        let Some(gone) = gone else {
            return match self.told.take() {
                Some(_) => Step::Close,
                None => Step::Nothing,
            };
        };
        if self.told.as_ref() == Some(&gone) {
            return Step::Nothing;
        }
        if before.as_ref() != Some(&gone) {
            return Step::Again;
        }
        if quiet() {
            return Step::Nothing;
        }
        self.told = Some(gone.clone());
        Step::Show(gone)
    }
}

fn message(gone: &str) -> Message {
    let exe = Path::new(gone)
        .file_name()
        .map_or_else(|| gone.into(), |name| name.to_string_lossy());
    Message::new(
        app().list_name,
        Glyph::Warning,
        app().list_words("Claude's questions do not reach Fleet"),
    )
    .detail(format!(
        "{exe} is gone. {REPAIR} connects {} in its place.",
        app().name
    ))
    .with_button(REPAIR)
}

/// A test copy looks only at settings of its own.
fn may_look() -> bool {
    let own = || std::env::var_os("CLAUDE_CONFIG_DIR").is_some_and(|dir| !dir.is_empty());
    !cfg!(test) && demo::view().is_none() && (!instance::is_test() || own())
}

/// The plugin's side of the notice, on the host thread.
#[derive(Default)]
pub(super) struct LinkSide {
    rules: Rules,
    notice: Option<Notice>,
    listener: Option<Listener>,
}

impl Fleet {
    pub(super) fn link_start(&mut self) {
        if may_look() {
            self.link_look_in(SOON_MS);
        }
    }

    fn link_look_in(&self, ms: u32) {
        let hwnd = self.home_hwnd() as HWND;
        if !hwnd.is_null() {
            unsafe { SetTimer(hwnd, TIMER_ID, ms, None) };
        }
    }

    pub(super) fn link_stop(&mut self) {
        let hwnd = self.home_hwnd() as HWND;
        if !hwnd.is_null() {
            unsafe { KillTimer(hwnd, TIMER_ID) };
        }
        self.link = LinkSide::default();
    }

    pub(super) fn on_link_message(&mut self, msg: u32, wparam: usize) {
        if msg == WM_TIMER && wparam == TIMER_ID {
            self.link_look();
        }
        if msg == host::PLUGIN_POST && wparam == POST_ID {
            let heard = self.link.listener.as_ref().map(Listener::take);
            for what in heard.unwrap_or_default() {
                if let Heard::Click(x, y) = what {
                    self.link_click(x, y);
                }
            }
        }
    }

    fn link_look(&mut self) {
        let gone = settings::settings_path().and_then(|path| settings::gone_program(&path));
        let step = self.link.rules.step(gone, quiet::now);
        self.link_look_in(if step == Step::Again {
            SOON_MS
        } else {
            EVERY_MS
        });
        match step {
            Step::Nothing | Step::Again => {}
            Step::Close => self.link.notice = None,
            Step::Show(gone) => self.link_show(&gone),
        }
    }

    fn link_show(&mut self, gone: &str) {
        self.link.notice = None;
        if self.link.listener.is_none() {
            match Listener::new(&instance::name(&LISTEN_CLASS), POST_ID) {
                Ok(listener) => self.link.listener = Some(listener),
                Err(reason) => {
                    log::warn!("the notice of the connection cannot hear the mouse: {reason}")
                }
            }
        }
        let Some(target) = self.link.listener.as_ref().map(Listener::hwnd) else {
            return;
        };
        self.link.notice = Notice::show(&message(gone), &instance::name(&NOTICE_CLASS), target);
        log::warn!("deck: the program of the Claude Code hook is gone: {gone}");
        // The settings page says it too.
        host::plugin_changed();
    }

    fn link_click(&mut self, x: i32, y: i32) {
        let Some(notice) = self.link.notice.take() else {
            return;
        };
        if notice.on_button(x, y) {
            drop(notice);
            hook_link::repair(self.hold_s());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::tests::as_app;
    use crate::FLEET;

    const EXE: &str = "C:/Programs/WinCraft/wincraft.exe";

    fn gone() -> Option<String> {
        Some(EXE.to_string())
    }

    fn step(rules: &mut Rules, gone: Option<String>) -> Step {
        rules.step(gone, || false)
    }

    #[test]
    fn the_user_is_told_once_at_the_second_look() {
        let mut rules = Rules::default();
        assert_eq!(step(&mut rules, None), Step::Nothing);
        assert_eq!(step(&mut rules, gone()), Step::Again);
        assert_eq!(step(&mut rules, gone()), Step::Show(EXE.to_string()));
        assert_eq!(step(&mut rules, gone()), Step::Nothing);
        assert_eq!(step(&mut rules, None), Step::Close, "it is back");
        assert_eq!(step(&mut rules, None), Step::Nothing);
        assert_eq!(step(&mut rules, gone()), Step::Again, "and gone again");
        assert_eq!(step(&mut rules, gone()), Step::Show(EXE.to_string()));
    }

    #[test]
    fn an_update_that_swaps_the_program_says_nothing() {
        let mut rules = Rules::default();
        assert_eq!(step(&mut rules, gone()), Step::Again);
        assert_eq!(step(&mut rules, None), Step::Nothing);
        assert_eq!(step(&mut rules, gone()), Step::Again);
        let other = Some("D:/other/fleet.exe".to_string());
        assert_eq!(step(&mut rules, other), Step::Again, "another program");
    }

    #[test]
    fn in_a_quiet_time_the_notice_waits() {
        let mut rules = Rules::default();
        assert_eq!(rules.step(gone(), || true), Step::Again);
        assert_eq!(rules.step(gone(), || true), Step::Nothing);
        assert_eq!(rules.step(gone(), || false), Step::Show(EXE.to_string()));
    }

    #[test]
    fn the_notice_names_the_program_and_what_the_button_does() {
        let in_fleet = as_app(&FLEET, || message(EXE));
        assert_eq!(in_fleet.app, "Fleet");
        assert_eq!(in_fleet.text, "Claude's questions do not reach Fleet");
        assert_eq!(
            in_fleet.detail.as_deref(),
            Some("wincraft.exe is gone. Repair connects Fleet in its place.")
        );
        assert_eq!(in_fleet.button, Some("Repair"));
        let in_wincraft = message("C:/Programs/Fleet/fleet.exe");
        assert_eq!(
            in_wincraft.text,
            "Claude's questions do not reach WinCraft Chats"
        );
        assert_eq!(
            in_wincraft.detail.as_deref(),
            Some("fleet.exe is gone. Repair connects WinCraft in its place.")
        );
    }

    /// The notice to look at: `cargo test link_notice_pictures -- --ignored`,
    /// into `target/shots/page`.
    #[test]
    #[ignore]
    fn link_notice_pictures() {
        use crate::core::config::ThemeName;
        use crate::core::theme::Tokens;
        use crate::plugins::fleet::tests::canvas::save_card;
        let of_fleet = as_app(&FLEET, || message(EXE));
        let of_wincraft = message("C:/Programs/Fleet/fleet.exe");
        for (name, text) in [("fleet", of_fleet), ("wincraft", of_wincraft)] {
            for dark in [false, true] {
                let tokens = Tokens::of(ThemeName::Classic, dark);
                let image = crate::core::notice::render(&text, 1.75, &tokens).0;
                let mode = if dark { "dark" } else { "light" };
                let file = format!("target/shots/page/link-{name}-{mode}.png");
                let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
                save_card(&path, &image.into_image(), tokens.window_bg);
            }
        }
    }

    #[test]
    fn a_test_never_looks_at_the_users_settings() {
        assert!(!may_look());
    }
}
