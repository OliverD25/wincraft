//! The right-click menu of a file that a step of a task names: open it as a
//! click does, open the folder it is in, open it with another app, copy its
//! path. The user views a film in one app and cuts it in another.
//!
//! The apps are the ones Windows offers for the file type, and before them
//! the ones the user picked here. Windows is asked once for each type while
//! Fleet runs, on a background thread: the menu shows at once, and the apps
//! come into it when they are known.
//!
//! - `kind`: a folder, a file that Windows would run, or any other file.
//! - `apps`: asks Windows for the apps and starts one.
//! - `store`: the apps the user picked, in a small file.
//! - `menu`: the rows and how they are drawn.

pub mod apps;
pub mod kind;
pub mod menu;
pub mod store;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{Context, Id, Popup, Pos2, Rect, Sense, TextureHandle, Ui};
use serde::{Deserialize, Serialize};

use super::tasks::open::whole;
use super::{menu_keys, monitors};
use crate::core::theme::Tokens;
use crate::search::icons;
use apps::Found;
pub use kind::Kind;
pub use menu::Pick;

/// The menu shows at most this many apps; a low window shows fewer
/// (`menu::fit`).
pub const MOST: usize = 12;
/// Windows did not answer: the next menu asks again.
const ASK_AGAIN: Duration = Duration::from_secs(10);

/// An app that opens files.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct App {
    /// What Windows calls it: its program file, or the id of a Store app.
    pub id: String,
    /// The name the user sees.
    pub name: String,
}

impl App {
    /// The same app, whatever name it has now.
    pub fn is(&self, other: &App) -> bool {
        self.id.to_lowercase() == other.id.to_lowercase()
    }
}

/// What the background threads found, by the ending of the files.
type Answers = Arc<Mutex<Vec<(String, Vec<Found>)>>>;

/// The file a menu is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub file: PathBuf,
    pub line: usize,
    pub kind: Kind,
}

struct Open {
    target: Target,
    at: Pos2,
    /// It was asked for and not drawn yet.
    opens: bool,
    by_key: bool,
}

enum Known {
    Asked(Instant),
    Here(Vec<(App, Option<TextureHandle>)>),
}

#[derive(Default)]
pub struct OpenWith {
    open: Option<Open>,
    /// The apps by the ending of the files, until Fleet ends.
    known: HashMap<String, Known>,
    answers: Answers,
    /// What a test's clicks would have started.
    #[cfg(test)]
    pub started: Vec<(Pick, PathBuf)>,
}

impl OpenWith {
    /// Opens the menu of a file at `at`; `by_key`: the Menu key asked.
    pub fn open(&mut self, (file, line): (PathBuf, usize), at: Pos2, by_key: bool) {
        let file = whole(&file);
        let kind = Kind::of(&file);
        if let Kind::File(ending) = &kind {
            self.ask(ending);
        }
        self.open = Some(Open {
            target: Target { file, line, kind },
            at,
            opens: true,
            by_key,
        });
    }

    fn ask(&mut self, ending: &str) {
        match self.known.get(ending) {
            Some(Known::Here(_)) => return,
            Some(Known::Asked(at)) if at.elapsed() < ASK_AGAIN => return,
            _ => {}
        }
        let asked = Known::Asked(Instant::now());
        self.known.insert(ending.to_string(), asked);
        let (answers, of) = (Arc::clone(&self.answers), ending.to_string());
        if !work(move || look(&answers, of)) {
            self.known.remove(ending);
        }
    }

    fn take_answers(&mut self, ctx: &Context) {
        let answers = match self.answers.try_lock() {
            Ok(mut answers) => std::mem::take(&mut *answers),
            Err(_) => return,
        };
        for (ending, found) in answers {
            let with_texture = |found: Found| {
                let icon = found.icon.as_ref();
                let icon = icon.map(|icon| icons::texture(ctx, "fleet-open-with", icon));
                (found.app, icon)
            };
            let rows = found.into_iter().map(with_texture).collect();
            self.known.insert(ending, Known::Here(rows));
        }
    }

    /// Draws the open menu over the page; what was picked in it.
    pub fn show(&mut self, ui: &Ui, tokens: &Tokens) -> Option<(Pick, Target)> {
        self.open.as_ref()?;
        self.take_answers(ui.ctx());
        let open = self.open.as_mut()?;
        let apps = match &open.target.kind {
            Kind::File(ending) => self.known.get(ending),
            Kind::Folder | Kind::Runs => None,
        };
        let apps = match apps {
            Some(Known::Here(apps)) => Some(apps.as_slice()),
            _ => None,
        };
        let names: Option<Vec<App>> =
            apps.map(|apps| apps.iter().map(|(app, _)| app.clone()).collect());
        let fit = menu::fit(ui.ctx().content_rect().height());
        let names = names.map(|names: Vec<App>| names.into_iter().take(fit).collect::<Vec<App>>());
        let rows = menu::rows(&open.target.kind, names.as_deref());
        let icon = |app: &App| {
            let (_, icon) = apps?.iter().find(|(one, _)| one == app)?;
            icon.clone()
        };
        let place = Rect::from_pos(open.at);
        let place = ui.interact(place, Id::new("fleet-open-with"), Sense::hover());
        // This click closes a menu that is open; the new one opens after it.
        let popup = Popup::default_response_id(&place);
        let opens = open.opens && !Popup::is_id_open(ui.ctx(), popup);
        open.opens &= !opens;
        let (by_key, at) = (open.by_key, open.at);
        let pick = menu_keys::popup_of(&place, opens, by_key, at, |ui| {
            menu::draw(ui, &rows, &icon, tokens)
        });
        let pick = pick.map(|pick| (pick, open.target.clone()));
        if !open.opens && !Popup::is_id_open(ui.ctx(), popup) {
            self.open = None;
        }
        pick
    }

    /// Opens the file with the app, which stands first from now on.
    pub fn with(&mut self, app: App, target: &Target) {
        let Kind::File(ending) = &target.kind else {
            return;
        };
        if let Some(Known::Here(apps)) = self.known.get_mut(ending) {
            if let Some(at) = apps.iter().position(|(one, _)| one.is(&app)) {
                apps[..=at].rotate_right(1);
            }
        }
        #[cfg(test)]
        self.started
            .push((Pick::With(app.clone()), target.file.clone()));
        let (ending, file) = (ending.clone(), target.file.clone());
        work(move || open_and_remember(&app, &ending, &file));
    }

    /// Windows' own window. The app picked there is often in Windows' list
    /// afterwards, so the next menu asks for the list again.
    pub fn other(&mut self, target: &Target, owner: isize) {
        if let Kind::File(ending) = &target.kind {
            self.known.remove(ending);
        }
        #[cfg(test)]
        self.started.push((Pick::Other, target.file.clone()));
        let file = target.file.clone();
        work(move || apps::ask_windows(&file, owner));
    }

    /// The user picks a program file: it opens the file and stands first in
    /// the list from now on.
    pub fn add(&mut self, target: &Target, owner: isize) {
        let Kind::File(ending) = &target.kind else {
            return;
        };
        #[cfg(test)]
        self.started.push((Pick::Add, target.file.clone()));
        let (ending, file) = (ending.clone(), target.file.clone());
        let answers = Arc::clone(&self.answers);
        work(move || {
            if let Some(app) = apps::pick_program(owner) {
                open_and_remember(&app, &ending, &file);
                look(&answers, ending);
            }
        });
    }

    /// The apps of a file type, for a test.
    #[cfg(test)]
    pub fn put(&mut self, ending: &str, found: Vec<Found>) {
        let mut answers = self.answers.lock().expect("the answers");
        answers.push((ending.to_string(), found));
    }
}

/// Asks for the apps now, and wakes the window with the answer.
fn look(answers: &Answers, ending: String) {
    let chosen = store::chosen(&store::path(), &ending);
    let found = apps::find(&ending, &chosen);
    if let Ok(mut answers) = answers.lock() {
        answers.push((ending, found));
    }
    monitors::wake();
}

fn open_and_remember(app: &App, ending: &str, file: &Path) {
    match apps::start(app, ending, file) {
        Ok(()) => store::remember(&store::path(), ending, app),
        Err(why) => log::warn!(
            "Fleet: {} could not open {} ({why})",
            app.name,
            file.display()
        ),
    }
}

/// Runs a job that asks Windows. A test asks nothing and starts nothing.
fn work(job: impl FnOnce() + Send + 'static) -> bool {
    if cfg!(test) {
        return true;
    }
    let started = deck_engine::workers::run(job);
    if let Err(err) = &started {
        log::warn!("Fleet: could not ask Windows for the apps of a file: {err}");
    }
    started.is_ok()
}
