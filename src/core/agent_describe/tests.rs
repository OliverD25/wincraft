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
    assert!(text.len() < 10_000, "{} characters", text.len());
}

/// The overview joins the commands of a noun, so each one must still be in
/// a line of its noun and its risk.
#[test]
fn every_verb_is_in_the_short_lines_of_the_overview() {
    let lines = cli_lines();
    let line = |start: &str, risk: &str| {
        lines
            .iter()
            .find(|line| line["usage"].as_str().unwrap().starts_with(start) && line["risk"] == risk)
            .unwrap_or_else(|| panic!("no line \"{start}\" with risk {risk}"))["usage"]
            .as_str()
            .unwrap()
            .to_string()
    };
    for verb in verbs() {
        let (noun, name) = verb.name.split_once('.').unwrap_or((verb.name, ""));
        let line = line(&format!("wincraft {noun}"), verb.risk.word());
        assert!(
            name.is_empty() || line.split([' ', '|']).any(|word| word == name),
            "{}: {line}",
            verb.name
        );
        assert_eq!(details(&[], verb.name).unwrap()["usage"], verb.usage);
    }
    assert_eq!(
        line("wincraft hotkey", "medium"),
        "wincraft hotkey set <plugin>.<action> <keys> | remove <plugin>.<action> | reset <plugin>.<action>|--all"
    );
    assert_eq!(
        line("wincraft plugin", "medium"),
        "wincraft plugin on|off <id>"
    );
    assert!(line("wincraft describe", "low").contains("[<name>] [--goal"));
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
    assert_eq!(names("add a bookmark"), ["add-bookmark"]);
    assert!(names("bake bread").is_empty());
    let recipe = recipe_json(recipes_for("change a setting")[0]);
    assert_eq!(
        recipe["steps"][1]["run"],
        "setting set <plugin>.<key> <value> --dry-run"
    );
    assert!(RECIPES.len() >= 4 && RECIPES.len() <= 8);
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

/// Fleet has no palette, no plugins to switch and no QuickJump `pins`, so its
/// map never sends an agent to one. The tabs it can pin are its own.
#[test]
fn fleets_map_and_help_list_only_what_fleet_has() {
    use crate::core::app::tests::as_app;
    let wrong = |text: &str| {
        let low = text.to_lowercase();
        [
            "wincraft",
            "plugin",
            "palette",
            "pins",
            "quick access",
            "bookmark",
        ]
        .into_iter()
        .find(|word| low.contains(word))
    };
    as_app(&crate::FLEET, || {
        let plugins = load_active_plugins();
        let mut texts = vec![help_text(), overview(&plugins).to_string()];
        for verb in verbs() {
            texts.push(help_for(verb.name).unwrap());
            texts.push(details(&plugins, verb.name).unwrap().to_string());
        }
        texts.extend(recipes().map(|recipe| recipe_json(recipe).to_string()));
        for text in &texts {
            assert_eq!(wrong(text), None, "{text}");
        }
        assert!(texts[0].contains("fleet setting set"));
        assert!(help_for("plugin.on").is_none());
        assert!(details(&plugins, "pins.set").is_none());
        assert!(texts[1].contains("fleet"));
    });
}
