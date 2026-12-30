//! The menu of a file: its rows, the apps and their order, and the menu in
//! the window. Nothing here starts a program; `real` only lists apps.

mod pictures;
mod real;
mod rules;
mod step_clicks;
mod window;

use std::path::PathBuf;
use std::sync::Arc;

use egui::vec2;

use super::apps::Found;
use super::menu::{ADD, CONTAINING, COPY_PATH, HEAD, LOOKING, OTHER};
use super::App;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::tasks::{files, parse};
use crate::plugins::fleet::tests::deck::Deck;
use crate::plugins::fleet::tests::pictures::deck;
use crate::search::icons::Pixels;

fn app(name: &str) -> App {
    App {
        id: format!(r"C:\Apps\{name}\{name}.exe"),
        name: name.to_string(),
    }
}

/// An app with a picture in one colour.
fn found(name: &str, [red, green, blue]: [u8; 3]) -> Found {
    let side = 32;
    let rgba = [red, green, blue, 255].repeat(side * side);
    Found {
        app: app(name),
        icon: Some(Pixels { side, rgba }),
    }
}

/// Invented apps for a film.
fn film_apps() -> Vec<Found> {
    let mut apps = vec![
        found("Film Cutter", [214, 84, 60]),
        found("Night Player", [72, 120, 214]),
        found("Media Box", [80, 168, 96]),
    ];
    apps.push(Found {
        app: app("Picture Viewer"),
        icon: None,
    });
    apps
}

fn many_apps() -> Vec<Found> {
    let one = |n: usize| found(&format!("Player {n}"), [90, 110, 150]);
    (1..=super::MOST).map(one).collect()
}

const STEP: &str = "- [ ] 1. Cut `clips/first.mp4` and read [the plan](plan.md).\n  \
    You see: [the page](https://example.com/a).\n\
    - [ ] 2. Run `tools/go.ps1`, then look into `clips/`.\n";

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A folder with the files of `STEP`, and Fleet with the task open.
fn on_task(name: &str, mode: ThemeChoice, size: [f32; 2]) -> (Deck, Folder) {
    on_steps(name, mode, size, STEP)
}

/// The same with other steps.
fn on_steps(name: &str, mode: ThemeChoice, size: [f32; 2], steps: &str) -> (Deck, Folder) {
    let own = format!("fleet-open-with-{name}-{}", std::process::id());
    let root = std::env::temp_dir().join(own);
    for file in [
        "docs/my-tasks.md",
        "docs/plan.md",
        "clips/first.mp4",
        "tools/go.ps1",
    ] {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x").unwrap();
    }
    let mut deck = deck("parts", mode, Some(size));
    let path = PathBuf::from("C:\\code\\weather-api");
    let project = deck.state.tasks.project_of(&path.to_string_lossy());
    let mut project = project.cloned().expect("the project");
    let text = format!("### 2. Cut the film\n\n- **State:** Ready\n\n{steps}");
    project.tasks = parse::tasks(&text).into();
    project.file = root.join("docs").join("my-tasks.md");
    let named = files::named(&project.tasks);
    project.files = Arc::new(files::there(&named, &project.file, &project.path));
    let surely = files::surely(&project.tasks);
    project.gone = Arc::new(files::gone(&surely, &project.file, &project.path));
    project.modified += std::time::Duration::from_secs(1);
    deck.state.tasks.set_projects(vec![project]);
    (deck, Folder(root))
}

fn size(width: f32) -> egui::Vec2 {
    vec2(width, 900.0)
}
