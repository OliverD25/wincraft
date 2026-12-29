pub(crate) mod arrange;
pub(crate) mod dwm_thumbs;
pub use deck_engine::fuzzy;
mod letters;
pub(crate) mod old_strip;
mod palette;
pub(crate) mod peek;
pub(crate) mod reveal;
pub(crate) mod settings;
pub(crate) mod slide;
mod spot;
pub mod taskbar_badges;
pub(crate) mod widgets;

pub use palette::set_scene_select_update;

use std::sync::mpsc::Receiver;
use std::sync::Arc;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::core::app::{app, Name};
use crate::core::open_timing::{self, OpenStep};
use crate::core::theme;
use crate::core::traits::{PluginWindow, WindowFrame};
use crate::core::ui_bridge::{
    HostChannel, HostRequest, MonitorRect, UiChannel, UiCommand, UiSnapshot, UpdateStatus,
};
use crate::core::{config, detailed, raw_input, wide};
use crate::search::Router;
use crate::ui::arrange::Arrange;
use crate::ui::palette::{Outcome, Palette};
use crate::ui::settings::Settings;

pub fn start(
    rx: Receiver<UiCommand>,
    to_ui: Arc<UiChannel>,
    to_host: Arc<HostChannel>,
    snapshot: UiSnapshot,
    router: Router,
    windows: Vec<(String, Box<dyn PluginWindow>)>,
) -> Option<std::thread::JoinHandle<()>> {
    let started = std::thread::Builder::new()
        .name("wincraft-ui".to_string())
        .spawn(move || run(rx, to_ui, to_host, snapshot, router, windows));
    match started {
        Ok(thread) => Some(thread),
        Err(err) => {
            log::error!("could not start the UI thread: {err}");
            None
        }
    }
}

fn run(
    rx: Receiver<UiCommand>,
    to_ui: Arc<UiChannel>,
    to_host: Arc<HostChannel>,
    snapshot: UiSnapshot,
    router: Router,
    windows: Vec<(String, Box<dyn PluginWindow>)>,
) {
    crate::core::off_taskbar::quiet_thread();
    crate::core::stay_back::hold_thread();
    // The palette is the root viewport because only the root exposes a Win32
    // handle, which the host needs for SetForegroundWindow and to switch off the
    // system frame. It starts hidden so the first press of the hotkey is instant.
    let viewport = egui::ViewportBuilder::default()
        .with_title(&*TITLE)
        // Without one eframe puts its own icon on the window in front.
        .with_icon(window_icon())
        .with_visible(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_resizable(false)
        .with_taskbar(false)
        .with_active(true)
        .with_inner_size(root_size(app()));

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            builder.with_any_thread(true);
        })),
        ..Default::default()
    };

    let result = eframe::run_native(
        &TITLE,
        options,
        Box::new(move |cc| {
            to_ui.attach(cc.egui_ctx.clone());
            // They would make every window larger at once. Fleet has a size for
            // each of its parts instead.
            cc.egui_ctx
                .options_mut(|options| options.zoom_with_keyboard = false);
            letters::keep_small(&cc.egui_ctx);
            theme::install_fonts(&cc.egui_ctx);
            theme::apply(&cc.egui_ctx, snapshot.theme, snapshot.mode);
            let palette_hwnd = report_palette_window(cc, &to_host);
            to_ui.attach_window(palette_hwnd);
            Ok(Box::new(App::new(
                rx,
                to_host,
                snapshot,
                palette_hwnd,
                router,
                windows,
            )))
        }),
    );
    if let Err(err) = result {
        log::error!("the UI thread stopped: {err}");
        say_no_windows(&no_windows_text(&err.to_string()));
    }
}

/// The palette's size, or one point where there is no palette: that window
/// only opens for a question then (`Prompt`) and gets its size there. The
/// graphics driver keeps three pictures of a window in memory even while it
/// is hidden, 18 MB for the palette's.
fn root_size(app: &crate::core::app::App) -> egui::Vec2 {
    if app.has_palette {
        egui::vec2(palette::WIDTH, palette::HEIGHT)
    } else {
        egui::Vec2::splat(1.0)
    }
}

/// Without this the app would sit in the tray and a click would do nothing.
fn no_windows_text(err: &str) -> String {
    let app = app();
    let why = if err.to_lowercase().contains("opengl") {
        "It needs a graphics driver with OpenGL 2.0 or newer. Install the \
         newest driver of your graphics card"
    } else {
        "Restart the PC"
    };
    format!(
        "{name} cannot show its windows on this PC. {why}, then start {name} again.\n\n\
         What went wrong: {err}\nThe log: {log}",
        name = app.name,
        log = config::log_path().display()
    )
}

/// Windows' own message box, because nothing of ours can be drawn.
fn say_no_windows(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(text).as_ptr(),
            wide(app().name).as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        )
    };
}

fn report_palette_window(cc: &eframe::CreationContext<'_>, to_host: &Arc<HostChannel>) -> isize {
    let handle = match cc.window_handle() {
        Ok(handle) => handle,
        Err(err) => {
            log::warn!("no window handle for the palette: {err}");
            return 0;
        }
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return 0;
    };
    let palette_hwnd = isize::from(win32.hwnd);
    log::info!("palette window ready");
    to_host.send(HostRequest::UiReady { palette_hwnd });
    palette_hwnd
}

struct App {
    /// The palette's HWND, and its own style while the glass is on.
    palette_window: isize,
    palette_style: Option<isize>,
    rx: Receiver<UiCommand>,
    to_host: Arc<HostChannel>,
    snapshot: UiSnapshot,
    palette: Palette,
    palette_visible: bool,
    /// The window does not have the palette's size yet (`root_size`).
    palette_unsized: bool,
    pending_position: Option<MonitorRect>,
    /// The work area the palette was last opened on.
    shown_on: Option<MonitorRect>,
    /// The user dragged the palette since it opened: remember where it ended.
    dragged: bool,
    settings_open: bool,
    settings: Settings,
    arrange_life: arrange::Life,
    arrange: Arrange,
    quitting: bool,
    applied_scale: f32,
    painted_once: bool,
    rehide_root: bool,
    closing: bool,
    appear: f32,
    icon: Arc<egui::IconData>,
    palette_hwnd: isize,
    plugin_windows: Vec<(String, Box<dyn PluginWindow>)>,
}

/// The title of the palette window.
pub(crate) static TITLE: Name = Name::new(|app| app.name.to_string());
/// The title of the Settings window. Where one plugin is the whole app,
/// that plugin's window has the plain name, so this one says what it is.
pub(crate) static SETTINGS_TITLE: Name = Name::new(|app| match app.only_plugin() {
    Some(_) => format!("{} settings", app.name),
    None => app.name.to_string(),
});

fn motion_id() -> egui::Id {
    egui::Id::new("wincraft-palette-motion")
}

/// The handout's app icon as raw pixels: eframe takes RGBA, and decoding a PNG
/// would need an image crate.
fn window_icon() -> Arc<egui::IconData> {
    Arc::new(egui::IconData {
        rgba: app().window_icon.to_vec(),
        width: 64,
        height: 64,
    })
}

impl App {
    fn new(
        rx: Receiver<UiCommand>,
        to_host: Arc<HostChannel>,
        snapshot: UiSnapshot,
        palette_hwnd: isize,
        router: Router,
        plugin_windows: Vec<(String, Box<dyn PluginWindow>)>,
    ) -> Self {
        let to_host_for_settings = Arc::clone(&to_host);
        let snapshot_for_settings = snapshot.clone();
        let mut palette = Palette::new(router);
        palette.set_window(palette_hwnd);
        Self {
            palette_window: palette_hwnd,
            palette_style: None,
            rx,
            to_host,
            snapshot,
            palette,
            palette_visible: false,
            palette_unsized: !app().has_palette,
            pending_position: None,
            shown_on: None,
            dragged: false,
            settings_open: false,
            arrange_life: arrange::Life::None,
            arrange: Arrange::new(Arc::clone(&to_host_for_settings), palette_hwnd),
            settings: Settings::new(to_host_for_settings, snapshot_for_settings, palette_hwnd),
            quitting: false,
            applied_scale: 0.0,
            painted_once: false,
            rehide_root: false,
            closing: false,
            appear: 0.0,
            icon: window_icon(),
            palette_hwnd,
            plugin_windows,
        }
    }

    fn drain(&mut self, ctx: &egui::Context) {
        while let Ok(command) = self.rx.try_recv() {
            match command {
                UiCommand::ShowPalette(monitor) => {
                    self.update_glass(ctx);
                    self.palette.opened();
                    self.fit_palette(ctx, monitor);
                    self.palette_visible = true;
                    self.closing = false;
                    self.pending_position = Some(monitor);
                    self.shown_on = Some(monitor);
                    self.dragged = false;
                    self.set_palette_visible(ctx, true);
                    log::info!("palette shown");
                }
                UiCommand::ShowPrompt(prompt, monitor) => {
                    self.update_glass(ctx);
                    self.palette.opened();
                    self.fit_palette(ctx, monitor);
                    self.palette.ask(prompt);
                    self.palette_visible = true;
                    self.closing = false;
                    self.pending_position = Some(monitor);
                    self.shown_on = Some(monitor);
                    self.dragged = false;
                    self.set_palette_visible(ctx, true);
                    log::info!("palette shown with a question");
                }
                UiCommand::ShowSettings(page) => {
                    self.settings.open_at(page);
                    self.settings_open = true;
                    ctx.request_repaint();
                    log::info!("settings shown");
                }
                UiCommand::ShowArrange(snapshot) => {
                    open_timing::mark(OpenStep::UiGot);
                    self.arrange.open(snapshot);
                    self.arrange_life.open();
                    ctx.request_repaint();
                    log::info!("arrange windows shown");
                }
                UiCommand::ArrangeUpdate(snapshot) => {
                    self.arrange.update(snapshot);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeSelect(place) => {
                    self.arrange.select_place(place);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeSelectWindow(hwnd) => {
                    self.arrange.select_window(hwnd);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeSelectNext => {
                    self.arrange.select_next();
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeKey(key) => {
                    self.arrange.route_key(key);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeKeysRouted(on) => {
                    self.arrange.keys_routed(on);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeNote(text) => {
                    self.arrange.note(text);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::ArrangeMarked {
                    windows,
                    stopped,
                    undone,
                } => {
                    self.arrange.marked_seen(windows, stopped, undone);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::HideArrange => {
                    if self.arrange_life.close() {
                        self.arrange.hidden();
                        log::info!("arrange windows hidden");
                    }
                }
                UiCommand::FreeArrange => {
                    let kept = self.arrange_life.keeps_window();
                    if self.arrange_life.free() {
                        self.arrange.hidden();
                    }
                    if kept {
                        log::info!("WindowDeck is off: its hidden window is freed");
                    }
                }
                UiCommand::LayoutUpdate(layout) => {
                    self.settings.set_layout(layout);
                    ctx.request_repaint_of(settings::viewport_id());
                }
                UiCommand::PluginWindow {
                    plugin,
                    window,
                    open,
                } => {
                    for (_, found) in self
                        .plugin_windows
                        .iter_mut()
                        .filter(|(id, found)| *id == plugin && found.id() == window)
                    {
                        if open {
                            found.open();
                        } else {
                            found.close();
                        }
                    }
                    ctx.request_repaint();
                }
                UiCommand::ClosePluginWindows(plugin) => {
                    for (_, found) in self
                        .plugin_windows
                        .iter_mut()
                        .filter(|(id, _)| *id == plugin)
                    {
                        found.close();
                    }
                    ctx.request_repaint();
                }
                UiCommand::ShowPluginPage(id) => {
                    self.settings.open_plugin(&id);
                    self.settings_open = true;
                    ctx.request_repaint();
                    log::info!("settings shown on the {id} page");
                }
                UiCommand::ShowHotkeyDialog { id, keys } => {
                    self.settings.open_hotkey_scene(&id, keys);
                    self.settings_open = true;
                    ctx.request_repaint();
                    log::info!("settings shown with the hotkey dialog on {id}");
                }
                UiCommand::TypeInPalette(text) => {
                    self.palette.type_in(&text);
                    ctx.request_repaint();
                    log::info!("palette query set to \"{text}\"");
                }
                UiCommand::ClearPaletteUsage => self.palette.clear_usage(),
                UiCommand::ChangeHotkeyOf(hotkey) => {
                    match settings::command_of(&self.snapshot.shortcuts, hotkey) {
                        Some(id) => {
                            self.settings.change_hotkey(&id);
                            self.settings_open = true;
                            ctx.request_repaint();
                            log::info!("settings shown with the hotkey dialog on {id}");
                        }
                        None => log::warn!(
                            "no command holds {}, so there is no hotkey to change",
                            crate::core::hotkeys::format(hotkey)
                        ),
                    }
                }
                UiCommand::CentrePalette => self.centre_palette(ctx),
                UiCommand::CommandList { id, list } => {
                    self.palette.set_command_list(id, list);
                    ctx.request_repaint();
                }
                UiCommand::CommandDetails { id, details } => {
                    self.palette.set_command_details(id, details);
                    ctx.request_repaint();
                }
                UiCommand::ToggleStates(states) => {
                    self.palette.set_toggle_states(states);
                    ctx.request_repaint();
                }
                UiCommand::PeekCard(card) => {
                    self.arrange.peek_card(card);
                    ctx.request_repaint_of(arrange::viewport_id());
                }
                UiCommand::HideAll => {
                    self.hide_palette(ctx);
                    theme::preview(ctx, None);
                    self.settings_open = false;
                    if self.arrange_life.close() {
                        self.arrange.hidden();
                    }
                }
                UiCommand::Snapshot(snapshot) => {
                    self.settings.set_snapshot((*snapshot).clone());
                    // The settings window is its own viewport and sleeps when
                    // idle, so it must be told to draw the new values.
                    if self.settings_open {
                        ctx.request_repaint_of(settings::viewport_id());
                    }
                    // ThemeChanged reaches the UI before the snapshot that
                    // carries the new choice, so the choice is applied here.
                    let look = (snapshot.theme, snapshot.mode);
                    if look != (self.snapshot.theme, self.snapshot.mode) {
                        theme::apply(ctx, look.0, look.1);
                        self.update_glass(ctx);
                    }
                    self.snapshot = *snapshot;
                    self.palette.invalidate();
                }
                UiCommand::ThemeChanged => {
                    theme::apply(ctx, self.snapshot.theme, self.snapshot.mode);
                    self.update_glass(ctx);
                }
                UiCommand::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn set_palette_visible(&self, ctx: &egui::Context, visible: bool) {
        if visible {
            crate::core::glass::set_corners(self.palette_window, self.palette.glass());
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(visible));
        ctx.request_repaint();
    }

    /// Starts the 80 ms fade; the window is hidden when it reaches zero.
    fn begin_hide(&mut self, ctx: &egui::Context) {
        if self.palette_visible && !self.closing {
            self.closing = true;
            ctx.request_repaint();
        }
    }

    fn hide_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_visible {
            return;
        }
        self.palette.flush_usage();
        self.remember_palette_spot(ctx);
        self.palette.hidden();
        self.palette_visible = false;
        self.closing = false;
        self.set_palette_visible(ctx, false);
    }

    /// Puts Windows' glass behind the palette, or takes it away, when the
    /// theme or the Windows settings that decide it changed. Asked when the
    /// palette opens and when the theme or Windows' colours change, which
    /// covers the transparency switch; battery saver is seen at the next
    /// opening, the only time the glass can be seen anyway.
    fn update_glass(&mut self, ctx: &egui::Context) {
        let theme = theme::Tokens::get(ctx).theme;
        let wanted = self.palette_window != 0
            && crate::core::glass::allowed(theme, crate::core::glass::conditions());
        if wanted == self.palette.glass() {
            return;
        }
        crate::core::glass::set_palette(self.palette_window, wanted, &mut self.palette_style);
        self.palette.set_glass(wanted);
        if !self.palette_unsized {
            self.size_palette(ctx);
        }
    }

    fn size_palette(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            self.palette.window_width(),
            self.palette.window_height(),
        )));
    }

    /// On a monitor narrower than 1100 px the inspector does not fit beside
    /// the list, so the window narrows to the list and the inspector opens
    /// over it.
    fn fit_palette(&mut self, ctx: &egui::Context, monitor: MonitorRect) {
        let scale = ctx.pixels_per_point().max(0.1);
        let narrow = palette::is_narrow((monitor.right - monitor.left) as f32 / scale);
        let before = self.palette.window_width();
        self.palette.set_narrow(narrow);
        let unsized_before = std::mem::take(&mut self.palette_unsized);
        if unsized_before || (self.palette.window_width() - before).abs() > f32::EPSILON {
            self.size_palette(ctx);
        }
    }

    /// Where the panel's top-left corner goes on this monitor, in physical
    /// pixels: where the user last dragged it, or the default spot.
    fn panel_corner(&self, monitor: MonitorRect, scale: f32) -> (i32, i32) {
        let work = (monitor.left, monitor.top, monitor.right, monitor.bottom);
        let size = (
            (self.palette.panel_width() * scale) as i32,
            (palette::PANEL_HEIGHT * scale) as i32,
        );
        let saved = spot::of_work_area(monitor)
            .and_then(|found| self.snapshot.palette_spots.get(&found.name).copied());
        spot::panel_corner(saved, work, size)
    }

    /// Double-click on blank space and the "Move back to the centre" command.
    fn centre_palette(&mut self, ctx: &egui::Context) {
        let Some(monitor) = self.shown_on else {
            return;
        };
        if let Some(found) = spot::of_work_area(monitor) {
            self.snapshot.palette_spots.remove(&found.name);
            self.to_host.send(HostRequest::SetPaletteSpot {
                monitor: found.name,
                spot: None,
            });
        }
        self.dragged = false;
        if self.palette_visible {
            self.pending_position = Some(monitor);
            ctx.request_repaint();
        }
    }

    /// Tells the host where the user left the palette, on the monitor it is on.
    fn remember_palette_spot(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.dragged) {
            return;
        }
        let Some((found, (x, y))) = spot::of_window(self.palette_window) else {
            return;
        };
        let margin = (self.palette.margin() * ctx.pixels_per_point()) as i32;
        let spot =
            crate::core::config::PaletteSpot::from_screen(found.work, x + margin, y + margin);
        self.snapshot.palette_spots.insert(found.name.clone(), spot);
        self.to_host.send(HostRequest::SetPaletteSpot {
            monitor: found.name,
            spot: Some(spot),
        });
    }

    /// Placing the window through the builder is unreliable across monitors
    /// with different scaling, so the position is sent once the window exists.
    fn place_palette(&mut self, ctx: &egui::Context) {
        let Some(monitor) = self.pending_position.take() else {
            return;
        };
        let scale = ctx.pixels_per_point().max(0.1);
        let (left, top) = self.panel_corner(monitor, scale);
        // The window starts the shadow margin before the panel.
        let margin = self.palette.margin() * scale;
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
            (left as f32 - margin) / scale,
            (top as f32 - margin) / scale,
        )));
        ctx.request_repaint();
    }
}

thread_local! {
    /// When this frame's `logic` began, while the detailed log is on.
    static FRAME_BEGAN: std::cell::Cell<Option<std::time::Instant>> =
        const { std::cell::Cell::new(None) };
}

/// A frame slower than this gets a line in the detailed log.
const SLOW_FRAME_MS: f64 = 33.0;

/// Writes a slow frame to the detailed log when `ui` ends, however it ends.
struct FrameEnd;

impl Drop for FrameEnd {
    fn drop(&mut self) {
        if let Some(began) = FRAME_BEGAN.with(|began| began.take()) {
            let ms = began.elapsed().as_secs_f64() * 1000.0;
            if let Some(line) = detailed::slow_line("ui frame", ms, SLOW_FRAME_MS) {
                detailed::write(line);
            }
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        FRAME_BEGAN.with(|began| began.set(detailed::on().then(std::time::Instant::now)));
        raw_input::keep_hooks_working();
        self.drain(ctx);
        // Stroke widths are snapped to physical pixels when the theme is
        // applied, so a move to a monitor with other scaling re-applies it.
        let scale = ctx.pixels_per_point();
        if (scale - self.applied_scale).abs() > f32::EPSILON {
            self.applied_scale = scale;
            theme::apply(ctx, self.snapshot.theme, self.snapshot.mode);
        }
        if self.quitting {
            return;
        }
        self.place_palette(ctx);

        // Show: 120 ms fade and 4 px rise, easing out. Hide: 80 ms fade.
        let target = self.palette_visible && !self.closing;
        let (time, easing): (f32, fn(f32) -> f32) = if target {
            (0.12, egui::emath::easing::cubic_out)
        } else {
            (0.08, egui::emath::easing::linear)
        };
        self.appear = ctx.animate_bool_with_time_and_easing(motion_id(), target, time, easing);
        if self.closing && self.appear <= 0.0 {
            self.hide_palette(ctx);
        }

        if std::mem::take(&mut self.rehide_root) && !self.palette_visible {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            ctx.request_repaint();
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_palette(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let _frame_end = FrameEnd;
        let ctx = ui.ctx().clone();

        // eframe shows the root window after its first painted frame, to avoid
        // a white flash at startup. The root is the palette and starts hidden,
        // so that first frame only comes when the settings window opens, and
        // the palette would then sit on screen, transparent but always on top,
        // catching clicks meant for the windows under it. eframe does this
        // once, so hiding it once on the next frame is enough. Its own
        // visibility flag cannot be used: it stays unknown on Windows.
        if !std::mem::replace(&mut self.painted_once, true) && !self.palette_visible {
            self.rehide_root = true;
            ctx.request_repaint();
        }

        if self.settings_open {
            if self.settings.was_closed() {
                self.settings_open = false;
                self.settings.hidden();
                theme::preview(&ctx, None);
            } else {
                self.settings.show(&ctx, Some(Arc::clone(&self.icon)));
            }
        }
        if self.arrange_life.is_open() && self.arrange.was_closed() {
            self.arrange_life.close();
            self.arrange.hidden();
        }
        // Shown also while closed, so egui keeps the hidden window.
        if self.arrange_life.keeps_window() {
            self.arrange.show(&ctx, Some(Arc::clone(&self.icon)));
        }

        if self
            .plugin_windows
            .iter()
            .any(|(_, window)| window.is_open())
        {
            let frame = WindowFrame {
                icon: Some(Arc::clone(&self.icon)),
                palette_hwnd: self.palette_hwnd,
                to_host: Arc::clone(&self.to_host),
                update: offered(&self.snapshot),
            };
            for (_, window) in self.plugin_windows.iter_mut() {
                if window.is_open() {
                    window.show(&ctx, &frame);
                }
            }
        }

        if !self.palette_visible {
            return;
        }
        let interactive = !self.closing;
        match self
            .palette
            .show(ui, &self.snapshot, &self.to_host, self.appear, interactive)
        {
            Outcome::Stay => {}
            Outcome::Hide => self.begin_hide(&ctx),
            Outcome::OpenPlugin(id) => {
                self.settings.open_plugin(&id);
                self.settings_open = true;
                self.begin_hide(&ctx);
            }
            Outcome::OpenSetting(id) => {
                self.settings.open_setting(&id);
                self.settings_open = true;
                self.begin_hide(&ctx);
            }
            Outcome::OpenShortcut { id, label } => {
                self.settings.open_shortcut(&id, &label);
                self.settings_open = true;
                self.begin_hide(&ctx);
            }
            Outcome::OpenSettings(page) => {
                self.settings.open_at(page);
                self.settings_open = true;
                self.begin_hide(&ctx);
            }
        }
        match self.palette.take_window_step() {
            palette::WindowStep::None => {}
            palette::WindowStep::StartDrag => {
                self.dragged = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            palette::WindowStep::Centre => self.centre_palette(&ctx),
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.arrange.hidden();
        for (_, window) in self.plugin_windows.iter_mut() {
            window.close();
        }
        self.palette.flush_usage();
        if !self.quitting {
            self.to_host.send(HostRequest::Exit);
        }
    }
}

/// The newer version a plugin's window offers to install: only in an app
/// that is this plugin alone, when this copy can update itself, and not
/// while it does.
fn offered(snapshot: &UiSnapshot) -> Option<String> {
    let update = &snapshot.update;
    let running = matches!(
        update.status,
        UpdateStatus::Downloading(_) | UpdateStatus::Installing
    );
    if app().only_plugin().is_none() || update.blocked.is_some() || running {
        return None;
    }
    let release = update.available.as_ref()?;
    Some(release.tag.trim_start_matches(['v', 'V']).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_offers_an_update_only_in_fleet_and_only_when_it_can_start() {
        use crate::core::ui_bridge::NewRelease;
        let mut snapshot = UiSnapshot::default();
        let fleet = |snapshot: &UiSnapshot| {
            crate::core::app::tests::as_app(&crate::FLEET, || offered(snapshot))
        };
        assert_eq!(fleet(&snapshot), None, "up to date");
        snapshot.update.available = Some(NewRelease {
            tag: "v0.6.0".to_string(),
            notes: String::new(),
            page: String::new(),
        });
        assert_eq!(fleet(&snapshot).as_deref(), Some("0.6.0"));
        assert_eq!(offered(&snapshot), None, "WinCraft has its palette");
        snapshot.update.status = UpdateStatus::Downloading(None);
        assert_eq!(fleet(&snapshot), None, "it runs already");
        snapshot.update.status = UpdateStatus::Idle;
        snapshot.update.blocked = Some("not installed".to_string());
        assert_eq!(fleet(&snapshot), None);
    }

    #[test]
    fn a_window_for_a_palette_is_large_only_in_an_app_that_has_one() {
        assert_eq!(root_size(&crate::FLEET), egui::Vec2::splat(1.0));
        assert_eq!(
            root_size(&crate::WINCRAFT),
            egui::vec2(palette::WIDTH, palette::HEIGHT)
        );
    }

    /// Fleet asks for a chat's new name in the palette's window.
    #[test]
    fn a_question_gives_the_small_window_its_size_once() {
        crate::core::app::tests::as_app(&crate::FLEET, || {
            let bridge = crate::core::ui_bridge::create();
            let router = Router::new(Vec::new(), &std::collections::BTreeMap::new());
            let snapshot = UiSnapshot::default();
            let mut app = App::new(
                bridge.ui_rx,
                Arc::clone(&bridge.to_host),
                snapshot,
                0,
                router,
                Vec::new(),
            );
            let ctx = egui::Context::default();
            theme::install_fonts(&ctx);
            let mut sizes_after = |command: UiCommand| {
                bridge.to_ui.send(command);
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.drain(ui.ctx()));
                output.textures_delta.clear();
                output.viewport_output[&egui::ViewportId::ROOT]
                    .commands
                    .iter()
                    .filter_map(|command| match command {
                        egui::ViewportCommand::InnerSize(size) => Some(*size),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            };
            let monitor = MonitorRect {
                left: 0,
                top: 0,
                right: 2560,
                bottom: 1440,
            };
            assert_eq!(sizes_after(UiCommand::ThemeChanged), []);
            let ask = || UiCommand::ShowPrompt(Default::default(), monitor);
            let whole = egui::vec2(palette::WIDTH, palette::HEIGHT);
            assert_eq!(sizes_after(ask()), [whole]);
            assert_eq!(sizes_after(ask()), []);
        });
    }

    #[test]
    fn a_pc_that_cannot_draw_gets_a_message_that_names_the_app_and_the_fix() {
        let text = no_windows_text("egui_glow: OpenGL: egui_glow requires opengl 2.0+. ");
        assert!(text.starts_with("WinCraft cannot show its windows on this PC."));
        assert!(text.contains("newest driver of your graphics card, then start WinCraft again"));
        assert!(text.contains("wincraft.log"), "{text}");

        let other = no_windows_text("no event loop");
        assert!(!other.contains("OpenGL"), "{other}");
        assert!(other.contains("Restart the PC, then start WinCraft again"));
    }
}
