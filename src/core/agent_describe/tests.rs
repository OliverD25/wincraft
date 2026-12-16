use super::*;
use crate::plugins::load_active_plugins;

#[test]
fn the_overview_lists_every_command_with_its_risk_in_under_2k_tokens() {
    let plugins = load_active_plugins();
    let overview = overview(&plugins);
    let listed: usize = overview["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["commands"].as_array().unwrap().len())
        .sum();
    assert_eq!(listed, registry::commands(&plugins).len());
    for group in overview["groups"].as_array().unwrap() {
        for command in group["commands"].as_array().unwrap() {
            assert!(["low", "medium", "high"].contains(&command["risk"].as_str().unwrap()));
        }
    }
    let text = serde_json::to_string(&overview).unwrap();
    // About four characters a token.
    assert!(text.len() < 9_000, "{} characters", text.len());
}

#[test]
fn details_cover_verbs_commands_settings_and_hotkeys() {
    let plugins = load_active_plugins();
    assert_eq!(details(&plugins, "setting set").unwrap()["dry_run"], true);
    assert_eq!(details(&plugins, "plugin.list").unwrap()["dry_run"], false);
    let quit = details(&plugins, "wincraft.quit").unwrap();
    assert_eq!(quit["risk"], "high");
    assert_eq!(quit["errors"][0]["code"], "refused");
    let setting = details(&plugins, "bitwarden.lock_after").unwrap();
    assert_eq!(setting["kind"]["type"], "choice");
    assert_eq!(
        details(&plugins, "wincraft.theme").unwrap()["kind"]["type"],
        "choice"
    );
    assert_eq!(
        details(&plugins, "bitwarden.search").unwrap()["kind"],
        "hotkey"
    );
    assert!(details(&plugins, "bitwarden.nothing").is_none());
}

#[test]
fn a_goal_finds_its_recipe_by_plain_words() {
    let names = |goal: &str| {
        recipes_for(goal)
            .iter()
            .map(|recipe| recipe.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(names("change a hotkey"), ["change-hotkey"]);
    assert_eq!(names("rebind the Bitwarden shortcut"), ["change-hotkey"]);
    assert_eq!(names("disable a plugin"), ["turn-plugin-on-off"]);
    assert_eq!(names("revert what the agent did"), ["undo-a-change"]);
    assert!(names("bake bread").is_empty());
    let recipe = recipe_json(recipes_for("change a setting")[0]);
    assert_eq!(
        recipe["steps"][1]["run"],
        "setting set <plugin>.<key> <value> --dry-run"
    );
    assert!(RECIPES.len() >= 4 && RECIPES.len() <= 6);
}

#[test]
fn help_names_every_verb_and_the_exit_codes() {
    let text = help_text();
    for verb in &VERBS {
        assert!(text.contains(verb.usage), "{}", verb.name);
    }
    assert!(text.contains("0 done, 1 failed, 2 refused"));
    assert!(help_for("hotkey set").unwrap().contains("--dry-run"));
    assert!(help_for("dance").is_none());
}
