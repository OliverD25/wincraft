//! `wincraft <noun> <verb>`: the command line of the agent door. It never
//! starts a second WinCraft: `describe` and `help` read this exe's own
//! registry, and everything else is one request to the running WinCraft
//! (`agent_door::client`). JSON when stdout is not a terminal or with
//! `--json`; short plain text in a terminal.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{IsTerminal, Write};

use serde_json::{json, Value};

use crate::core::agent_coverage;
use crate::core::agent_describe as describe;
use crate::core::agent_door::{self, client, Exit, Request, Verdict};
use crate::core::app::app;
use crate::core::hotkeys;
use crate::core::other_app;
use crate::core::path_command::{self, PathAction};
use crate::core::quick_pins::link;
use crate::plugins::fleet::favorites::cli::{self as favorites, Verb as FavoritesVerb};
use crate::plugins::fleet::group_order::cli as move_cli;
use crate::plugins::fleet::icons::cli::{self as deck_icons, Kind as IconKind};
use crate::plugins::fleet::roadmap::cli as project_roadmap;
use crate::plugins::fleet::tasks::cli::Verb as TasksVerb;
use crate::plugins::fleet::tasks::cli_files as task_files;
use crate::plugins::fleet::tasks::cli_steps as task_steps;
use crate::plugins::fleet::tasks::order::Order;
use crate::plugins::fleet::tasks::sort::Sort;
use crate::plugins::fleet::tasks::walks::Say;
use crate::plugins::fleet::{fold_cli, subs_cli};

/// The first words that make the arguments an agent command.
const NOUNS: [&str; 24] = [
    "describe",
    "cmd",
    "coverage",
    "setting",
    "hotkey",
    "plugin",
    "path",
    "tasks",
    "favorites",
    "pins",
    "bookmarks",
    "layout",
    "chats",
    "inbox",
    "waits",
    "usage",
    "servers",
    "news",
    "roadmap",
    "groups",
    "tabs",
    "help",
    "--help",
    "-h",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Cli {
    Help(Option<String>),
    Describe {
        name: Option<String>,
        goal: Option<String>,
    },
    /// Done in this process: which actions have a command.
    Coverage {
        missing: bool,
    },
    Door(Request),
    /// Done in this process: it changes only the user's own PATH.
    Path {
        action: PathAction,
        dry_run: bool,
        actor: String,
    },
    /// Done in this process: `list` only reads the projects' task lists;
    /// `hide` and `show` send the new settings to the running WinCraft.
    Tasks {
        verb: TasksVerb,
        project: Option<String>,
        /// `tasks list --sort`: None takes the saved setting.
        sort: Option<Sort>,
        /// `tasks list --order`, in the same way.
        order: Option<Order>,
        number: Option<u32>,
        dry_run: bool,
        actor: String,
    },
    /// `tasks steps|tick`, done in this process: `steps` only reads;
    /// `tick` changes the task file and Fleet's memory of the task.
    TaskSteps {
        ask: task_steps::Ask,
        actor: String,
    },
    /// `tasks apps|open`, done in this process: `apps` only reads; `open`
    /// starts an app of its list with a file that a step names.
    TaskFiles {
        ask: task_files::Ask,
        actor: String,
    },
    /// Done in this process: it reads the project's own files.
    Roadmap {
        project: String,
        stage: Option<String>,
    },
    /// Done in this process: `list` only reads; the changes send the new
    /// order to the running WinCraft as a setting.
    Favorites {
        verb: FavoritesVerb,
        chat: String,
        /// `move`: the new place, from 1.
        to: Option<usize>,
        dry_run: bool,
        actor: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub cli: Cli,
    pub json: bool,
}

/// A command line that is wrong: what is wrong, and what to type instead.
pub type Usage = (String, String);

/// None when the arguments are not an agent command, so WinCraft starts
/// or takes its other flags as before.
pub fn parse(args: &[String]) -> Option<Result<Parsed, Usage>> {
    let first = args.get(1)?;
    if !NOUNS.contains(&first.as_str()) {
        return None;
    }
    Some(parse_words(&args[1..]))
}

fn sort_word(word: &str) -> Result<Sort, Usage> {
    Sort::from_word(word).ok_or_else(|| {
        let words: Vec<&str> = Sort::ALL.iter().map(|sort| sort.word()).collect();
        usage(
            &format!("\"{word}\" is not a sort order"),
            &format!("wincraft tasks list --sort <{}>", words.join("|")),
        )
    })
}

fn order_word(word: &str) -> Result<Order, Usage> {
    Order::from_word(word).ok_or_else(|| {
        let words: Vec<&str> = Order::ALL.iter().map(|order| order.word()).collect();
        usage(
            &format!("\"{word}\" is not an order of tasks"),
            &format!("wincraft tasks list --order <{}>", words.join("|")),
        )
    })
}

fn unknown_command(words: &[String]) -> Usage {
    usage(
        &format!("unknown command \"{}\"", words.join(" ")),
        "wincraft help lists the commands",
    )
}

fn usage(message: &str, hint: &str) -> Usage {
    (message.to_string(), hint.to_string())
}

fn parse_words(args: &[String]) -> Result<Parsed, Usage> {
    let mut json = false;
    let mut dry_run = false;
    let mut help = false;
    let mut missing = false;
    let mut goal = None;
    let mut project = None;
    let mut sort = None;
    let mut order = None;
    let mut say = None;
    let (mut file, mut with) = (None, None);
    let (mut phrase, mut place) = (None, None);
    let mut words: Vec<String> = Vec::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--dry-run" => dry_run = true,
            "--missing" => missing = true,
            "--all" if words == ["hotkey", "reset"] => words.push(arg.clone()),
            "--limit" if reads::takes_limit(&words) => words.push(arg.clone()),
            other if other.starts_with("--limit=") && reads::takes_limit(&words) => {
                let number = other["--limit=".len()..].to_string();
                words.extend(["--limit".to_string(), number]);
            }
            "--help" | "-h" => help = true,
            "--goal" => {
                goal = Some(rest.next().cloned().ok_or_else(|| {
                    usage(
                        "--goal needs words",
                        "wincraft describe --goal \"change a hotkey\"",
                    )
                })?)
            }
            other if other.starts_with("--goal=") => {
                goal = Some(other["--goal=".len()..].to_string())
            }
            "--project" => {
                project = Some(rest.next().cloned().ok_or_else(|| {
                    usage(
                        "--project needs a name",
                        "wincraft tasks list --project wincraft",
                    )
                })?)
            }
            other if other.starts_with("--project=") => {
                project = Some(other["--project=".len()..].to_string())
            }
            "--open" => say = Some(Say::Open),
            "--wrong" => {
                say = Some(Say::Wrong(rest.next().cloned().ok_or_else(|| {
                    usage(
                        "--wrong needs what you saw",
                        "wincraft tasks tick wincraft 107 9 --wrong \"no card shows\"",
                    )
                })?))
            }
            other if other.starts_with("--wrong=") => {
                say = Some(Say::Wrong(other["--wrong=".len()..].to_string()))
            }
            "--file" => {
                file = Some(rest.next().cloned().ok_or_else(|| {
                    usage(
                        "--file needs the file's name in the step",
                        "wincraft tasks apps wincraft 107 2 --file clips/first.mp4",
                    )
                })?)
            }
            other if other.starts_with("--file=") => {
                file = Some(other["--file=".len()..].to_string())
            }
            "--with" => {
                with = Some(rest.next().cloned().ok_or_else(|| {
                    usage(
                        "--with needs an app of the list",
                        "wincraft tasks open wincraft 107 2 --with \"Notepad\"",
                    )
                })?)
            }
            other if other.starts_with("--with=") => {
                with = Some(other["--with=".len()..].to_string())
            }
            "--phrase" | "--place" => {
                let text = rest.next().cloned().ok_or_else(|| {
                    usage(
                        &format!("{arg} needs the new text"),
                        "wincraft bookmarks edit \"my notes\" --place \"D:\\New\"",
                    )
                })?;
                *(if arg == "--phrase" {
                    &mut phrase
                } else {
                    &mut place
                }) = Some(text);
            }
            other if other.starts_with("--phrase=") => {
                phrase = Some(other["--phrase=".len()..].to_string())
            }
            other if other.starts_with("--place=") => {
                place = Some(other["--place=".len()..].to_string())
            }
            "--sort" => {
                sort = Some(sort_word(
                    rest.next().map(String::as_str).unwrap_or_default(),
                )?)
            }
            other if other.starts_with("--sort=") => {
                sort = Some(sort_word(&other["--sort=".len()..])?)
            }
            "--order" => {
                order = Some(order_word(
                    rest.next().map(String::as_str).unwrap_or_default(),
                )?)
            }
            other if other.starts_with("--order=") => {
                order = Some(order_word(&other["--order=".len()..])?)
            }
            other if other.starts_with("--") => {
                return Err(usage(&format!("unknown flag {other}"), "wincraft help"))
            }
            other => words.push(other.to_string()),
        }
    }
    let word = |at: usize| words.get(at).cloned();
    let cli = if help || words.first().map(String::as_str) == Some("help") {
        let topic = words
            .iter()
            .skip(usize::from(
                words.first().map(String::as_str) == Some("help"),
            ))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        Cli::Help((!topic.is_empty()).then_some(topic))
    } else if words == ["coverage"] {
        Cli::Coverage { missing }
    } else {
        door_or_describe(
            &words,
            word,
            dry_run,
            goal,
            project,
            (sort, order),
            (say, file, with, (phrase, place)),
        )?
    };
    Ok(Parsed { cli, json })
}

/// The new phrase and the new place of `bookmarks edit`.
type NewWords = (Option<String>, Option<String>);

fn door_or_describe(
    words: &[String],
    word: impl Fn(usize) -> Option<String>,
    dry_run: bool,
    goal: Option<String>,
    project: Option<String>,
    (sort, order): (Option<Sort>, Option<Order>),
    (say, file, with, new): (Option<Say>, Option<String>, Option<String>, NewWords),
) -> Result<Cli, Usage> {
    let request = |action: &str, target: Option<String>, value: Option<Value>| {
        Cli::Door(Request {
            action: action.to_string(),
            target: target.unwrap_or_default(),
            value,
            dry_run,
            actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
            verdict: None,
            verdicts: Default::default(),
            chat_name: None,
            session: agent_door::own_session(),
        })
    };
    let needs = |what: &str, example: &str| {
        usage(
            &format!("{what} is missing"),
            &format!("for example: {example}"),
        )
    };
    let rest_from = |at: usize| (words.len() > at).then(|| words[at..].join(" "));
    let noun = word(0).unwrap_or_default();
    let verb = word(1).unwrap_or_default();
    if !describe::has_noun(&noun) {
        return Err(unknown_command(words));
    }
    // The examples name something this app has.
    let either = |many: &str, one: &str| app().either(many, one).into_owned();
    Ok(match (noun.as_str(), verb.as_str()) {
        ("describe", _) => Cli::Describe {
            name: rest_from(1),
            goal,
        },
        ("path", "add" | "remove" | "status") => Cli::Path {
            action: match verb.as_str() {
                "add" => PathAction::Add,
                "remove" => PathAction::Remove,
                _ => PathAction::Status,
            },
            dry_run,
            actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
        },
        ("tasks", "list" | "hide" | "show") => {
            let verb = match verb.as_str() {
                "hide" => TasksVerb::Hide,
                "show" => TasksVerb::Show,
                _ => TasksVerb::List,
            };
            let named = word(2);
            if verb != TasksVerb::List && named.is_none() {
                return Err(needs(
                    "the project",
                    &either(
                        "wincraft tasks hide wincraft 12",
                        "wincraft tasks hide my-project 12",
                    ),
                ));
            }
            let number = match word(3) {
                Some(text) => Some(text.parse::<u32>().map_err(|_| {
                    usage(
                        &format!("\"{text}\" is not a task number"),
                        "wincraft tasks hide <project> [<number>]",
                    )
                })?),
                None => None,
            };
            Cli::Tasks {
                verb,
                project: if verb == TasksVerb::List {
                    project
                } else {
                    named
                },
                sort,
                order,
                number,
                dry_run,
                actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
            }
        }
        ("tasks", "steps" | "tick") => Cli::TaskSteps {
            ask: task_steps::words(&words[1..], say, dry_run)?,
            actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
        },
        ("tasks", "apps" | "open") => Cli::TaskFiles {
            ask: task_files::words(&words[1..], (file, with), dry_run)?,
            actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
        },
        ("favorites", "list" | "add" | "remove" | "move") => {
            let (verb, chat, to) = favorites::words(&verb, &words[2..])?;
            Cli::Favorites {
                verb,
                chat,
                to,
                dry_run,
                actor: agent_door::actor_from(std::env::var("CLAUDE_SESSION_ID").ok()),
            }
        }
        ("cmd" | "plugin" | "pins" | "bookmarks" | "layout", "list") => {
            request(&format!("{noun}.list"), None, None)
        }
        ("layout", "save" | "forget" | "desktop") => {
            let (window, value) = layout::words(&verb, &words[2..])?;
            request(&format!("layout.{verb}"), Some(window), value)
        }
        ("pins", "put" | "remove") => {
            let (pin, place) = pins::words(&verb, &words[2..])?;
            request(
                &format!("pins.{verb}"),
                Some(pin),
                place.map(|place| json!(place)),
            )
        }
        ("bookmarks", "add" | "edit" | "remove") => {
            let (phrase, value) = bookmarks::words(&verb, &words[2..], new)?;
            request(&format!("bookmarks.{verb}"), Some(phrase), value)
        }
        ("chats", "icon") | ("groups", "icon") => {
            let kind = if noun == "chats" {
                IconKind::Chat
            } else {
                IconKind::Group
            };
            let (who, emoji) = deck_icons::words(kind, &words[2..])?;
            request(kind.action(), Some(who), Some(json!(emoji)))
        }
        ("chats", "sub") => {
            let (who, wanted) = subs_cli::words(&words[2..])?;
            request("chats.sub", Some(who), Some(json!(wanted)))
        }
        ("chats", "fold" | "unfold") => {
            let (who, side) = fold_cli::words(&words[2..])?;
            request(&format!("chats.{verb}"), Some(who), Some(json!(side)))
        }
        ("chats", "move") => {
            let (who, ask) = move_cli::words(&words[2..])?;
            request("chats.move", Some(who), Some(json!(ask)))
        }
        ("chats" | "inbox" | "news" | "servers" | "waits", "list") | ("usage", "show") => {
            let limit = reads::limit(&words[2..])?;
            request(&format!("{noun}.{verb}"), None, limit)
        }
        ("chats", "show") => {
            let who =
                rest_from(2).ok_or_else(|| needs("the chat", "wincraft chats show local_abc"))?;
            request("chats.show", Some(who), None)
        }
        ("roadmap", "show") => {
            let (project, stage) = reads::roadmap(&words[2..])?;
            Cli::Roadmap { project, stage }
        }
        ("tabs", "list") => request("tabs.list", None, None),
        ("tabs", "open" | "close" | "pin" | "unpin") => request(
            &format!("tabs.{verb}"),
            Some(
                rest_from(2)
                    .ok_or_else(|| needs("the chat", &format!("wincraft tabs {verb} local_abc")))?,
            ),
            None,
        ),
        ("setting", "list") => request("setting.list", word(2), None),
        ("setting", "find") => request(
            "setting.find",
            Some(rest_from(2).ok_or_else(|| {
                needs("the words to look for", "wincraft setting find dark mode")
            })?),
            None,
        ),
        ("cmd", "run") => request(
            "cmd.run",
            Some(word(2).ok_or_else(|| {
                needs(
                    "the command name",
                    &either(
                        "wincraft cmd run bitwarden.sync-vault",
                        "wincraft cmd run fleet.stay-on-top",
                    ),
                )
            })?),
            None,
        ),
        ("setting", "press") => request(
            "setting.press",
            Some(word(2).ok_or_else(|| {
                needs(
                    "the button's name",
                    &either(
                        "wincraft setting press <plugin>.<key>",
                        "wincraft setting press <group>.<key>",
                    ),
                )
            })?),
            None,
        ),
        ("setting", "get") | ("hotkey", "get") => request(
            &format!("{noun}.get"),
            Some(word(2).ok_or_else(|| {
                needs(
                    "the name",
                    &either(
                        "wincraft setting get bitwarden.clear_seconds",
                        "wincraft setting get fleet.cold_after_hours",
                    ),
                )
            })?),
            None,
        ),
        ("setting", "set") | ("hotkey", "set") => {
            let name = word(2).ok_or_else(|| {
                needs(
                    "the name",
                    &either(
                        "wincraft setting set bitwarden.clear_seconds 45",
                        "wincraft setting set fleet.cold_after_hours 24",
                    ),
                )
            })?;
            let value = rest_from(3).ok_or_else(|| {
                needs(
                    "the value",
                    &either(
                        "wincraft hotkey set bitwarden.search Win+Alt+Q",
                        "wincraft hotkey set fleet.open Win+Alt+Q",
                    ),
                )
            })?;
            request(&format!("{noun}.set"), Some(name), Some(json!(value)))
        }
        ("hotkey", "remove" | "reset") => {
            let name = word(2).ok_or_else(|| {
                needs(
                    "the name",
                    &either(
                        &format!("wincraft hotkey {verb} bitwarden.search"),
                        &format!("wincraft hotkey {verb} fleet.open"),
                    ),
                )
            })?;
            request(&format!("hotkey.{verb}"), Some(name), None)
        }
        ("setting", "reset") => request(
            "setting.reset",
            Some(word(2).ok_or_else(|| {
                needs(
                    "the page",
                    &either(
                        "wincraft setting reset layout_keeper",
                        "wincraft setting reset fleet",
                    ),
                )
            })?),
            None,
        ),
        ("plugin", "on") | ("plugin", "off") => request(
            &format!("plugin.{verb}"),
            Some(
                word(2)
                    .ok_or_else(|| needs("the plugin id", "wincraft plugin off quick_actions"))?,
            ),
            None,
        ),
        _ => return Err(unknown_command(words)),
    })
}

/// Runs an agent command and returns its exit code; None when the
/// arguments are not one.
pub fn run(args: &[String]) -> Option<i32> {
    let parsed = parse(args)?;
    crate::core::console::for_output();
    let as_json = args.iter().any(|arg| arg == "--json") || !std::io::stdout().is_terminal();
    let (output, exit) = match parsed {
        Err((message, hint)) => {
            let reply = agent_door::failed("usage", &message, &hint);
            (render(&reply, as_json), Exit::Failed)
        }
        Ok(parsed) => execute(parsed.cli, as_json),
    };
    // Nobody may be reading: a closed pipe must not turn into a panic.
    let _ = writeln!(std::io::stdout(), "{}", output.trim_end());
    Some(exit as i32)
}

fn execute(cli: Cli, as_json: bool) -> (String, Exit) {
    match cli {
        Cli::Help(None) if as_json => answer(&overview(), as_json),
        Cli::Help(None) => (describe::help_text(), Exit::Done),
        Cli::Help(Some(topic)) => match (describe::help_for(&topic), as_json) {
            (Some(text), false) => (text, Exit::Done),
            (Some(_), true) => answer(&describe_one(&topic), true),
            (None, _) => answer(
                &agent_door::failed(
                    "help",
                    &format!("no command \"{topic}\""),
                    "wincraft help lists them",
                ),
                as_json,
            ),
        },
        Cli::Describe {
            goal: Some(goal), ..
        } => answer(&describe_goal(&goal), as_json),
        Cli::Describe {
            name: Some(name), ..
        } => answer(&describe_one(&name), as_json),
        Cli::Describe { .. } => answer(&overview(), as_json),
        Cli::Coverage { missing } => answer(&agent_coverage::run(missing), as_json),
        Cli::Path {
            action,
            dry_run,
            actor,
        } => answer(&path_command::run(action, dry_run, &actor), as_json),
        Cli::Tasks {
            verb: verb @ (TasksVerb::Hide | TasksVerb::Show),
            project,
            number,
            sort: _,
            order: _,
            dry_run,
            actor,
        } => answer(
            &crate::plugins::fleet::tasks::cli::change(
                verb,
                project.as_deref().unwrap_or_default(),
                number,
                dry_run,
                &actor,
            ),
            as_json,
        ),
        Cli::Tasks {
            project,
            sort,
            order,
            ..
        } => {
            let reply = crate::plugins::fleet::tasks::cli::list(project.as_deref(), (sort, order));
            if as_json || reply["ok"] != json!(true) {
                answer(&reply, as_json)
            } else {
                (
                    crate::plugins::fleet::tasks::cli::plain(&reply["data"]),
                    Exit::Done,
                )
            }
        }
        Cli::TaskSteps { ask, actor } => {
            let reply = task_steps::run(&ask, &actor);
            if as_json || reply["ok"] != json!(true) || ask.tick.is_some() {
                answer(&reply, as_json)
            } else {
                (task_steps::plain(&reply["data"]), Exit::Done)
            }
        }
        Cli::TaskFiles { ask, actor } => {
            let reply = task_files::run(&ask, &actor);
            if as_json || reply["ok"] != json!(true) || ask.with.is_some() {
                answer(&reply, as_json)
            } else {
                (task_files::plain(&reply["data"]), Exit::Done)
            }
        }
        Cli::Roadmap { project, stage } => {
            answer(&project_roadmap::show(&project, stage.as_deref()), as_json)
        }
        Cli::Favorites {
            verb: FavoritesVerb::List,
            ..
        } => answer(&favorites::list(), as_json),
        Cli::Favorites {
            verb,
            chat,
            to,
            dry_run,
            actor,
        } => answer(
            &favorites::change(verb, &chat, to, dry_run, &actor),
            as_json,
        ),
        Cli::Door(mut request) => {
            if request.action == "hotkey.set" {
                request.verdict = request
                    .value
                    .as_ref()
                    .and_then(Value::as_str)
                    .and_then(verdict_for);
            }
            if matches!(request.action.as_str(), "hotkey.reset" | "setting.reset") {
                request.verdicts = default_verdicts(&request);
            }
            if request.action == "pins.put" {
                request.chat_name = favorites::name_of(&request.target);
            }
            let mut reply = match link::partner().filter(|_| is_theirs(&request.action)) {
                Some(other) => client::send_to(other_app::host_window(other), &request)
                    .unwrap_or_else(|error| {
                        let hint = "try again in a moment";
                        agent_door::failed(&request.action, &error.message_of(other), hint)
                    }),
                None => client::send(&request).unwrap_or_else(|error| {
                    agent_door::failed(&request.action, &error.message(), error.hint())
                }),
            };
            bookmarks::look(&request.action, &mut reply);
            layout::look(&request.action, &mut reply);
            answer(&reply, as_json)
        }
    }
}

/// Whether the other app does this one: QuickJump and its pins are
/// WinCraft's, also for `fleet pins`.
fn is_theirs(action: &str) -> bool {
    action.starts_with("pins.") && !app().has_plugin("quick_jump")
}

fn answer(reply: &Value, as_json: bool) -> (String, Exit) {
    (render(reply, as_json), agent_door::exit_of(reply))
}

fn overview() -> Value {
    agent_door::ok(
        "describe",
        describe::overview(&crate::plugins::load_active_plugins()),
    )
}

fn describe_one(name: &str) -> Value {
    match describe::details(&crate::plugins::load_active_plugins(), name) {
        Some(details) => agent_door::ok("describe", details),
        None => agent_door::failed(
            "describe",
            &format!("nothing named \"{name}\""),
            "wincraft describe lists the commands; wincraft setting list the settings",
        ),
    }
}

fn describe_goal(goal: &str) -> Value {
    let found = describe::recipes_for(goal);
    if found.is_empty() {
        let names: Vec<&str> = describe::RECIPES
            .iter()
            .map(|recipe| recipe.summary)
            .collect();
        return agent_door::failed(
            "describe",
            &format!("no recipe matches \"{goal}\""),
            &format!("try one of: {}", names.join("; ")),
        );
    }
    let recipes: Vec<Value> = found.into_iter().map(describe::recipe_json).collect();
    agent_door::ok("describe", json!({ "goal": goal, "recipes": recipes }))
}

/// ShortcutManager's verdict on the keys, read here so the host does not
/// wait for the shortcut files to be scanned. None for keys that do not
/// parse: the host answers that.
fn verdict_for(keys: &str) -> Option<Verdict> {
    let hotkey = hotkeys::parse(keys).ok()?;
    let owners = crate::plugins::shortcut_detector::cli_owners();
    let (status, owner, text) = crate::plugins::shortcut_detector::cli_check(&owners, hotkey);
    Some(Verdict {
        status,
        owner,
        text,
    })
}

/// The verdict on each default that this reset gives back. A dry run first
/// says which they are; when it fails, the real request says why.
fn default_verdicts(request: &Request) -> BTreeMap<String, Verdict> {
    let mut plan = request.clone();
    plan.dry_run = true;
    let reply = client::send(&plan).unwrap_or(Value::Null);
    let changes = reply["changes"].as_array().into_iter().flatten();
    let keys: BTreeSet<&str> = changes
        .filter(|change| change["entity"] == "hotkey")
        .filter_map(|change| change["to"].as_str())
        .collect();
    let checked = keys.into_iter().filter_map(|keys| {
        let verdict = verdict_for(keys)?;
        Some((keys.to_string(), verdict))
    });
    checked.collect()
}

/// The reply as JSON, or as a few plain lines for a person.
pub fn render(reply: &Value, as_json: bool) -> String {
    if as_json {
        return serde_json::to_string(reply).unwrap_or_default();
    }
    if reply["ok"].as_bool() != Some(true) {
        let error = &reply["error"];
        let mut text = format!(
            "{}\nHint: {}",
            error["message"].as_str().unwrap_or("failed"),
            error["hint"].as_str().unwrap_or_default()
        );
        if let Some(changes) = reply["changes"].as_array().filter(|list| !list.is_empty()) {
            text.push_str(&changes_text(changes));
        }
        return text;
    }
    let data = &reply["data"];
    if data.is_null() {
        let changes = reply["changes"].as_array().cloned().unwrap_or_default();
        if changes.is_empty() {
            return "Nothing to change: it is set like that already.".to_string();
        }
        let head = if reply["dry_run"] == json!(true) {
            "Dry run, nothing changed. It would set:"
        } else {
            "Done:"
        };
        let mut text = format!("{head}{}", changes_text(&changes));
        if let Some(id) = reply["audit_id"].as_str() {
            text.push_str(&format!("\nAudit: {id}"));
        }
        if let Some(note) = reply["note"].as_str() {
            text.push_str(&format!("\nNote: {note}"));
        }
        return text;
    }
    plain_data(data)
}

fn changes_text(changes: &[Value]) -> String {
    changes
        .iter()
        .map(|change| {
            format!(
                "\n  {} {}: {} -> {}",
                change["id"].as_str().unwrap_or_default(),
                change["field"].as_str().unwrap_or_default(),
                change["from"],
                change["to"]
            )
        })
        .collect()
}

fn plain_data(data: &Value) -> String {
    let line = |item: &Value| {
        [
            "id", "name", "title", "app", "desktop", "open", "phrase", "place", "found", "usage",
            "label", "summary", "risk", "value", "keys", "on",
        ]
        .iter()
        .filter_map(|key| match &item[*key] {
            Value::Null => None,
            Value::String(text) => Some(text.clone()),
            other => Some(format!("{key}: {other}")),
        })
        .collect::<Vec<_>>()
        .join("  ")
    };
    if let Some(text) = agent_coverage::text(data) {
        return text;
    }
    let mut text = String::new();
    if let Some(about) = data["about"].as_str() {
        text.push_str(about);
        text.push('\n');
    }
    for key in [
        "cli",
        "commands",
        "plugins",
        "settings",
        "hotkeys",
        "recipes",
        "bookmarks",
        "windows",
    ] {
        for item in data[key].as_array().into_iter().flatten() {
            text.push_str(&format!("  {}\n", line(item)));
        }
    }
    for group in data["groups"].as_array().into_iter().flatten() {
        text.push_str(&format!("{}\n", group["name"].as_str().unwrap_or_default()));
        for item in group["commands"].as_array().into_iter().flatten() {
            text.push_str(&format!("  {}\n", line(item)));
        }
    }
    if text.is_empty() {
        return serde_json::to_string_pretty(data).unwrap_or_default();
    }
    text
}

mod bookmarks;
mod layout;
mod pins;
mod reads;
#[cfg(test)]
mod tests;
