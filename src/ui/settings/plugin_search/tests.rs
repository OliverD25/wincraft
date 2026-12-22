use super::*;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::traits::FieldKind;
use crate::core::ui_bridge::{FieldInfo, HostChannel, HotkeyInfo, Page, UiSnapshot};
use crate::ui::settings::{draw_pages, SettingsState};
use std::sync::Arc;

fn field(key: &str, label: &str, help: &str, group: Option<&str>) -> FieldInfo {
    FieldInfo {
        key: key.to_string(),
        label: label.to_string(),
        help: help.to_string(),
        kind: FieldKind::Toggle,
        value: serde_json::Value::Bool(false),
        group: group.map(str::to_string),
        sketches: &[],
        greyed: false,
    }
}

fn deck() -> PluginInfo {
    let hotkey = |action: &str, label: &str, binding: &str| HotkeyInfo {
        action: action.to_string(),
        label: label.to_string(),
        binding: binding.to_string(),
        default_binding: binding.to_string(),
        registered: true,
    };
    PluginInfo {
        id: "claude_deck".to_string(),
        name: "Fleet".to_string(),
        former_name: "ClaudeDeck".to_string(),
        description: "What the plugin does.".to_string(),
        enabled: true,
        fields: vec![
            field("stay_on_top", "Stay on top", "", None),
            field(
                "notify",
                "Notify when a chat needs you",
                "A card above the taskbar.",
                None,
            ),
            field("model", "Model name", "", Some("View")),
            field("mark", "Token mark", "A line on each row.", Some("View")),
        ],
        hotkeys: vec![
            hotkey("open", "Open Fleet", "Win+Alt+X"),
            hotkey("mini", "Fleet mini mode", ""),
        ],
        ..PluginInfo::default()
    }
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    theme::apply(&ctx, ThemeName::Classic, ThemeChoice::Dark);
    ctx
}

struct Window {
    ctx: egui::Context,
    snapshot: UiSnapshot,
    state: SettingsState,
    to_host: Arc<HostChannel>,
}

impl Window {
    fn on(plugin: PluginInfo) -> Self {
        Self {
            ctx: context(),
            state: SettingsState {
                page: Page::Plugins,
                open_plugin: Some(plugin.id.clone()),
                ..SettingsState::default()
            },
            snapshot: UiSnapshot {
                plugins: vec![plugin],
                ..UiSnapshot::default()
            },
            to_host: crate::core::ui_bridge::create().to_host,
        }
    }

    /// Every text on the window after a few frames; the events go in first.
    fn texts(&mut self, mut events: Vec<egui::Event>) -> Vec<String> {
        let mut found = Vec::new();
        for _ in 0..4 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1024.0, 3000.0),
                )),
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            let mut output = self.ctx.run_ui(input, |ui| {
                draw_pages(ui, &self.snapshot, &mut self.state, &self.to_host);
            });
            output.textures_delta.clear();
            found.clear();
            for clipped in &output.shapes {
                collect(&clipped.shape, &mut found);
            }
        }
        found
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) -> Vec<String> {
        self.texts(vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }])
    }
}

fn collect(shape: &egui::Shape, into: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => into.push(text.galley.text().to_string()),
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, into)),
        _ => {}
    }
}

fn has(texts: &[String], text: &str) -> bool {
    texts.iter().any(|one| one == text)
}

#[test]
fn words_find_rows_by_name_help_and_heading_but_never_by_the_plugin_s_own_name() {
    let find = |words: &str| matches(&deck(), words).unwrap();
    assert_eq!(matches(&deck(), "  "), None);
    assert_eq!(find("notify"), ["notify"]);
    assert_eq!(find("taskbar"), ["notify"]);
    assert_eq!(find("view"), ["model", "mark"]);
    assert_eq!(
        find("fleet"),
        ["claude_deck.open", "claude_deck.mini"],
        "only the rows that say Fleet themselves"
    );
    assert!(find("zzzz").is_empty());
}

#[test]
fn typing_leaves_the_matching_rows_under_their_heading_and_esc_brings_the_page_back() {
    let mut window = Window::on(deck());
    let all = window.texts(Vec::new());
    assert!(has(&all, "What the plugin does.") && has(&all, "Stay on top"));

    window.press(Key::F, Modifiers::COMMAND);
    let found = window.texts(vec![egui::Event::Text("token".to_string())]);
    assert_eq!(window.state.plugin_search.query, "token");
    assert!(window.state.search.query.is_empty(), "not the side menu's");
    assert!(has(&found, "Token mark") && has(&found, "1 of 6 settings and hotkeys"));
    assert!(found.iter().any(|text| text.eq_ignore_ascii_case("view")));
    assert!(!has(&found, "Stay on top") && !has(&found, "What the plugin does."));

    let back = window.press(Key::Escape, Modifiers::NONE);
    assert!(window.state.plugin_search.query.is_empty());
    assert!(has(&back, "Stay on top"));
}

#[test]
fn enter_goes_on_to_the_first_match() {
    let mut window = Window::on(deck());
    window.press(Key::F, Modifiers::COMMAND);
    window.texts(vec![egui::Event::Text("model".to_string())]);
    window.press(Key::Enter, Modifiers::NONE);
    assert_eq!(row_flash::pointed(&window.ctx).as_deref(), Some("model"));
    assert!(
        !window.ctx.memory(|memory| memory.has_focus(box_id())),
        "the keyboard is on the row's switch"
    );
}

#[test]
fn another_plugin_s_page_starts_with_an_empty_box() {
    let mut window = Window::on(deck());
    window.texts(Vec::new());
    window.state.plugin_search.query = "model".to_string();
    let mut other = deck();
    other.id = "other".to_string();
    window.snapshot.plugins.push(other);
    window.state.open_plugin = Some("other".to_string());
    assert!(has(&window.texts(Vec::new()), "Stay on top"));
    assert!(window.state.plugin_search.query.is_empty());
}

#[test]
fn a_plugin_that_stepped_back_says_so_over_the_page_while_searching_too() {
    let mut plugin = deck();
    plugin.enabled = false;
    plugin.stepped_back = true;
    plugin.status = Some("Fleet runs the chat list now.".to_string());
    let mut window = Window::on(plugin);
    let count = |texts: &[String]| {
        texts
            .iter()
            .filter(|text| *text == "Fleet runs the chat list now.")
            .count()
    };
    assert_eq!(count(&window.texts(Vec::new())), 1);
    window.state.plugin_search.query = "model".to_string();
    assert_eq!(count(&window.texts(Vec::new())), 1);
}

#[test]
fn a_hotkey_without_keys_is_not_called_registered() {
    let mut window = Window::on(deck());
    let texts = window.texts(Vec::new());
    let registered = texts.iter().filter(|text| *text == "registered").count();
    assert_eq!(registered, 1, "only Open Fleet has keys: {texts:?}");
}
