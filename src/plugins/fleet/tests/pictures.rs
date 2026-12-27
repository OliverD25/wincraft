//! The scenes of the two parts as pictures, to look at next to the design
//! page. Run by hand: `cargo test two_parts_pictures -- --ignored`; they go
//! to `target/shots/two-parts`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::canvas::{save_card, Canvas};
use super::deck::Deck;
use super::screen::Screen;
use crate::core::app::tests::as_app;
use crate::core::clock::now_ms;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::other_install;
use crate::core::quick_pins;
use crate::core::theme::Tokens;
use crate::plugins::fleet::answer::card::{render, Look, View};
use crate::plugins::fleet::answer::{DEFAULT_TEXT, DEFAULT_WIDTH};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::page::{walk, Page};
use crate::plugins::fleet::window::{DeckUi, Pick};
use crate::plugins::fleet::{demo, mini};
use crate::plugins::fleet::{quick, quick_view};
use crate::plugins::fleet::{MarkStyle, Settings};

pub(in crate::plugins::fleet) fn deck(
    scene: &str,
    mode: ThemeChoice,
    size: Option<[f32; 2]>,
) -> Deck {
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

/// The line round the window while it stays on top, with the keyboard in it
/// and without, and with the pin off.
#[test]
#[ignore]
fn on_top_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for (name, mode, pinned, in_front) in [
        ("pinned", dark, true, false),
        ("pinned-keyboard", dark, true, true),
        ("pinned", light, true, true),
        ("not-pinned", dark, false, false),
    ] {
        let mut deck = deck("parts", mode, Some([900.0, 420.0]));
        deck.settings.stay_on_top = pinned;
        deck.state.in_front = in_front;
        save("on-top", name, mode, deck);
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

/// Which app is this (design section 27h): the header, the quick settings
/// and mini mode of both apps.
#[test]
#[ignore]
fn which_app_pictures() {
    for app in [&crate::WINCRAFT, &crate::FLEET] {
        as_app(app, || {
            for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
                for width in [1463.0, 300.0] {
                    let deck = deck("parts", mode, Some([width, 1598.0]));
                    save("which-app", &format!("{}-header", app.id), mode, deck);
                }
                let mut deck = deck("mini", mode, None);
                as_mini(&mut deck);
                save("which-app", &format!("{}-mini", app.id), mode, deck);
                for installed in [false, true] {
                    other_install::INSTALLED.set(installed);
                    let scene = if installed { "open" } else { "install" };
                    menu(&format!("{}-menu-{scene}", app.id), mode);
                }
            }
        });
    }
}

/// The rows with the status in words, and the branch at the top of the page.
#[test]
#[ignore]
fn row_words_pictures() {
    for (scene, mode, text) in [
        ("words", ThemeChoice::Dark, true),
        ("words", ThemeChoice::Light, true),
        ("words-one-line", ThemeChoice::Dark, false),
    ] {
        as_app(&crate::FLEET, || {
            let mut deck = deck("half", mode, None);
            deck.settings.mark = MarkStyle::ShapesAndWords;
            deck.settings.model = true;
            deck.settings.text = text;
            save("row-words", scene, mode, deck);
        });
    }
}

/// The Fleet app while WinCraft's QuickJump holds places for its chats: the
/// numbers on the rows, and the menu of a chat with none, with a number and
/// with a letter. Run by hand and alone: every test sees these places.
#[test]
#[ignore]
fn chat_number_pictures() {
    demo::connect_for_pictures();
    demo::show_quick_places();
    let mut held = quick_pins::held().unwrap_or_default();
    let last = held.len() - 1;
    let chat = held[last].session.clone().expect("a chat");
    for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
        as_app(&crate::FLEET, || {
            for (scene, slot) in [
                ("rows", 4),
                ("menu-none", 4),
                ("menu-number", 4),
                ("menu-letter", 12),
            ] {
                held[last].slot = slot;
                quick_pins::publish(held.clone(), "Win+`");
                let from = if scene == "menu-none" {
                    "menu"
                } else {
                    "chats"
                };
                let mut deck = deck(from, mode, None);
                if from != "menu" && scene != "rows" {
                    let pick = Some(Pick::Chat(chat.clone()));
                    deck.state.selected.clone_from(&pick);
                    deck.state.menu_for = pick;
                }
                save("chat-numbers", scene, mode, deck);
            }
        });
    }
    quick_pins::close();
}

/// WinCraft's page of the list, with the list off and on.
#[test]
#[ignore]
fn list_off_pictures() {
    use crate::core::host::tests::list_off::snapshot_for_pictures;
    let scenes = [
        ("open", false, false, true),
        ("install", false, false, false),
        ("runs", false, true, true),
        ("list-on", true, false, true),
    ];
    for (scene, list_on, runs, installed) in scenes {
        let snapshot = snapshot_for_pictures(list_on, runs, installed);
        for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
            let mut screen = Screen::sized(mode, egui::vec2(1024.0, 900.0));
            screen.canvas = Some(Canvas::new(1.0));
            let mut draw = crate::ui::settings::plugin_page("fleet", &snapshot);
            screen.settle(&mut draw);
            screen.settle(&mut draw);
            screen.canvas.iter_mut().for_each(|canvas| canvas.on = true);
            screen.frame(Vec::new(), &mut draw);
            let name = format!("target/shots/list-off/{scene}-{}.png", word(mode));
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
            screen.canvas.as_ref().expect("a canvas").save(&file);
        }
    }
}

/// The quick settings menu alone, which mini mode shows beside the column.
fn menu(scene: &str, mode: ThemeChoice) {
    let mut screen = Screen::sized(mode, egui::vec2(360.0, 420.0));
    screen.canvas = Some(Canvas::new(1.0));
    let tokens = screen.tokens();
    let mut state = DeckUi::default();
    state.quick.by_key = true;
    let settings = Settings::default();
    let mut draw = |ui: &mut egui::Ui| {
        quick::show(ui, &mut state, &settings, &tokens);
    };
    screen.settle(&mut draw);
    screen.settle(&mut draw);
    screen.canvas.iter_mut().for_each(|canvas| canvas.on = true);
    screen.frame(Vec::new(), &mut draw);
    let name = format!("target/shots/which-app/{scene}-{}.png", word(mode));
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    screen.canvas.as_ref().expect("a canvas").save(&file);
}

/// Mini mode, as wide as its window is.
pub(super) fn as_mini(deck: &mut Deck) {
    deck.settings.mini = true;
    deck.build();
    let lines = deck.lines();
    let items = mini::items(&lines);
    deck.screen.size = mini::size(&items, mini::wide(&lines, &items));
}

/// What the user did on the Tasks page before the picture.
pub(in crate::plugins::fleet) fn walked(deck: &mut Deck, scene: &str) {
    use egui::{Event, Key};
    let weather = Path::new("C:\\code\\weather-api");
    let canvas = &mut deck.screen.canvas;
    canvas.get_or_insert_with(|| Canvas::new(1.0));
    deck.settle();
    if scene == "tab" || scene == "over" {
        walk::open_from_tab(&mut deck.state, weather, 2);
        deck.state.news.tab = Tab::Tasks;
        deck.state.tasks.unfolded.insert(weather.to_path_buf());
    } else {
        let number = if scene == "decision" { 1 } else { 2 };
        walk::open(&mut deck.state, weather, number);
    }
    deck.settle();
    let steps = match scene {
        "end" | "reported" => 6,
        "decision" | "stats" => 0,
        _ => 1,
    };
    for _ in 0..steps {
        deck.key(Key::Space);
    }
    match scene {
        "list" | "stats" => {
            deck.key(Key::Escape);
        }
        "note" | "wrong" => {
            deck.key(Key::W);
            deck.settle();
            let saw = "Only five days show, and the last one is empty";
            deck.frame(vec![Event::Text(saw.to_string())]);
        }
        "decision" => {
            deck.key(Key::Enter);
        }
        "reported" => {
            deck.key(Key::Enter);
        }
        _ => {}
    }
    match scene {
        "wrong" => {
            deck.key(Key::Enter);
        }
        "stats" => {
            deck.key(Key::ArrowLeft);
        }
        _ => {}
    }
    deck.now = now_ms();
}

/// Marked text on the page at the right.
#[test]
#[ignore]
fn mark_text_pictures() {
    use super::mark_text::*;
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let picture = |scene: &str, mode, percent, size, name: &str, act: &dyn Fn(&mut Deck)| {
        let mut deck = deck("parts", mode, Some(size));
        deck.settings.page_text = percent;
        walked(&mut deck, scene);
        deck.settle();
        act(&mut deck);
        save("mark-text", name, mode, deck);
    };
    let page = [1100.0, 1100.0];
    let steps = |deck: &mut Deck| {
        mark(deck, "Search for this town", SEE_SIXTH);
    };
    picture("task", dark, 115, page, "steps", &steps);
    picture("task", light, 115, page, "steps", &steps);
    picture("task", dark, 200, [1300.0, 1900.0], "steps-200", &steps);
    picture("task", light, 115, page, "word", &|deck| {
        let at = on_word(deck, FIFTH, "town", 15.0);
        clicks(deck, at, 2);
    });
    picture("task", dark, 115, page, "menu", &|deck| {
        mark(deck, SIXTH, SEE_SIXTH);
        let at = at_right(&deck.settle(), SIXTH).center();
        deck.right_click(at);
    });
    picture("task", light, 200, [1300.0, 1900.0], "menu-200", &|deck| {
        mark(deck, SIXTH, SEE_SIXTH);
        let at = at_right(&deck.settle(), SIXTH).center();
        deck.right_click(at);
    });
    picture("task", dark, 115, page, "whole", &|deck| {
        mark(deck, PHONE, "Done when");
    });
    picture("list", light, 115, page, "list", &|deck| {
        mark(deck, PHONE, "4. Try the alerts with the sound off");
    });
    picture("stats", dark, 115, page, "stats", &|deck| {
        mark(deck, "Your tasks in weather-api", COLOURS);
    });
    picture("end", light, 115, page, "report", &|deck| {
        mark(
            deck,
            "You went through every step.",
            "After it the list shows",
        );
    });
}

/// The Tasks page (stage D10), to look at next to its design:
/// `design/fleet/task-walk/design.png`.
#[test]
#[ignore]
fn task_walk_pictures() {
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let page = Some([1100.0, 800.0]);
    let mut all = Vec::new();
    for scene in ["list", "task", "note", "end"] {
        all.extend([(scene, dark, page), (scene, light, page)]);
    }
    all.extend([
        ("task", dark, None),
        ("list", dark, None),
        ("tab", dark, page),
        ("stats", dark, None),
        ("decision", dark, page),
        ("reported", dark, page),
        ("wrong", dark, page),
        ("list", dark, Some([800.0, 900.0])),
        ("task", light, Some([800.0, 900.0])),
        ("over", dark, Some([500.0, 900.0])),
        ("over", light, Some([300.0, 900.0])),
    ]);
    for (scene, mode, size) in all {
        let mut deck = deck("parts", mode, size);
        walked(&mut deck, scene);
        save("task-walk", scene, mode, deck);
    }
}

/// The order of the tasks: the button on the page, and the menu of "Sort:".
#[test]
#[ignore]
fn task_order_pictures() {
    for (mode, size) in [
        (ThemeChoice::Dark, [1200.0, 800.0]),
        (ThemeChoice::Light, [760.0, 800.0]),
    ] {
        let mut deck = deck("parts", mode, Some(size));
        walked(&mut deck, "list");
        deck.key(egui::Key::S);
        deck.key(egui::Key::S);
        save("task-order", "page", mode, deck);
    }
    let mut deck = deck("tasks", ThemeChoice::Dark, None);
    deck.screen.canvas.get_or_insert_with(|| Canvas::new(1.0));
    let at = deck.settle().at("Latest chat");
    deck.click(at);
    save("task-order", "menu", ThemeChoice::Dark, deck);
}

/// A step that names two files and a command, wide and narrow.
#[test]
#[ignore]
fn step_file_pictures() {
    const STEP: &str = "### 2. Watch the two films (about 3 minutes)\n\n- **State:** Ready\n\n\
        - [ ] 1. Play the two films one after the other. Files: \
        `clips/tests/labelled/first-round.mp4`, `clips/tests/labelled/second-round.mp4`. \
        Then run `cargo test`.\n  You see: the same film as in [the plan](plan.md).\n\
        - [ ] 2. Open `clips/tests/` and count the files.\n";
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    for (mode, size) in [
        (dark, [1100.0, 800.0]),
        (light, [1100.0, 800.0]),
        (dark, [420.0, 800.0]),
    ] {
        let mut deck = deck("parts", mode, Some(size));
        let project = deck.state.tasks.project_of("C:\\code\\weather-api");
        let mut project = project.cloned().expect("the project");
        project.tasks = crate::plugins::fleet::tasks::parse::tasks(STEP).into();
        project.files = crate::plugins::fleet::tasks::files::named(&project.tasks).into();
        project.modified += std::time::Duration::from_secs(1);
        deck.state.tasks.set_projects(vec![project]);
        let canvas = &mut deck.screen.canvas;
        canvas.get_or_insert_with(|| Canvas::new(1.0));
        deck.settle();
        let path = Path::new("C:\\code\\weather-api");
        if size[0] < 600.0 {
            walk::open_from_tab(&mut deck.state, path, 2);
            deck.state.news.tab = Tab::Tasks;
        } else {
            walk::open(&mut deck.state, path, 2);
        }
        save("step-files", "step", mode, deck);
    }
}

/// The scale of the product page's pictures: 150 %.
const PAGE: f32 = 1.5;

/// The pictures of the product page, from `tools/fleet-demo-shots.ps1`:
/// the Fleet app with invented chats. Nothing is copied from the screen, so
/// nothing of the user can be in them.
#[test]
#[ignore]
fn demo_page_pictures_light() {
    page(ThemeChoice::Light);
}

#[test]
#[ignore]
fn demo_page_pictures_dark() {
    page(ThemeChoice::Dark);
}

fn page(mode: ThemeChoice) {
    demo::connect_for_pictures();
    as_app(&crate::FLEET, || {
        for scene in ["parts", "walk", "half", "chats", "tasks", "menu", "mini"] {
            let from = if scene == "walk" { "parts" } else { scene };
            let mut deck = deck(from, mode, None);
            deck.settings.model = true;
            deck.state.news.count = deck.state.chats.iter().filter(|chat| chat.news).count();
            // The Fleet app has no QuickJump.
            deck.settings.quick_numbers = false;
            if scene == "mini" {
                as_mini(&mut deck);
            }
            if scene == "walk" {
                deck.screen.canvas = Some(Canvas::new(PAGE));
                walked(&mut deck, "task");
            }
            paint(&page_file(scene, mode), PAGE, deck);
        }
        let held = demo::asked(now_ms());
        let view = View {
            held: &held,
            now: held.started + 20_000,
            keyboard: false,
            hover: None,
            scroll: 0.0,
            follow: false,
            keys: "Win+Alt+Z",
        };
        let look = Look {
            width: DEFAULT_WIDTH,
            text: DEFAULT_TEXT,
        };
        let tokens = Tokens::of(ThemeName::Classic, mode == ThemeChoice::Dark);
        let image = render(&view, PAGE, look, &tokens, None).0.into_image();
        save_card(&page_file("answer", mode), &image, tokens.window_bg);
    });
}

fn page_file(scene: &str, mode: ThemeChoice) -> PathBuf {
    let name = format!("target/shots/page/{scene}-{}.png", word(mode));
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn word(mode: ThemeChoice) -> &'static str {
    if mode == ThemeChoice::Dark {
        "dark"
    } else {
        "light"
    }
}

/// Saves the scene under `target/shots/<folder>`.
pub(in crate::plugins::fleet) fn save(folder: &str, scene: &str, mode: ThemeChoice, deck: Deck) {
    let [width, height] = [deck.screen.size.x, deck.screen.size.y];
    let name = format!(
        "target/shots/{folder}/{scene}-{width}x{height}-{}.png",
        word(mode)
    );
    paint(&Path::new(env!("CARGO_MANIFEST_DIR")).join(name), 1.0, deck);
}

pub(super) fn paint(file: &Path, scale: f32, mut deck: Deck) {
    // The letters are uploaded once, so the canvas is there from the start.
    let canvas = &mut deck.screen.canvas;
    canvas.get_or_insert_with(|| Canvas::new(scale));
    deck.settle();
    deck.settle();
    deck.screen.canvas.iter_mut().for_each(|c| c.on = true);
    deck.frame(Vec::new());
    deck.screen.canvas.as_ref().expect("a canvas").save(file);
}

/// The Claude app's projects in the list, to look at next to section 30 of
/// `design/claude-design/Fleet.dc.html`.
#[test]
#[ignore]
fn projects_pictures() {
    use deck_engine::spaces::Spaces;
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let pick = |key: &str| Pick::Space(key.to_string());
    let picture = |name: &str, mode, size: [f32; 2], found: Option<Spaces>, picked| {
        as_app(&crate::FLEET, || {
            let mut deck = deck("parts", mode, Some(size));
            deck.settings.projects = true;
            let found = found.unwrap_or_else(|| demo::spaces(deck.now));
            deck.state.projects.found = Some(Arc::new(found));
            deck.state.selected = picked;
            deck.state.scroll_to_selected = true;
            // The rows alone are for a close look.
            let scale = if size[0] < 800.0 { 2.0 } else { 1.0 };
            let file = format!("target/shots/projects/{name}-{}.png", word(mode));
            let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            paint(&file, scale, deck);
        });
    };
    let (window, list) = ([1463.0, 1598.0], [360.0, 860.0]);
    let thread = Some(pick("garden/photo"));
    picture("thread", dark, window, None, thread);
    picture("project", light, window, None, Some(pick("garden")));
    picture("rows", light, list, None, None);
    let broken = Spaces::Unreadable("a test".into());
    picture("unreadable", dark, list, Some(broken), None);
    let empty = Spaces::Found(Vec::new());
    picture("empty", light, list, Some(empty), None);
    as_app(&crate::FLEET, || projects_switch(dark));
}

/// The switch on the settings page, with the row of the hook under it.
fn projects_switch(mode: ThemeChoice) {
    use crate::core::traits::{FieldKind, WinCraftPlugin};
    use crate::core::ui_bridge::FieldInfo;
    use crate::plugins::fleet::projects;
    use crate::ui::widgets::{field, text};
    let plugin = crate::plugins::fleet::Fleet::new();
    let info = |key: &str, label: &str, help: &str, kind: FieldKind| FieldInfo {
        key: key.to_string(),
        label: label.to_string(),
        help: help.to_string(),
        kind,
        value: serde_json::Value::Bool(false),
        group: None,
        sketches: &[],
        greyed: false,
    };
    let fixed = plugin.settings_fields().into_iter();
    let own = fixed.filter(|field| field.key == projects::KEY);
    let mut fields: Vec<FieldInfo> = own.map(|f| info(f.key, f.label, f.help, f.kind)).collect();
    let hook = plugin.dynamic_fields().remove(0);
    fields.push(info(&hook.key, &hook.label, &hook.help, hook.kind));
    let mut screen = Screen::sized(mode, egui::vec2(620.0, 260.0));
    screen.canvas = Some(Canvas::new(1.0));
    let fill = screen.tokens().window_bg;
    let mut draw = |ui: &mut egui::Ui| {
        let frame = egui::Frame::NONE.fill(fill).inner_margin(20.0);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            text::group_header(ui, "Claude Code");
            for info in &fields {
                field::show(ui, info);
            }
        });
    };
    screen.settle(&mut draw);
    screen.canvas.iter_mut().for_each(|canvas| canvas.on = true);
    screen.frame(Vec::new(), &mut draw);
    let name = "target/shots/projects/switch.png";
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    screen.canvas.as_ref().expect("a canvas").save(&file);
}

/// The design's section 31 as built: the tabs in the title bar, the lower
/// lines, one line for each chat, its switch, and the Notion desk.
#[test]
#[ignore]
fn more_rows_pictures() {
    use super::more_rows::{drawn, THREE};
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let list = |mode, one_line, size: [f32; 2]| {
        let mut deck = drawn(&THREE, one_line, size[0]);
        deck.screen = Screen::sized(mode, size.into());
        deck.settings.right_part = false;
        deck
    };
    let two_parts = |mode, one_line| {
        let mut deck = deck("parts", mode, Some([1463.0, 1598.0]));
        deck.settings.one_line = one_line;
        deck.state.page.desk.given = Some("https://app.notion.com/p/0a1b2c3d".into());
        deck
    };
    let save = |scene, mode, deck| save("more-rows", scene, mode, deck);
    save("two-parts", dark, two_parts(dark, false));
    save("two-parts-one-line", light, two_parts(light, true));
    save("list", light, list(light, false, [820.0, 1060.0]));
    save("list-one-line", dark, list(dark, true, [820.0, 780.0]));
    save("narrow", dark, list(dark, false, [440.0, 1100.0]));
    save("narrow-one-line", light, list(light, true, [440.0, 820.0]));
    let mut large = list(dark, false, [1240.0, 1500.0]);
    large.settings.list_text = 150;
    save("text-150", dark, large);
    let mut open = list(light, true, [440.0, 900.0]);
    open.state.saved.cold_open = true;
    open.state.selected = Some(Pick::Cold);
    save("cold-open", light, open);
    let mut about = deck("half", dark, Some([1000.0, 900.0]));
    about.state.page.desk.given = Some("https://app.notion.com/p/0a1b2c3d".into());
    about.screen.canvas = Some(Canvas::new(1.0));
    save("notion", dark, about);
    for (name, text) in [("view-menu", true), ("view-menu-no-text", false)] {
        let mut screen = Screen::sized(dark, egui::vec2(380.0, 480.0));
        screen.canvas = Some(Canvas::new(1.0));
        let settings = Settings {
            text,
            ..Settings::default()
        };
        let mut draw = |ui: &mut egui::Ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                egui::containers::menu::menu_style(ui.style_mut());
                quick_view::items(ui, &settings);
            });
        };
        screen.settle(&mut draw);
        screen.canvas.iter_mut().for_each(|canvas| canvas.on = true);
        screen.frame(Vec::new(), &mut draw);
        let name = format!("target/shots/more-rows/{name}-dark.png");
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        screen.canvas.as_ref().expect("a canvas").save(&file);
    }
}

/// The design's section 32 as built: the sub-sessions that are not in Fleet,
/// in the list and on the page Sessions.
#[test]
#[ignore]
fn family_pictures() {
    use super::family::drawn;
    let (dark, light) = (ThemeChoice::Dark, ThemeChoice::Light);
    let opened = ["shop".to_string()];
    let deck = |mode, size: [f32; 2], right_part: bool, open: bool| {
        let mut deck = drawn(size, right_part);
        deck.screen = Screen::sized(mode, size.into());
        if open {
            deck.state.saved.outside_open = opened.clone().into();
        }
        if right_part {
            let page = &mut deck.state.page;
            (page.page, page.focused) = (Page::Sessions, true);
            let (_, roadmap) = demo::roadmap::loaded(super::NOW);
            page.roadmap.set(r"E:\code\Garden", Some(roadmap));
        }
        deck
    };
    let save = |scene, mode, deck| save("family", scene, mode, deck);
    as_app(&crate::FLEET, || {
        save("page", dark, deck(dark, [1463.0, 1598.0], true, true));
        let mut folds = deck(light, [1463.0, 1598.0], true, false);
        folds.state.selected = Some(Pick::Sub {
            id: "search".into(),
            forgotten: false,
        });
        folds.state.saved.outside_open = opened.clone().into();
        folds.screen.canvas = Some(Canvas::new(1.0));
        folds.settle();
        folds.key(egui::Key::End);
        folds.key(egui::Key::Enter);
        folds.key(egui::Key::ArrowUp);
        save("page-of-a-sub-session", light, folds);
        save(
            "narrow-page",
            dark,
            deck(dark, [900.0, 1000.0], true, false),
        );
        save("list", dark, deck(dark, [420.0, 560.0], false, false));
        let mut open = deck(light, [420.0, 760.0], false, true);
        open.state.saved.forgotten_open = true;
        save("list-open", light, open);
        let mut one_line = deck(dark, [456.0, 560.0], false, true);
        one_line.settings.one_line = true;
        one_line.state.saved.forgotten_open = true;
        one_line.state.selected = Some(Pick::Sub {
            id: "feed".into(),
            forgotten: false,
        });
        save("one-line", dark, one_line);
        let mut large = deck(dark, [680.0, 1060.0], false, true);
        large.settings.list_text = 150;
        large.state.saved.forgotten_open = true;
        save("text-150", dark, large);
        let mut large = deck(light, [1463.0, 1598.0], true, true);
        large.settings.page_text = 150;
        save("page-150", light, large);
        let mut largest = deck(dark, [800.0, 700.0], true, false);
        largest.settings.page_text = 200;
        save("page-200-narrow", dark, largest);
    });
}
