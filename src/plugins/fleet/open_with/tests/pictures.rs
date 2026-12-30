//! The menu as pictures, with invented apps. Run by hand:
//! `cargo test open_with_pictures -- --ignored`; they go to
//! `target/shots/open-with`.

use super::*;
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::walk;
use crate::plugins::fleet::tests::canvas::Canvas;
use crate::plugins::fleet::tests::pictures::save;

#[test]
#[ignore]
fn open_with_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let wide = [1100.0, 800.0];
    for (scene, mode, size, file) in [
        ("film", dark, wide, "clips/first.mp4"),
        ("film", light, wide, "clips/first.mp4"),
        ("film", dark, [420.0, 800.0], "clips/first.mp4"),
        ("many", dark, [1463.0, 1598.0], "clips/first.mp4"),
        ("low", dark, [1100.0, 560.0], "clips/first.mp4"),
        ("looking", light, wide, "clips/first.mp4"),
        ("through", dark, wide, "clips/first.mp4"),
        ("script", dark, wide, "tools/go.ps1"),
        ("gone", dark, wide, ""),
        ("gone", light, wide, ""),
    ] {
        let (mut deck, folder) = on_task(&format!("picture-{scene}"), mode, size);
        let canvas = &mut deck.screen.canvas;
        canvas.get_or_insert_with(|| Canvas::new(1.0));
        deck.settle();
        let path = std::path::Path::new("C:\\code\\weather-api");
        if size[0] < 600.0 {
            walk::open_from_tab(&mut deck.state, path, 2);
            deck.state.news.tab = Tab::Tasks;
        } else {
            walk::open(&mut deck.state, path, 2);
        }
        deck.settle();
        if scene == "through" {
            deck.key(egui::Key::Space);
        }
        if scene == "gone" {
            for file in ["clips/first.mp4", "tools/go.ps1"] {
                std::fs::remove_file(folder.0.join(file)).unwrap();
            }
            deck.state.tasks.look_again(path);
            deck.settle();
            save("open-with", scene, mode, deck);
            continue;
        }
        if scene == "script" {
            deck.key(egui::Key::ArrowDown);
        }
        if scene == "film" {
            deck.state.open_with.put("mp4", film_apps());
        }
        if matches!(scene, "many" | "low") {
            deck.state.open_with.put("mp4", many_apps());
        }
        let painted = deck.settle();
        let mut all = painted.rects.iter().rev();
        let place = if scene == "through" {
            let step = all.find(|(text, _)| text.starts_with("1. Cut"));
            step.expect("the step").1.left_center() + vec2(90.0, 0.0)
        } else {
            let boxed = all.find(|(text, _)| text == file);
            boxed.expect("the file").1.center()
        };
        deck.right_click(place);
        save("open-with", scene, mode, deck);
    }
}
