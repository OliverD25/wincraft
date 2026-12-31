//! Fleet's settings page: the fields and their groups.

use crate::core::traits::{FieldKind, SettingField};

use super::chat_tabs::idle;
use super::subs::view::View;
use super::*;

/// The heading of the settings that change what the list shows, the name
/// of the quick settings' submenu too. It was "On each row"; the saved
/// keys stayed the same.
const VIEW_GROUP: &str = super::quick_view::VIEW;

pub(super) const BUTTON_LABEL: &str = "Show in the taskbar and Alt+Tab";
pub(super) const COUNT_LABEL: &str = "Show a count on Fleet's icons";
pub(super) const LIVE_LABEL: &str = "Live in the tray (no taskbar button)";

pub(super) fn fields() -> Vec<SettingField> {
    let mut fields = all();
    if is_the_app() {
        for field in &mut fields {
            match field.key {
                // The tray icon is always there, so the choice is only
                // whether the window has a taskbar button beside it.
                LIVE_KEY => *field = taskbar_button(),
                TRAY_KEY => field.help = COUNT_HELP_ALONE,
                favorites::KEY if !has_quick_numbers() => field.help = favorites::HELP_ALONE,
                _ => {}
            }
        }
    }
    if !has_quick_numbers() {
        fields.retain(|field| field.key != QUICK_NUMBERS_KEY);
    }
    fields
}

fn taskbar_button() -> SettingField {
    SettingField {
        key: BUTTON_KEY,
        label: BUTTON_LABEL,
        help: "While its window is open, Fleet has a button in the taskbar and is in Alt+Tab, with its own icon. The tray icon is always there, and the \u{d7} button hides the window to it.",
        kind: FieldKind::Toggle,
    }
}

/// The count's help where the deck is the whole app.
const COUNT_HELP_ALONE: &str = "A number on the tray icon and on the taskbar button. Orange: the chats that need your approval or ask you. Blue, only when none asks: the chats with a new reply. The tray icon's tooltip says both, for example \"Fleet \u{2014} 2 chats ask you, 11 with new replies\".";

fn all() -> Vec<SettingField> {
    vec![
        SettingField {
            key: STAY_ON_TOP_KEY,
            label: "Stay on top",
            help: "Keep Fleet above other windows. The pin in its header does the same.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: RIGHT_KEY,
            label: "Show the picked chat at the right",
            help: "When Fleet's window is wide, a second part at the right shows the chat you picked: what it works on, your tasks and its numbers. The button in the header and Ctrl+E do the same.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: CLICKS_KEY,
            label: "Open a chat with",
            help: "With One click, a click on a chat opens it, and Ctrl+click only picks it, so the right part shows it. With Double-click, one click only picks it. Ctrl+Enter always opens the picked chat.",
            kind: FieldKind::Choice(&[parts::ONE_CLICK, parts::DOUBLE_CLICK]),
        },
        SettingField {
            key: sizes::LIST_KEY,
            label: sizes::LIST_LABEL,
            help: sizes::LIST_HELP,
            kind: FieldKind::Number {
                min: sizes::LEAST as f64,
                max: sizes::MOST as f64,
            },
        },
        SettingField {
            key: sizes::PAGE_KEY,
            label: sizes::PAGE_LABEL,
            help: sizes::PAGE_HELP,
            kind: FieldKind::Number {
                min: sizes::LEAST as f64,
                max: sizes::MOST as f64,
            },
        },
        SettingField {
            key: idle::KEY,
            label: idle::LABEL,
            help: idle::HELP,
            kind: FieldKind::Choice(&[idle::HOURS, idle::DAY, idle::WEEK, idle::NEVER]),
        },
        SettingField {
            key: ONLY_OPEN_KEY,
            label: "Only open windows",
            help: "List only the chats that have a window open.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: FADE_KEY,
            label: "Fade when the mouse is away",
            help: "Fleet turns half see-through a few seconds after the mouse leaves it. It is solid again when the mouse comes back, when it has the keyboard, or when a chat starts to wait for you.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: switcher::MAIN_KEY,
            label: switcher::MAIN_LABEL,
            help: switcher::MAIN_HELP,
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: cold::KEY,
            label: cold::LABEL,
            help: "On the Servers tab, a chat with no activity for this many hours goes to Cold chats. In the list its mark turns blue.",
            kind: FieldKind::Number {
                min: cold::MIN_HOURS as f64,
                max: cold::MAX_HOURS as f64,
            },
        },
        SettingField {
            key: LIVE_KEY,
            label: LIVE_LABEL,
            help: "Fleet gets a tray icon of its own instead of a taskbar button, and it is not in Alt+Tab. Its \u{d7} button hides it to the tray; a click on its tray icon, its hotkey or the palette brings it back where it was. While it lives in the tray, Fleet keeps reading your chats and servers, so its count stays current.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: TRAY_KEY,
            label: COUNT_LABEL,
            help: "A number on Fleet's own icon: on its tray icon with Live in the tray on, on its taskbar button with it off. Orange: the chats that need your approval or ask you. Blue, only when none asks: the chats with a new reply. The tray icon's tooltip says both, for example \"Fleet \u{2014} 2 chats ask you, 11 with new replies\"; with Live in the tray off, WinCraft's tray icon says it, and only while Fleet is open.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: NOTIFY_KEY,
            label: notice::LABEL,
            help: notice::HELP,
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: ANSWER_KEY,
            label: answer::LABEL,
            help: answer::HELP,
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: answer::UNTIL_KEY,
            label: answer::UNTIL_LABEL,
            help: answer::UNTIL_HELP,
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: HOLD_KEY,
            label: answer::HOLD_LABEL,
            help: answer::HOLD_HELP,
            kind: FieldKind::Number {
                min: answer::MIN_HOLD_S as f64,
                max: answer::MAX_HOLD_S as f64,
            },
        },
        SettingField {
            key: answer::WIDTH_KEY,
            label: answer::WIDTH_LABEL,
            help: answer::WIDTH_HELP,
            kind: FieldKind::Number {
                min: answer::MIN_WIDTH as f64,
                max: answer::MAX_WIDTH as f64,
            },
        },
        SettingField {
            key: answer::TEXT_KEY,
            label: answer::TEXT_LABEL,
            help: answer::TEXT_HELP,
            kind: FieldKind::Number {
                min: answer::MIN_TEXT as f64,
                max: answer::MAX_TEXT as f64,
            },
        },
        SettingField {
            key: MARK_KEY,
            label: "Status mark",
            help: "A shape for each status, a shape and a short word, or no mark. The word starts the line of text under the name.",
            kind: FieldKind::Choice(&[MARK_SHAPES, MARK_WORDS, MARK_OFF]),
        },
        SettingField {
            key: motion::KEY,
            label: motion::LABEL,
            help: motion::HELP,
            kind: FieldKind::Choice(&[motion::FOLLOW, motion::ALWAYS, motion::NEVER]),
        },
        SettingField {
            key: TEXT_KEY,
            label: "A line of text (the question, or what it does)",
            help: "A second line under the name: the question when the chat waits, else what it does or what it said last. Resting the mouse on a chat shows all of it.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: ONE_LINE_KEY,
            label: "One line for each chat",
            help: "The text stands after the name and not under it, so more chats fit. A long text is cut sooner. The tab Inbox keeps two lines. It needs the line of text above.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: TIME_KEY,
            label: "Time in the status",
            help: "How long the chat has been in its status, at the right edge.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: BRANCH_KEY,
            label: "Git branch",
            help: "The chat's git branch after its name. The page Stats at the right always shows it.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: JOBS_KEY,
            label: "Job count",
            help: "How many background jobs a chat runs.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: MODEL_KEY,
            label: "Model name",
            help: "The Claude model the chat uses.",
            kind: FieldKind::Toggle,
        },
        SettingField {
            key: QUICK_NUMBERS_KEY,
            label: "Quick access numbers",
            help: "The box with a chat's Quick access number from QuickJump, before its name. Off hides the box; the numbers still work.",
            kind: FieldKind::Toggle,
        },
        subs_view(Side::List),
        subs_view(Side::Right),
        SettingField {
            key: token_mark::KEY,
            label: token_mark::LABEL,
            help: "Each chat's share of the tokens, weighed by model price: a thin line under the row, a grey fill behind it, or four small bars before the status mark. The chat that used most fills the row. WinCraft reads the chats' files on this PC once a minute while Fleet is open. The Stats tab shows the numbers.",
            kind: FieldKind::Choice(&[
                token_mark::LINE,
                token_mark::FILL,
                token_mark::SIGNAL,
                token_mark::OFF,
            ]),
        },
        SettingField {
            key: token_mark::COUNTS_KEY,
            label: token_mark::COUNTS_LABEL,
            help: "Which tokens the mark shows a share of. With Today, a chat that used none today shows no mark.",
            kind: FieldKind::Choice(&[token_mark::TODAY, token_mark::WEEK]),
        },
        SettingField {
            key: SERVERS_KEY,
            label: "Servers (ssh names)",
            help: "For example rdehome1, rdehome2. Empty: no servers are read. WinCraft reads them every 30 s while the Fleet window is open, or all the time while Fleet lives in the tray, and never changes anything on them.",
            kind: FieldKind::Text,
        },
        SettingField {
            key: tasks::FOLDERS_KEY,
            label: tasks::FOLDERS_LABEL,
            help: tasks::FOLDERS_HELP,
            kind: FieldKind::Text,
        },
        SettingField {
            key: tasks::sort::KEY,
            label: tasks::sort::LABEL,
            help: tasks::sort::HELP,
            kind: FieldKind::Choice(&[
                tasks::sort::LATEST,
                tasks::sort::READY,
                tasks::sort::CHANGED,
                tasks::sort::OLDEST,
                tasks::sort::NAME,
            ]),
        },
        SettingField {
            key: tasks::order::KEY,
            label: tasks::order::LABEL,
            help: tasks::order::HELP,
            kind: FieldKind::Choice(&[
                tasks::order::AS_FILE,
                tasks::order::OLDEST,
                tasks::order::NEWEST,
            ]),
        },
        SettingField {
            key: tasks::hide::PROJECTS_KEY,
            label: tasks::hide::PROJECTS_LABEL,
            help: tasks::hide::PROJECTS_HELP,
            kind: FieldKind::Text,
        },
        SettingField {
            key: tasks::hide::SHOWN_KEY,
            label: tasks::hide::SHOWN_LABEL,
            help: tasks::hide::SHOWN_HELP,
            kind: FieldKind::Text,
        },
        SettingField {
            key: tasks::hide::TASKS_KEY,
            label: tasks::hide::TASKS_LABEL,
            help: tasks::hide::TASKS_HELP,
            kind: FieldKind::Text,
        },
        SettingField {
            key: favorites::KEY,
            label: favorites::LABEL,
            help: favorites::HELP,
            kind: FieldKind::Text,
        },
        // Last: the row of the hook follows it, under the same heading.
        SettingField {
            key: projects::KEY,
            label: projects::LABEL,
            help: projects::HELP,
            kind: FieldKind::Toggle,
        },
    ]
}

fn subs_view(side: Side) -> SettingField {
    SettingField {
        key: side.key(),
        label: side.label(),
        help: side.help(),
        kind: FieldKind::Choice(&View::LABELS),
    }
}

pub(super) fn group(key: &str) -> Option<&'static str> {
    if Side::ALL.iter().any(|side| side.key() == key) {
        return Some(VIEW_GROUP);
    }
    match key {
        MARK_KEY
        | motion::KEY
        | TEXT_KEY
        | ONE_LINE_KEY
        | TIME_KEY
        | BRANCH_KEY
        | JOBS_KEY
        | MODEL_KEY
        | QUICK_NUMBERS_KEY
        | token_mark::KEY
        | token_mark::COUNTS_KEY => Some(VIEW_GROUP),
        SERVERS_KEY => Some("Homelab"),
        hook_link::KEY | hook_link::MOVE_KEY | projects::KEY => Some(hook_link::GROUP),
        codex_link::KEY => Some(codex_link::GROUP),
        _ => None,
    }
}
