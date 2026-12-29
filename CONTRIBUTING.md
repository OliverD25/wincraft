# Adding a plugin to WinCraft

Before you start, read [CONSTITUTION.md](CONSTITUTION.md): one page with
WinCraft's goal and seven principles. A change that fits them is easy to
review and merge. A short path for a first contribution:

1. Pick an issue labelled `good first issue`, or open one to describe your
   idea first.
2. Fork the repo, then turn on the pre-push check once:
   `git config core.hooksPath .githooks`.
3. Make the change, and run `tools\check.ps1` (or `tools/check.sh`).
4. Open a pull request; its template lists what to check.

Everything a feature needs — the tray icon, the hidden window, global hotkeys,
config storage, logging, the settings page and the palette entries — already
belongs to the host. A plugin says what it wants and gets called back. It never
creates a tray icon, a message loop, or a line of UI code.

## Naming

A mini program inside WinCraft is a plugin. Use the word plugin in code, docs, UI and config. The word module is only for Rust mod files.

## The checklist

1. Create `src/plugins/<your_id>/mod.rs`.
2. Write `src/plugins/<your_id>/README.md`. It is loaded with `include_str!`,
   so a plugin without one does not compile. It is shown on the plugin's page
   and in the store.
3. Implement `WinCraftPlugin` (see below).
4. Add `settings_fields()` if your plugin has options.
5. Add one line to `wincraft()` in
   [`src/plugins/mod.rs`](src/plugins/mod.rs).
6. Run `wincraft --write-plugin-index` from the repo root to regenerate
   `plugins.json`, and commit the result. A test compares the committed file
   with what your build produces, so forgetting this fails CI.
7. Open a pull request. CI must be green.

Use the same short lowercase id everywhere: the folder name, `id` in
`PluginMetadata`, and the file name under `plugins\`.

## Category and picture

The Plugins page and the Plugin Store show every plugin as a tile, with chips
that filter the tiles by category. Three fields of `PluginMetadata` feed them:

- `category` is one short word, such as `Monitors`, `Keyboard`, `Windows` or
  `Input`. Reuse a word another plugin already uses when it fits, so the chip
  row stays short. An empty category is shown as `Other`.
- `icon` is `None`, or the lucide name of the icon on the plugin's tile and
  on its group on the Hotkeys page, such as `Some("pin")`. The names WinCraft
  draws are in `Icon::NAMED` in `src/ui/widgets/icons.rs`. With `None`, or a
  name not in that list, the category's icon shows. It is written to
  `plugins.json` for the store.
- `thumbnail` is `None`, or the path of a 16:9 picture inside the repository.
  It is written to `plugins.json` for the store. The tiles do not draw it yet,
  because WinCraft has no image decoder; they show the plugin's icon.

Both fields are copied into `plugins.json` by `wincraft --write-plugin-index`.
An index file without them still reads, and its plugins land under `Other`.

## A whole plugin

```rust
use crate::core::traits::{
    FieldKind, HostContext, PluginMetadata, SettingField, TrayAction, WinCraftPlugin,
};

#[derive(Default)]
pub struct Hello {
    greeting: String,
}

impl Hello {
    pub fn new() -> Self {
        Self::default()
    }
}

impl WinCraftPlugin for Hello {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            id: "hello",
            name: "Hello",
            description: "Says hello in the log.",
            author: "you",
            version: "1.0.0",
            readme: include_str!("README.md"),
            category: "Input",
            icon: None,
            thumbnail: None,
        }
    }

    fn default_settings(&self) -> serde_json::Value {
        serde_json::json!({ "greeting": "hello" })
    }

    fn settings_fields(&self) -> Vec<SettingField> {
        vec![SettingField {
            key: "greeting",
            label: "Greeting",
            help: "What to write in the log.",
            kind: FieldKind::Text,
        }]
    }

    fn init(&mut self, ctx: &HostContext) -> Result<(), String> {
        self.greeting = ctx.settings["greeting"].as_str().unwrap_or("hello").to_string();
        Ok(())
    }

    fn on_settings_changed(&mut self, settings: &serde_json::Value) -> bool {
        self.greeting = settings["greeting"].as_str().unwrap_or("hello").to_string();
        true
    }

    fn tray_actions(&self) -> Vec<TrayAction> {
        vec![TrayAction { id: 1, label: "Say hello" }]
    }

    fn on_tray_action(&mut self, action_id: u32) {
        if action_id == 1 {
            log::info!("{}", self.greeting);
        }
    }
}
```

That plugin now has a settings page, a palette entry, a tray item and a config
file, without a single line of egui.

## Settings without UI code

Return a `SettingField` per option and WinCraft draws the control, saves the
value to your plugin's file, and hands you the whole settings object through
`on_settings_changed`. Return `true` if you applied the change live; return
`false` and the host stops and starts your plugin instead, which is always
correct and merely slower.

| `FieldKind` | Control |
|---|---|
| `Toggle` | On/off switch |
| `Slider { min, max, step }` | Slider with the value shown |
| `Number { min, max }` | Box you type a number into, kept between `min` and `max` |
| `Text` | One-line text box |
| `Choice(&["a", "b"])` | Segmented control for up to 4 options, a dropdown for 5 or more |
| `Path` | One-line text box for a file path, with a Browse… button |
| `Button("Text")` | A button; a click calls `on_button(key)` and saves nothing. Its help line can say the state it changes |

The About page lists the kinds the build you are running can draw.

## What the host does for you

| Trait item | When the host calls it |
|---|---|
| `metadata` | Any time it needs your id, name, version or README. Keep it cheap. |
| `default_settings` | At startup, to fill missing keys in your config file. |
| `migrate_settings(settings)` | At startup, right after missing keys were filled in, to rewrite values an older version stored. The host saves the file afterwards. |
| `settings_fields` | When drawing your settings page. |
| `dynamic_fields` | When drawing your settings page, after `settings_fields`. For settings that depend on what the plugin sees, such as one per connected monitor: the key is a JSON pointer into your settings (`/monitors/PHL 323E7/mode`, each step made with `config::pointer_token`), and you give the current value. The host writes the chosen value at that place. |
| `choice_sketches` | When drawing your settings page. Small pictures for a `Choice` field, one per option in the options' order: window shapes in a 120 x 60 box (`SketchShape`, each with a look such as `Window` or `Selected`). The settings window draws them in the theme's colours under the row and marks the chosen option. WindowDeck's "Open a group as" is the example (`src/plugins/window_deck/sketches.rs`). |
| `migrate_hotkeys(hotkeys, settings)` | At startup, right before `migrate_settings`, to move stored keys an older version wrote, such as an old default that another plugin now uses. Keep a note in `settings` if it must happen only once. |
| `init` | When the plugin is switched on. Return `Err` and the host logs it, shows a tray notification and leaves the plugin off. |
| `on_settings_changed` | After the user changes one of your settings. |
| `hotkey_actions` | To register your hotkeys, and to list them in the palette and on your page. |
| `on_hotkey(id)` | When one of your hotkeys is pressed. |
| `on_hotkeys_bound(keys)` | Right after `init`, with the keys each of your hotkey actions has, as the user set them (`"Win+Alt+Q"`, `"Win+Alt+K, J"`, or empty for none). Keep them if you name your keys on screen; a change starts your plugin again. |
| `on_taskbar_created` | When Explorer restarts and builds a new taskbar. It is still empty then, so wait a few seconds before touching its buttons. |
| `tray_actions` | Every time the tray menu opens. Only your **first** tray action goes into the tray menu; every tray action appears in the palette. |
| `on_tray_action(id)` | When your menu entry or its palette entry is chosen. |
| `tray_toggles` | Every time the tray menu opens. Ticked on/off entries, shown after your first tray action, for a setting people switch often. Choosing one calls `on_tray_action` with its id, so keep it apart from your tray action ids (and below 100). Call `host::save_setting` to keep the new value. |
| `palette_commands` | For entries that are neither a hotkey nor a tray item. `words` holds more words the palette finds the entry by, split by spaces, such as `"night light"` for a dark-mode switch. `confirm`, when not empty, makes the palette ask for Enter twice within 5 s and shows that text before the second; use it for a command that cannot be undone. A hotkey on such a command opens the palette on it instead of running it. |
| `command_list(kind, id)` / `on_list_pick(kind, id, row)` | For a palette command with `list: true`: when the user presses Enter on it, its rows (a `SubList` of `ListRow`s, each with an id, a title, a detail, an optional confirm text for Enter twice, and a `current` mark). The palette shows them in place, filters them as the user types, and calls `on_list_pick` with the picked row's id. |
| `toggle_state(kind, id)` | For a palette command with `toggle` set (its on and off icons, as Lucide names `Icon::named` knows, and its tile colour when on): its state now, as a `ToggleState` with on, off or no switch and a line of words such as "Hidden files are shown". Asked each time the palette opens and right after the command ran from the palette, never in the background; read it fresh every time. The row shows a state tile and a switch, and Enter flips it with the palette left open. None shows "State unknown". |
| `command_details(kind, id)` | When one of your command rows becomes selected in the palette, once per selection, never in the background. A status line ("Now: Dark · Enter switches to Light") and name/value lines for the inspector. Keep it quick: it runs on the host thread while the user waits. |
| `on_palette_command(id)` | When one of those is chosen. |
| `search_providers` | Once at startup, whether the plugin is on or not. Extra sources of palette results; see below. |
| `windows` | Once at startup, whether the plugin is on or not. Windows your plugin draws itself with egui; see below. |
| `status` | When building your page. One line under your description; call `host::plugin_changed()` when it changes. |
| `page_action` | When building your page. One of your hotkey actions, or failing that one of your palette commands, shown as a button under the status line. |
| `palette_subtitle(kind, id)` | Each time the palette's list is rebuilt. A second line under one of your palette entries, such as the state the command would change; `kind` says whether `id` is a hotkey, tray or palette id, because those numbers can overlap. Return `None` for no subtitle, and call `host::plugin_changed()` when the answer changes. |
| `window_groups` | When the Arrange strip (WindowDeck) opens (`host::open_arrange()`) and after every change made in it. A plugin that keeps a window order (LayoutKeeper) is asked first; while none is on, the plugin that decides when the strip opens (WindowDeck) lists the open windows itself. |
| `strip_look` | When the strip opens and after every change made in it: whether a rest on a card previews the window, and the view. Only for the plugin that decides when the strip opens (WindowDeck); while no such plugin is on, the strip never opens. The strip saves the view the user picks as that plugin's `arrange_view` setting. |
| `split_from` / `take_over(old, new)` | Once, at the first start of a plugin that was split out of another one (it has no settings file yet): `take_over` moves its settings and hotkeys out of the other plugin's stored config and decides whether it starts on. WindowDeck uses it for what it took from LayoutKeeper. |
| `on_arrange_action(action)` | When the user does something in the Arrange strip: activates a window, drags windows into a new order inside a taskbar group, moves a window to another desktop, or closes it. Rename and Clear name on a card go to WindowNamer instead, whichever plugin draws the strip. |
| `layout_snapshot` | While the Layout page is open, every two seconds: the plugin's saved windows, grouped by app. Only for plugins that keep a saved layout. |
| `on_layout_action(action)` | When the user does something on the Layout page: picks another desktop for a saved window, forgets a closed one, or asks to restore or save now. |
| `on_prompt_answer(id, target, text)` | When the user answers a question the plugin asked with `host::ask`: see below. |
| `on_windows_message` | On `WM_DISPLAYCHANGE`, `WM_SETTINGCHANGE`, `WM_POWERBROADCAST`, `WM_TIMER`, `WM_WTSSESSION_CHANGE` (Windows locked or unlocked; `wparam` is `WTS_SESSION_LOCK` and so on), `WM_QUERYENDSESSION` and `WM_ENDSESSION`. The two session messages arrive while every program is still open; the host answers `WM_QUERYENDSESSION` with TRUE itself. |
| `teardown` | When the plugin is switched off and at exit. Release every window and handle here. |

Hotkey and tray actions appear in the command palette automatically. You only
need `palette_commands` for something that has neither. The tray menu stays
short on purpose: it shows each plugin's first tray action, and the rest are
reached through the palette.

Every palette command also needs a `name` and a `risk`. The `name` is a
lowercase slug unique inside your plugin, such as `"save-now"` or
`"toggle-dark-mode"`; agents and scripts call the command as
`<plugin id>.<name>`, so a released name never changes. The `risk` is `Low`
for a command that only reads or is easy to undo, `Medium` for a real change
that can be undone, and `High` for one that cannot be undone or could
surprise the user: it closes, moves or hides windows they did not ask to
touch, deletes, or quits (Principle 1). A command with a `confirm` text must
be `High`; a test checks it.

Agents reach every palette command, settings field (a `Button` field too,
and the dynamic ones) and hotkey action of your plugin by itself, with
`wincraft cmd run`, `setting set|press` and `hotkey set`: you write no
extra code. The parity test (`cargo test parity`, in
`src/core/host/agent/parity.rs`) runs the agent door against every plugin
and fails with the name that has no door. A command that asks for a pick
from a list (`list: true`), a `High` one, and a button whose key or label
says reset, clear, delete, forget or connect are refused to agents on
purpose; the test accepts exactly those refusals.

`wincraft setting reset <plugin>` sets your page back to its defaults, and its
Undo puts every setting and hotkey back. If a reset of your plugin loses
something that is not in its settings file, say so in `reset_loses`; agents
are then refused.

`hotkey set` changes the keys of a hotkey action, but no agent can press it.
What the hotkey does needs a palette command too, and so does a tray item: name
that command in `src/core/agent_coverage/keys.rs`, or a test fails.

An action that only a screen has (a menu row, a button, a drag) needs its own
command. `cargo test agent_coverage` names each action and each label of
`docs/ui-map.md` that has none: build the command and give it a row in
`src/core/agent_coverage/`. A label that only looks or moves around goes under
`[moves]` or `[text]` in `labels.txt` there; `tools/agent-gaps.txt` never gets
a new name.

`host::notify(title, text)` shows a tray balloon. It is safe to call from any
callback: the balloon appears once the host's message loop comes round.

`host::save_setting(plugin_id, key, value)` changes one of your own settings
and saves it, as if the user had changed it on your page; you hear of it
through `on_settings_changed`. Use it for a tray toggle or a palette command
that flips a setting.

`host::open_arrange_at(app, button)` opens the Arrange strip on an app,
centred above its taskbar button, without taking the keyboard from the
window in front; `host::close_arrange()` closes the strip. WindowDeck's
hover strip uses them.

`host::set_tray_tip(Some(text))` sets the tray icon's tooltip (Windows keeps
the first 127 characters) and `host::set_tray_tip(None)` puts the plain name
back. It is safe to call from any callback too.

`host::set_own_tray(id, Some(OwnTray { icon, tip, badge }))` gives your
plugin a tray icon of its own, beside WinCraft's: your square RGBA picture,
scaled to the tray's size, a tooltip that names your plugin, and a red count
badge when `badge` is above 0 ("9+" above 9). `None` removes it; the host
also removes it when your plugin is switched off or WinCraft quits. A left
click calls `on_own_tray_click`; a right click shows the menu that
`own_tray_menu` returns at that moment, and a pick calls `on_tray_action`
with the entry's id. Fleet uses it for "Live in the tray".

`host::open_palette_with(text)` opens the palette with `text` in its box,
prefix and all, as if typed: Bitwarden's hotkey opens it on `bw `. Nothing
runs. Safe to call from any callback.

`host::ask(prompt)` opens the palette as a one-line text box: a `Prompt`
names your plugin, your own number for the question, what it is about (a
`target`, such as a window handle), the chip before the box, the grey text in
the empty box, the text to start with (selected, so typing replaces it) and
what Enter does with some text and with none. When the user presses Enter,
the text comes back through `on_prompt_answer`; Esc sends nothing.
WindowNamer's rename box works this way. Like `notify`, it is safe to call
from any callback.

## A window of your own

Most plugins need no window: settings, the tray, the palette and the
notices are the host's. When yours keeps a list that people browse and
edit, such as QuickJump's Quick access window, return a `PluginWindow` from
`windows()`. Like a search provider it is made once at startup and moved to
the UI thread, so share data with your plugin through an `Arc<Mutex<…>>`
and wake your plugin with a message to a window of its own.
`host::show_window(plugin_id, window_id)` opens it from any callback, and
the host closes every window of a plugin that is switched off. Its `show`
runs every frame while `is_open` says so, and draws its own viewport with
`ctx.show_viewport_deferred`; `WindowFrame` gives it the app icon, the
palette's handle (to find its own window with `ui::settings::find_window`)
and the channel to the host, for `HostRequest::FocusWindow`. The widgets in
`ui::widgets`, the theme tokens and `ui::dwm_thumbs` are there to reuse.

## Window titles

WindowNamer can put a user's name on another app's window. Read titles
through the two functions made for it, never with `GetWindowTextW`:

- `windows_list::window_text(hwnd)` is the app's own title, also for a
  renamed window. Use it for anything that identifies or matches windows:
  saved state, rules, lookups.
- `window_names::display_title(hwnd)` is what the user should read: the name
  when there is one. Use it for labels.

## Adding a source of palette results

Commands are for things your plugin *does*. When it has things to *find* — a
list of bookmarks, recent files, saved layouts — give it a search provider.
The palette asks every provider on each keystroke and merges the rows; a
provider can also own a prefix so that typing it sends the search there alone.
WinCraft's own apps, windows, folders, calculator and web search are providers
too, in `src/search/providers/`; read one of them before writing yours.

```rust
use crate::search::{Action, Choice, Context, Query, ResultItem, SearchProvider};
use crate::ui::fuzzy;

struct Bookmarks {
    urls: Vec<(String, String)>,
}

impl SearchProvider for Bookmarks {
    fn id(&self) -> &'static str { "bookmarks" }
    fn name(&self) -> &'static str { "Bookmarks" }
    fn description(&self) -> &'static str { "Open a saved address" }
    fn default_prefix(&self) -> Option<&'static str> { Some("*") }

    fn query(&mut self, query: &Query, _context: &Context) -> Vec<ResultItem> {
        self.urls
            .iter()
            .filter_map(|(name, url)| {
                let score = fuzzy::score(&query.text, name)?;
                Some(ResultItem {
                    group: "Bookmarks".to_string(),
                    title: name.clone(),
                    subtitle: url.clone(),
                    score,
                    enter: Some(Choice {
                        label: "Open".to_string(),
                        action: Action::OpenUrl(url.clone()),
                    }),
                    ..Default::default()
                })
            })
            .take(query.limit)
            .collect()
    }
}

// In your plugin:
fn search_providers(&self) -> Vec<Box<dyn SearchProvider>> {
    vec![Box::new(Bookmarks { urls: load_bookmarks() })]
}
```

What to know:

- **The provider lives on the UI thread**, not with your plugin. It is moved
  there at startup, which is why the trait needs `Send`. It cannot call your
  plugin; give it the data it needs when you create it, or share it through an
  `Arc<Mutex<…>>` that your plugin updates.
- **`query` runs on every keystroke** and must answer in a millisecond or two.
  Answer from memory. If you have to read something slow, do it on your own
  thread and let `query` read the result, as the apps provider does with the
  Start menu.
- **It is only asked while your plugin is on.**
- **A row's keys** are `enter`, `shift_enter`, `ctrl_enter`, `tab` and
  `show` (`Ctrl+O`, for a fuller view of the row). Actions with no key go in
  `more`, reached with `→`. The
  `Action`s a row can carry are listed in `src/search/mod.rs`; the host runs
  most of them. `Action::Provider` comes back to your provider's `act()` on
  the UI thread, for work only it can do, such as starting a command whose
  output it then shows.
- **Work in the background** by answering `waiting()` while it runs and
  `has_news()` once it has something; the palette then asks `query` again.
  The drives list and the terminal work this way.
- **`blended()`** returns true to also answer searches typed without a prefix.
  Keep that for things people look for all the time, and limit yourself to
  `query.limit` rows so you do not bury the commands.
- **`private()`** returns true when what is typed behind your prefix, and
  your rows, must stay out of the detailed log, as for a password vault.
  Give such rows no `usage_key` either: picks and typed text are saved.
- **Rows can rank higher once picked.** Give a row a `usage_key` that
  stays the same for the same thing (a path, an id; never a title that
  changes) and the palette counts Enter on it and moves it up next time.
  The router adds your provider's id in front, so keys only need to be
  unique within your provider. Leave it `None` for rows that are answers
  rather than things, like a sum or a web search.
- **A provider can ask a question.** Return `Reply::Ask(Ask { .. })` from
  `act()` and the palette turns into a one-line box (the Ctrl+B bookmark box
  is one). The answer comes back to your `answered(payload, text, context)`,
  which returns another `Ask` when it needs more, such as a second Enter to
  confirm. `payload` is yours: it carries what the answer needs. The
  question is answered in the palette, with no trip through the host.
- **More keys on a row:** `bookmark` is the action for Ctrl+B, `delete` for
  Ctrl+Delete and `copy` for Ctrl+C (when nothing is selected in the box).
  The inspector lists every key a row has, the first being Enter, and the
  footer shows at most five of them with Esc last, so give each choice a
  short `label`: its first word is the Enter pill's verb ("Switch", "Copy").
- **An answer leads the list.** Set `answer` on a row that is worked out
  from the text, as the calculator's is: it goes first and its title is
  drawn large.
- **A scope word** is a short word that sends the search to you when a space
  follows it, such as `w` for windows. Return it from `scope()`; a word that
  is taken is not given twice, and the log says so.
- **Suggestions under an empty box.** `suggestions()` returns rows for
  "Recent and suggested". The palette shows the three picked most, and a row
  with `open` set even when it was never picked; keep `open` for open
  windows.
- **Users can move or switch off your prefix** in config.json under
  `search.prefixes`, keyed by your provider's `id`. If your default prefix is
  already taken, your provider gets none and the log says so.

## If your plugin opens a window

`on_hotkey` and `on_tray_action` are called while the host has its own state
mutably borrowed. Inside them your plugin may **create** a window, but it must
not do anything that reads the host back — `host::registered_hotkeys()` is the
one that will catch you out.

The way round it is one line. Create the window, then post it a message and do
the real work when that message arrives:

```rust
fn open(&mut self) {
    let hwnd = create_my_window();
    unsafe { PostMessageW(hwnd, WM_APP_MY_WORK, 0, 0) };
    self.window = Some(hwnd);
}
```

By the time `WM_APP_MY_WORK` comes back through the message loop the host is no
longer borrowed. The same applies to `WM_CREATE`, which `CreateWindowExW`
delivers before it has even returned. ShortcutManager does exactly this; copy
it if you need a window.

## Threads

There are two: the Win32 host loop on the main thread, and the egui UI thread.

- Your plugin lives on the **host thread** and is only ever called from its
  message loop. That is why the trait has no `Send + Sync` bound and why you
  may hold raw `HWND`s.
- **Never touch an egui or winit object from the host thread**, and never touch
  a plugin from the UI thread. The two sides exchange messages
  (`src/core/ui_bridge.rs`) and a read-only snapshot.
- If you spawn a thread, do not touch plugin state from it — post a message to
  the host window instead. `host::post_to_plugins(id)` does that: your plugin
  gets `on_windows_message(host::PLUGIN_POST, id, 0)` on the host thread.
  Pick an id as unlikely to clash as a timer id.
- Never block in a callback. `on_hotkey` and the rest run inside the message
  loop; anything slow freezes the tray menu and the palette.

## Rules

- **Keep `docs/ui-map.md` right.** A change that adds, renames or moves a
  label the user sees (a menu item, a page, a button, a setting) updates
  `docs/ui-map.md` in the same commit. `cargo test` checks that every bold
  label in the map is still in `src/` or `crates/`.

- **`core::hotkeys` knows the whole keyboard.** Letters, digits, `F1`–`F24`,
  the navigation and editing keys, the numeric keypad and the punctuation keys
  all parse and format. `hotkeys::all_keys()` returns every one, and it is the
  same list ShortcutManager probes.
- **Hotkey defaults must start with `Win+Alt`.** That combination is nearly
  free on Windows, which keeps clashes rare and makes every WinCraft hotkey
  feel like one family. `wincraft --hotkey-verdict=Win+Alt+Shift+F1,Win+Alt+K`
  prints ShortcutManager's verdict on each combination before you pick one;
  a key your own running WinCraft holds shows as taken by another app.
- **Record hotkeys only through `ui::widgets::hotkey_capture`.** Its hook
  sends an unassigned mask key (`0xE8`) when it hides a key while Alt or Win
  is held, and it hides that key's release too. Its guard on the recording
  window drops `SC_KEYMENU` and character messages. Keep all three: without
  them Alt+Space opens the window's system menu, Alt+F4 closes the window and
  Win+<key> opens the Start menu while the user is only naming a hotkey.
  A place where the user changes a hotkey opens the one hotkey dialog,
  `ui::widgets::hotkey_dialog`, which records through that hook.
- **Short background jobs go through `deck_engine::workers::run`,** not
  through a new thread. NVIDIA's OpenGL driver keeps about 72 KB for each
  thread that ever started in a program with a window, also after the thread
  ended. A thread for each small read made Fleet grow by 3 MB a minute. Work
  that runs as long as the app, or that changes its own thread (a lower
  priority), still gets a thread of its own. Windows' own pool threads are
  kept by `src/core/pool_threads.rs` for the same reason.
- **No new crates without discussing it first.** WinCraft depends on
  `windows-sys`, `serde`, `serde_json`, `log`, `eframe`/`egui`,
  `egui_commonmark`, `ureq`, `winit` and `raw-window-handle`, and that is
  meant to stay true. `winit` and `raw-window-handle` are the versions eframe
  already uses, named directly: `winit` lets the egui event loop run on the UI
  thread instead of the main thread, and `raw-window-handle` gives the host the
  palette window's `HWND`. If you need a
  Win32 call that is not enabled yet, add the feature to the existing
  `windows-sys` entry in `Cargo.toml`.
- **Fonts.** The UI text is Segoe UI, read from `%WINDIR%\Fonts` when WinCraft
  starts; it is never bundled or committed. If it is missing, the bundled
  Selawik (a free, metric-compatible Segoe UI substitute) is used instead.
  JetBrains Mono is bundled for code and file paths, and Lora and Cormorant
  for the Paper theme. The Terminal theme reads Cascadia Mono (or Consolas)
  from `%WINDIR%\Fonts`. Every bundled font is under the SIL Open Font
  License 1.1, and its licence file sits next to it in `assets/fonts/`. Use
  the helpers in `core::theme` (`regular`, `semibold`, `mono`) rather than
  naming a font: the theme decides which face they give.
- **Themes are token sets.** Colours, corner radii, the palette row height,
  the border width and the fonts come from `core::theme::Tokens`
  (`Tokens::get(ctx)`), never from a number in a widget. Use
  `theme::line(ctx, colour)` for a border, so High contrast can make it
  2 px. A new theme is one more token set in `src/core/theme.rs` and one more
  `ThemeName`.
- **The test pictures are painted by a small crate**, `crates/test-canvas`. Only
  the tests use it; it is apart so that a debug build can optimise it.
- **The deck engine is its own crate**, `crates/deck-engine`: it reads what
  an agent tool writes about its chats and tells what it adds up to. Its
  rules: no Windows code, no environment variable, and no agent tool's name
  outside that tool's adapter; its test `neutral` reads the source for all
  three. It depends only on `log`, `serde` and `serde_json`, and its tests
  also run on Linux (`tools\engine-linux.ps1`, in WSL).
- **An agent tool is connected through an adapter**, one implementation of
  `deck_engine::agent::Agent`. Only its names, its reading and its list of
  chats are required; what a tool cannot tell stays "not known". Fleet
  asks `core::agents::engine()`, never a tool's own module, about a chat
  it lists. `core::agents` also says where the files are and lends the
  engine a clock and a safe way to write (`deck_engine::host::Host`).
- **What the deck shows is worked out in the engine, and drawn in the app.**
  `Engine::snapshot` gives the whole list; the app gives it the windows and
  the waits, and adds its own rows through `snapshot::Adds`. The search, the
  waiting chats, the news and the statistics are in `deck_engine::view`, the
  answer card's rules in `card`, what a hook event means in `hook`, and the
  files of a held question in `hold`. The demo scenes list a made-up agent
  through the same way (`fleet/demo/agent.rs`).
- **Log with `log::info!`, `log::warn!`, `log::error!`.** They go to
  `%LOCALAPPDATA%\WinCraft\wincraft.log`. Use `log::debug!` for detail that
  only matters while debugging; it is off unless `WINCRAFT_DEBUG=1` is set.
- **Write what a bug hunt needs to the detailed log.** The user's "Detailed
  log" switch (`core::detailed`) records into
  `%LOCALAPPDATA%\WinCraft\detailed\`, and also gets every `log` line,
  debug lines included. A plugin writes a line with
  `host::detailed(format_args!("deck: ..."))`, which formats nothing while
  the log is off; gather anything costly only when `host::detailed_on()` is
  true. Core code uses `crate::detailed!(...)`. A keyboard hook builds a
  `host::DetailedKey` (or `core::detailed::KeyEvent`) only when the log is
  on, after its decision, and never writes a file itself: the line goes to
  the writer thread through a channel. Start a line with a short word for
  its kind (`key`, `front`, `host`, `deck`, `palette`, `plugin`, `call`),
  which `tools\detailed-log.ps1` sorts by. That script sums a detailed log
  up (`powershell -NoProfile -ExecutionPolicy Bypass -File
  tools\detailed-log.ps1 <file>`); a test runs it on
  `tools\samples\detailed-sample.log`, so a change to a line's form that
  the script reads needs the sample changed with it.
- **Use the shared Win32 helpers in `src/core/`** instead of writing another
  copy: `com` (the owned COM pointer), `windows_list` (the Alt+Tab window
  filter, window text, a process's program path), `desktop_manager` (which
  virtual desktop a window is on), `clipboard`, `monitors` (left, centre,
  right), `wide` / `from_wide_ptr` for UTF-16 strings,
  `window_identity` (finding a window again by its program and title),
  `live_windows` (the app windows open now, with their taskbar group),
  `window_snapshot` (the same windows read on a thread of their own, which
  `live_windows` answers from while one is in use),
  `app_names` (what to call an app's group), `monitor_list` (the monitors
  connected now, for the strip), `taskbar_order` (a group's thumbnail order
  and the calls that set it), `strip_groups` (the strip's data from windows
  in order), `window_actions` (switch to, close or move one window),
  `chord` (waiting for the key after a hotkey), `chord_tip` (the tip that
  shows while a chord waits: pass `chord_tip::show` your keys and the list
  of keys that can follow, and `chord_tip::end` how the wait ended),
  `canvas` (drawing an
  on-screen panel for `core::layered`), `notice` (the notice with Undo
  that QuickJump and QuickActions show after a change), `window_hint`
  (after you bring a window to the front, `window_hint::show` points to it
  when it is on another monitor than the one the user looks at),
  `animations` (whether the Windows setting "Animation effects" is on) and
  `front_watch` (a call at once when the window in front changes; the hook
  thread runs only while someone listens).
  A frameless egui window that the user drags by its own header calls
  `dpi_follow::follow(hwnd)` once, so it keeps its size in points and does
  not flip between two scales when it is dragged to a monitor with another
  scale.
- **Clean up in `teardown`.** A plugin can be switched off and on again from
  the settings window, so `init` must work a second time.
- **The app's name comes from `core::app`, never from a literal.** Two apps
  are built from the host's code: WinCraft and Fleet (see "Fleet, the second
  app"). `run` sets one `App`, and `app()` gives it. A window class, a file, an event or an
  environment variable is a `Name` made from it
  (`Name::new(|app| app.class("Host"))`). A text that is only our own is
  written with the word WinCraft and goes through `app().words("...")`; a text
  that also holds something of the user's is put together with
  `{app}` and `app = app().name`. `env!("CARGO_PKG_VERSION")` stays in
  `apps.rs`; elsewhere it is `app().version`. The test `core::outside_names`
  holds the names other programs know WinCraft by: when it fails, the code is
  wrong, not the list. The texts of a plugin that only WinCraft has may name
  WinCraft.
- **`cargo fmt --all`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets` and a warning-free
  `cargo build --release`.** CI runs `cargo fmt --all --check`, the
  tests, clippy and the release build, with clippy and the build treating
  warnings as errors, so a formatting slip, a lint or a warning fails CI.
  Do not reach for `#[allow]`; fix the cause. CI runs on pull requests and by
  hand (Actions → CI → Run workflow), not on pushes to `main`: run the same
  four checks locally before you push. Releases build on `v*` tags.
- **A test that starts a console program sets `CREATE_NO_WINDOW`.** A test
  that runs `cmd`, `attrib`, `powershell` or a similar program calls
  `.creation_flags(CREATE_NO_WINDOW)`. Without it, each run opens a terminal
  window on the tester's screen, and that window takes the keyboard focus.
- **`tools\check.ps1` runs all of it.** `tools\check.ps1` (or `tools/check.sh`
  from Git Bash or WSL) runs fmt, the tests, clippy, the release build with
  warnings as errors in `target\verify`, a look into `fleet.exe` for parts
  that only WinCraft has, the line-coverage floor in
  `tools\coverage-floor.txt` (needs `cargo install cargo-llvm-cov`), and
  Fleet's limits for time and memory (`tools\fleet-limits.ps1`; add
  `-SkipLimits` on a slower PC), and stops at the first failure. It has three
  levels:
  - `-Fast`: fmt and only the tests of the modules you changed since the
    last commit (all tests when the change is wide, or touches `lib.rs`,
    `build.rs` or `Cargo.toml`). A few seconds. Use it while you work.
  - `-Quick`: fmt, every test and clippy. The pre-push hook runs this.
  - no switch: everything, with the release build and the coverage run.
    Run it once, before a pull request or a release.
  `-Smoke` also starts every plugin in a test instance (see
  `tools\smoke.ps1`). Raise the floor when coverage grows; never lower it to
  make a change pass.
- **Remove a feature completely, in one commit.** When you remove a feature,
  setting, flag, view or screenshot scene, remove its tests, its docs (README
  lines, plugin README, this file) and its scene in `tools\screenshots.ps1` in
  the same commit. A test of something that no longer exists gives
  a wrong feeling of safety. The one exception is a test written for a bug that a user saw: it
  stays, next to the code that still has the behaviour. Then run
  `tools\test-map.ps1`. It regenerates `docs\test-map.md` (tests per feature,
  thin features, suspects, who uses each flag) and you commit the result. The
  full `tools\check.ps1` prints the suspect count as a report; it never fails
  the check.
- **A pre-push hook runs `check.ps1 -Quick`.** Turn it on once in each clone
  with `git config core.hooksPath .githooks`. `git push --no-verify` skips it
  for one push.

## Fleet, the second app

`cargo build` makes two exes: `wincraft.exe`, and `fleet.exe`, an app of its
own that has only the Fleet plugin (`fleet`). The code is one library:

- `src/lib.rs` holds the modules and `run(app, parts)`. `src/main.rs` and
  `src/bin/fleet.rs` only call it, each with its own `App` from `src/apps.rs`
  and its own `Parts` from `src/parts.rs`.
- **What only WinCraft uses is not in `fleet.exe`.** `Parts` holds the plugins
  and the big tools of an app as functions, and only that app's `main` names
  them, so the linker leaves the rest out. One call from shared code into a
  WinCraft plugin brings the plugin back. Put code that both need into
  `src/core/`, or ask `parts()`. After the release build, `tools\check.ps1`
  runs `tools\fleet-parts.ps1`: it reads the Windows functions and texts in
  `fleet.exe` and fails when one of `tools\fleet-parts.txt` is there. A new
  plugin that uses a Windows function Fleet does not need gets a line there.
- What an app does not have, it does not show. Ask the value, never the name:
  `app().has_palette`, `app().has_store`, `app().has_plugin("...")`, and
  `app().only_plugin()` for an app that is one plugin. Such an app has no
  Plugins page (the plugin's page is in the side menu, under
  `page_name()`), one tray icon (the plugin's, with the host's entries in its
  menu), and a plugin that cannot be turned off. A text that speaks of plugins
  or the palette needs a second wording: `app().either("...", "...")`.
- **The list has two names.** "Fleet" is only the app; the same list inside
  WinCraft is **WinCraft Chats** (`app().list_name`). A text of the list is
  written with the word Fleet and goes through `app().list_words("...")`; the
  plugin's labels and help go through `list_label` by themselves. A text about
  the Fleet app itself does not. The test
  `wincrafts_own_list_never_calls_itself_fleet` finds a text that forgot it.
- `build.rs` gives each exe its own icon, version and publisher facts. Fleet's
  version is `version` under `[package.metadata.fleet]` in `Cargo.toml`, and
  nowhere else.
- Fleet's icons are made from `design/fleet/logo-rows.svg`, and those of
  WinCraft Chats (the same list inside WinCraft) from `logo-chats.svg` beside
  it, by `python tools\fleet-icon.py`. `--sheet <file.png>` also draws them enlarged,
  to check the small ones by eye.

Run it with `cargo run --bin fleet`; `cargo run` alone runs WinCraft. A test
runs code as Fleet with `as_app(&crate::FLEET, || ...)`
(`core::app::tests`). `src/core/host/tests/fleet.rs` draws Fleet's Settings
and fails on a text that names WinCraft, a plugin, the palette or the store.
Everything in the next section works for `fleet.exe` too, with `FLEET_`
instead of `WINCRAFT_` in the variables and `Fleet` as the data folder.

Fleet has releases of its own: a tag `fleet-v<version>` here becomes the
release `v<version>` in the repository `OliverD25/fleet`. Its README, licence
and release notes are kept in [docs/fleet/repo](docs/fleet/repo) and
[docs/fleet/release-notes](docs/fleet/release-notes), with the source of each
claim in [docs/fleet/repo-sources.md](docs/fleet/repo-sources.md).
GitHub builds the exe when the tag arrives (`release-fleet.yml`), and
`tools\release-fleet.ps1` on the creator's PC publishes that file. With
`-DryRun` it checks everything and publishes nothing.
Below 1.0.0 the releases are pre-releases, which GitHub never calls "latest", so
the updater of such an app (`pre_releases` in its `App`) asks for the list of
releases and takes the highest version.
That is also why the README of `OliverD25/fleet` links to
`https://fleet.intellekt.dev/download`: the website goes from there to the
newest `fleet.exe` that answers. It needs a tag `v<version>` and a file named
`fleet.exe`. Check the address after a release, and after one was hidden.

WinCraft's own list is off unless the user switches it on
(`chat_list_in_wincraft`, stage D11). `src/core/host/list_off.rs` holds what is
left of it: the open key, the rows in the palette and the tray menu, and the
page. A test instance started with `--open-fleet` or `--fleet-demo` has the list
on.

Two things only Fleet does: started again, it shows the window of the one
that runs, and `--open` (its other name is `--open-fleet`) opens the
window at the start.

## Version numbers

One rule for both apps, WinCraft and Fleet (the creator's choice: 2026-12-17
for WinCraft, 2026-12-22 for Fleet). A version is `first.middle.last`:

| What the release brings | What goes up | Example |
| --- | --- | --- |
| A finished feature or roadmap stage that a user can try | the middle number; the last one starts at 0 again | 0.32.1 → 0.33.0 |
| Only fixes and small changes to what is there | the last number | 0.33.0 → 0.33.1 |
| The step to 1.0.0, and any later rise of the first number | the first number, only on the creator's word | 0.40.2 → 1.0.0 |

- A release with a feature and fixes counts as a feature.
- **Each app has its own number.** Look at what the users of that app get: the
  same work can be 0.33.1 in WinCraft and 0.7.1 in Fleet. An app that gets
  nothing new has no release and keeps its number.
- **A number is used once.** A version whose tag is pushed is never built
  again, also when it was never published or was hidden later. The next one
  takes the next number.
- **A number never goes down.** The updaters install only a higher version. To
  take back a bad release, hide it and publish a fix with a higher number.
- One release per finished feature. Small fixes wait for the next release,
  unless a fault stops people from using the app.
- **A change in the hook needs a release of both apps.** One entry in Claude
  Code's settings serves both, and it runs the exe of the app that was
  connected first. On 2026-12-24 a fix went out with Fleet alone and did
  nothing on a PC whose hook was WinCraft's. `tools\hook-check.ps1` names the
  apps whose last release has an older hook; the full check runs it. Test such
  a fix with the program the entry names, not only with the new exe.
- The app that holds a question writes the text the hook prints
  (`claude_hold::printed`), so a change in that text needs only the app with
  the card, once both apps have a hook that says `prints` in its request
  (Fleet 0.15.0, WinCraft 0.35.2).
- WinCraft's number is `version` under `[package]` in `Cargo.toml`, its tag is
  `v<version>`. Fleet's number is `version` under `[package.metadata.fleet]`, its
  tag is `fleet-v<version>`.

## Testing next to your own WinCraft

A test build can run while your everyday WinCraft keeps running, as long as
it is a separate instance:

- **`WINCRAFT_INSTANCE=<suffix>`** adds `.<suffix>` to everything that tells
  one WinCraft from another: the single-instance mutex, the host window class
  and the autostart logon task (`WinCraft.<suffix>`, and the Run value when a
  task cannot be made). With it set, a test instance
  starts beside yours, `--quit` only reaches the instance with the same
  suffix, and the autostart setting cannot touch yours. If a test leaves a task
  behind, `schtasks /Delete /TN WinCraft.<suffix> /F` removes it (for your own
  WinCraft it is `schtasks /Delete /TN WinCraft /F`). Unset, every name is
  exactly as in a normal install. Only letters, digits, `-` and `_` count.
- **Point `LOCALAPPDATA` at a scratch folder** so the test instance has its
  own config, log and plugin files. Write a `plugins\<id>.json` with
  `{"enabled": false}` for every plugin you are not testing: with no file, a
  plugin starts enabled with its defaults, and LayoutKeeper would then watch
  and restore your real windows.
- **No window of a test instance comes to the taskbar or to Alt+Tab**, so
  your own buttons never move while a test runs. The rule is in one place,
  `src/core/off_taskbar.rs`, and holds from before a window shows. To look at
  the button itself, set `WINCRAFT_TASKBAR=1` (`FLEET_TASKBAR` for Fleet). A
  tool that starts test copies loads `tools\taskbar-watch.ps1` and fails when
  one of their windows got a button.
- **No window of a test instance takes the keyboard by itself**, so what you
  type goes on into your own window. Click into the window to type there. The
  rule is in `src/core/stay_back.rs`; to test the keyboard itself, set
  `WINCRAFT_KEYBOARD=1` (`FLEET_KEYBOARD` for Fleet).
- **A test instance writes its detailed log to `detailed.<suffix>`** under
  its data folder, never into `detailed`, so it cannot touch yours.
- **A test instance is read-only towards real windows.** Its LayoutKeeper
  watches, saves into the scratch folder and WindowDeck shows the strip, but never
  restores, reorders taskbar buttons, moves, raises, switches to or closes a
  real window; each such step is logged as "read-only test instance: ...
  skipped". Its hover strip never keeps keys from the window in front
  either: no keyboard hook goes in, and the log says when it would have.
- **Scene flags open one view without any input**, and only in a test
  instance (a normal WinCraft logs that it ignored them):

  | Flag | Opens |
  |---|---|
  | `--open-palette=<query>` | The palette with the query typed in, prefix and all: `/`, `=2+2*3`, `<chrome`, `?`. Nothing runs. |
  | `--open-settings=<page>` | `general`, `plugins`, `hotkeys` (or `shortcuts`), `layout`, `store`, `about`, or a plugin's page: `plugin:layout_keeper`. |
  | `--open-hotkey-dialog=<id>[:<keys>]` | The Hotkeys page with the hotkey dialog open on that command (`wincraft.palette`, `screen_dimmer.toggle_monitor_1`), and the keys after the colon shown as pressed: `wincraft.palette:Win+L`. No keyboard hook runs and nothing is saved. |
  | `--open-fleet` | Fleet's window, with the chats of this PC. Clicks on a chat bring nothing forward in a test instance, and `Esc` gives the keyboard back to nothing. A flag without a value; `--open-fleet=mini` opens it in mini mode, without saving that. |
  | `--fleet-demo=<view>` | Fleet with invented chats, projects and tasks, and nothing read from the real Claude app, windows or files, for the product pictures (`tools/fleet-demo-shots.ps1`). Views: `chats`, `mini`, `tasks`, `answer` (the answer card, no window), `menu` (a chat's right-click menu open), and the window in two parts: `parts` (1463 x 1598), `half` (800 x 700), `empty` (no plan and no tasks), `counting` (a chat read for the first time) and `nothing` (no chat picked). `cargo test two_parts_pictures -- --ignored` draws those with no window into `target\shots\two-parts`. Only a test instance reads it. |
  | `--open-quick-access` | QuickJump's Quick access with the test instance's own pins (`plugins\quick_jump.state.json` in its scratch folder). A pin whose app is not running shows as not open; nothing is started or moved. Needs QuickJump on. A flag without a value. |
  | `--open-arrange=<group>` | WindowDeck on a group, by its place (`0` is the first) or its key. |
  | `--peek-card=<n>` | The strip with the hover peek on card `n` (from 0), or `chip` for the first card of a window that is not on the primary monitor. |
  | `--attention=<hwnd>` | Marks that window as wanting attention at start, as if it had flashed its taskbar button, so its card in the strip is orange. The window itself is not touched. |
  | `--theme=light` or `dark` | That theme for this run. |
  | `--ask-name=<hwnd>` | The palette's rename box for that window (WindowNamer). Nothing is renamed without Enter. |
  | `--show-tip=<id>` | Lets that in-app tip show. A test instance shows no tip otherwise, so no other scene carries one. `bookmark-ctrl-b` is the hint over a folder or file row (pair it with a query that selects one, such as `--open-palette=/C:\Windows\`); `bookmark-saved` opens the palette on the confirmation that follows saving a bookmark, with no Enter needed. |
  | `--show-restore-panel` | LayoutKeeper's please-wait panel with sample progress, and nothing else. A flag without a value. |
  | `--show-window-hint` | The window hint (`core::window_hint`) around a test window of WinCraft's own in the middle of the monitor with the mouse: the accent glow, and a sample pill "Telegram · Right monitor →" at the window's left edge. No real window is read or touched; it stays until the instance quits. A flag without a value. |
  | `--allow-hide-popup` | Lets WindowDeck's hover strip hide Windows' taskbar preview. Without it a test instance opens the strip on hover but never hides the preview, and logs "hiding Windows' taskbar preview skipped". Use it only for a test you watch: it acts on your real taskbar. A flag without a value. |
  | `--ddc-test=<what>` | ScreenDimmer's DDC/CI check on real monitors, printed step by step, then exit; no tray icon, no plugins. `list` only reads each monitor's power mode and brightness. `left`, `centre` or `right` turns that monitor off the way Auto does, keeps it so for 10 s and brings it back; `wake-left` and so on only wakes it. Run it only with the person at the PC: it really turns a screen off. |
  | `--show-update-available` | A sample newer release (v9.9.9), shown as if this copy could install it: About lists it and the palette pins its "Update ready" row above Recent. Every real update stays refused. A flag without a value. |
  | `--select-update` | With the one above and `--open-palette`: the palette opens with the "Update ready" row selected, so its inspector shows. Nothing runs. A flag without a value. |
  | `--show-update-progress` | About and the update panel at the bottom right half way through a sample download of v9.9.9 (42 %). Nothing is downloaded. A flag without a value. |
  | `--update-now` | Checks for an update at once and installs what it finds, as if Update now were clicked. With `WINCRAFT_RELEASES_URL` pointing at a fake releases API on this PC and `WINCRAFT_INSTALL_DIR` (or a scratch `LOCALAPPDATA`) giving the test instance an install folder of its own, the whole update and its rollback run without the internet. `--update`, which users have too, installs a version it already knows without asking again. A flag without a value. |
  | `--press-old-copy` | Does what the button for an old copy does, as soon as it would show: "Install the newest" or "Open the installed one" of the app's own red strip, or of WinCraft's notice about an old or a removed Fleet. It downloads only from a fake releases API, and opens no window. For `tools\old-copy-test.ps1`. A flag without a value. |
  | `--rename-window=<hwnd>:<name>` | Renames that window through WindowNamer at start, for a live test on a window the test owns. Never point it at a window you did not create. |
  | `--measure=<plan>:<file>` | Fleet measures itself and writes the times into the file, for `tools\measure-fleet.ps1`. The window stands beside the monitors and never takes the keyboard. |

  A test instance's WindowNamer renames only on request and puts saved
  names back by title only, never on an app's only window, so a name saved
  in a test cannot land on one of your own windows.

  Each scene is a fresh test instance, started with its flags and stopped
  with `--quit`, so no scene can leave state behind for the next.
- **Installs and updates in a test instance** never reach yours.
  `--install` gives the shortcut the suffix too (`WinCraft.<suffix>.lnk`) and
  starts the copy directly, not through the logon task, which would start it
  without the test environment. `WINCRAFT_INSTALL_DIR` moves a test
  instance's install folder, and `WINCRAFT_RELEASES_URL` points its update
  check at a fake of `releases/latest`; a test instance may download from
  `http://127.0.0.1:` only then. `WINCRAFT_RELEASES_PAGE_URL` points the
  fallback for GitHub's request limit at a fake of the releases page, which
  answers with a redirect to `/releases/tag/<tag>`. For Fleet the first is a
  list of releases and the second a feed with a link per release. Without it a test
  instance never asks the real page. Without that fake a test instance never
  checks on its own, and it only logs the update balloons. `--install` and
  `--uninstall` refuse inside another app's package, so from a shell started
  by Claude Desktop use a scratch `LOCALAPPDATA` under
  `%LOCALAPPDATA%\Temp`, which is not redirected.
- **`tools\update-test.ps1 -App wincraft`** (or `-App fleet`) does all of that
  in one run of about two minutes: it installs a test copy in a scratch folder,
  refuses a damaged download, takes back an update that never says it is
  healthy, updates to a good one and uninstalls, against a made-up release page
  on this PC. At the end it checks that your own logon tasks, PATH, Start menu
  and running WinCraft are as they were. Run it after any change to the install
  or update code, for both apps. It needs a release build
  (`cargo build --release`); `-OldExe` and `-NewExe` name others, for example
  the last release and your build.
- **`tools\update-all-test.ps1 -Old <folder> -New <folder>`** runs "Update all"
  in test copies of both apps against made-up release pages, in about four
  minutes: both new, none new, only Fleet new, a damaged download, a Fleet that
  did not run, a WinCraft that goes back to its old version, and the one notice
  for both apps. Each folder has `wincraft.exe` and `fleet.exe`; the new ones
  need higher versions (the help of the script says how to build them). Run it
  after a change to `src/core/update_all.rs`, `src/core/update_news.rs`, their
  host files, or the install and update code.
- **`tools\old-copy-test.ps1 -Old <folder>`** starts old test copies of both apps
  where a newer version ran before, in under two minutes: they say that they are
  old, WinCraft sees an old and a removed Fleet, and each button brings the
  newest version, by a download from a made-up release page or with none. A copy
  that is not old says nothing. The old exes need lower versions (the help of the
  script says how to build them). Run it after a change to `src/core/old_copy.rs`
  and its folder, `src/core/other_install.rs` or the install code.
- **`tools\two-apps-test.ps1`** runs a test copy of WinCraft and one of Fleet
  side by side in about half a minute: which of them runs the deck, which one
  holds a question, what happens when Fleet is stopped while it holds one, and
  whether the Quick access places reach Fleet and stay through restarts.
  Two test instances find each other when `WINCRAFT_INSTANCE` and
  `FLEET_INSTANCE` hold the same word, and never find your own apps. Run it
  after a change to the hook, to `src/core/host/step_back.rs` or `list_off.rs`, or to
  `src/core/quick_pins/link.rs`.
- **`tools\measure-fleet.ps1`** measures how fast Fleet is and how much memory
  it takes, in about 3 minutes, and prints a table: the start, the window that
  shows, a key and a click until the frame with their effect was handed to
  Windows, one frame of every tab and page, a changed file until its row shows
  it, the memory, and the processor time while hidden. The same numbers go
  into `target\measure\fleet-<chats>.json`, under names that do not change.
  `-Chats today` has about 30 invented chats and `-Chats 200` has 200;
  `-Long 60` keeps the window open for an hour while files change, and
  `-Exe` measures another build. It needs `cargo build --release`. Let the PC
  rest while it runs: when a build runs or the processor is busy, it says that
  the numbers are not reliable. `tools\measure-fleet-data.ps1` writes the chats
  and projects, `tools\measure-fleet-sums.ps1` holds the names of the numbers,
  and `src/plugins/fleet/measure` is the part inside Fleet.
- **`tools\watch-fleet-memory.ps1`** writes down the memory of your own,
  installed Fleet every five minutes for a day, into `target\measure\day.csv`.
  It only reads, so you can keep working. It shows whether the memory grows.
- **`tools\fleet-limits.ps1`** measures Fleet with 200 chats and stops when it
  breaks a limit of `tools\fleet-limits.json`: the window shows within 0.2
  seconds, a key or a click answers within 0.05 seconds, and so on. Nine of
  ten times must be within the limit. A broken one is measured again, three
  times at most, because a busy PC only makes Fleet slower. The full check
  runs it (`-SkipLimits` leaves it out on a PC that is slower than the one
  the limits were measured on), and `tools\release-fleet.ps1` runs it on the
  exe it is about to publish. **A limit may only get stricter.** The script
  compares the file with the one of Fleet's last release; a looser limit
  needs the creator's yes and a `"looser": "<date and reason>"`.
- **`wincraft.exe --quit`** asks the running instance to shut down the way
  the tray's Quit does and waits up to 10 seconds. It prints one line and
  exits with 0 when WinCraft closed, 1 when none was running and 2 when it was
  still running after 10 seconds. It uses `WINCRAFT_INSTANCE` too.

### One scene, now

`tools\scene-shot.ps1` takes one picture of one scene at once, to look at a UI
change before a release: a test instance (`WINCRAFT_INSTANCE=sceneshot`, its
own `LOCALAPPDATA` under `%LOCALAPPDATA%\Temp`, every plugin off unless
`-Plugins` names it) opens the scene, its largest window is captured from the
screen, and the instance quits. It uses the newest of `target\debug`,
`target\verify\release` and `target\release`. Each run starts from an empty
scratch folder and a safe `config.json` (no start with Windows, and a palette
hotkey that no one presses, so the test copy never takes yours).

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\scene-shot.ps1 -Scene '--open-palette=toggle' -Plugins quick_actions -Theme fluent -Mode light
```

- `-App fleet` takes the picture of `fleet.exe` instead, with the instance
  variable `FLEET_INSTANCE`: `-App fleet -Scene
  '--open-settings=general,--fleet-demo=answer'`.
- `-Theme` is the theme name (`classic`, `fluent`, `terminal`, `paper`,
  `high-contrast`) and goes into the test `config.json`. `-Mode` is `light` or
  `dark` (default `dark`) and goes on the command line as `--theme=<mode>`.
- `-Scene` takes several flags as one comma list:
  `'--show-update-available,--select-update,--open-palette=9.9.9'`.
- `-Demo` shows a plain full-screen backdrop behind the scene, so glass
  themes show nothing of your desktop. With `--open-arrange=demo` it also
  opens four demo windows (a small program the script builds as `Notes.exe`)
  and the scene opens WindowDeck on their group. It also puts a demo window in
  front, so rows such as "Always on top" name a demo window and not yours.
  The script closes everything it opened, also after an error, and touches no
  window of yours.
- A palette search lists your own windows, files and folders. For a picture
  you will share, use a query that matches none of them, such as `=2+2*3`.

`tools\take-readme-shots.ps1` and `tools\compose-readme-shots.ps1` use it to
make the pictures in `docs\screenshots\` (light and dark) for the README.

It does not wait for you to be away: the scene shows for a few seconds and
may take the keyboard, and the window that was in front gets it back at the
end. For every scene in both themes, use the script below.

### Screenshots while you are away

`tools\screenshots.ps1` takes a PNG of every scene (the palette empty and
with `/`, `=2+2*3`, `<`, `?` and `toggle`; settings General, Plugins, Hotkeys, the
hotkey dialog waiting, with free keys, a conflict and a Windows shortcut, LayoutKeeper's
page and About; the empty Bookmarks page and the palette's two bookmark tips; the strip in the view Auto picks and in the Flat view; the
strip with a peek on a card of a window off the primary monitor; WindowNamer's rename box for the window that was in front; the strip
with a renamed window, which is a minimized window the harness opens
itself and closes at the end), in the dark and the light theme, from test
instances only. It is
built for a PC someone is using: it starts only after `-IdleSeconds` (180 by
default) without keyboard or mouse input and only while the desktop is
unlocked, it sends no input itself, and it checks the last input time before
and after every scene. Any input stops it at once: the test instance quits,
the window that was in front gets the focus back, `ABORTED.txt` names the
scene it reached, and it exits with 3. Your own WinCraft is never touched;
the report says whether its process was the same before and after.

```powershell
cargo build --release --target-dir target\verify
powershell -NoProfile -ExecutionPolicy Bypass -File tools\screenshots.ps1 -DryRun
powershell -NoProfile -ExecutionPolicy Bypass -File tools\screenshots.ps1
```

`-DryRun` checks the conditions and prints the plan without starting
anything. The pictures, `report.txt` and the test instance's scratch
folder go to `target\shots\<date-time>\` (or `-Out`). `-Exe` picks another
build; it refuses an exe that is already running. `-SimulateInputAfterScene
N` acts as if you came back after scene N, to test the abort. `-Query no` adds a
palette scene with that text typed, `-UsageFile <file>` starts the test
instances with that `palette_usage.json`, and `-Only <scene>` runs just the
scenes named. Exit codes: 0
done, 1 error, 2 refused to start, 3 aborted.

The palette pictures include the shadow margin around the panel, so they
show a little of whatever is behind it, and the peek pictures show the real
windows on that monitor.

## Ids

Three separate numbering spaces, all local to your plugin:

- **Hotkey action ids** (`HotkeyAction::id`) — any `u32`. ScreenDimmer uses
  1, 2, 3 for covering the monitors from the left, 11, 12, 13 for turning
  them off and 100 for "wake all", leaving room to add more.
  A `page_action` id is looked up among these first, then among the palette
  command ids, so give a page button a number no hotkey action uses.
- **Tray action ids** (`TrayAction::id`) — must be **below 100**. The host
  packs them into menu item ids with the plugin's position in the list.
- **Palette command ids** (`PaletteCommand::id`) — any `u32`.
