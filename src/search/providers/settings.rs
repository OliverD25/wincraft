//! Settings by name: typing "dark" or "deck sound" lists the matching
//! settings next to the commands, and Enter opens Settings at that row. It
//! searches the same index as the Settings window's search box.

use crate::core::settings_index::{self, Hit, Tier};
use crate::search::{Action, Choice, Context, Glyph, IconRef, Query, ResultItem, SearchProvider};
use crate::ui::fuzzy;

pub const GROUP: &str = "Settings";

pub struct Settings;

impl SearchProvider for Settings {
    fn id(&self) -> &'static str {
        "settings"
    }

    fn name(&self) -> &'static str {
        "Settings"
    }

    fn description(&self) -> &'static str {
        "WinCraft and plugin settings by name"
    }

    fn blended(&self) -> bool {
        true
    }

    fn query(&mut self, query: &Query, context: &Context) -> Vec<ResultItem> {
        if query.text.trim().chars().count() < 2 {
            return Vec::new();
        }
        // No Hotkeys page rows: the commands provider lists those commands,
        // with "Change hotkey…" on them.
        let all = settings_index::build(context.plugins, &[]);
        settings_index::find(&all, &query.text)
            .into_iter()
            .filter(|hit| hit.strong)
            .take(query.limit.max(1))
            .map(|hit| row(&hit))
            .collect()
    }
}

/// Below a command that matches as well: a setting's row only opens a page,
/// and an exact command name must stay first.
fn score(hit: &Hit) -> i32 {
    let below = match hit.tier {
        Tier::Name => 5,
        Tier::Place => 25,
        Tier::Help => 45,
    };
    hit.inner.min(fuzzy::EXACT - 1) - below
}

fn row(hit: &Hit) -> ResultItem {
    let entry = hit.entry;
    let subtitle = if entry.help.is_empty() {
        entry.at.clone()
    } else {
        format!("{} \u{b7} {}", entry.at, entry.help)
    };
    ResultItem {
        group: GROUP.to_string(),
        title: entry.label.clone(),
        subtitle,
        icon: IconRef::Glyph(Glyph::Command),
        score: score(hit),
        enter: Some(Choice {
            label: "Open in Settings".to_string(),
            action: Action::OpenSetting(entry.id()),
        }),
        usage_key: Some(entry.id()),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::traits::FieldKind;
    use crate::core::ui_bridge::{FieldInfo, PluginInfo};

    fn deck() -> PluginInfo {
        PluginInfo {
            id: "claude_deck".to_string(),
            name: "ClaudeDeck".to_string(),
            fields: vec![FieldInfo {
                key: "sound".to_string(),
                label: "Play a sound".to_string(),
                help: "When a chat waits for you.".to_string(),
                kind: FieldKind::Toggle,
                value: serde_json::Value::Null,
                group: None,
                sketches: &[],
                greyed: false,
            }],
            ..PluginInfo::default()
        }
    }

    fn ask(text: &str) -> Vec<ResultItem> {
        let plugins = [deck()];
        let context = Context {
            plugins: &plugins,
            ..crate::search::test_context()
        };
        let query = Query {
            text: text.to_string(),
            prefix: None,
            limit: 8,
        };
        Settings.query(&query, &context)
    }

    #[test]
    fn a_plugin_setting_is_a_palette_row_that_opens_settings_at_it() {
        let rows = ask("play sound");
        let row = rows.iter().find(|row| row.title == "Play a sound").unwrap();
        assert_eq!(row.group, GROUP);
        assert_eq!(
            row.enter.as_ref().unwrap().action,
            Action::OpenSetting("plugin:claude_deck/sound".to_string())
        );
        assert!(row.subtitle.starts_with("ClaudeDeck"));
    }

    #[test]
    fn a_host_setting_is_found_too() {
        let rows = ask("dark");
        assert!(rows.iter().any(|row| row.title == "Mode"), "{rows:?}");
    }

    #[test]
    fn scattered_letters_and_one_letter_find_nothing() {
        assert!(ask("p").is_empty());
        assert!(ask("pas").iter().all(|row| row.title != "Play a sound"));
    }

    #[test]
    fn a_setting_ranks_below_an_exact_command_name() {
        for row in ask("theme") {
            assert!(row.score < fuzzy::EXACT, "{row:?}");
        }
    }
}
