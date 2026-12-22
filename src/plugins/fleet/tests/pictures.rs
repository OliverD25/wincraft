//! The scenes of the two parts as pictures, to look at next to the design
//! page. Run by hand: `cargo test two_parts_pictures -- --ignored`; they go
//! to `target/shots/two-parts`.

use std::path::Path;
use std::sync::Arc;

use super::deck::Deck;
use super::screen::Screen;
use crate::core::clock::now_ms;
use crate::core::config::ThemeChoice;
use crate::plugins::fleet::demo;
use crate::plugins::fleet::Settings;

fn deck(scene: &str, mode: ThemeChoice, size: Option<[f32; 2]>) -> Deck {
    let now = now_ms();
    let (state, engine, own) = demo::picture(scene, now);
    let mut deck = Deck::new(Vec::new(), Settings::default());
    deck.now = now;
    deck.state = state;
    deck.state.page.engine = Some(Arc::clone(&engine));
    deck.screen = Screen::sized(mode, size.unwrap_or(own).into());
    deck
}

#[test]
#[ignore]
fn two_parts_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let scenes = [
        ("parts", dark, None),
        ("parts", light, None),
        ("half", light, None),
        ("half", light, Some([800.0, 1460.0])),
        ("half", dark, Some([1000.0, 900.0])),
        ("parts", dark, Some([1900.0, 1000.0])),
        ("empty", dark, None),
        ("counting", light, None),
        ("nothing", dark, None),
    ];
    for (scene, mode, size) in scenes {
        save("two-parts", scene, mode, deck(scene, mode, size));
    }
}

/// The header with its update button, wide and as narrow as the list gets.
#[test]
#[ignore]
fn update_button_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let sizes = [
        (dark, 1463.0),
        (light, 1463.0),
        (dark, 390.0),
        (light, 330.0),
    ];
    for (mode, width) in sizes {
        let mut deck = deck("parts", mode, Some([width, 1598.0]));
        deck.state.quick.update = Some("0.6.1".to_string());
        save("update", "header", mode, deck);
    }
}

/// The user's tasks with their times, at the creator's window size and as
/// narrow as the page gets.
#[test]
#[ignore]
fn task_time_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for (scene, mode, size) in [
        ("parts", dark, [1463.0, 1598.0]),
        ("parts", light, [1463.0, 1598.0]),
        ("half", light, [800.0, 1460.0]),
    ] {
        let mut deck = deck(scene, mode, Some(size));
        let times = [" (about 3 minutes)", " (about 65 minutes)", ""];
        let mut projects = (**deck.state.tasks.projects.as_ref().expect("projects")).clone();
        for project in &mut projects {
            for (task, time) in Arc::make_mut(&mut project.tasks)
                .iter_mut()
                .zip(times.iter().cycle())
            {
                task.title.push_str(time);
            }
        }
        deck.state.tasks.set_projects(projects);
        save("times", scene, mode, deck);
    }
}

/// Saves the scene under `target/shots/<folder>`.
fn save(folder: &str, scene: &str, mode: ThemeChoice, mut deck: Deck) {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shots");
    deck.screen.canvas = Some(Default::default());
    deck.settle();
    deck.settle();
    deck.screen.canvas.iter_mut().for_each(|c| c.on = true);
    deck.frame(Vec::new());
    let [width, height] = [deck.screen.size.x, deck.screen.size.y];
    let mode = if mode == ThemeChoice::Dark {
        "dark"
    } else {
        "light"
    };
    let name = format!("{scene}-{width}x{height}-{mode}.png");
    let canvas = deck.screen.canvas.as_ref().expect("a canvas");
    canvas.save(&out.join(folder).join(&name));
}
