use super::*;
use crate::core::config::{ThemeChoice, ThemeName};
use crate::core::quick_pins::painted;
use crate::core::traits::FieldKind;
use crate::core::ui_bridge::{FieldInfo, HotkeyInfo, PluginInfo, ShortcutInfo};

fn deck() -> PluginInfo {
    PluginInfo {
        id: "claude_deck".to_string(),
        name: "ClaudeDeck".to_string(),
        enabled: true,
        fields: vec![
            FieldInfo {
                key: "animate".to_string(),
                label: "Animate cards".to_string(),
                help: "Cards slide in and out when they change.".to_string(),
                kind: FieldKind::Toggle,
                value: serde_json::Value::Bool(true),
                group: Some("View".to_string()),
                sketches: &[],
                greyed: false,
            },
            FieldInfo {
                key: "sound".to_string(),
                label: "Play a sound".to_string(),
                help: "When a chat waits for you, with a very long help text that runs \
                       far past the width of any results list so it must be cut short."
                    .to_string(),
                kind: FieldKind::Toggle,
                value: serde_json::Value::Bool(false),
                group: None,
                sketches: &[],
                greyed: false,
            },
        ],
        hotkeys: vec![HotkeyInfo {
            action: "open".to_string(),
            label: "Open ClaudeDeck".to_string(),
            binding: "Win+Alt+C".to_string(),
            default_binding: "Win+Alt+C".to_string(),
            registered: true,
        }],
        ..PluginInfo::default()
    }
}

fn snapshot() -> UiSnapshot {
    UiSnapshot {
        plugins: vec![deck()],
        shortcuts: vec![ShortcutInfo {
            id: "wincraft.open-settings".to_string(),
            command: None,
            group: "WinCraft".to_string(),
            plugin: None,
            category: String::new(),
            icon: None,
            label: "Open settings".to_string(),
            description: String::new(),
            binding: String::new(),
            default_binding: String::new(),
            registered: true,
            one_press: false,
        }],
        ..UiSnapshot::default()
    }
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    theme::apply(&ctx, ThemeName::Classic, ThemeChoice::Dark);
    ctx
}

fn key(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// One frame of the side menu's box and, while it has text, the results.
fn frame(
    ctx: &egui::Context,
    snapshot: &UiSnapshot,
    state: &mut SettingsState,
    events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        nav(ui, snapshot, state, false);
        if state.search.active() {
            results(ui, snapshot, state);
        }
    });
    output.textures_delta.clear();
}

fn typed(ctx: &egui::Context, snapshot: &UiSnapshot, state: &mut SettingsState, text: &str) {
    state.search.query = text.to_string();
    frame(ctx, snapshot, state, Vec::new());
}

#[test]
fn esc_clears_the_box_and_shows_the_page_you_were_on() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState {
        page: Page::About,
        ..SettingsState::default()
    };
    typed(&ctx, &snapshot, &mut state, "sound");
    assert!(state.search.active());
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Escape, Modifiers::NONE)],
    );
    assert!(state.search.query.is_empty());
    assert_eq!(state.page, Page::About);
    assert_eq!(state.open_plugin, None);
}

#[test]
fn enter_opens_the_plugin_page_at_the_field_and_marks_it() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState::default();
    typed(&ctx, &snapshot, &mut state, "sound play");
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(state.page, Page::Plugins);
    assert_eq!(state.open_plugin.as_deref(), Some("claude_deck"));
    assert!(state.search.query.is_empty());
    assert_eq!(row_flash::pointed(&ctx).as_deref(), Some("sound"));
}

#[test]
fn down_then_enter_opens_the_second_result() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState::default();
    typed(&ctx, &snapshot, &mut state, "deck");
    let all = entries(&snapshot);
    let second = settings_index::find(&all, "deck")[1].entry.anchor.clone();
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::ArrowDown, Modifiers::NONE)],
    );
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(row_flash::pointed(&ctx), Some(second));
}

#[test]
fn a_host_row_opens_its_page_and_a_hotkey_opens_the_hotkeys_page() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState::default();
    typed(&ctx, &snapshot, &mut state, "mode");
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(state.page, Page::Themes);
    assert_eq!(row_flash::pointed(&ctx).as_deref(), Some("mode"));

    typed(&ctx, &snapshot, &mut state, "open settings");
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Enter, Modifiers::NONE)],
    );
    assert_eq!(state.page, Page::Shortcuts);
    assert_eq!(state.shortcuts.query, "Open settings");
}

#[test]
fn the_palette_opens_settings_at_a_setting_on_the_next_frame() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState::default();
    state.search.open_later("plugin:claude_deck/animate");
    frame(&ctx, &snapshot, &mut state, Vec::new());
    assert_eq!(state.open_plugin.as_deref(), Some("claude_deck"));
    assert_eq!(row_flash::pointed(&ctx).as_deref(), Some("animate"));
}

#[test]
fn the_opened_field_gets_the_keyboard_and_its_mark_fades_away() {
    let (ctx, snapshot) = (context(), snapshot());
    let bridge = crate::core::ui_bridge::create();
    let mut state = SettingsState::default();
    typed(&ctx, &snapshot, &mut state, "play sound");
    frame(
        &ctx,
        &snapshot,
        &mut state,
        vec![key(Key::Enter, Modifiers::NONE)],
    );
    let mut page = |time: f64| {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            super::super::plugins::show(ui, &snapshot, &mut state, &bridge.to_host);
        });
        output.textures_delta.clear();
    };
    // The mark started at time 0 (the Enter frame had no time).
    page(0.1);
    page(0.2);
    assert!(
        ctx.memory(|memory| memory.focused().is_some()),
        "a control has the keyboard"
    );
    assert!(row_flash::strength(&ctx, "sound").is_some());
    page(row_flash::SHOWN_FOR + 0.1);
    assert!(row_flash::pointed(&ctx).is_none(), "the mark is gone");
    assert!(bridge.host_rx.try_recv().is_err(), "nothing was changed");
}

#[test]
fn ctrl_f_goes_to_the_box_except_on_pages_with_their_own_search() {
    let (ctx, snapshot) = (context(), snapshot());
    let mut state = SettingsState::default();
    let ctrl_f = || vec![key(Key::F, Modifiers::COMMAND)];
    frame(&ctx, &snapshot, &mut state, ctrl_f());
    frame(&ctx, &snapshot, &mut state, Vec::new());
    assert!(ctx.memory(|memory| memory.has_focus(box_id())));

    ctx.memory_mut(|memory| memory.surrender_focus(box_id()));
    state.page = Page::Shortcuts;
    frame(&ctx, &snapshot, &mut state, ctrl_f());
    frame(&ctx, &snapshot, &mut state, Vec::new());
    assert!(!ctx.memory(|memory| memory.has_focus(box_id())));
}

#[test]
fn the_results_list_has_no_text_on_text() {
    let snapshot = snapshot();
    for narrow in [false, true] {
        let width = if narrow { 420.0 } else { 760.0 };
        let mut state = SettingsState::default();
        // Every row, many of them with long names and places; then the one
        // whose help is far too long for the list.
        for query in ["e", "play sound"] {
            state.search.query = query.to_string();
            let size = egui::vec2(width, 3000.0);
            let frames = painted::texts(size, |ui| {
                results(ui, &snapshot, &mut state);
            });
            for texts in frames {
                assert_eq!(painted::overlaps(&texts), Vec::<(String, String)>::new());
                // A long help line is cut to one line inside the list.
                assert_eq!(painted::off_screen(&texts, size), Vec::<String>::new());
                if let Some((_, help)) = texts
                    .iter()
                    .find(|(text, _)| text.starts_with("When a chat"))
                {
                    assert!(help.height() < 20.0, "the help takes one line");
                }
            }
        }
    }
}

#[test]
fn no_match_says_so() {
    let snapshot = snapshot();
    let mut state = SettingsState::default();
    state.search.query = "zzqqxx".to_string();
    let frames = painted::texts(egui::vec2(760.0, 600.0), |ui| {
        results(ui, &snapshot, &mut state);
    });
    assert!(frames[0].iter().any(|(text, _)| text == NO_MATCH));
}
