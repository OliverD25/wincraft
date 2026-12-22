//! The row that puts the `wincraft` command on the user's PATH, or takes it
//! off. Install and update never do it. The registry read and write run on
//! a thread, because the change tells every window about it and that can
//! take a moment.

use std::sync::{Mutex, PoisonError};

use crate::core::app::app;
use crate::core::path_command;
use crate::core::theme::Tokens;
use crate::ui::widgets::button::{self, Kind};
use crate::ui::widgets::row::{settings_row, RowText};

const HELP: &str = "So agents and terminals can run the wincraft command. Adds the WinCraft folder to your user PATH; Remove takes it out.";

#[derive(Clone, Debug, PartialEq)]
enum State {
    /// Not read yet.
    Unknown,
    /// A read or a change is running on its thread.
    Working,
    On,
    Off,
    /// What went wrong, shown in place of the help, and whether the folder
    /// is on the PATH as far as known.
    Failed(String, bool),
}

static STATE: Mutex<State> = Mutex::new(State::Unknown);

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The label of the button for the state; None while nothing can be done.
fn button_label(state: &State) -> Option<&'static str> {
    match state {
        State::On | State::Failed(_, true) => Some("Remove wincraft from PATH"),
        State::Off | State::Failed(_, false) => Some("Add wincraft to PATH"),
        State::Unknown | State::Working => None,
    }
}

fn start(ctx: &egui::Context, work: impl FnOnce() -> State + Send + 'static) {
    *state() = State::Working;
    let ctx = ctx.clone();
    let spawned = std::thread::Builder::new()
        .name("wincraft-path".to_string())
        .spawn(move || {
            let next = work();
            *state() = next;
            ctx.request_repaint();
        });
    if spawned.is_err() {
        *state() = State::Failed("could not start the work".to_string(), false);
    }
}

fn read_state() -> State {
    match path_command::install_folder_on_path() {
        Ok(true) => State::On,
        Ok(false) => State::Off,
        Err(err) => State::Failed(err, false),
    }
}

pub fn row(ui: &mut egui::Ui) {
    let tokens = Tokens::get(ui.ctx());
    if *state() == State::Unknown {
        start(ui.ctx(), read_state);
    }
    let now = state().clone();
    let help = app().words(HELP);
    let (desc, colour) = match &now {
        State::Failed(err, _) => (err.as_str(), tokens.warning),
        _ => (&*help, tokens.text_secondary),
    };
    settings_row(
        ui,
        "wincraft-on-path",
        RowText::new(&app().words("wincraft command on PATH")).desc(desc, colour),
        false,
        |ui| {
            let Some(label) = button_label(&now) else {
                return;
            };
            if button::button(ui, &app().words(label), Kind::Secondary).clicked() {
                let on = matches!(now, State::On | State::Failed(_, true));
                start(ui.ctx(), move || {
                    match path_command::set_install_folder(!on) {
                        Ok(_) => read_state(),
                        Err(err) => State::Failed(err, on),
                    }
                });
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_adds_when_off_and_removes_when_on() {
        assert_eq!(button_label(&State::Off), Some("Add wincraft to PATH"));
        assert_eq!(button_label(&State::On), Some("Remove wincraft from PATH"));
        assert_eq!(
            button_label(&State::Failed("x".into(), false)),
            Some("Add wincraft to PATH")
        );
        assert_eq!(button_label(&State::Working), None);
        assert_eq!(button_label(&State::Unknown), None);
    }
}
