use super::*;

fn args(words: &[&str]) -> Vec<String> {
    std::iter::once("wincraft.exe")
        .chain(words.iter().copied())
        .map(str::to_string)
        .collect()
}

fn door(words: &[&str]) -> Request {
    match parse(&args(words)).unwrap().unwrap().cli {
        Cli::Door(request) => request,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_old_flags_and_no_arguments_are_not_agent_commands() {
    for words in [
        &[][..],
        &["--quit"],
        &["--hotkey-verdict=Win+Alt+X"],
        &["--waiting", "x"],
        &["--open-palette"],
    ] {
        assert!(parse(&args(words)).is_none(), "{words:?}");
    }
}

#[test]
fn each_noun_and_verb_becomes_its_request() {
    let set = door(&[
        "setting",
        "set",
        "bitwarden.lock_after",
        "After",
        "a",
        "week",
        "--dry-run",
    ]);
    assert_eq!(set.action, "setting.set");
    assert_eq!(set.target, "bitwarden.lock_after");
    assert_eq!(set.value, Some(json!("After a week")));
    assert!(set.dry_run);
    assert!(set.actor.starts_with("agent"));
    let hotkey = door(&["hotkey", "set", "bitwarden.search", "Win+Alt+Q"]);
    assert_eq!(
        (hotkey.action.as_str(), hotkey.value),
        ("hotkey.set", Some(json!("Win+Alt+Q")))
    );
    assert_eq!(
        door(&["cmd", "run", "bitwarden.sync-vault"]).action,
        "cmd.run"
    );
    assert_eq!(door(&["cmd", "list", "--json"]).action, "cmd.list");
    assert_eq!(door(&["plugin", "off", "quick_jump"]).target, "quick_jump");
    assert_eq!(door(&["setting", "list"]).target, "");
    assert_eq!(door(&["setting", "list", "wincraft"]).target, "wincraft");
    assert_eq!(door(&["hotkey", "get", "bitwarden"]).action, "hotkey.get");
}

#[test]
fn help_and_describe_are_answered_here() {
    let cli = |words: &[&str]| parse(&args(words)).unwrap().unwrap().cli;
    assert_eq!(cli(&["help"]), Cli::Help(None));
    assert_eq!(cli(&["--help"]), Cli::Help(None));
    assert_eq!(
        cli(&["help", "setting", "set"]),
        Cli::Help(Some("setting set".into()))
    );
    assert_eq!(
        cli(&["hotkey", "set", "--help"]),
        Cli::Help(Some("hotkey set".into()))
    );
    assert_eq!(
        cli(&["describe", "--goal", "change a hotkey"]),
        Cli::Describe {
            name: None,
            goal: Some("change a hotkey".into())
        }
    );
    assert_eq!(
        cli(&["describe", "bitwarden.search"]),
        Cli::Describe {
            name: Some("bitwarden.search".into()),
            goal: None
        }
    );
    assert!(parse(&args(&["describe", "--json"])).unwrap().unwrap().json);
}

#[test]
fn a_wrong_command_line_says_what_to_type() {
    for words in [
        &["cmd", "run"][..],
        &["setting", "set", "bitwarden.clear_seconds"],
        &["plugin", "explode", "x"],
        &["cmd", "list", "--force"],
        &["describe", "--goal"],
    ] {
        let (message, hint) = parse(&args(words)).unwrap().unwrap_err();
        assert!(!message.is_empty() && !hint.is_empty(), "{words:?}");
    }
}

#[test]
fn plain_text_shows_errors_with_hints_and_changes_by_name() {
    let refused = agent_door::refused("cmd.run", agent_door::HIGH_RISK, "ask the user");
    assert_eq!(
        render(&refused, false),
        format!("{}\nHint: ask the user", agent_door::HIGH_RISK)
    );
    let change = agent_door::Change::new(
        "setting",
        "bitwarden.clear_seconds",
        "value",
        json!(30),
        json!(45),
    );
    let dry = agent_door::changed("setting.set", true, &[change], None);
    assert_eq!(
        render(&dry, false),
        "Dry run, nothing changed. It would set:\n  bitwarden.clear_seconds value: 30 -> 45"
    );
    let same = agent_door::changed("setting.set", false, &[], None);
    assert!(render(&same, false).starts_with("Nothing to change"));
    let json_text = render(&dry, true);
    assert_eq!(serde_json::from_str::<Value>(&json_text).unwrap(), dry);
    let list = agent_door::ok(
        "plugin.list",
        json!({"plugins": [{"id": "bitwarden", "name": "Bitwarden", "on": true}]}),
    );
    assert_eq!(render(&list, false), "  bitwarden  Bitwarden  on: true\n");
}

#[test]
fn path_commands_run_in_this_process_and_take_a_dry_run() {
    let parsed = |words: &[&str]| parse(&args(words)).unwrap().unwrap().cli;
    for (word, want) in [
        ("add", PathAction::Add),
        ("remove", PathAction::Remove),
        ("status", PathAction::Status),
    ] {
        match parsed(&["path", word, "--dry-run"]) {
            Cli::Path {
                action, dry_run, ..
            } => {
                assert_eq!(action, want);
                assert!(dry_run);
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(parse(&args(&["path", "sideways"])).unwrap().is_err());
}

#[test]
fn tasks_hide_and_show_take_a_project_and_an_optional_number() {
    let parsed = |words: &[&str]| parse(&args(words)).unwrap();
    let Ok(Parsed {
        cli:
            Cli::Tasks {
                verb,
                project,
                number,
                dry_run,
                ..
            },
        ..
    }) = parsed(&["tasks", "hide", "wincraft", "12", "--dry-run"])
    else {
        panic!("not a tasks command");
    };
    assert_eq!(verb, TasksVerb::Hide);
    assert_eq!(project.as_deref(), Some("wincraft"));
    assert_eq!((number, dry_run), (Some(12), true));
    let Ok(Parsed {
        cli: Cli::Tasks { verb, number, .. },
        ..
    }) = parsed(&["tasks", "show", "E:\\code\\x"])
    else {
        panic!("not a tasks command");
    };
    assert_eq!((verb, number), (TasksVerb::Show, None));
    assert!(parsed(&["tasks", "hide"]).is_err(), "a project is needed");
    assert!(
        parsed(&["tasks", "hide", "x", "two"]).is_err(),
        "a number is needed"
    );
}

#[test]
fn tasks_tick_takes_a_step_and_what_is_said_about_it() {
    let ask = |words: &[&str]| match parse(&args(words)).unwrap().map(|parsed| parsed.cli) {
        Ok(Cli::TaskSteps { ask, .. }) => Ok(ask),
        Ok(other) => panic!("{other:?}"),
        Err((message, _)) => Err(message),
    };
    let steps = ask(&["tasks", "steps", "wincraft", "107"]).unwrap();
    assert_eq!((steps.project.as_str(), steps.number), ("wincraft", 107));
    assert_eq!(steps.tick, None);
    let tick = ask(&["tasks", "tick", "x", "107", "Part", "B", "1", "--dry-run"]).unwrap();
    assert_eq!(tick.tick, Some(("Part B 1".to_string(), Say::Done)));
    assert!(tick.dry_run);
    let tick = ask(&["tasks", "tick", "x", "1", "9", "--wrong", "no card"]).unwrap();
    assert_eq!(tick.tick, Some(("9".into(), Say::Wrong("no card".into()))));
    let tick = ask(&["tasks", "tick", "x", "1", "9", "--open"]).unwrap();
    assert_eq!(tick.tick, Some(("9".into(), Say::Open)));
    for wrong in [
        &["tasks", "steps"][..],
        &["tasks", "steps", "x"],
        &["tasks", "steps", "x", "two"],
        &["tasks", "tick", "x", "1"],
        &["tasks", "tick", "x", "1", "9", "--wrong"],
    ] {
        assert!(ask(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn tasks_open_takes_a_step_a_file_and_an_app() {
    let ask = |words: &[&str]| match parse(&args(words)).unwrap().map(|parsed| parsed.cli) {
        Ok(Cli::TaskFiles { ask, .. }) => Ok(ask),
        Ok(other) => panic!("{other:?}"),
        Err((message, _)) => Err(message),
    };
    let apps = ask(&["tasks", "apps", "x", "107", "Part", "B", "1"]).unwrap();
    assert_eq!((apps.number, apps.step.as_str()), (107, "Part B 1"));
    assert_eq!((apps.file, apps.with), (None, None));
    let open = ask(&[
        "tasks",
        "open",
        "x",
        "1",
        "2",
        "--file=a.mp4",
        "--with",
        "Film Cutter",
        "--dry-run",
    ])
    .unwrap();
    assert_eq!(open.with.as_deref(), Some("Film Cutter"));
    assert_eq!(open.file.as_deref(), Some("a.mp4"));
    assert!(open.dry_run);
    for wrong in [
        &["tasks", "open", "x", "1", "2"][..],
        &["tasks", "open", "x", "1", "2", "--with"],
        &["tasks", "open", "x", "1", "--with", "a"],
        &["tasks", "apps", "x", "two", "1"],
        &["tasks", "apps", "x"],
    ] {
        assert!(ask(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn tasks_list_takes_a_sort_word() {
    let sort_of = |words: &[&str]| match parse(&args(words)).unwrap().unwrap().cli {
        Cli::Tasks { sort, .. } => sort,
        other => panic!("{other:?}"),
    };
    assert_eq!(sort_of(&["tasks", "list"]), None);
    assert_eq!(
        sort_of(&["tasks", "list", "--sort", "ready"]),
        Some(Sort::MostReady)
    );
    assert_eq!(
        sort_of(&["tasks", "list", "--sort=oldest"]),
        Some(Sort::OldestTask)
    );
    assert!(parse(&args(&["tasks", "list", "--sort", "newest"]))
        .unwrap()
        .is_err());
    assert!(parse(&args(&["tasks", "list", "--sort"])).unwrap().is_err());
}

#[test]
fn tasks_list_takes_an_order_of_tasks() {
    use crate::plugins::fleet::tasks::order::Order;
    let order_of = |words: &[&str]| match parse(&args(words)).unwrap().unwrap().cli {
        Cli::Tasks { order, .. } => order,
        other => panic!("{other:?}"),
    };
    assert_eq!(order_of(&["tasks", "list"]), None);
    let newest = ["tasks", "list", "--order", "newest", "--sort", "name"];
    assert_eq!(order_of(&newest), Some(Order::Newest));
    assert_eq!(
        order_of(&["tasks", "list", "--order=oldest"]),
        Some(Order::Oldest)
    );
    assert!(parse(&args(&["tasks", "list", "--order", "name"]))
        .unwrap()
        .is_err());
}

#[test]
fn setting_find_sends_all_the_words_and_needs_at_least_one() {
    let request = door(&["setting", "find", "dark", "mode", "--json"]);
    assert_eq!(request.action, "setting.find");
    assert_eq!(request.target, "dark mode");
    assert!(parse(&args(&["setting", "find"])).unwrap().is_err());
}

#[test]
fn fleet_does_not_know_the_words_of_what_it_does_not_have() {
    use crate::core::app::tests::as_app;
    as_app(&crate::FLEET, || {
        for words in [&["plugin", "list"][..], &["pins", "list"][..]] {
            let answer = parse(&args(words)).unwrap();
            let Err(refused) = answer else {
                panic!("{words:?} is known");
            };
            assert!(refused.0.contains("unknown command"));
        }
        assert!(parse(&args(&["setting", "list"])).unwrap().is_ok());
        let missing = parse(&args(&["setting", "get"])).unwrap().err().unwrap();
        assert!(missing.1.contains("fleet"), "{}", missing.1);
    });
}

#[test]
fn the_reads_of_the_chat_list_take_a_limit_where_a_list_is_long() {
    let all = door(&["chats", "list"]);
    assert_eq!((all.action.as_str(), all.value), ("chats.list", None));
    for words in [
        &["news", "list", "--limit", "5"][..],
        &["news", "list", "--limit=5"],
    ] {
        let request = door(words);
        assert_eq!(
            (request.action.as_str(), request.value),
            ("news.list", Some(json!(5)))
        );
    }
    assert_eq!(door(&["chats", "show", "My", "chat"]).target, "My chat");
    assert_eq!(door(&["usage", "show"]).action, "usage.show");
    for wrong in [
        &["chats", "list", "--limit"][..],
        &["chats", "list", "--limit", "0"],
        &["waits", "list", "--limit", "5"],
        &["servers", "list", "home9"],
        &["chats", "show"],
        &["roadmap", "show"],
    ] {
        assert!(parse(&args(wrong)).unwrap().is_err(), "{wrong:?}");
    }
    let stage = parse(&args(&["roadmap", "show", "my project", "A3"])).unwrap();
    assert_eq!(
        stage.unwrap().cli,
        Cli::Roadmap {
            project: "my project".into(),
            stage: Some("A3".into())
        }
    );
}
