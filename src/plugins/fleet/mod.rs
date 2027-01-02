//! Fleet: a small window that lists the user's Claude Code chats,
//! grouped by project, with forks under the chat they came from and a mark
//! for what each chat is doing. It only reads: a click or Enter brings a
//! chat's own window to the front, nothing else (Principle 1).
//!
//! The list is drawn on the UI thread (`window.rs`). While it is open it
//! asks the host every few seconds to read the chats again
//! (`HostRequest::FleetRefresh`); when it is closed nothing runs.

mod again;
mod answer;
mod brand;
mod by_agent;
mod chat_tabs;
mod codex_link;
mod context;
mod copy;
mod data;
mod demo;
mod drop;
mod edges;
mod edit;
mod enter;
mod fade;
mod family;
pub mod favorites;
mod fields;
mod find;
mod fork;
mod forks;
mod front;
mod full_screen;
pub mod group_order;
mod handled;
mod handled_rows;
mod header;
mod hook_link;
mod hover;
pub mod icons;
mod inbox;
mod jump;
mod keep;
mod key_list;
mod keys;
mod labels;
mod last_list;
mod link_notice;
mod list;
mod looked;
mod marks;
mod maximize;
pub mod measure;
mod menu;
mod menu_keys;
mod mini;
mod model;
mod modes;
mod monitor_keys;
mod monitors;
mod motion;
mod news;
mod next_wait;
mod no_windows;
mod note;
mod notice;
mod old_mark;
mod on_top;
mod one_list;
mod open_app;
mod open_with;
mod overlay;
mod own_order;
mod page;
mod parts;
mod place;
mod projects;
mod quick;
mod quick_number;
mod quick_view;
mod reading;
pub mod reads;
mod reveal;
pub mod roadmap;
mod rows;
mod scale;
mod sections;
mod select;
mod servers;
mod side_menu;
mod sizes;
mod stats;
mod status;
mod store;
mod subs;
mod switcher;
mod tab_keys;
mod taskbar;
pub mod tasks;
mod title_bar;
mod token_mark;
mod tray_home;
mod waits;
mod window;
mod window_sign;

use std::sync::{Arc, Mutex};

pub use chat_tabs::door as tabs_door;
pub use subs::cli as subs_cli;
pub use subs::fold_cli;

use deck_engine::list::{arrange, cold, emit, listed, order};

use serde_json::Value;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, WM_ENDSESSION};

use crate::core::app::app;
use crate::core::other_install::OPEN_FLAG;
use crate::core::traits::{
    DynamicField, HostContext, Hotkey, HotkeyAction, PaletteCommand, PluginMetadata, PluginWindow,
    Risk, SettingField, TrayAction, WinCraftPlugin,
};
use crate::core::tray::MenuItem;
use crate::core::ui_bridge::ArrangeAction;
use crate::core::ui_bridge::{ActionKind, ListRow, SubList};
use crate::core::{claude_windows, host, instance, quick_pins, renamed, window_actions};

use subs::view::Side;

const ID: &str = "fleet";
const ACTION_OPEN: u32 = 1;
const ACTION_MINI: u32 = 2;
const ACTION_TOKEN_MARK: u32 = 3;
const ACTION_TOKEN_COUNTS: u32 = 4;
// 5 and 6 are the card's (`notice`, `answer`).
const ACTION_ONE_LINE: u32 = 7;
// 8 is the switcher's (`switcher`).
/// The palette command that lists the servers to open a terminal on.
const COMMAND_TERMINAL: u32 = 1;
/// The palette command that opens the window with its quick settings.
const COMMAND_QUICK: u32 = 2;
/// The palette command that shows the picked chat in the Claude app.
const COMMAND_SHOW: u32 = 3;
/// The palette command that switches Stay on top.
const COMMAND_PIN: u32 = 8;
const COMMAND_BUTTON: u32 = 10;
// The token mark's palette commands are 4 and 5 (`token_mark`).
/// The `host::post_to_plugins` id the window sends when the tray count
/// changed.
pub(crate) const TRAY_POST_ID: usize = 0xC1A0_DEC0;

pub(crate) const STAY_ON_TOP_KEY: &str = "stay_on_top";
pub(crate) const ONLY_OPEN_KEY: &str = "only_open_windows";
const MARK_KEY: &str = "status_mark";
const TIME_KEY: &str = "show_time";
/// Off from 0.11.0. The switch before it, "show_project", was on for
/// everybody and is not read any more.
const BRANCH_KEY: &str = "show_branch";
const JOBS_KEY: &str = "show_jobs";
const MODEL_KEY: &str = "show_model";
const QUICK_NUMBERS_KEY: &str = "show_quick_numbers";
const TEXT_KEY: &str = "show_text";
const ONE_LINE_KEY: &str = "one_line";
const FADE_KEY: &str = "fade_when_away";
const TRAY_KEY: &str = "tray_count";
const LIVE_KEY: &str = "live_in_tray";
/// The Fleet app always has its tray icon; this is the button beside it.
const BUTTON_KEY: &str = "taskbar_button";
const SERVERS_KEY: &str = "servers";
const NOTIFY_KEY: &str = notice::KEY;
const ANSWER_KEY: &str = answer::KEY;
const HOLD_KEY: &str = answer::HOLD_KEY;
/// Not on the settings page: the window's mini mode, kept across restarts.
pub(crate) const MINI_KEY: &str = "mini_mode";
/// The picked chat shows at the right of the list, where there is room.
pub(crate) const RIGHT_KEY: &str = "right_part";
/// How many clicks open a chat (`parts::click_opens`).
pub(crate) const CLICKS_KEY: &str = "open_with";
/// Not on the settings page: how wide the list is beside it, in points.
const LIST_WIDTH_KEY: &str = "list_width";

const MARK_SHAPES: &str = "Shapes";
const MARK_WORDS: &str = "Shapes and words";
const MARK_OFF: &str = "Off";

/// A test instance opens the window at start with this flag, so a scene
/// can show it without a hotkey.
const SCENE_FLAG: &str = "--open-fleet";
/// The same in mini mode, which is not saved.
const SCENE_MINI_FLAG: &str = "--open-fleet=mini";

/// A test scene that shows the list has it in WinCraft too, where it is off.
pub fn scene_shows_the_list() -> bool {
    let shows = |arg: String| {
        arg == renamed::OLD_OPEN_FLAG || arg.starts_with(SCENE_FLAG) || arg.starts_with(demo::FLAG)
    };
    instance::is_test() && std::env::args().skip(1).any(shows)
}

/// Whether the deck is the whole app (Fleet) and not one tool of WinCraft.
fn is_the_app() -> bool {
    app().only_plugin() == Some(ID)
}

/// How the status mark is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkStyle {
    #[default]
    Shapes,
    ShapesAndWords,
    Off,
}

/// The settings, as the window reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub stay_on_top: bool,
    pub only_open: bool,
    /// Idle this many hours, a chat is cold ("Cold after").
    pub cold_hours: u32,
    pub mark: MarkStyle,
    /// Whether the marks of chats that work or wait move.
    pub animate: motion::Animate,
    pub time: bool,
    /// The git branch after the name.
    pub branch: bool,
    pub jobs: bool,
    pub model: bool,
    /// How a chat row shows its share of the tokens.
    pub token_mark: token_mark::Style,
    /// The style the on/off command turns the mark back on to; never Off.
    pub token_last: token_mark::Style,
    /// Whether the share is of today's tokens or the last 7 days'.
    pub token_counts: token_mark::Counts,
    /// The box with the chat's Quick access number on its row.
    pub quick_numbers: bool,
    /// The line of text under the name.
    pub text: bool,
    /// The text stands after the name, so a chat takes one line. It means
    /// nothing while `text` is off.
    pub one_line: bool,
    /// How the sub-sessions look in the list, and at the right.
    pub subs_list: subs::view::View,
    pub subs_right: subs::view::View,
    pub fade: bool,
    /// The list of "Switch between sessions" opens on the main monitor.
    pub switcher_on_main: bool,
    pub tray_count: bool,
    /// A card when a chat starts to need the user.
    pub notify: bool,
    /// A question or approval waits on the card to be answered there.
    pub answer: bool,
    /// How long it waits there, in seconds.
    pub hold_s: u64,
    /// How wide the answer card is and how big its text is.
    pub answer_look: answer::card::Look,
    /// Live in the tray: its own tray icon, no taskbar button.
    pub tray_home: bool,
    /// A taskbar button and an Alt+Tab entry while the window shows: without
    /// `tray_home` always, with it only where the deck is the whole app.
    pub taskbar_button: bool,
    /// The narrow column of marks instead of the list.
    pub mini: bool,
    /// The right part, with the picked chat's page (`parts`).
    pub right_part: bool,
    /// A double-click opens a chat, and one click only picks it.
    pub double_click: bool,
    /// The list's width beside it, in points.
    pub list_width: u32,
    /// The text sizes of the list and of the page beside it, in percent.
    pub list_text: u32,
    pub page_text: u32,
    /// The ssh names of the servers to read; empty is off.
    pub servers: Vec<String>,
    /// More folders the Tasks tab looks through ("Task folders").
    pub task_folders: Vec<String>,
    /// What the Tasks tab hides.
    pub hidden: tasks::hide::Hidden,
    /// How the Tasks tab orders its projects.
    pub tasks_sort: tasks::sort::Sort,
    /// How the tasks inside a project are ordered.
    pub tasks_order: tasks::order::Order,
    /// When a tab that is not used closes by itself.
    pub close_tabs: chat_tabs::idle::After,
    /// The favorite chats in their order.
    pub favorites: Vec<String>,
    /// The Claude app's projects have a tab.
    pub projects: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            stay_on_top: true,
            only_open: false,
            cold_hours: cold::DEFAULT_HOURS,
            mark: MarkStyle::Shapes,
            animate: motion::Animate::Follow,
            time: true,
            branch: false,
            jobs: true,
            model: false,
            token_mark: token_mark::Style::Line,
            token_last: token_mark::Style::Line,
            token_counts: token_mark::Counts::Week,
            quick_numbers: true,
            text: true,
            one_line: false,
            subs_list: Side::List.first(),
            subs_right: Side::Right.first(),
            fade: true,
            switcher_on_main: false,
            tray_count: true,
            notify: true,
            answer: true,
            hold_s: answer::DEFAULT_HOLD_S,
            answer_look: answer::card::Look::default(),
            tray_home: true,
            taskbar_button: false,
            mini: false,
            right_part: true,
            double_click: false,
            list_width: parts::LIST,
            list_text: sizes::LIST_START,
            page_text: sizes::PAGE_START,
            servers: Vec::new(),
            task_folders: Vec::new(),
            hidden: tasks::hide::Hidden::default(),
            tasks_sort: tasks::sort::Sort::default(),
            tasks_order: tasks::order::Order::default(),
            close_tabs: Default::default(),
            favorites: Vec::new(),
            projects: false,
        }
    }
}

impl Settings {
    /// Whether a row has its text in a second line.
    pub fn two_lines(&self) -> bool {
        self.text && !self.one_line
    }

    /// Whether a row has its text after the name.
    pub fn text_beside(&self) -> bool {
        self.text && self.one_line
    }

    /// What gives the rows of the list their heights.
    pub fn shape(&self) -> list::hold::Shape {
        (self.two_lines(), self.subs_list)
    }

    /// The cold time in ms.
    pub fn cold_ms(&self) -> u64 {
        cold::ms(self.cold_hours)
    }

    fn read(settings: &Value) -> Self {
        let defaults = Settings::default();
        let flag = |key: &str, default: bool| {
            settings
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(default)
        };
        let text = |key: &str| {
            settings
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
        };
        let mark = match settings.get(MARK_KEY).and_then(Value::as_str) {
            Some(MARK_WORDS) => MarkStyle::ShapesAndWords,
            Some(MARK_OFF) => MarkStyle::Off,
            _ => MarkStyle::Shapes,
        };
        let (token_mark, token_last, token_counts) = token_mark::read(settings);
        Settings {
            stay_on_top: flag(STAY_ON_TOP_KEY, defaults.stay_on_top),
            only_open: flag(ONLY_OPEN_KEY, defaults.only_open),
            cold_hours: cold::read(settings),
            mark,
            animate: motion::read(settings),
            time: flag(TIME_KEY, defaults.time),
            branch: flag(BRANCH_KEY, defaults.branch),
            jobs: flag(JOBS_KEY, defaults.jobs),
            model: flag(MODEL_KEY, defaults.model),
            token_mark,
            token_last,
            token_counts,
            quick_numbers: flag(QUICK_NUMBERS_KEY, defaults.quick_numbers),
            text: flag(TEXT_KEY, defaults.text),
            one_line: flag(ONE_LINE_KEY, defaults.one_line),
            subs_list: Side::List.read(settings),
            subs_right: Side::Right.read(settings),
            fade: flag(FADE_KEY, defaults.fade),
            switcher_on_main: flag(switcher::MAIN_KEY, defaults.switcher_on_main),
            tray_count: flag(TRAY_KEY, defaults.tray_count),
            notify: flag(NOTIFY_KEY, defaults.notify),
            answer: flag(ANSWER_KEY, defaults.answer),
            hold_s: answer::read_hold(settings),
            answer_look: answer::read_look(settings),
            tray_home: is_the_app() || flag(LIVE_KEY, defaults.tray_home),
            taskbar_button: if is_the_app() {
                flag(BUTTON_KEY, true)
            } else {
                !flag(LIVE_KEY, defaults.tray_home)
            },
            right_part: flag(RIGHT_KEY, defaults.right_part),
            double_click: settings.get(CLICKS_KEY).and_then(Value::as_str)
                == Some(parts::DOUBLE_CLICK),
            list_width: parts::read_width(settings.get(LIST_WIDTH_KEY)),
            list_text: sizes::read(settings, sizes::Part::List),
            page_text: sizes::read(settings, sizes::Part::Page),
            mini: flag(MINI_KEY, defaults.mini) || demo::view() == Some(demo::View::Mini),
            servers: servers::parse_servers(
                settings
                    .get(SERVERS_KEY)
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            ),
            task_folders: tasks::read::parse_folders(
                settings
                    .get(tasks::FOLDERS_KEY)
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            ),
            hidden: tasks::hide::Hidden::parse(
                text(tasks::hide::PROJECTS_KEY),
                text(tasks::hide::SHOWN_KEY),
                text(tasks::hide::TASKS_KEY),
            ),
            tasks_sort: tasks::sort::Sort::read(settings),
            tasks_order: tasks::order::Order::read(settings),
            close_tabs: chat_tabs::idle::After::read(settings),
            favorites: favorites::read(settings),
            projects: flag(projects::KEY, defaults.projects),
        }
    }
}

/// What the plugin and its window share.
#[derive(Default)]
pub struct Shared {
    pub open: bool,
    pub settings: Settings,
    /// The hotkey opened the window: the window that was in front then,
    /// which Esc gives the keyboard back to.
    pub by_hotkey: Option<isize>,
    /// Living in the tray, and the counts the tray shows.
    pub home: tray_home::Home,
    /// The next `open` only brings the window forward: the mini mode
    /// hotkey never closes it.
    pub keep_open: bool,
    /// The palette asked for the quick settings menu.
    pub quick_wanted: bool,
    /// The chat picked in the list that the Claude app can show: its id and
    /// name. The window keeps it up to date for the palette command.
    pub picked: Option<(String, String)>,
    /// The next `open` picks this chat (the card's "more" words).
    pub pick_wanted: Option<String>,
    /// The next `open` shows the Inbox with its first chat picked.
    pub waits_wanted: bool,
    /// The next `open` brings the window back after an update.
    pub after_update: bool,
    /// The window asks whether to copy from WinCraft (`copy`).
    pub copy_asks: bool,
    /// The hotkeys as the user set them, for the list of keys.
    pub hotkeys: key_list::Hotkeys,
}

pub type Handle = Arc<Mutex<Shared>>;

#[derive(Default)]
pub struct Fleet {
    shared: Handle,
    home: tray_home::PluginSide,
    notice: notice::NoticeSide,
    link: link_notice::LinkSide,
    switcher: switcher::Switcher,
    /// Its settings files were replaced; the host reads them again.
    replaced: bool,
}

/// With the flag of a demo scene, the made-up chats take the place of the
/// user's. Before anything asks the engine.
pub fn connect_demo() {
    demo::connect();
}

impl Fleet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the window. A second press brings it to the front, or closes
    /// it when it is already in front (the window decides, on its thread).
    fn open(&mut self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.open = true;
        }
        host::show_window(ID, window::WINDOW_ID);
    }

    /// The hotkey of "One line for each chat". With no line of text the
    /// switch is grey, and the keys do nothing either.
    fn flip_one_line(&self) {
        let one_line = self.shared.lock().ok().and_then(|mut shared| {
            let settings = &mut shared.settings;
            settings.one_line ^= settings.text;
            settings.text.then_some(settings.one_line)
        });
        if let Some(on) = one_line {
            host::save_setting(ID, ONE_LINE_KEY, Value::Bool(on));
        }
    }

    /// "Hold a question on the card", in seconds.
    fn hold_s(&self) -> u64 {
        self.shared
            .lock()
            .map_or(answer::DEFAULT_HOLD_S, |shared| shared.settings.hold_s)
    }

    /// The answer card's width and text size.
    fn card_look(&self) -> answer::card::Look {
        self.shared.lock().map_or_else(
            |_| answer::card::Look::default(),
            |shared| shared.settings.answer_look,
        )
    }

    fn servers(&self) -> Vec<String> {
        self.shared
            .lock()
            .map(|shared| shared.settings.servers.clone())
            .unwrap_or_default()
    }

    fn apply(&mut self, settings: &Value) {
        if let Ok(mut shared) = self.shared.lock() {
            let mut fresh = Settings::read(settings);
            if let Some(last) = token_mark::keep_last(&shared.settings, &mut fresh) {
                host::save_setting(
                    ID,
                    token_mark::LAST_KEY,
                    token_mark::style_word(last).into(),
                );
            }
            shared.settings = fresh;
        }
        self.tray_settings_changed();
        self.notice_settings_changed();
    }
}

const TERMINAL_COMMAND: &str = "Fleet: Open a terminal on a server";

/// The palette's rows for "Open a terminal on a server": one per listed
/// server, "Fleet: Open a terminal on home2".
fn terminal_list(servers: &[String]) -> SubList {
    SubList {
        title: "Open a terminal on".to_string(),
        rows: servers
            .iter()
            .map(|server| ListRow {
                id: server.clone(),
                title: format!(
                    "{}: Open a terminal on {}",
                    app().list_name,
                    servers::group_name(server)
                ),
                detail: format!("ssh {server}, in the home folder"),
                ..ListRow::default()
            })
            .collect(),
        empty: app().list_words("No servers. List them in Fleet's settings, under Homelab."),
    }
}

/// Whether a click may bring this window forward: it must be one of the
/// Claude windows the host listed last. A test copy never does it.
fn may_activate(hwnd: isize, listed: &[claude_windows::ChatWindow], test: bool) -> bool {
    !test && hwnd != 0 && listed.iter().any(|window| window.hwnd == hwnd)
}

impl WinCraftPlugin for Fleet {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            id: ID,
            name: app().list_name,
            description: if is_the_app() {
                "Your Claude Code chats by project, with what each one is doing: what the list shows, and when Fleet tells you that a chat waits."
            } else {
                "The list of your Claude Code chats by project, with what each one is doing. It is in the app Fleet now; a switch shows it in WinCraft too."
            },
            author: "community",
            version: "0.1.0",
            readme: include_str!("README.md"),
            category: "Windows",
            icon: Some("fleet"),
            thumbnail: None,
        }
    }

    fn former_name(&self) -> &'static str {
        if is_the_app() {
            ""
        } else {
            renamed::FORMER_NAME
        }
    }

    fn page_name(&self) -> &'static str {
        "Chats"
    }

    fn on_started_again(&mut self) {
        self.tray_pick(tray_home::rules::MENU_SHOW);
    }

    fn shown_now(&self) -> Option<String> {
        self.window_shows().then(|| self.picked_id())
    }

    fn show_again(&mut self, what: &str) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.after_update = true;
            shared.pick_wanted = Some(what.to_string()).filter(|id| id != tray_home::NO_CHAT);
        }
        self.tray_pick(tray_home::rules::MENU_SHOW);
    }

    fn default_settings(&self) -> Value {
        let mut defaults = serde_json::json!({
            STAY_ON_TOP_KEY: true,
            ONLY_OPEN_KEY: false,
            cold::KEY: cold::DEFAULT_HOURS,
            MARK_KEY: MARK_SHAPES,
            motion::KEY: motion::FOLLOW,
            TIME_KEY: true,
            BRANCH_KEY: false,
            JOBS_KEY: true,
            MODEL_KEY: false,
            token_mark::KEY: token_mark::LINE,
            token_mark::COUNTS_KEY: token_mark::WEEK,
            QUICK_NUMBERS_KEY: true,
            TEXT_KEY: true,
            FADE_KEY: true,
            TRAY_KEY: true,
            NOTIFY_KEY: true,
            ANSWER_KEY: true,
            answer::UNTIL_KEY: false,
            HOLD_KEY: answer::DEFAULT_HOLD_S,
            answer::WIDTH_KEY: answer::DEFAULT_WIDTH,
            answer::TEXT_KEY: answer::DEFAULT_TEXT,
            LIVE_KEY: true,
            SERVERS_KEY: "",
            tasks::FOLDERS_KEY: "",
            tasks::hide::PROJECTS_KEY: "",
            tasks::hide::SHOWN_KEY: "",
            tasks::hide::TASKS_KEY: "",
            tasks::sort::KEY: tasks::sort::Sort::default().label(),
            favorites::KEY: "",
        });
        // The macro above has no room for one more.
        defaults[RIGHT_KEY] = Value::Bool(true);
        defaults[projects::KEY] = Value::Bool(false);
        defaults[ONE_LINE_KEY] = Value::Bool(false);
        for side in Side::ALL {
            defaults[side.key()] = Value::from(side.first().label());
        }
        defaults[switcher::MAIN_KEY] = Value::Bool(false);
        defaults[tasks::order::KEY] = Value::from(tasks::order::AS_FILE);
        defaults[chat_tabs::idle::KEY] = Value::from(chat_tabs::idle::DAY);
        defaults[CLICKS_KEY] = Value::from(parts::ONE_CLICK);
        defaults[sizes::LIST_KEY] = Value::from(sizes::LIST_START);
        defaults[sizes::PAGE_KEY] = Value::from(sizes::PAGE_START);
        if is_the_app() {
            defaults[BUTTON_KEY] = Value::Bool(true);
        }
        defaults
    }

    fn settings_fields(&self) -> Vec<SettingField> {
        let mut fields = fields::fields();
        for field in &mut fields {
            field.label = app().list_label(field.label);
            field.help = app().list_label(field.help);
        }
        fields
    }

    fn migrate_settings(&self, settings: &mut Value) {
        token_mark::migrate(settings);
    }

    fn settings_group(&self, key: &str) -> Option<&'static str> {
        fields::group(key)
    }

    fn field_greyed(&self, key: &str, settings: &Value) -> bool {
        let is = |key: &str, on: bool| settings.get(key).and_then(Value::as_bool) == Some(on);
        key == HOLD_KEY && is(answer::UNTIL_KEY, true) || key == ONE_LINE_KEY && is(TEXT_KEY, false)
    }

    fn dynamic_fields(&self) -> Vec<DynamicField> {
        let mut fields = vec![hook_link::field(self.hold_s())];
        fields.extend(hook_link::move_field());
        fields.extend(codex_link::field());
        fields.extend(copy::field());
        fields
    }

    fn on_button(&mut self, key: &str) {
        if key == hook_link::KEY {
            hook_link::press(self.hold_s());
        } else if key == hook_link::MOVE_KEY {
            hook_link::press_move(self.hold_s());
        } else if key == codex_link::KEY {
            codex_link::press();
        }
        if key == copy::KEY {
            self.copy_now();
        }
    }

    fn settings_replaced(&mut self) -> bool {
        std::mem::take(&mut self.replaced)
    }

    fn on_settings_changed(&mut self, settings: &Value) -> bool {
        self.apply(settings);
        true
    }

    fn init(&mut self, ctx: &HostContext) -> Result<(), String> {
        self.share_answers();
        self.apply(ctx.settings);
        last_list::file::load(&self.home.state);
        if let Some(view) = demo::view() {
            self.demo_start(view);
            self.start_tray(ctx.hwnd);
            self.notice_settings_changed();
            return Ok(());
        }
        self.copy_look();
        let scene = |flag: &str| std::env::args().skip(1).any(|arg| arg == flag);
        if instance::is_test() && scene(SCENE_MINI_FLAG) {
            if let Ok(mut shared) = self.shared.lock() {
                shared.settings.mini = true;
            }
        }
        let asked = [SCENE_FLAG, SCENE_MINI_FLAG, renamed::OLD_OPEN_FLAG]
            .into_iter()
            .any(scene);
        let first = is_the_app() && tray_home::first_start(&crate::core::config::data_dir());
        if (instance::is_test() && asked) || (is_the_app() && (asked || first || scene(OPEN_FLAG)))
        {
            self.open();
        }
        self.start_tray(ctx.hwnd);
        self.notice_settings_changed();
        self.link_start();
        measure::start();
        Ok(())
    }

    fn hotkey_actions(&self) -> Vec<HotkeyAction> {
        let mut actions = vec![
            HotkeyAction {
                id: ACTION_OPEN,
                name: "open",
                label: "Open Fleet",
                default: Hotkey {
                    modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT,
                    vk: u32::from(b'X'),
                },
            },
            HotkeyAction {
                id: ACTION_MINI,
                name: "mini",
                label: "Fleet mini mode",
                default: Hotkey::NONE,
            },
            HotkeyAction {
                id: ACTION_TOKEN_MARK,
                name: "token_mark",
                label: token_mark::ON_OFF_COMMAND,
                default: Hotkey {
                    modifiers: MOD_NOREPEAT | MOD_WIN | MOD_ALT | MOD_SHIFT,
                    vk: u32::from(b'T'),
                },
            },
            HotkeyAction {
                id: ACTION_TOKEN_COUNTS,
                name: "token_counts",
                label: token_mark::COUNTS_COMMAND,
                default: Hotkey::NONE,
            },
            notice::hotkey(),
            answer::hotkey(),
            HotkeyAction {
                id: ACTION_ONE_LINE,
                name: "one_line",
                label: "Fleet: one line for each chat",
                default: Hotkey::NONE,
            },
            switcher::hotkey(),
        ];
        for action in &mut actions {
            action.label = app().list_label(action.label);
        }
        actions
    }

    fn on_hotkey(&mut self, action_id: u32) {
        match action_id {
            ACTION_OPEN => {
                // The window in front now gets the keyboard back on Esc.
                let before = unsafe { GetForegroundWindow() } as isize;
                if let Ok(mut shared) = self.shared.lock() {
                    shared.by_hotkey = Some(before);
                }
                self.open();
            }
            ACTION_MINI => {
                let mini = match self.shared.lock() {
                    Ok(mut shared) => {
                        shared.settings.mini = !shared.settings.mini;
                        shared.keep_open = true;
                        Some(shared.settings.mini)
                    }
                    Err(_) => None,
                };
                if let Some(mini) = mini {
                    host::save_setting(ID, MINI_KEY, Value::Bool(mini));
                }
                self.open();
            }
            ACTION_TOKEN_MARK => token_mark::run(&self.shared, token_mark::Asked::Flip),
            ACTION_TOKEN_COUNTS => token_mark::run(&self.shared, token_mark::Asked::Counts),
            ACTION_ONE_LINE => self.flip_one_line(),
            switcher::ACTION => self.switch_pressed(),
            notice::ACTION => self.open_waiting(),
            answer::ACTION => self.answer_on_card(),
            _ => {}
        }
    }

    fn on_hotkeys_bound(&mut self, keys: &[(u32, String)]) {
        let text = |id: u32| {
            keys.iter()
                .find(|(action, _)| *action == id)
                .map(|(_, keys)| keys.clone())
                .unwrap_or_default()
        };
        token_mark::set_keys(&text(ACTION_TOKEN_MARK), &text(ACTION_TOKEN_COUNTS));
        self.notice.keys = text(answer::ACTION);
        self.switch_keys(&text(switcher::ACTION));
        let actions = self.hotkey_actions().into_iter();
        let named = actions.map(|action| (action.label.to_string(), text(action.id)));
        if let Ok(mut shared) = self.shared.lock() {
            shared.hotkeys = named.filter(|(_, keys)| !keys.is_empty()).collect();
        }
    }

    fn on_windows_message(&mut self, msg: u32, wparam: usize, _lparam: isize) {
        if msg == WM_ENDSESSION && wparam != 0 {
            self.save_last_list();
        }
        if msg == host::PLUGIN_POST && wparam == TRAY_POST_ID {
            self.publish_tray();
        }
        self.on_tray_timer(msg, wparam);
        self.on_notice_message(msg, wparam);
        self.on_link_message(msg, wparam);
        self.on_switch_message(msg, wparam);
        if msg == host::PLUGIN_POST && wparam == measure::POST_ID {
            measure::on_post(self);
        }
        if msg == host::PLUGIN_POST && wparam == open_app::NOTICE_POST_ID {
            open_app::show_pending();
        }
        if msg == host::PLUGIN_POST && wparam == open_app::RENAME_POST_ID {
            open_app::ask_pending_rename(ID);
        }
    }

    fn tray_actions(&self) -> Vec<TrayAction> {
        vec![TrayAction {
            id: ACTION_OPEN,
            label: app().list_name,
        }]
    }

    fn on_tray_action(&mut self, action_id: u32) {
        if action_id == ACTION_OPEN {
            self.open();
        }
        self.tray_pick(action_id);
    }

    fn own_tray_menu(&self) -> Vec<MenuItem> {
        self.tray_menu()
    }

    fn on_own_tray_click(&mut self) {
        self.tray_click();
    }

    fn palette_commands(&self) -> Vec<PaletteCommand> {
        let mut commands = vec![
            PaletteCommand {
                id: COMMAND_TERMINAL,
                name: "open-terminal",
                risk: Risk::Medium,
                label: TERMINAL_COMMAND,
                hint: "",
                words: "ssh server homelab shell",
                confirm: "",
                list: true,
                toggle: None,
            },
            PaletteCommand {
                id: COMMAND_QUICK,
                name: "quick-settings",
                risk: Risk::Low,
                label: "Fleet: Quick settings",
                hint: "Fade, stay on top, mini mode and what each row shows",
                words: "options preferences fade opacity",
                confirm: "",
                list: false,
                toggle: None,
            },
            PaletteCommand {
                id: COMMAND_SHOW,
                name: "show-chat-in-claude-app",
                risk: Risk::Medium,
                label: "Fleet: Show the picked chat in the Claude app",
                hint: "The main Claude window shows the chat picked in Fleet",
                words: "open chat main window desktop",
                confirm: "",
                list: false,
                toggle: None,
            },
            PaletteCommand {
                id: COMMAND_PIN,
                name: "stay-on-top",
                risk: Risk::Low,
                label: "Fleet: Stay on top",
                hint: "Keep Fleet above other windows, or stop doing that",
                words: "pin always on top float",
                confirm: "",
                list: false,
                toggle: None,
            },
            tray_home::button_command(),
            token_mark::command(token_mark::Asked::Flip),
            token_mark::command(token_mark::Asked::Counts),
            notice::command(),
            answer::command(),
        ];
        if is_the_app() {
            commands.push(copy::empty_command());
        }
        for command in &mut commands {
            command.label = app().list_label(command.label);
            command.hint = app().list_label(command.hint);
        }
        commands
    }

    fn on_palette_command(&mut self, id: u32) {
        if let Some(asked) = token_mark::asked_by(id) {
            token_mark::run(&self.shared, asked);
            return;
        }
        if id == notice::COMMAND_ID {
            self.open_waiting();
            return;
        }
        if id == answer::COMMAND_ID {
            self.answer_on_card();
            return;
        }
        if id == copy::COMMAND_EMPTY {
            if let Ok(mut shared) = self.shared.lock() {
                copy::start_empty(&mut shared);
            }
            return;
        }
        if id == COMMAND_PIN {
            let on = self.shared.lock().ok().map(|mut shared| {
                shared.settings.stay_on_top = !shared.settings.stay_on_top;
                shared.settings.stay_on_top
            });
            if let Some(on) = on {
                host::save_setting(ID, STAY_ON_TOP_KEY, Value::Bool(on));
            }
            return;
        }
        if id == COMMAND_BUTTON {
            self.flip_button();
            return;
        }
        if id == COMMAND_SHOW {
            let picked = self.shared.lock().ok().and_then(|s| s.picked.clone());
            match picked {
                Some((chat, title)) => open_app::show_in_app(&chat, &title),
                None => host::notify(
                    app().list_name,
                    &app().list_words("Fleet: pick a chat first."),
                ),
            }
            return;
        }
        if id != COMMAND_QUICK {
            return;
        }
        if let Ok(mut shared) = self.shared.lock() {
            shared.quick_wanted = true;
            shared.keep_open = true;
        }
        self.open();
    }

    fn command_list(&mut self, kind: ActionKind, action_id: u32) -> Option<SubList> {
        (kind == ActionKind::Palette && action_id == COMMAND_TERMINAL)
            .then(|| terminal_list(&self.servers()))
    }

    fn on_list_pick(&mut self, kind: ActionKind, action_id: u32, row: &str) {
        let listed = self.servers().iter().any(|server| server == row);
        if kind == ActionKind::Palette && action_id == COMMAND_TERMINAL && listed {
            servers::open_terminal(row, None);
        }
    }

    fn page_action(&self) -> Option<u32> {
        Some(ACTION_OPEN)
    }

    fn search_providers(&self) -> Vec<Box<dyn crate::search::SearchProvider>> {
        let state = self.home.state.clone();
        vec![Box::new(find::palette::Chats::new(
            self.shared.clone(),
            state,
        ))]
    }

    fn windows(&self) -> Vec<Box<dyn PluginWindow>> {
        let state = self.home.state.clone();
        vec![Box::new(window::DeckWindow::new(
            self.shared.clone(),
            state,
        ))]
    }

    fn on_prompt_answer(&mut self, prompt_id: u32, target: isize, text: &str) {
        if prompt_id == open_app::PROMPT_RENAME_CHAT {
            open_app::rename_answered(target, text);
        }
    }

    fn on_arrange_action(&mut self, action: &ArrangeAction) {
        let ArrangeAction::Activate(hwnd) = action else {
            return;
        };
        if instance::is_test() {
            log::info!("read-only test instance: switching to a Claude chat skipped");
            return;
        }
        if may_activate(*hwnd, &claude_windows::latest(), false) {
            window_actions::activate(*hwnd as HWND);
        }
    }

    fn teardown(&mut self) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.open = false;
        }
        self.switch_stop();
        self.stop_tray();
        self.notice_stop();
        self.link_stop();
        front::stop();
        monitor_keys::off("the plugin is off");
    }
}

/// The numbers come from QuickJump, another tool of WinCraft. Fleet has
/// them while WinCraft runs beside it with QuickJump on.
fn has_quick_numbers() -> bool {
    app().has_plugin("quick_jump") || quick_pins::held().is_some()
}

/// The names Windows knows the deck's windows by, for `core::outside_names`.
#[cfg(test)]
pub(crate) fn outside_names() -> [&'static str; 8] {
    [
        &notice::held_side::ANSWER_CLASS,
        &notice::side::LISTEN_CLASS,
        &notice::side::CARD_CLASS,
        &taskbar::APP_ID,
        &link_notice::LISTEN_CLASS,
        &link_notice::NOTICE_CLASS,
        &switcher::LIST_CLASS,
        &switcher::LISTEN_CLASS,
    ]
}

#[cfg(test)]
mod tests;
