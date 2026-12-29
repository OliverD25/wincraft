//! Quick settings: the gear in the header (or `Ctrl+,`) opens a small menu
//! of Fleet's on/off settings, with the labels of the Settings page,
//! the **View** submenu with what each row shows (`quick_view`), in
//! WinCraft the way to the Fleet app, and "All
//! settings…", which opens Fleet's page in WinCraft's Settings
//! window. A click flips a setting and saves it at once; the menu
//! stays open, so several can be changed. In mini mode the column is too
//! narrow for the menu, so it opens in a small window of its own beside it.

use egui::{pos2, vec2, Id, Pos2, Rect, Ui};
use serde_json::Value;

use crate::core::app::Name;
use crate::core::other_install::{self, Offer};
use crate::core::theme::Tokens;
use crate::core::ui_bridge::{CommandId, HostChannel, HostCommand, HostRequest};
use crate::ui::reveal::Immediate;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOW;

use super::by_agent::{self, Agents};
use super::header::{self, Click};
use super::overlay::Which;
use super::quick_view;
use super::scale::Tips;
use super::window::DeckUi;
use super::{Settings, ID, MINI_KEY, ONLY_OPEN_KEY, STAY_ON_TOP_KEY};

pub const TIP: &str = "Quick settings";
pub const ALL: &str = "All settings\u{2026}";
/// The row that opens the quick jump (`jump`).
pub const FIND: &str = "Find a session (Ctrl+P)";
/// The row that opens the list of all keys (`key_list`).
pub const KEYS: &str = "All keys (F1)";
/// The key that opens the menu, as the docs and the tooltip name it.
pub const KEY: &str = "Ctrl+,";

/// One on/off setting in the menu.
pub struct Toggle {
    pub label: &'static str,
    pub key: &'static str,
    pub(super) get: fn(&Settings) -> bool,
    pub(super) set: fn(&mut Settings, bool),
}

impl Toggle {
    /// The label in the menu. The fold toggle says the cold time: "Fold
    /// chats idle for over 2 days".
    /// Whether this app's menu has the row: the Fleet app always has its
    /// tray icon and asks about the taskbar button, WinCraft's tool asks
    /// whether it lives in the tray instead.
    fn here(&self) -> bool {
        match self.key {
            super::BUTTON_KEY => super::is_the_app(),
            super::LIVE_KEY => !super::is_the_app(),
            _ => true,
        }
    }

    pub fn text(&self, settings: &Settings) -> String {
        if self.key == super::FOLD_COLD_KEY {
            super::cold::fold_label(settings.cold_hours)
        } else {
            self.label.to_string()
        }
    }
}

/// The settings the menu lists, in its order. The row settings follow in
/// the **View** submenu.
pub const TOGGLES: [Toggle; 8] = [
    Toggle {
        label: "Fade when the mouse is away",
        key: super::FADE_KEY,
        get: |s| s.fade,
        set: |s, on| s.fade = on,
    },
    Toggle {
        label: "Only open windows",
        key: ONLY_OPEN_KEY,
        get: |s| s.only_open,
        set: |s, on| s.only_open = on,
    },
    Toggle {
        label: "Stay on top",
        key: STAY_ON_TOP_KEY,
        get: |s| s.stay_on_top,
        set: |s, on| s.stay_on_top = on,
    },
    Toggle {
        label: super::fields::BUTTON_LABEL,
        key: super::BUTTON_KEY,
        get: |s| s.taskbar_button,
        set: |s, on| s.taskbar_button = on,
    },
    Toggle {
        label: super::fields::LIVE_LABEL,
        key: super::LIVE_KEY,
        get: |s| s.tray_home,
        set: |s, on| {
            s.tray_home = on;
            s.taskbar_button = !on;
        },
    },
    Toggle {
        label: "Mini mode",
        key: MINI_KEY,
        get: |s| s.mini,
        set: |s, on| s.mini = on,
    },
    Toggle {
        label: super::fields::FOLD_LABEL,
        key: super::FOLD_COLD_KEY,
        get: |s| s.fold_cold,
        set: |s, on| s.fold_cold = on,
    },
    Toggle {
        label: "Show a count on the tray icon",
        key: super::TRAY_KEY,
        get: |s| s.tray_count,
        set: |s, on| s.tray_count = on,
    },
];
/// The height of a row, smaller than the theme's 32 px.
const ROW: f32 = 24.0;

/// What the user picked in the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Flip(usize),
    /// A row of the View submenu's on/off settings.
    View(usize),
    Mark(super::MarkStyle),
    /// The View submenu's **Token mark** row: on or off.
    TokenFlip,
    TokenStyle(super::token_mark::Style),
    TokenCounts(super::token_mark::Counts),
    All,
    /// "Find a session" or "All keys": a box over the window.
    Over(Which),
    /// "Update to 0.6.0".
    Update,
    /// "Open the Fleet app" or "Install the Fleet app".
    FleetApp,
    /// The filter by agent: a row of `by_agent::Agents::choices`.
    Agent(usize),
}

impl Pick {
    /// The settings leave the menu open, so several can be changed.
    fn ends_the_menu(self) -> bool {
        matches!(
            self,
            Pick::All | Pick::Over(_) | Pick::Update | Pick::FleetApp
        )
    }
}

/// The menu's state in the window.
#[derive(Default)]
pub struct Quick {
    /// The newer version that the header and the menu offer to install.
    pub update: Option<String>,
    /// What WinCraft's menu offers about the Fleet app, read when the menu
    /// opens; None in the Fleet app.
    fleet_app: Option<Offer>,
    /// The gear's place in the header this frame.
    pub gear: Option<Rect>,
    /// The gear was clicked: open or close the menu.
    pub toggle: bool,
    /// The key (or the palette) asked for the menu.
    pub by_key: bool,
    /// The first row takes the keyboard on the next frame.
    focus_first: bool,
    /// Mini mode: the menu's own window is open, and had the keyboard.
    mini_open: bool,
    mini_focused: bool,
    mini_size: Option<egui::Vec2>,
    /// Mini mode: the View items show under their row.
    mini_view: bool,
    /// The menu's own window shows once it has drawn.
    reveal: Immediate,
}

impl Quick {
    /// Whether the menu shows now, in either mode.
    pub fn is_open(&self, ctx: &egui::Context) -> bool {
        self.mini_open || egui::Popup::is_id_open(ctx, popup_id())
    }
}

fn popup_id() -> Id {
    Id::new("fleet-quick-settings")
}

/// The rows. A click flips a setting; the menu stays open. `below` is
/// the mini mode's open state of the View items.
fn rows(
    ui: &mut Ui,
    settings: &Settings,
    agents: &Agents,
    (update, fleet_app, focus_first): (Option<&str>, Option<Offer>, bool),
    below: Option<&mut bool>,
) -> Option<Pick> {
    // The theme's 32 px rows would make the menu too tall for the window.
    ui.spacing_mut().interact_size.y = ROW;
    ui.spacing_mut().item_spacing.y = 2.0;
    // In mini mode only the open View items show what the key changes.
    let mut picked = below
        .is_none()
        .then(|| quick_view::by_key(ui, settings))
        .flatten();
    if let Some(version) = update {
        let button = egui::Button::new(header::update_text(version)).right_text(header::UPDATE_KEY);
        let response = ui.add(button);
        if focus_first {
            response.request_focus();
        }
        if response.clicked() {
            picked = Some(Pick::Update);
        }
        ui.separator();
    }
    for (at, toggle) in TOGGLES.iter().enumerate().filter(|(_, t)| t.here()) {
        let mut on = (toggle.get)(settings);
        let response = ui.checkbox(&mut on, toggle.text(settings));
        if at == 0 && focus_first && update.is_none() {
            response.request_focus();
        }
        if response.clicked() {
            picked = Some(Pick::Flip(at));
        }
    }
    let choices = agents.choices();
    if !choices.is_empty() && !settings.mini {
        ui.separator();
        ui.weak(by_agent::TITLE);
        for (at, (name, on)) in choices.into_iter().enumerate() {
            if ui.radio(on, name).clicked() {
                picked = Some(Pick::Agent(at));
            }
        }
    }
    ui.separator();
    picked = quick_view::entry(ui, settings, below).or(picked);
    if let Some(offer) = fleet_app {
        ui.separator();
        if ui.button(offer.label()).tip(offer.hint(true)).clicked() {
            picked = Some(Pick::FleetApp);
        }
    }
    ui.separator();
    let boxes = [(FIND, Which::Jump), (KEYS, Which::Keys)];
    for (label, which) in boxes.into_iter().filter(|_| !settings.mini) {
        if ui.button(label).clicked() {
            picked = Some(Pick::Over(which));
        }
    }
    if ui.button(ALL).clicked() {
        picked = Some(Pick::All);
    }
    picked
}

/// One frame of the menu. In the full list it hangs under the gear, as
/// the rows' menus do; in mini mode it has a window of its own.
pub fn show(ui: &mut Ui, state: &mut DeckUi, settings: &Settings, tokens: &Tokens) -> Option<Pick> {
    let agents = &state.agents;
    let quick = &mut state.quick;
    if settings.mini {
        egui::Popup::close_id(ui.ctx(), popup_id());
        quick.gear = None;
        if std::mem::take(&mut quick.by_key) {
            quick.mini_open = true;
            quick.mini_focused = false;
            quick.focus_first = true;
            quick.fleet_app = other_install::offer();
        }
        quick.toggle = false;
        return beside(ui.ctx(), quick, (settings, agents), tokens);
    }
    quick.mini_open = false;
    let by_key = std::mem::take(&mut quick.by_key);
    let command = if std::mem::take(&mut quick.toggle) {
        Some(egui::SetOpenCommand::Toggle)
    } else {
        by_key.then_some(egui::SetOpenCommand::Bool(true))
    };
    if by_key {
        quick.focus_first = true;
    }
    if command.is_some() {
        quick.fleet_app = other_install::offer();
    }
    let full = ui.ctx().content_rect();
    let anchor = quick
        .gear
        .unwrap_or_else(|| Rect::from_min_size(full.min + vec2(8.0, 4.0), vec2(1.0, 20.0)));
    let focus_first = std::mem::take(&mut quick.focus_first);
    let (update, fleet_app) = (quick.update.as_deref(), quick.fleet_app);
    let first = (update, fleet_app, focus_first);
    let shown = egui::Popup::new(popup_id(), ui.ctx().clone(), anchor, ui.layer_id())
        .kind(egui::PopupKind::Menu)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .style(egui::containers::menu::menu_style)
        .open_memory(command)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| rows(ui, settings, agents, first, None));
    let picked = shown.and_then(|shown| shown.inner);
    if picked.is_some_and(Pick::ends_the_menu) {
        egui::Popup::close_id(ui.ctx(), popup_id());
    }
    if let Some(Pick::Over(which)) = picked {
        state.over.ask(which);
        ui.ctx().request_repaint();
    }
    picked
}

/// Where the menu's own window goes in mini mode: right of the column, or
/// left of it when the monitor has no room on the right.
pub fn beside_at(column: Rect, size: egui::Vec2, monitor_width: Option<f32>, gap: f32) -> Pos2 {
    let right_room = monitor_width.is_none_or(|width| column.right() + gap + size.x <= width);
    let left = if right_room {
        column.right() + gap
    } else {
        column.left() - gap - size.x
    };
    pos2(left, column.top())
}

static BESIDE_TITLE: Name = Name::new(|app| app.list_words("Fleet quick settings"));

fn beside(
    ctx: &egui::Context,
    quick: &mut Quick,
    (settings, agents): (&Settings, &Agents),
    tokens: &Tokens,
) -> Option<Pick> {
    if !quick.mini_open {
        return None;
    }
    let outer = ctx.input(|i| i.viewport().outer_rect)?;
    let monitor = ctx.input(|i| i.viewport().monitor_size).map(|m| m.x);
    let size = quick.mini_size.unwrap_or(vec2(320.0, 330.0));
    let builder = egui::ViewportBuilder::default()
        .with_title(&*BESIDE_TITLE)
        .with_decorations(false)
        .with_visible(false)
        .with_taskbar(false)
        .with_resizable(false)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(beside_at(outer, size, monitor, 6.0))
        .with_inner_size(size);
    let focus_first = std::mem::take(&mut quick.focus_first);
    let fill = tokens.panel_bg;
    let id = egui::ViewportId::from_hash_of("wincraft-fleet-quick");
    let (picked, close, focused, used) = ctx.show_viewport_immediate(id, builder, |ui, _class| {
        let shown = egui::Frame::menu(ui.style()).fill(fill).show(ui, |ui| {
            ui.set_width(300.0);
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                egui::containers::menu::menu_style(ui.style_mut());
                rows(
                    ui,
                    settings,
                    agents,
                    (quick.update.as_deref(), quick.fleet_app, focus_first),
                    Some(&mut quick.mini_view),
                )
            })
            .inner
        });
        let (esc, focused) = ui
            .ctx()
            .input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
        let used = shown.response.rect.size();
        (shown.inner, esc, focused, used)
    });
    quick.reveal.after_call(ctx, id, &BESIDE_TITLE, SW_SHOW);
    quick.mini_size = Some(used.ceil());
    if focused {
        quick.mini_focused = true;
    }
    let lost = quick.mini_focused && !focused;
    if close || lost || picked.is_some_and(Pick::ends_the_menu) {
        quick.mini_open = false;
    }
    picked
}

/// Carries out a pick: flips the setting in `settings` and saves it, the
/// way the header's switch and pin do. The pin, "Only open windows" and
/// mini mode go through the header's own clicks, so they act the same.
pub fn apply(settings: &mut Settings, pick: Pick, to_host: &HostChannel) -> Option<Click> {
    let toggle = match pick {
        Pick::All => {
            to_host.send(HostRequest::ShowPluginPage(ID.to_string()));
            return None;
        }
        Pick::Update => return Some(Click::Update),
        Pick::FleetApp => {
            to_host.send(HostRequest::RunCommand(CommandId::Host(
                HostCommand::OpenFleet,
            )));
            return None;
        }
        // `show` opens it.
        Pick::Agent(_) | Pick::Over(_) => return None,
        Pick::Flip(at) => TOGGLES.get(at)?,
        Pick::View(_)
        | Pick::Mark(_)
        | Pick::TokenFlip
        | Pick::TokenStyle(_)
        | Pick::TokenCounts(_) => {
            quick_view::apply(settings, pick, to_host);
            return None;
        }
    };
    match toggle.key {
        STAY_ON_TOP_KEY => return Some(Click::Pin),
        ONLY_OPEN_KEY => return Some(Click::OnlyOpen),
        MINI_KEY => return Some(Click::Mini),
        _ => {}
    }
    let on = !(toggle.get)(settings);
    (toggle.set)(settings, on);
    to_host.send(HostRequest::SetSetting {
        plugin: ID.to_string(),
        key: toggle.key.to_string(),
        value: Value::Bool(on),
    });
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::ThemeChoice;
    use crate::plugins::fleet::tests::screen::Screen;

    #[test]
    fn each_row_flips_its_own_setting_and_nothing_else() {
        for (at, toggle) in TOGGLES.iter().enumerate() {
            let mut settings = Settings::default();
            let before = settings.clone();
            let on = !(toggle.get)(&settings);
            (toggle.set)(&mut settings, on);
            assert_eq!((toggle.get)(&settings), on, "row {at}");
            (toggle.set)(&mut settings, !on);
            assert_eq!(settings, before, "row {at} touched another setting");
        }
    }

    #[test]
    fn the_rows_use_the_settings_page_labels() {
        let deck = super::super::Fleet::new();
        use crate::core::traits::WinCraftPlugin;
        let fields = deck.settings_fields();
        for toggle in TOGGLES.iter().filter(|t| t.key != MINI_KEY && t.here()) {
            let field = fields.iter().find(|field| field.key == toggle.key);
            assert_eq!(field.map(|field| field.label), Some(toggle.label));
        }
        assert_eq!(TOGGLES[5].label, super::super::header::MINI_TIP);
    }

    #[test]
    fn each_app_asks_about_the_taskbar_in_its_own_words() {
        let labels = || -> Vec<&str> {
            let here = TOGGLES.iter().filter(|toggle| toggle.here());
            here.map(|toggle| toggle.label).collect()
        };
        let (button, live) = (
            "Show in the taskbar and Alt+Tab",
            "Live in the tray (no taskbar button)",
        );
        let at = |labels: &[&str], label| labels.iter().position(|one| *one == label);
        let tool = labels();
        assert_eq!(at(&tool, live), at(&tool, "Stay on top").map(|at| at + 1));
        assert_eq!(at(&tool, button), None);
        let app = crate::core::app::tests::as_app(&crate::FLEET, labels);
        assert_eq!(at(&app, button), at(&app, "Stay on top").map(|at| at + 1));
        assert_eq!(at(&app, live), None);
    }

    #[test]
    fn the_fold_row_says_the_cold_time() {
        let fold = TOGGLES
            .iter()
            .find(|t| t.key == super::super::FOLD_COLD_KEY);
        let fold = fold.expect("the fold toggle is in the menu");
        let mut settings = Settings::default();
        assert_eq!(fold.text(&settings), "Fold chats idle for over 2 days");
        settings.cold_hours = 36;
        assert_eq!(fold.text(&settings), "Fold chats idle for over 36 h");
        assert_eq!(TOGGLES[0].text(&settings), TOGGLES[0].label);
    }

    #[test]
    fn a_flip_saves_the_setting_and_the_header_ones_go_through_the_header() {
        let bridge = crate::core::ui_bridge::create();
        let (to_host, from_ui) = (&bridge.to_host, &bridge.host_rx);
        let mut settings = Settings::default();
        assert_eq!(apply(&mut settings, Pick::Flip(0), to_host), None);
        assert!(!settings.fade, "fade was on by default and is off now");
        assert!(matches!(
            from_ui.try_recv(),
            Ok(HostRequest::SetSetting { key, value: Value::Bool(false), .. }) if key == "fade_when_away"
        ));
        assert_eq!(
            apply(&mut settings, Pick::Flip(1), to_host),
            Some(Click::OnlyOpen)
        );
        assert_eq!(
            apply(&mut settings, Pick::Flip(2), to_host),
            Some(Click::Pin)
        );
        assert_eq!(
            apply(&mut settings, Pick::Flip(5), to_host),
            Some(Click::Mini)
        );
        assert_eq!(apply(&mut settings, Pick::Flip(4), to_host), None);
        assert!(!settings.tray_home && settings.taskbar_button);
        assert!(matches!(
            from_ui.try_recv(),
            Ok(HostRequest::SetSetting { key, value: Value::Bool(false), .. }) if key == "live_in_tray"
        ));
        assert_eq!(apply(&mut settings, Pick::All, to_host), None);
        assert!(matches!(
            from_ui.try_recv(),
            Ok(HostRequest::ShowPluginPage(id)) if id == "fleet"
        ));
        assert_eq!(apply(&mut settings, Pick::Flip(99), to_host), None);
    }

    #[test]
    fn the_mini_menu_goes_right_of_the_column_or_left_when_there_is_no_room() {
        let column = Rect::from_min_size(pos2(100.0, 50.0), vec2(30.0, 300.0));
        let size = vec2(300.0, 320.0);
        assert_eq!(
            beside_at(column, size, Some(1920.0), 6.0),
            pos2(136.0, 50.0)
        );
        let far = Rect::from_min_size(pos2(1880.0, 50.0), vec2(30.0, 300.0));
        assert_eq!(beside_at(far, size, Some(1920.0), 6.0), pos2(1574.0, 50.0));
    }

    /// The boxes lie over the full window, and mini mode has none.
    #[test]
    fn the_rows_of_the_boxes_are_not_in_mini_modes_menu() {
        for mini in [false, true] {
            let settings = Settings {
                mini,
                ..Settings::default()
            };
            let mut screen = Screen::sized(ThemeChoice::Dark, vec2(400.0, 900.0));
            let painted = screen.settle(&mut |ui: &mut Ui| {
                let below = &mut false;
                let below = mini.then_some(below);
                rows(
                    ui,
                    &settings,
                    &Agents::default(),
                    (None, None, false),
                    below,
                );
            });
            assert!(painted.has(ALL));
            for row in [FIND, KEYS] {
                assert_eq!(painted.has(row), !mini, "{row}");
            }
        }
    }
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_pick: Pick {
        Pick::All | Pick::Over(_) => to::no(to::LOOKS),
        Pick::FleetApp => to::row("commands.high-risk"),
        Pick::Flip(_) | Pick::View(_) => to::At::AnyOf("settings.change"),
        Pick::Mark(_) => to::At::Settings(&["fleet.status_mark"]),
        Pick::TokenFlip | Pick::TokenStyle(_) => to::At::Settings(&["fleet.token_mark"]),
        Pick::TokenCounts(_) => to::At::Settings(&["fleet.token_mark_counts"]),
        Pick::Agent(_) => to::no(to::LOOKS),
        Pick::Update => to::At::Commands(&["wincraft.update"]),
    }
}
