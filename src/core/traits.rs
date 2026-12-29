use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};

use crate::core::config::PluginConfig;
use crate::core::saved_layout::{LayoutEdit, LayoutKept};
use crate::core::ui_bridge::HostChannel;
use crate::core::ui_bridge::{
    ActionKind, ArrangeAction, ArrangeDesktop, ArrangeGroup, ArrangeMonitor, ArrangeView,
    CommandDetails, LayoutAction, LayoutSnapshot, SubList, ToggleLook, ToggleState,
};
use crate::search::SearchProvider;

pub struct PluginMetadata {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub author: &'static str,
    pub version: &'static str,
    /// `include_str!("README.md")`, so a plugin without one fails to compile.
    pub readme: &'static str,
    /// One short word that groups the plugin on the Plugins page and in the
    /// store, such as "Windows" or "Input". Reuse a word another plugin
    /// already uses when it fits.
    pub category: &'static str,
    /// The icon on the plugin's tile and on its Hotkeys group, by its lucide
    /// name ("pin", "layout-grid"; see `ui::widgets::icons::Icon::named`).
    /// `None`, or a name WinCraft does not draw, shows the category's icon.
    pub icon: Option<&'static str>,
    /// A 16:9 picture for the plugin's tile, as a path inside the repository.
    /// `None` shows the category's icon instead.
    pub thumbnail: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: u32,
    pub vk: u32,
}

impl Hotkey {
    /// No keys: the default of an action that starts without a shortcut.
    pub const NONE: Hotkey = Hotkey {
        modifiers: 0,
        vk: 0,
    };

    pub fn is_none(self) -> bool {
        self.vk == 0
    }
}

pub struct HotkeyAction {
    pub id: u32,
    pub name: &'static str,
    pub label: &'static str,
    pub default: Hotkey,
}

pub struct TrayAction {
    pub id: u32,
    pub label: &'static str,
}

/// An on/off entry with a tick in the tray menu. Choosing it calls
/// `on_tray_action` with its id, which shares the tray ids' space.
pub struct TrayToggle {
    pub id: u32,
    /// Usually a fixed text; it may say more, such as "Keep awake until
    /// 15:30".
    pub label: std::borrow::Cow<'static, str>,
    pub on: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldKind {
    Toggle,
    Slider {
        min: f64,
        max: f64,
        step: f64,
    },
    Number {
        min: f64,
        max: f64,
    },
    Text,
    Choice(&'static [&'static str]),
    Path,
    /// A button with this text. Its row's help line can say the state the
    /// button changes. A click calls `on_button` with the field's key; no
    /// value is saved.
    Button(&'static str),
}

impl FieldKind {
    /// Listed on the About page so a plugin author can see what this build can
    /// draw without reading the source.
    pub const ALL: &'static [FieldKind] = &[
        FieldKind::Toggle,
        FieldKind::Slider {
            min: 0.0,
            max: 1.0,
            step: 0.05,
        },
        FieldKind::Number {
            min: 0.0,
            max: 100.0,
        },
        FieldKind::Text,
        FieldKind::Choice(&[]),
        FieldKind::Path,
        FieldKind::Button(""),
    ];

    pub fn name(&self) -> &'static str {
        match self {
            FieldKind::Toggle => "Toggle",
            FieldKind::Slider { .. } => "Slider",
            FieldKind::Number { .. } => "Number",
            FieldKind::Text => "Text",
            FieldKind::Choice(_) => "Choice",
            FieldKind::Path => "Path",
            FieldKind::Button(_) => "Button",
        }
    }
}

/// One editable option. The settings window draws the control from this, so a
/// plugin author never writes any UI code.
pub struct SettingField {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: FieldKind,
}

/// A small picture of one option of a `Choice` field, so the user sees what
/// the option does. It is window shapes in a 120 x 60 box; the settings
/// window draws them in the theme's colours, in order, so a later shape
/// covers an earlier one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sketch {
    pub shapes: &'static [SketchShape],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchShape {
    /// Left, top, width and height inside the 120 x 60 box.
    pub rect: [f32; 4],
    pub look: SketchLook,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchLook {
    /// A raised surface the other shapes sit on.
    Panel,
    /// Something in the background, drawn faintly.
    Faint,
    /// A window.
    Window,
    /// The window that has the selection, in the accent colour.
    Selected,
    /// A line of text.
    Text,
}

/// A setting whose key and text are only known while the plugin runs, such
/// as one per connected monitor. The key is a JSON pointer into the
/// plugin's settings ("/monitors/PHL 323E7/mode", each step made with
/// `config::pointer_token`), and the plugin says the current value itself.
pub struct DynamicField {
    pub key: String,
    pub label: String,
    pub help: String,
    pub kind: FieldKind,
    pub value: serde_json::Value,
}

/// How much a command can hurt, so an agent or a script knows when to stop
/// and ask. Constitution Principle 1 decides the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    /// Reads something, or is easy to undo.
    Low,
    /// A real change, and it can be undone.
    Medium,
    /// Cannot be undone, or surprises the user: it closes, moves or hides
    /// windows the user did not ask to touch, deletes, quits or uninstalls.
    /// A command with a `confirm` text is always High.
    High,
}

impl Risk {
    /// The word the agent door writes: "low", "medium" or "high".
    pub fn word(self) -> &'static str {
        match self {
            Risk::Low => "low",
            Risk::Medium => "medium",
            Risk::High => "high",
        }
    }
}

pub struct PaletteCommand {
    pub id: u32,
    /// A stable, lowercase slug, unique inside its plugin, such as
    /// "save-now". The public name is "<plugin id>.<name>". Agents and
    /// scripts call a command by it, so it never changes once released.
    pub name: &'static str,
    pub risk: Risk,
    pub label: &'static str,
    pub hint: &'static str,
    /// More words the palette finds the command by, split by spaces, such
    /// as "night light" for a dark-mode switch. Empty for none.
    pub words: &'static str,
    /// Not empty for a command that cannot be undone: the palette then
    /// asks for Enter twice within 5 s and shows this before the second,
    /// such as "Press Enter again to empty the Recycle Bin". A hotkey on
    /// it opens the palette on the command instead of running it.
    pub confirm: &'static str,
    /// Enter does not run the command but asks `command_list` for rows
    /// to pick from, and the pick goes to `on_list_pick`.
    pub list: bool,
    /// Set for a command that switches something on and off: the palette
    /// shows its state from `toggle_state`, and Enter flips it with the
    /// palette left open. A hotkey on it still runs it at once.
    pub toggle: Option<ToggleLook>,
}

/// What a plugin that keeps a window order shows in the Arrange strip.
pub struct WindowGroups {
    pub groups: Vec<ArrangeGroup>,
    pub desktops: Vec<ArrangeDesktop>,
    /// The group to show first, usually the front window's program.
    pub focus: usize,
    pub watched: Vec<String>,
    pub monitors: Vec<ArrangeMonitor>,
}

/// How the Arrange strip looks, from the plugin that decides when it opens.
pub struct StripLook {
    /// Whether resting the mouse on a card shows that window on its monitor.
    pub preview: bool,
    /// The view the user picked last. The strip saves a new pick as this
    /// plugin's `arrange_view` setting.
    pub view: ArrangeView,
    /// Whether the By monitor view shows its footer of key hints.
    pub hints: bool,
    /// Whether a strip opened from the taskbar of a monitor that is not the
    /// main one shows the toolbar (the app list and the view switch).
    pub toolbar_on_other_monitors: bool,
    /// Custom WindowDeck: the Claude desktop app's cards show each chat's
    /// status and age ("Claude card style" is not Off).
    pub claude_cards: bool,
    /// "Animate the Claude cards": the working ring turns.
    pub claude_animate: bool,
    /// "Open a group as" is "A fan", not a row centred on the stack.
    pub group_fan: bool,
    /// The saved groups of related windows while "Group related windows" is
    /// on; None while it is off, so the strip shows every window as a card.
    pub groups: Option<Vec<crate::core::deck_groups::DeckGroup>>,
}

/// A window a plugin draws itself with egui, such as a list it keeps. It
/// lives on the UI thread, like a search provider: share data with the
/// plugin through an `Arc<Mutex<…>>`, and wake the plugin with a message to
/// a window of its own.
pub trait PluginWindow: Send {
    /// Unique within the plugin; `host::show_window` names it.
    fn id(&self) -> &'static str;

    /// The plugin asked for the window with `host::show_window`.
    fn open(&mut self);

    /// The plugin asked for the window to go, or was switched off.
    fn close(&mut self);

    fn is_open(&self) -> bool;

    /// Draws the window's own viewport, every frame while it is open.
    fn show(&mut self, ctx: &egui::Context, frame: &WindowFrame);
}

/// What the UI thread gives a plugin's window to draw with.
pub struct WindowFrame {
    pub icon: Option<std::sync::Arc<egui::IconData>>,
    /// The palette's window, which the search for a viewport's own window
    /// skips (see `ui::settings::find_window`).
    pub palette_hwnd: isize,
    /// For the requests only the host thread can do, such as bringing the
    /// window to the front right after a hotkey.
    pub to_host: std::sync::Arc<HostChannel>,
    /// A newer version, "0.6.0", for a window with an update button
    /// (`HostRequest::UpdateFromWindow`); None when there is nothing to offer.
    pub update: Option<String>,
}

pub struct HostContext<'a> {
    pub hwnd: HWND,
    pub settings: &'a serde_json::Value,
}

pub trait WinCraftPlugin {
    fn metadata(&self) -> PluginMetadata;

    fn default_settings(&self) -> serde_json::Value {
        serde_json::json!({})
    }

    /// Rewrites stored settings from an older version, before the plugin
    /// starts. Called at every start after missing keys were filled in from
    /// `default_settings`; the host saves the file afterwards.
    fn migrate_settings(&self, settings: &mut serde_json::Value) {
        let _ = settings;
    }

    /// Rewrites stored hotkeys from an older version, as `migrate_settings`
    /// does for settings: `hotkeys` maps each action's name to its keys as
    /// config text. A plugin that keeps a note that it already did this
    /// writes it to `settings`. The host saves the file afterwards.
    fn migrate_hotkeys(
        &self,
        hotkeys: &mut std::collections::BTreeMap<String, String>,
        settings: &mut serde_json::Value,
    ) {
        let _ = (hotkeys, settings);
    }

    /// The plugin this one was split out of, if any. The first time this
    /// plugin starts, when it has no settings file yet, `take_over` gets
    /// that plugin's stored settings and hotkeys.
    fn split_from(&self) -> Option<&'static str> {
        None
    }

    /// Moves what this plugin now owns out of `old`, the stored config of
    /// the `split_from` plugin, into `new`, and decides whether `new` starts
    /// on. Runs once, before `migrate_hotkeys`; the host saves both files.
    /// Returns whether anything was moved.
    fn take_over(&self, old: &mut PluginConfig, new: &mut PluginConfig) -> bool {
        let _ = (old, new);
        false
    }

    fn init(&mut self, ctx: &HostContext) -> Result<(), String>;

    fn hotkey_actions(&self) -> Vec<HotkeyAction> {
        Vec::new()
    }

    fn on_hotkey(&mut self, action_id: u32) {
        let _ = action_id;
    }

    /// The keys each hotkey action has, as the user set them ("Win+Alt+Q",
    /// "Win+Alt+K, J", or empty for none), right after `init`. A plugin
    /// that names its keys on screen keeps them; a change starts the plugin
    /// again, so this comes again too.
    fn on_hotkeys_bound(&mut self, keys: &[(u32, String)]) {
        let _ = keys;
    }

    fn on_windows_message(&mut self, msg: u32, wparam: WPARAM, lparam: LPARAM) {
        let _ = (msg, wparam, lparam);
    }

    /// Explorer restarted and built a new taskbar. It is still being filled
    /// when this arrives, so wait a few seconds before touching its buttons.
    fn on_taskbar_created(&mut self) {}

    fn tray_actions(&self) -> Vec<TrayAction> {
        Vec::new()
    }

    fn on_tray_action(&mut self, action_id: u32) {
        let _ = action_id;
    }

    /// Ticked entries for the tray menu, shown after the plugin's first
    /// tray action. For a setting people switch often.
    /// The menu of the plugin's own tray icon (`host::set_own_tray`), built
    /// when it is right-clicked. A pick comes back through `on_tray_action`.
    fn own_tray_menu(&self) -> Vec<crate::core::tray::MenuItem> {
        Vec::new()
    }

    /// The plugin's own tray icon was clicked with the left button.
    fn on_own_tray_click(&mut self) {}

    fn tray_toggles(&self) -> Vec<TrayToggle> {
        Vec::new()
    }

    fn settings_fields(&self) -> Vec<SettingField> {
        Vec::new()
    }

    /// The group a field of `settings_fields` belongs to, by its key: the
    /// settings page puts a heading with this name above the first field of
    /// each group. None keeps the field under "Settings".
    fn settings_group(&self, _key: &str) -> Option<&'static str> {
        None
    }

    /// Pictures for a `Choice` field of `settings_fields`, by its key: one
    /// per option, in the options' order. The settings page shows them
    /// under the row and marks the chosen one. Empty (the default), or a
    /// count that does not match the options, shows no pictures.
    fn choice_sketches(&self, _key: &str) -> &'static [Sketch] {
        &[]
    }

    /// Whether the field of `settings_fields` with this key is greyed out
    /// on the settings page while the plugin's settings are `settings`:
    /// another field makes it count for nothing now. It still shows.
    fn field_greyed(&self, _key: &str, _settings: &serde_json::Value) -> bool {
        false
    }

    /// Settings drawn after `settings_fields`, built from what the plugin
    /// sees now. Asked each time the settings window gets fresh data.
    fn dynamic_fields(&self) -> Vec<DynamicField> {
        Vec::new()
    }

    /// The user clicked the `Button` field with this key on the settings
    /// page. Call `host::plugin_changed()` when its row should change.
    fn on_button(&mut self, key: &str) {
        let _ = key;
    }

    /// Whether the plugin just put other files in place of its settings
    /// file and the host's (a copy from another app). Asked after a button;
    /// the host then reads both files again.
    fn settings_replaced(&mut self) -> bool {
        false
    }

    /// What a reset of this plugin's page would throw away for good, beside
    /// its settings and hotkeys. An agent may not reset the page then.
    fn reset_loses(&self) -> Option<&'static str> {
        None
    }

    /// Called with the whole settings object after the user changes one value.
    /// Return true if the change was applied live; returning false tells the
    /// host to stop and start the plugin instead.
    fn on_settings_changed(&mut self, settings: &serde_json::Value) -> bool {
        let _ = settings;
        false
    }

    /// Extra palette entries. Hotkey and tray actions are listed automatically,
    /// so most plugins need nothing here.
    fn palette_commands(&self) -> Vec<PaletteCommand> {
        Vec::new()
    }

    fn on_palette_command(&mut self, id: u32) {
        let _ = id;
    }

    /// Extra sources of palette results, such as a list of bookmarks. Asked
    /// once at startup whether the plugin is on or not; the palette asks a
    /// provider for rows only while its plugin is on. The provider is moved
    /// to the UI thread and queried there on every keystroke.
    fn search_providers(&self) -> Vec<Box<dyn SearchProvider>> {
        Vec::new()
    }

    /// Windows the plugin draws itself, asked once at startup whether the
    /// plugin is on or not, and moved to the UI thread. `host::show_window`
    /// opens one; the host closes them all when the plugin is switched off.
    fn windows(&self) -> Vec<Box<dyn PluginWindow>> {
        Vec::new()
    }

    /// One line shown under the description on the plugin's page, for state
    /// the user should see without opening the log. Call
    /// `host::plugin_changed()` when it changes.
    fn status(&self) -> Option<String> {
        None
    }

    /// A second line for one of the plugin's palette entries, such as the
    /// state it would change. Asked each time the palette's list is rebuilt;
    /// call `host::plugin_changed()` when the answer changes.
    /// What the palette's inspector shows while one of your command rows
    /// is selected, read at that moment: the state the command would
    /// change and what Enter does now. Keep it quick; it runs on the host
    /// thread while the user waits.
    fn command_details(&mut self, kind: ActionKind, action_id: u32) -> Option<CommandDetails> {
        let _ = (kind, action_id);
        None
    }

    /// The state of one of your commands with `toggle` set, read each time
    /// the palette opens and right after the command ran from it. Read
    /// it fresh, never from what the last run did. Keep it quick: it runs
    /// on the host thread. None shows "State unknown".
    fn toggle_state(&mut self, kind: ActionKind, action_id: u32) -> Option<ToggleState> {
        let _ = (kind, action_id);
        None
    }

    /// The rows of a command with `list: true`, read when the user presses
    /// Enter on it.
    fn command_list(&mut self, kind: ActionKind, action_id: u32) -> Option<SubList> {
        let _ = (kind, action_id);
        None
    }

    /// A row of that list was picked; `row` is its id.
    fn on_list_pick(&mut self, kind: ActionKind, action_id: u32, row: &str) {
        let _ = (kind, action_id, row);
    }

    fn palette_subtitle(&self, kind: ActionKind, action_id: u32) -> Option<String> {
        let _ = (kind, action_id);
        None
    }

    /// The keys that reach a tray or palette command, written as a
    /// shortcut such as "Win+`, A" (two presses in a row), for the palette
    /// to draw as keycaps with "then" between the presses. None for none.
    fn palette_keys(&self, kind: ActionKind, action_id: u32) -> Option<String> {
        let _ = (kind, action_id);
        None
    }

    /// The name of its settings page in an app that is this plugin alone.
    /// The plugin's own name is the app's there, and says nothing.
    fn page_name(&self) -> &'static str {
        self.metadata().name
    }

    /// The app that is this plugin alone was started a second time: show
    /// its window.
    fn on_started_again(&mut self) {}

    /// The app that is this plugin alone restarts for an update: what
    /// `show_again` needs to show its window as it is now. None when the
    /// window does not show.
    fn shown_now(&self) -> Option<String> {
        None
    }

    /// The start after that update, with what `shown_now` said.
    fn show_again(&mut self, _what: &str) {}

    /// What the plugin was called before, split by spaces. The palette and
    /// the settings search find all of it by these words too, without
    /// showing them.
    fn former_name(&self) -> &'static str {
        ""
    }

    /// More words the palette finds a hotkey or tray command by, split by
    /// spaces, such as a plugin's old name. Palette commands carry their
    /// own `words`.
    fn search_words(&self, kind: ActionKind, action_id: u32) -> &'static str {
        let _ = (kind, action_id);
        ""
    }

    /// One of the plugin's hotkey actions, or failing that one of its
    /// palette commands, shown as a button on its page.
    fn page_action(&self) -> Option<u32> {
        None
    }

    /// Groups for the Arrange strip, for a plugin that keeps a window order,
    /// or that lists the windows itself while none is on. The host asks a
    /// plugin that keeps an order first (it is not the one that answers
    /// `strip_look`), when the strip opens and after every change;
    /// `host::open_arrange()` opens it from a plugin callback.
    fn window_groups(&mut self) -> Option<WindowGroups> {
        None
    }

    /// How the strip looks, for the plugin that decides when it opens. The
    /// strip opens only while a plugin that answers this is on.
    fn strip_look(&self) -> Option<StripLook> {
        None
    }

    /// The strip asked for something to be done with one window.
    fn on_arrange_action(&mut self, action: &ArrangeAction) {
        let _ = action;
    }

    /// The saved windows for the Layout page, for a plugin that keeps a
    /// layout. The host asks while the page is open.
    fn layout_snapshot(&mut self) -> Option<LayoutSnapshot> {
        None
    }

    /// The Layout page asked for something to be done.
    fn on_layout_action(&mut self, action: &LayoutAction) {
        let _ = action;
    }

    /// An agent changes the saved layout. The answer is what the notice's
    /// Undo needs, or why nothing was changed. No window may move here.
    fn edit_layout(&mut self, edit: &LayoutEdit) -> Result<LayoutKept, String> {
        let _ = edit;
        Err("this plugin keeps no layout".to_string())
    }

    /// The answer to a question the plugin asked with `host::ask`: the
    /// prompt's id and target, and the text typed, which may be empty.
    fn on_prompt_answer(&mut self, prompt_id: u32, target: isize, text: &str) {
        let _ = (prompt_id, target, text);
    }

    fn teardown(&mut self) {}
}

#[cfg(test)]
mod tests;
