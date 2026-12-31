//! The **View** submenu of the quick settings menu: what each chat row
//! shows, with the labels and the order of the Settings page's **View**
//! heading. In the full list it opens in a small window of its own beside
//! the menu (`side_menu`, as the chat menu's submenus), to the right or to
//! the left when there is no room, so it never covers the menu and can go
//! past Fleet's edge. The mini mode's menu is a window of its own
//! already, so there the items open below the **View** row. A click or `Enter` changes a setting and
//! saves it; the menu stays open. When the keyboard opens the submenu, its
//! first item takes the keyboard. Its last part is the token mark: on or
//! off, its three styles, and what it counts.

use egui::{Id, Ui};
use serde_json::Value;

use crate::core::ui_bridge::{HostChannel, HostRequest};

use super::header;
use super::keys;
use super::quick::{Pick, Toggle};
use super::side_menu;
use super::subs::view::{self, Side, View};
use super::token_mark::{self, Counts, Style};
use super::{MarkStyle, Settings, ID};

pub const VIEW: &str = "View";
/// The heading over the three ways to draw the status mark.
const MARK: &str = "Status mark";

/// The status mark's choices, with the Settings page's words.
pub const MARKS: [(&str, MarkStyle); 3] = [
    (super::MARK_SHAPES, MarkStyle::Shapes),
    (super::MARK_WORDS, MarkStyle::ShapesAndWords),
    (super::MARK_OFF, MarkStyle::Off),
];

/// The on/off row settings, in the Settings page's order.
pub const TOGGLES: [Toggle; 7] = [
    Toggle {
        label: "A line of text (the question, or what it does)",
        key: super::TEXT_KEY,
        get: |s| s.text,
        set: |s, on| s.text = on,
    },
    Toggle {
        label: "One line for each chat",
        key: super::ONE_LINE_KEY,
        get: |s| s.one_line,
        set: |s, on| s.one_line = on,
    },
    Toggle {
        label: "Time in the status",
        key: super::TIME_KEY,
        get: |s| s.time,
        set: |s, on| s.time = on,
    },
    Toggle {
        label: "Git branch",
        key: super::BRANCH_KEY,
        get: |s| s.branch,
        set: |s, on| s.branch = on,
    },
    Toggle {
        label: "Job count",
        key: super::JOBS_KEY,
        get: |s| s.jobs,
        set: |s, on| s.jobs = on,
    },
    Toggle {
        label: "Model name",
        key: super::MODEL_KEY,
        get: |s| s.model,
        set: |s, on| s.model = on,
    },
    Toggle {
        label: "Quick access numbers",
        key: super::QUICK_NUMBERS_KEY,
        get: |s| s.quick_numbers,
        set: |s, on| s.quick_numbers = on,
    },
];

fn focus_id() -> Id {
    Id::new("fleet-quick-view-focus")
}

/// The **View** row. `below` is the mini mode's open state: Some draws
/// the items under the row instead of in a submenu.
pub fn entry(ui: &mut Ui, settings: &Settings, below: Option<&mut bool>) -> Option<Pick> {
    let (response, picked) = match below {
        Some(open) => {
            let arrow = if *open { "\u{23f7}" } else { "\u{23f5}" };
            let response = ui.add(egui::Button::new(VIEW).right_text(arrow));
            if response.clicked() {
                *open = !*open;
            }
            let picked = if *open {
                ui.indent("fleet-quick-view", |ui| items(ui, settings))
                    .inner
            } else {
                None
            };
            (response, picked)
        }
        None => {
            let (picked, response) = side_menu::show(ui, VIEW, |ui| items(ui, settings));
            (response, picked)
        }
    };
    // `clicked` also counts Enter and Space; a mouse click leaves the
    // keyboard where it is. The Right arrow opens the side window too.
    let right_key = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::ArrowRight));
    if right_key || (response.clicked() && !response.clicked_by(egui::PointerButton::Primary)) {
        ui.ctx().data_mut(|data| data.insert_temp(focus_id(), true));
    }
    picked
}

pub fn items(ui: &mut Ui, settings: &Settings) -> Option<Pick> {
    let focus_first = ui
        .ctx()
        .data_mut(|data| data.remove_temp::<bool>(focus_id()))
        .unwrap_or(false);
    let mut picked = by_key(ui, settings);
    ui.weak(MARK);
    for (at, (label, style)) in MARKS.iter().enumerate() {
        let response = ui.radio(settings.mark == *style, *label);
        if at == 0 && focus_first {
            response.request_focus();
        }
        if response.clicked() {
            picked = Some(Pick::Mark(*style));
        }
    }
    ui.separator();
    for (at, toggle) in TOGGLES.iter().enumerate() {
        if toggle.key == super::QUICK_NUMBERS_KEY && !super::has_quick_numbers() {
            continue;
        }
        let mut on = (toggle.get)(settings);
        // With no line of text a row is one line anyway.
        let enabled = toggle.key != super::ONE_LINE_KEY || settings.text;
        let shown = if toggle.key == super::ONE_LINE_KEY {
            let keys = egui::RichText::new(header::ONE_LINE_KEYS).weak();
            egui::Checkbox::new(&mut on, (toggle.label, egui::Atom::grow(), keys))
        } else {
            egui::Checkbox::new(&mut on, toggle.label)
        };
        if ui.add_enabled(enabled, shown).clicked() {
            picked = Some(Pick::View(at));
        }
    }
    subs_items(ui, settings)
        .or_else(|| token_items(ui, settings))
        .or(picked)
}

/// The three views of the sub-sessions, in the list and at the right.
fn subs_items(ui: &mut Ui, settings: &Settings) -> Option<Pick> {
    let mut picked = None;
    for side in Side::ALL {
        ui.weak(side.label());
        ui.horizontal(|ui| {
            for view in View::ALL {
                let on = side.of(settings) == view;
                if ui.radio(on, view.label()).clicked() {
                    picked = Some(Pick::Subs(side, view));
                }
            }
        });
    }
    ui.separator();
    picked
}

/// **Token mark** with its keys, the three styles under it, a line, and
/// the two counts, and the note on the counts hotkey when it has keys.
fn token_items(ui: &mut Ui, settings: &Settings) -> Option<Pick> {
    let mut picked = None;
    let mut on = settings.token_mark != Style::Off;
    let label = (
        token_mark::LABEL,
        egui::Atom::grow(),
        egui::RichText::new(token_mark::flip_keys()).weak(),
    );
    if ui.add(egui::Checkbox::new(&mut on, label)).clicked() {
        picked = Some(Pick::TokenFlip);
    }
    ui.indent("fleet-token-styles", |ui| {
        for (label, style) in token_mark::STYLES {
            if ui.radio(settings.token_mark == style, label).clicked() {
                picked = Some(Pick::TokenStyle(style));
            }
        }
    });
    ui.separator();
    for (label, counts) in [
        (token_mark::COUNT_TODAY, Counts::Today),
        (token_mark::COUNT_WEEK, Counts::Week),
    ] {
        if ui.radio(settings.token_counts == counts, label).clicked() {
            picked = Some(Pick::TokenCounts(counts));
        }
    }
    if let Some(note) = token_mark::switch_note() {
        ui.weak(note);
    }
    picked
}

/// "One line for each chat" by its keys, while the menu has the keyboard.
pub fn by_key(ui: &Ui, settings: &Settings) -> Option<Pick> {
    // The submenu is also laid out unseen, and what that picks is dropped.
    let pressed = ui.is_visible() && keys::one_line_pressed(ui, settings);
    let at = TOGGLES
        .iter()
        .position(|toggle| toggle.key == super::ONE_LINE_KEY);
    at.filter(|_| pressed).map(Pick::View)
}

/// Ctrl+L in the window. With no line of text it does nothing, as the grey
/// row does.
pub fn flip_one_line(settings: &mut Settings, to_host: &HostChannel) {
    if settings.text {
        settings.one_line = !settings.one_line;
        let on = Value::Bool(settings.one_line);
        save(vec![(super::ONE_LINE_KEY, on)], to_host);
    }
}

/// Changes and saves a View pick. False for a pick of another kind.
pub fn apply(settings: &mut Settings, pick: Pick, to_host: &HostChannel) -> bool {
    let (key, value) = match pick {
        Pick::Mark(style) => {
            settings.mark = style;
            let name = MARKS
                .iter()
                .find(|(_, s)| *s == style)
                .map_or(super::MARK_SHAPES, |(name, _)| *name);
            (super::MARK_KEY, Value::String(name.to_string()))
        }
        Pick::View(at) => {
            let Some(toggle) = TOGGLES.get(at) else {
                return true;
            };
            let on = !(toggle.get)(settings);
            (toggle.set)(settings, on);
            (toggle.key, Value::Bool(on))
        }
        Pick::Subs(side, view) => {
            view::set(settings, (side, view), to_host);
            return true;
        }
        Pick::TokenFlip => return save(token_mark::flip(settings), to_host),
        Pick::TokenStyle(style) => return save(token_mark::set_style(settings, style), to_host),
        Pick::TokenCounts(counts) => {
            return save(token_mark::set_counts(settings, counts), to_host)
        }
        Pick::Flip(_)
        | Pick::Agent(_)
        | Pick::All
        | Pick::Over(_)
        | Pick::Update
        | Pick::FleetApp => return false,
    };
    save(vec![(key, value)], to_host)
}

/// Sends each change to the host, which saves it.
pub fn save(saves: token_mark::Saves, to_host: &HostChannel) -> bool {
    for (key, value) in saves {
        to_host.send(HostRequest::SetSetting {
            plugin: ID.to_string(),
            key: key.to_string(),
            value,
        });
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_items_follow_the_settings_page_in_its_order() {
        use crate::core::traits::WinCraftPlugin;
        let deck = super::super::Fleet::new();
        let fields = deck.settings_fields();
        let view: Vec<&str> = fields
            .iter()
            .filter(|field| deck.settings_group(field.key) == Some(VIEW))
            // "Animate status marks" is on the settings page only.
            .filter(|field| field.key != super::super::motion::KEY)
            .map(|field| field.label)
            .collect();
        let mut menu = vec![MARK];
        menu.extend(TOGGLES.iter().map(|toggle| toggle.label));
        menu.extend(Side::ALL.map(Side::label));
        menu.extend([token_mark::LABEL, token_mark::COUNTS_LABEL]);
        assert_eq!(view, menu);
        for toggle in &TOGGLES {
            let field = fields.iter().find(|field| field.key == toggle.key);
            assert_eq!(field.map(|field| field.label), Some(toggle.label));
        }
    }

    #[test]
    fn each_view_item_changes_its_own_setting_and_saves_it() {
        let bridge = crate::core::ui_bridge::create();
        let (to_host, from_ui) = (&bridge.to_host, &bridge.host_rx);
        for (at, toggle) in TOGGLES.iter().enumerate() {
            let mut settings = Settings::default();
            let before = settings.clone();
            assert!(apply(&mut settings, Pick::View(at), to_host));
            assert_ne!(settings, before, "row {at}");
            assert!(matches!(
                from_ui.try_recv(),
                Ok(HostRequest::SetSetting { key, .. }) if key == toggle.key
            ));
            assert!(apply(&mut settings, Pick::View(at), to_host));
            assert_eq!(settings, before, "row {at} touched another setting");
            let _ = from_ui.try_recv();
        }
        let mut settings = Settings::default();
        assert!(apply(&mut settings, Pick::Mark(MarkStyle::Off), to_host));
        assert_eq!(settings.mark, MarkStyle::Off);
        assert!(matches!(
            from_ui.try_recv(),
            Ok(HostRequest::SetSetting { key, value: Value::String(word), .. })
                if key == "status_mark" && word == "Off"
        ));
        assert!(!apply(&mut settings, Pick::All, to_host));
    }
}
