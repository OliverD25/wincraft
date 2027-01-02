//! `wincraft describe` and `wincraft help`: the map an agent reads before
//! it acts. It is made from the registry of the plugins in this exe, so it
//! works without a running WinCraft.

use serde_json::{json, Value};

use crate::core::app::app;
use crate::core::other_app;
use crate::core::quick_pins::link;
use crate::core::registry::{self, CommandEntry, Kind, SettingEntry};
use crate::core::traits::{FieldKind, Risk, WinCraftPlugin};

/// One verb of the command line.
pub struct Verb {
    pub name: &'static str,
    pub usage: &'static str,
    pub summary: &'static str,
    pub risk: Risk,
    pub changes: bool,
}

pub const VERBS: [Verb; 61] = [
    Verb {
        name: "describe",
        usage: "wincraft describe [<name>] [--goal \"<text>\"]",
        summary: "This map; the details of one name; the steps for a goal",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "coverage",
        usage: "wincraft coverage [--missing]",
        summary: "Everything a person can do here, and whether an agent has a command for it, is kept out on purpose, or has none yet; --missing lists only the last, with their place on screen. Only reads; runs in the terminal, WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "cmd.list",
        usage: "wincraft cmd list",
        summary: "Every palette command, its risk, and whether it can run now",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "cmd.run",
        usage: "wincraft cmd run <name> [--dry-run]",
        summary: "Run a palette command; high risk is refused until stage A4",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "setting.list",
        usage: "wincraft setting list [<plugin>]",
        summary: "Settings with their kind and value; wincraft for WinCraft's own",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "setting.get",
        usage: "wincraft setting get <plugin>.<key>",
        summary: "One setting's kind and value",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "setting.find",
        usage: "wincraft setting find <text>",
        summary: "Settings whose name, help, plugin or section match the words, best first, with where they are in Settings",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "setting.set",
        usage: "wincraft setting set <plugin>.<key> <value> [--dry-run]",
        summary: "Change a setting; read back, logged, shown with Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "setting.press",
        usage: "wincraft setting press <plugin>.<key> [--dry-run]",
        summary: "Press a button on a plugin's settings page; buttons that delete, reset or connect are refused",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "setting.reset",
        usage: "wincraft setting reset <plugin> [--dry-run]",
        summary: "Set a page of settings and its hotkeys back to the defaults, as Reset to defaults on that page does; <plugin> is its id. The reply names each change, also of settings the page does not show, and Undo puts all of them back. Refused when it would throw away more than that",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "hotkey.get",
        usage: "wincraft hotkey get <plugin>[.<action>]",
        summary: "A plugin's hotkeys and command shortcuts and their keys; wincraft.palette is the palette's hotkey",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "hotkey.set",
        usage: "wincraft hotkey set <plugin>.<action> <keys> [--dry-run]",
        summary: "Change a hotkey; keys another app or Windows holds are refused",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "hotkey.remove",
        usage: "wincraft hotkey remove <plugin>.<action> [--dry-run]",
        summary: "Take the keys of a hotkey or a command shortcut away; what it does stays",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "hotkey.reset",
        usage: "wincraft hotkey reset <plugin>.<action>|--all [--dry-run]",
        summary: "Give a hotkey its default keys again; --all does it for every one that was changed, with one Undo for all. Refused, with nothing changed, when Windows, another app or a command that keeps its keys holds a default",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "plugin.list",
        usage: "wincraft plugin list",
        summary: "Every plugin and whether it is on",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "plugin.on",
        usage: "wincraft plugin on <id> [--dry-run]",
        summary: "Turn a plugin on",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "path.status",
        usage: "wincraft path status",
        summary: "Whether the WinCraft folder is on your user PATH. Runs in the terminal; WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "path.add",
        usage: "wincraft path add [--dry-run]",
        summary: "Put the WinCraft folder on your user PATH, so new terminals find the wincraft command. Install and update never do this",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "path.remove",
        usage: "wincraft path remove [--dry-run]",
        summary: "Take the WinCraft folder off your user PATH",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "tasks.list",
        usage: "wincraft tasks list [--project <name>] [--sort <latest-chat|ready|changed|oldest|name>] [--order <file|oldest|newest>]",
        summary: "The tasks that wait for you in each project's docs/my-tasks.md, ready and waiting, as Fleet's Tasks tab shows them, in the saved Sort order unless --sort says one, and the tasks of each in the saved order unless --order says one. Only reads; runs in the terminal, WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "tasks.hide",
        usage: "wincraft tasks hide <project> [<number>] [--dry-run]",
        summary: "Hide a project, or one of its tasks, on Fleet's Tasks tab. Only WinCraft remembers it; the project's docs/my-tasks.md is never written. <project> is the name the tab shows or the folder path. Needs the running WinCraft; its notice has Undo",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tasks.show",
        usage: "wincraft tasks show <project> [<number>] [--dry-run]",
        summary: "Bring a hidden or old project, or a hidden task, back on Fleet's Tasks tab. Needs the running WinCraft; its notice has Undo",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tasks.steps",
        usage: "wincraft tasks steps <project> <number>",
        summary: "One task as Fleet's Tasks page shows it: its steps with how each stands (open, done by the user, ticked in the file, looks wrong), the options of a decision, the step the user is on, the counts and the report. Only reads; runs in the terminal, WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "tasks.tick",
        usage: "wincraft tasks tick <project> <number> <step> [--open|--wrong \"<note>\"] [--dry-run]",
        summary: "Tick a step of a task, as a click in Fleet does; --wrong says it looks wrong, --open takes it back. Changes the one box in the project's docs/my-tasks.md (a step with no box is only remembered) and Fleet's memory. <step> is its number, its name from tasks steps (Part B step 1) or how its words begin. Runs in the terminal, WinCraft need not be running; --open undoes it",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tasks.apps",
        usage: "wincraft tasks apps <project> <number> <step> [--file <name>]",
        summary: "The files and folders that a step of a task names, each with its path and the apps of its menu Open with in Fleet: those the user chose there, then the ones Windows offers, at most 6. None for a folder, a program or a script. Only reads; runs in the terminal, WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "tasks.open",
        usage: "wincraft tasks open <project> <number> <step> --with \"<app>\" [--file <name>] [--dry-run]",
        summary: "Open a file that a step names with an app, as the menu Open with in Fleet does. <app> is a name from tasks apps, never a path to a program; --file says which file when the step names more than one. The app starts on the user's screen, so there is no undo. Runs in the terminal, WinCraft need not be running",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "favorites.list",
        usage: "wincraft favorites list",
        summary: "Fleet's favorite chats in order, each with the Quick access digit it holds (the first ten: 1 to 9, then 0). Only reads; runs in the terminal, WinCraft need not be running",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "favorites.add",
        usage: "wincraft favorites add <chat> [--dry-run]",
        summary: "Make a chat a favorite, at the end of Fleet's Favorites group. <chat> is its id (local_...) or its name; a fork or a server chat cannot be one. It takes the next Quick access number, and a pin you gave that number moves after the favorites. Needs the running WinCraft; its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "favorites.remove",
        usage: "wincraft favorites remove <chat> [--dry-run]",
        summary: "Take a chat out of Fleet's favorites: it goes back to its project group, loses its Quick access number, and the favorites below move up one number. Needs the running WinCraft; its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "favorites.move",
        usage: "wincraft favorites move <chat> <number> [--dry-run]",
        summary: "Move a favorite to place <number> (from 1) in Fleet's Favorites group; the Quick access numbers follow the new order. Needs the running WinCraft; its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "pins.list",
        usage: "wincraft pins list",
        summary: "QuickJump's Quick access pins: each taken place (1 to 9, 0, A to Z) with its name, chat id and window handle. Needs QuickJump on",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "pins.put",
        usage: "wincraft pins put <pin> <place> [--dry-run]",
        summary: "Put a pin at a place: 1 to 9, 0, or a letter A to Z. <pin> is a place that holds a pin (3 or C), a chat id (local_...), or an open window's handle (0x1A2B); a place is read first. A window has one place, so it leaves its old one; a letter another pin held unpins that pin; a pin at a taken number moves down. Letters never fill by themselves. QuickJump's notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "pins.remove",
        usage: "wincraft pins remove <place> [--dry-run]",
        summary: "Take the pin at a place away; the other pins keep their places. QuickJump's notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "bookmarks.list",
        usage: "wincraft bookmarks list",
        summary: "The palette's bookmarks: phrase, place, kind (path or address), and for a path whether it was found on disk",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "bookmarks.add",
        usage: "wincraft bookmarks add <phrase> <place> [--dry-run]",
        summary: "Add a bookmark: typing the phrase in the palette opens the place. <place> is a folder, a file (full path) or a web address (https://...); put both in quotes. A phrase that is taken is refused, never overwritten: use bookmarks edit. A path that is not found is saved with a note, as in Settings. The notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "bookmarks.edit",
        usage: "wincraft bookmarks edit <phrase> [--phrase \"<new>\"] [--place \"<new>\"] [--dry-run]",
        summary: "Change a bookmark's phrase, its place or both. The notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "bookmarks.remove",
        usage: "wincraft bookmarks remove <phrase> [--dry-run]",
        summary: "Remove a bookmark; the folder, file or site stays. The notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "layout.list",
        usage: "wincraft layout list",
        summary: "The windows LayoutKeeper has saved, as Settings -> Layout shows them: id, title, app, desktop, monitor, whether each is open now, and since when it is closed; the desktops; when it last saved; and its last 20 log lines, newest first (activity)",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "layout.save",
        usage: "wincraft layout save [--dry-run]",
        summary: "Save the window layout now, as Save now does; no window moves. Undo brings the earlier saved layout back, but only until LayoutKeeper's next own save, every 30 seconds by default. Refused during a restore, and while the layout from before an app restarted is kept",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "layout.forget",
        usage: "wincraft layout forget <window> [--dry-run]",
        summary: "Drop a closed window from the saved layout, so no restore waits for it. <window> is an id of layout list, or a title that only one saved window has. An open window is refused: it would be saved again at once",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "layout.desktop",
        usage: "wincraft layout desktop <window> <desktop> [--dry-run]",
        summary: "Save another desktop for a closed window; it opens there at the next restore. <desktop> is a name or an id of layout list; put both in quotes. An open window is refused, because it would move on screen now",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "chats.list",
        usage: "wincraft chats list",
        summary: "Every chat in Fleet, in the order of its list, then the hidden ones: id, name, project, group, agent, status and since when, waits, tokens, favorite, kept, hidden, in_list, subs_folded, open_window. --limit <n> gives the first n; more says how many are left out; read_seconds_ago says how old it is",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "chats.show",
        usage: "wincraft chats show <chat>",
        summary: "One chat as its page Stats in Fleet shows it: what it says now, model, branch, context, tokens, the open tasks of its project. <chat> is its id or name. Its plan and costs only while it is the picked chat",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "inbox.list",
        usage: "wincraft inbox list",
        summary: "The tab Inbox in Fleet, each chat once: those that ask or need approval, those with new replies, then the handled and older ones; count is the number on the tab. --limit <n> gives the first n. Only the user answers",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "waits.list",
        usage: "wincraft waits list",
        summary: "What waits for the user in Fleet: approvals, questions and replies not opened yet, the most urgent first, and the ones handled lately. Only the user answers",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "usage.show",
        usage: "wincraft usage show",
        summary: "The tokens and the cost of today and of the last 7 days in Fleet: top chats, groups, models, days and hours. Plan limits are not in it",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "servers.list",
        usage: "wincraft servers list",
        summary: "The user's servers in Fleet: load, chats, work from this PC, processes, services and problems, as read last",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "news.list",
        usage: "wincraft news list",
        summary: "The replies of the last day in Fleet, and the last older one of each chat: chat, time, unseen, first words. --limit <n> gives the first n",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "roadmap.show",
        usage: "wincraft roadmap show <project>",
        summary: "The goal, the stages and the work of now from a project's docs/roadmap.md, read now; the app need not run. <project> is its folder's name or path; a stage's id after it gives the points of that stage",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "chats.icon",
        usage: "wincraft chats icon <chat> <emoji> [--dry-run]",
        summary: "Give a chat in Fleet an emoji icon, shown before its name and in mini mode; \"\" removes it. <chat> is its id (local_...) or name. Only Fleet's list changes; its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "chats.sub",
        usage: "wincraft chats sub <chat> <show|hide> [--dry-run]",
        summary: "Say whether a sub-session (a fork, or a chat another chat started) has a line in Fleet's list. Each has one under its chat until it is hidden; show also brings an unlisted chat in. Only Fleet's list changes; its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "chats.fold",
        usage: "wincraft chats fold <chat> <list|right|both> [--dry-run]",
        summary: "Fold the sub-sessions of a chat in Fleet: in the list, at the right, or both. The chat still shows their number. Nothing is hidden or closed; its notice has Undo",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "chats.unfold",
        usage: "wincraft chats unfold <chat> <list|right|both> [--dry-run]",
        summary: "Show the folded sub-sessions of a chat in Fleet again. Its notice has Undo",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "chats.move",
        usage: "wincraft chats move <chat> <group> [<place>] [--dry-run]",
        summary: "Put a chat into one of the user's groups in Fleet, at a place in it: first, last, before <chat> or after <chat>; with none, at the end. The group all takes it out. Names with spaces go in quotes. Only the user's order changes; its notice has Undo",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "groups.icon",
        usage: "wincraft groups icon <group> <emoji> [--dry-run]",
        summary: "Give a group in Fleet an emoji icon; its chats show it faded until they get their own; \"\" removes it. <group> is its id (g1) or name. Its notice has Undo",
        risk: Risk::Medium,
        changes: true,
    },
    Verb {
        name: "tabs.list",
        usage: "wincraft tabs list",
        summary: "Fleet's open tabs, left to right: chat, name, project, page, preview, pinned, picked, used_at; and closed, those closed lately",
        risk: Risk::Low,
        changes: false,
    },
    Verb {
        name: "tabs.open",
        usage: "wincraft tabs open <chat> [--dry-run]",
        summary: "Open a chat in a tab of Fleet that stays. <chat> is its id (local_...) or name. The tab is not picked and the window stays where it is. With 20 open, the one not used for longest closes, never a pinned one",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tabs.close",
        usage: "wincraft tabs close <chat> [--dry-run]",
        summary: "Close the tab of a chat in Fleet; the chat goes on",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tabs.pin",
        usage: "wincraft tabs pin <chat> [--dry-run]",
        summary: "Pin the tab of a chat in Fleet: it stands first and never closes by itself. A chat with no tab gets one",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "tabs.unpin",
        usage: "wincraft tabs unpin <chat> [--dry-run]",
        summary: "Take the pin off a tab in Fleet; the tab stays open",
        risk: Risk::Low,
        changes: true,
    },
    Verb {
        name: "plugin.off",
        usage: "wincraft plugin off <id> [--dry-run]",
        summary: "Turn a plugin off",
        risk: Risk::Medium,
        changes: true,
    },
];

pub struct Recipe {
    pub name: &'static str,
    pub summary: &'static str,
    /// More words a goal may use for it.
    pub words: &'static str,
    pub steps: &'static [(&'static str, &'static str)],
}

pub const RECIPES: [Recipe; 7] = [
    Recipe {
        name: "change-hotkey",
        summary: "Change a hotkey",
        words: "shortcut keys key rebind bind",
        steps: &[
            ("hotkey get <plugin>.<action>", "see the keys now"),
            (
                "hotkey set <plugin>.<action> <keys> --dry-run",
                "see the change; keys another app or Windows holds are refused here",
            ),
            (
                "hotkey set <plugin>.<action> <keys>",
                "set them; WinCraft shows a notice with Undo",
            ),
        ],
    },
    Recipe {
        name: "change-setting",
        summary: "Change a setting",
        words: "option value configure set preference",
        steps: &[
            (
                "setting list <plugin>",
                "find the key, its kind and the allowed values",
            ),
            (
                "setting set <plugin>.<key> <value> --dry-run",
                "see the change",
            ),
            (
                "setting set <plugin>.<key> <value>",
                "set it; read back and logged",
            ),
        ],
    },
    Recipe {
        name: "turn-plugin-on-off",
        summary: "Turn a plugin on or off",
        words: "enable disable switch start stop",
        steps: &[
            ("plugin list", "find the id and whether it is on"),
            ("plugin off <id> --dry-run", "see the change"),
            ("plugin off <id>", "do it; plugin on <id> turns it back on"),
        ],
    },
    Recipe {
        name: "run-command",
        summary: "Run a palette command",
        words: "do action execute palette",
        steps: &[
            (
                "cmd list",
                "find the name, its risk and whether it can run now",
            ),
            ("describe <name>", "read what it does; high risk is refused"),
            ("cmd run <name> --dry-run", "check it would run"),
            ("cmd run <name>", "run it"),
        ],
    },
    Recipe {
        name: "find-what-wincraft-can-do",
        summary: "Find what WinCraft can do",
        words: "help list overview commands explore",
        steps: &[
            ("describe", "groups, commands and their risk"),
            (
                "describe <name>",
                "one command, setting or hotkey in detail",
            ),
            ("setting list", "every setting with its value"),
        ],
    },
    Recipe {
        name: "add-bookmark",
        summary: "Add a bookmark",
        words: "bookmarks phrase opens folder file web address site url link path directory remove edit",
        steps: &[
            ("bookmarks list", "see which phrases are taken"),
            (
                "bookmarks add \"<phrase>\" \"<place>\" --dry-run",
                "see what would be saved, and whether the place is found",
            ),
            (
                "bookmarks add \"<phrase>\" \"<place>\"",
                "save it; the user opens it by typing the phrase in the palette",
            ),
            (
                "bookmarks edit \"<phrase>\" --place \"<new>\"",
                "only when the phrase is taken and should open another place",
            ),
        ],
    },
    Recipe {
        name: "undo-a-change",
        summary: "Undo a change an agent made",
        words: "revert back restore previous mistake",
        steps: &[
            (
                "the user presses Undo on the WinCraft notice",
                "within about 8 seconds of the change",
            ),
            (
                "setting set <name> <from> (or hotkey set, plugin on/off)",
                "else set the \"from\" value of the change back",
            ),
        ],
    },
];

/// The verbs this app has: no plugins to switch in an app that is one
/// plugin, no pins without QuickJump, which holds them: this app's, or the
/// one of the other app while that runs.
pub fn verbs() -> impl Iterator<Item = &'static Verb> {
    VERBS.iter().filter(|verb| has_noun(verb.name))
}

/// Whether this app has the commands that start with this word, given as
/// the word or as a verb's whole name ("plugin.on").
pub fn has_noun(name: &str) -> bool {
    match name.split('.').next() {
        Some("plugin") => app().only_plugin().is_none(),
        Some("pins") => {
            app().has_plugin("quick_jump") || link::partner().is_some_and(other_app::runs)
        }
        Some("bookmarks") => app().has_palette,
        Some("layout") => app().has_plugin("layout_keeper"),
        _ => true,
    }
}

/// The recipes this app has.
fn recipes() -> impl Iterator<Item = &'static Recipe> {
    RECIPES.iter().filter(|recipe| match recipe.name {
        "turn-plugin-on-off" => app().only_plugin().is_none(),
        "add-bookmark" => app().has_palette,
        _ => true,
    })
}

/// A text of this map in the app's own words. The map of an app that is
/// one plugin has "groups" (its own settings, the plugin's) where WinCraft
/// has plugins, and commands without a palette.
fn say(text: &str) -> String {
    let mut text = app().list_words(text);
    if app().only_plugin().is_some() {
        for (from, to) in [
            ("<plugin>", "<group>"),
            ("palette command", "command"),
            ("a plugin's settings page", "a settings page"),
            ("A plugin's hotkeys", "A group's hotkeys"),
            ("name, help, plugin or section", "name, help or section"),
            (" (or hotkey set, plugin on/off)", " (or hotkey set)"),
        ] {
            text = text.replace(from, to);
        }
    }
    if !app().has_palette {
        text = text.replace(
            &format!("; {} is the palette's hotkey", app().key("palette")),
            "",
        );
    }
    if !app().has_plugin("quick_jump") {
        for with_numbers in [
            ", each with the Quick access digit it holds (the first ten: 1 to 9, then 0)",
            ". It takes the next Quick access number, and a pin you gave that number moves after the favorites",
            ", loses its Quick access number, and the favorites below move up one number",
            "; the Quick access numbers follow the new order",
        ] {
            text = text.replace(with_numbers, "");
        }
    }
    text
}

fn all_settings(plugins: &[Box<dyn WinCraftPlugin>]) -> Vec<SettingEntry> {
    let mut all = registry::host_settings();
    all.extend(registry::settings(plugins));
    all
}

/// The verbs in short, one line for the reads of a noun and one for its
/// changes: "hotkey get <a> | set <a> <keys>". Each command alone, with its
/// summary, is in `details`.
fn cli_lines() -> Vec<Value> {
    // Noun, risk, and the verbs that take the same words after them.
    type Line = (String, Risk, Vec<(String, String)>);
    let mut lines: Vec<Line> = Vec::new();
    for verb in verbs() {
        let usage = say(verb.usage).replace(" [--dry-run]", "");
        let mut words = usage.splitn(4, ' ').skip(1);
        let noun = words.next().unwrap_or_default().to_string();
        // `describe [<name>]` has no verb.
        let (name, after) = match (verb.name.contains('.'), words.next(), words.next()) {
            (true, Some(name), after) => (name.to_string(), after.unwrap_or_default().to_string()),
            (_, first, second) => {
                let after: Vec<&str> = first.into_iter().chain(second).collect();
                (String::new(), after.join(" "))
            }
        };
        let known = lines
            .iter_mut()
            .find(|(own, risk, _)| *own == noun && *risk == verb.risk);
        match known {
            Some((_, _, parts)) => match parts.last_mut().filter(|(_, last)| *last == after) {
                Some((names, _)) => names.push_str(&format!("|{name}")),
                None => parts.push((name, after)),
            },
            None => lines.push((noun, verb.risk, vec![(name, after)])),
        }
    }
    lines
        .into_iter()
        .map(|(noun, risk, parts)| {
            let parts: Vec<String> = parts
                .iter()
                .map(|(names, after)| format!("{names} {after}").trim().to_string())
                .collect();
            let usage = format!("{} {noun} {}", app().id, parts.join(" | "));
            json!({"usage": usage, "risk": risk.word()})
        })
        .collect()
}

/// `wincraft describe`: everything, one line each.
pub fn overview(plugins: &[Box<dyn WinCraftPlugin>]) -> Value {
    let mut groups: Vec<(String, Vec<Value>)> = Vec::new();
    for entry in registry::commands(plugins) {
        let owner = entry
            .full_name
            .split('.')
            .next()
            .unwrap_or_default()
            .to_string();
        let line =
            json!({"name": entry.full_name, "summary": entry.label, "risk": entry.risk.word()});
        match groups.iter_mut().find(|(name, _)| *name == owner) {
            Some((_, commands)) => commands.push(line),
            None => groups.push((owner, vec![line])),
        }
    }
    json!({
        "app": app().id,
        "about": app().about,
        "cli": cli_lines(),
        "groups": groups.into_iter().map(|(name, commands)| json!({"name": name, "commands": commands})).collect::<Vec<_>>(),
        "recipes": recipes().map(|recipe| json!({"name": say(recipe.name), "summary": say(recipe.summary)})).collect::<Vec<_>>(),
        "next": format!(
            "| in a cli line parts the commands of one word; every change takes --dry-run; describe <name> for details; describe --goal \"<text>\" for steps; setting list for the {} settings",
            all_settings(plugins).len()
        ),
    })
}

/// A verb typed as "setting.set" or "setting set".
pub fn verb(name: &str) -> Option<&'static Verb> {
    let name = name.trim().replace(' ', ".");
    verbs().find(|verb| verb.name == name)
}

fn kind_words(kind: &FieldKind) -> Value {
    match kind {
        FieldKind::Choice(options) => json!({"type": "choice", "options": options}),
        FieldKind::Slider { min, max, .. } | FieldKind::Number { min, max } => {
            json!({"type": "number", "min": min, "max": max})
        }
        other => json!({"type": other.name().to_lowercase()}),
    }
}

fn command_details(entry: &CommandEntry) -> Value {
    let refused = entry.risk == Risk::High;
    json!({
        "name": entry.full_name,
        "summary": entry.label,
        "from": match entry.kind {
            Kind::Host => app().id,
            Kind::Plugin if app().only_plugin().is_some() => app().id,
            Kind::Plugin => "plugin",
        },
        "hint": entry.hint,
        "run": format!("{} cmd run {}", app().id, entry.full_name),
        "shortcut": (app().has_palette || !entry.asks)
            .then(|| format!("{} hotkey set {} <keys>", app().id, entry.full_name)),
        "inputs": {},
        "output": "the standard result shape, with changes and audit_id",
        "risk": entry.risk.word(),
        "dry_run": true,
        "undo": null,
        "errors": if refused {
            json!([{"code": "refused", "hint": "high risk: refused until the owner queue of stage A4; ask the user"}])
        } else {
            json!([{"code": "failed", "hint": app().either("its plugin is off: wincraft plugin on <id>", "WinCraft is not running")}])
        },
        "before": ["cmd list"],
        "after": [],
    })
}

fn setting_details(entry: &SettingEntry) -> Value {
    if let Some(reason) = registry::only_the_user_sets(&entry.full_name) {
        return json!({
            "name": entry.full_name,
            "summary": entry.label,
            "help": entry.help,
            "kind": kind_words(&entry.kind),
            "run": format!("{} setting get {}", app().id, entry.full_name),
            "refused": format!("setting set: {reason}"),
        });
    }
    json!({
        "name": entry.full_name,
        "summary": entry.label,
        "help": entry.help,
        "kind": kind_words(&entry.kind),
        "run": if matches!(entry.kind, FieldKind::Button(_)) {
            format!("{} setting press {}", app().id, entry.full_name)
        } else {
            format!("{} setting set {} <value>", app().id, entry.full_name)
        },
        "risk": "medium",
        "dry_run": true,
        "undo": app().words("Undo on the WinCraft notice, or set the change's \"from\" value back"),
        "before": [format!("setting get {}", entry.full_name)],
        "after": [],
    })
}

/// `wincraft describe <name>`: a verb, a command, a setting or a hotkey.
pub fn details(plugins: &[Box<dyn WinCraftPlugin>], name: &str) -> Option<Value> {
    if let Some(verb) = verb(name) {
        return Some(json!({
            "name": verb.name,
            "usage": say(verb.usage),
            "summary": say(verb.summary),
            "risk": verb.risk.word(),
            "dry_run": verb.changes,
            "output": if verb.changes {
                "ok, dry_run, changes [{entity, id, field, from, to}], verify {passed, checks}, audit_id"
            } else {
                "ok and data"
            },
            "errors": [{"code": "refused", "hint": "exit 2: a rule says no; the hint says which"},
                       {"code": "failed", "hint": app().words("exit 1: a wrong name or value, or WinCraft is not running")}],
        }));
    }
    if let Some(entry) = registry::commands(plugins)
        .into_iter()
        .find(|entry| entry.full_name == name)
    {
        return Some(command_details(&entry));
    }
    if let Some(entry) = all_settings(plugins)
        .into_iter()
        .find(|entry| entry.full_name == name)
    {
        return Some(setting_details(&entry));
    }
    let (owner, action) = name.split_once('.')?;
    let label = if name == app().key("palette") && app().has_palette {
        "Open the palette".to_string()
    } else {
        plugins
            .iter()
            .find(|plugin| plugin.metadata().id == owner)?
            .hotkey_actions()
            .into_iter()
            .find(|hotkey| hotkey.name == action)?
            .label
            .to_string()
    };
    Some(json!({
        "name": name,
        "summary": label,
        "kind": "hotkey",
        "run": format!("{} hotkey set {name} <keys>", app().id),
        "risk": "medium",
        "dry_run": true,
        "undo": app().words("Undo on the WinCraft notice"),
        "before": [format!("hotkey get {name}")],
        "after": [],
    }))
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| {
            word.len() > 2 && !["the", "and", "for", "how", "want", "with"].contains(word)
        })
        .map(str::to_string)
        .collect()
}

/// `wincraft describe --goal "<text>"`: the recipes that share the most
/// words with the goal; none when no word matches.
pub fn recipes_for(goal: &str) -> Vec<&'static Recipe> {
    let wanted = words(goal);
    let score = |recipe: &Recipe| {
        let known = words(&format!(
            "{} {} {}",
            recipe.name.replace('-', " "),
            recipe.summary,
            recipe.words
        ));
        wanted.iter().filter(|word| known.contains(word)).count()
    };
    let best = recipes().map(score).max().unwrap_or(0);
    if best == 0 {
        return Vec::new();
    }
    recipes().filter(|recipe| score(recipe) == best).collect()
}

pub fn recipe_json(recipe: &Recipe) -> Value {
    json!({
        "name": say(recipe.name),
        "summary": say(recipe.summary),
        "steps": recipe.steps.iter().map(|(run, why)| json!({"run": say(run), "why": say(why)})).collect::<Vec<_>>(),
    })
}

/// `wincraft help`: the verbs, as plain text.
pub fn help_text() -> String {
    let mut text =
        String::from(app().words("WinCraft for agents and scripts. Run with --json for JSON.\n\n"));
    for verb in verbs() {
        text.push_str(&format!(
            "  {}\n      {}\n",
            say(verb.usage),
            say(verb.summary)
        ));
    }
    text.push_str(&app().words(
        "\nExit codes: 0 done, 1 failed, 2 refused. Every error has a hint.\n\
         wincraft help <command> shows one command; wincraft describe --goal \"<text>\" gives steps.\n",
    ));
    text
}

/// `wincraft help <command>`; None for a name that is not a verb.
pub fn help_for(name: &str) -> Option<String> {
    let verb = verb(name)?;
    Some(format!(
        "{}\n{}\nRisk: {}.{}\n",
        say(verb.usage),
        say(verb.summary),
        verb.risk.word(),
        if verb.changes {
            " --dry-run shows the change and changes nothing."
        } else {
            ""
        }
    ))
}

#[cfg(test)]
mod tests;
