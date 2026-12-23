//! A submenu of a right-click menu, in a small window of its own, so it can
//! go past Fleet's edge like a Windows menu (decided 2026-12-16).
//!
//! egui opens a submenu inside the window and pushes it back over the menu
//! when it does not fit, so in a narrow Fleet it lay over the menu's
//! own items (2026-12-14), and a later fix opened its items under the row.
//! Now the submenu opens to the right of the menu, or to the left when the
//! monitor's work area has no room on the right; it never covers the menu.
//! Only a monitor too narrow for the menu and the submenu side by side
//! still shows the items under the row, indented, like the mini mode's View
//! row; whether they are shown is forgotten when the menu closes.
//!
//! The items are laid out once unseen to learn the window's size, so the
//! window is made at its final place and size. It is made hidden and shown
//! once it has drawn (`Immediate`), so it never shows white first. Opened
//! with the mouse it does not take the keyboard; opened with Enter or the
//! Right arrow it does, and its first item has focus: the arrows move it,
//! Enter picks, Esc or the Left arrow closes the submenu.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use egui::containers::menu::{MenuState, SubMenu};
use egui::{
    pos2, vec2, Align, Frame, Id, Key, Layout, PointerButton, Pos2, Rangef, Rect, Response, Shadow,
    Style, Ui, UiBuilder, Vec2, ViewportCommand, ViewportId,
};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, SW_SHOW, SW_SHOWNA,
};

use crate::core::app::app;
use crate::core::window_place;
use crate::ui::reveal::Immediate;

use super::scale;

const OPEN_RIGHT: &str = "\u{23f5}";
const OPEN_LEFT: &str = "\u{23f4}";
const OPEN_DOWN: &str = "\u{23f7}";

/// The space between the menu and its submenu.
const GAP: f32 = 2.0;

/// Where a submenu opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Under,
}

/// The side a submenu `width` wide opens at, so that it stays on the
/// monitor's `work` area and does not cover `menu`. Both ranges are screen
/// coordinates. The right is the default, as in Windows.
pub fn side(menu: Rangef, work: Rangef, width: f32) -> Side {
    if menu.max + GAP + width <= work.max {
        Side::Right
    } else if menu.min - GAP - width >= work.min {
        Side::Left
    } else {
        Side::Under
    }
}

/// The top-left corner of a submenu window of `size` at `side` of `menu`,
/// its top at `top` but kept inside the `work` area from top to bottom.
pub fn place(side: Side, menu: Rangef, top: f32, size: Vec2, work: Rect) -> Pos2 {
    let x = if side == Side::Left {
        menu.min - GAP - size.x
    } else {
        menu.max + GAP
    };
    let y = top.min(work.bottom() - size.y).max(work.top());
    pos2(x, y)
}

#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    /// Whether its items are shown under the row.
    open: bool,
    /// The pass the row was last drawn in.
    pass: Option<u64>,
}

/// The memory for a row drawn in `pass`: the items fold again when the row
/// was not drawn in the pass before, as the menu was closed in between.
fn for_pass(memory: Memory, pass: u64) -> Memory {
    let reopened = memory.pass.is_none_or(|last| pass.saturating_sub(last) > 1);
    Memory {
        open: memory.open && !reopened,
        pass: Some(pass),
    }
}

/// Where the parent window is on the screen, all in egui points.
struct Screen {
    /// The top-left corner of the parent's client area.
    origin: Pos2,
    /// The work area of the monitor the menu is on.
    work: Rect,
}

impl Screen {
    /// Where the window's place or the monitor is not known (the tests
    /// draw no real window), the window's own area stands in for the
    /// monitor.
    fn of(ctx: &egui::Context, menu: Rect) -> Screen {
        let origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map_or(Pos2::ZERO, |inner| inner.min);
        let scale = scale::natural(ctx);
        let centre = (menu.center() + origin.to_vec2()) * scale;
        let point = POINT {
            x: centre.x.round() as i32,
            y: centre.y.round() as i32,
        };
        let known = ctx.input(|i| i.viewport().inner_rect).is_some();
        let work = known
            .then(|| window_place::work_area_at(point))
            .flatten()
            .map(|(left, top, right, bottom)| {
                Rect::from_min_max(
                    pos2(left as f32, top as f32) / scale,
                    pos2(right as f32, bottom as f32) / scale,
                )
            })
            .unwrap_or_else(|| ctx.content_rect().translate(origin.to_vec2()));
        Screen { origin, work }
    }
}

/// The submenu window's frame: the menu's frame, without the shadow that
/// would fall outside the window.
fn window_frame(style: &Style) -> Frame {
    Frame::menu(style).shadow(Shadow::NONE)
}

/// The size of the items `add` draws, laid out unseen at their own width.
fn measure<R>(ui: &mut Ui, add: &mut impl FnMut(&mut Ui) -> Option<R>) -> Vec2 {
    let room = Rect::from_min_size(ui.max_rect().min, vec2(4000.0, 4000.0));
    let mut unseen = ui.new_child(
        UiBuilder::new()
            .id_salt("fleet-side-menu-measure")
            .max_rect(room)
            .layout(Layout::top_down(Align::Min))
            .sizing_pass()
            .invisible(),
    );
    let _ = add(&mut unseen);
    unseen.min_rect().size()
}

/// The menu's outer rect, in the parent's points.
fn menu_rect(ui: &Ui) -> Rect {
    let menu_id = MenuState::from_ui(ui, |_, stack| stack.id);
    ui.ctx()
        .read_response(menu_id)
        .map(|menu| menu.rect)
        .unwrap_or_else(|| ui.max_rect() + Frame::menu(ui.style()).total_margin())
}

/// A row titled `title` that opens `add` in a window at the side with room,
/// or under the row when the monitor has room at neither side. Returns what
/// `add` returned, and the row, so the menu's arrow keys can reach it.
pub fn show<R>(
    ui: &mut Ui,
    title: &str,
    mut add: impl FnMut(&mut Ui) -> Option<R>,
) -> (Option<R>, Response) {
    let id = Id::new(("fleet-side-menu", title));
    let memory: Memory = ui.ctx().data(|data| data.get_temp(id)).unwrap_or_default();
    let mut memory = for_pass(memory, ui.ctx().cumulative_pass_nr());
    let margin = window_frame(ui.style()).total_margin().sum();
    // The menu is drawn `factor` times its design size, and so is the
    // submenu. `size` and the places are in the window's points.
    let factor = scale::factor(ui);
    let size = ((measure(ui, &mut add) + margin) * factor).ceil();
    // The items fill the whole window, rounded up to whole points.
    let content = size / factor - margin;
    let whole = menu_rect(ui);
    let inner = scale::in_window(ui, whole - Frame::menu(ui.style()).total_margin());
    let menu = scale::in_window(ui, whole);
    let screen = Screen::of(ui.ctx(), menu);
    let menu_x = menu.translate(screen.origin.to_vec2()).x_range();
    let at_side = side(menu_x, screen.work.x_range(), size.x);
    let picked = if at_side == Side::Under {
        let arrow = if memory.open { OPEN_DOWN } else { OPEN_RIGHT };
        let row = ui.add(egui::Button::new(title).right_text(arrow));
        if row.clicked() {
            memory.open = !memory.open;
        }
        let picked = if memory.open {
            ui.indent(id, add).inner
        } else {
            None
        };
        (picked, row)
    } else {
        let flyout = Flyout {
            side: at_side,
            menu,
            inner,
            screen,
            content,
            size,
            factor,
            margin_top: window_frame(ui.style()).total_margin().top * factor,
        };
        flyout.show(ui, title, &mut add)
    };
    ui.ctx().data_mut(|data| data.insert_temp(id, memory));
    picked
}

/// Whether the submenu of `row`, a row `show` drew, is open in its own
/// window.
pub fn is_open(ui: &Ui, row: &Response) -> bool {
    let sub_id = SubMenu::id_from_widget_id(row.id);
    MenuState::from_ui(ui, |state, _| state.open_item) == Some(sub_id)
}

/// What a submenu window keeps from pass to pass.
#[derive(Default)]
struct Window {
    reveal: Immediate,
    /// Opened by the keyboard: it takes the keyboard when shown.
    by_key: bool,
    /// Its first item takes the keyboard in the next pass.
    focus_first: bool,
    /// When it opened, to warn once when it does not reach the screen.
    since: Option<Instant>,
    warned: bool,
    /// The parent's pass it was last shown in.
    pass: u64,
}

/// A window that is not on screen this long after it opened is reported.
const SHOW_LONGEST: Duration = Duration::from_secs(1);

/// Forgets the windows of submenus that were not shown in the last pass:
/// the menu was closed by a pick, a click elsewhere or Esc.
fn forget_closed(windows: &mut HashMap<Id, Window>, pass: u64) {
    windows.retain(|_, window| {
        let open = window.pass + 1 >= pass;
        if !open {
            log::info!("Fleet: submenu window closes: the menu closed");
        }
        open
    });
}

thread_local! {
    static WINDOWS: RefCell<HashMap<Id, Window>> = RefCell::new(HashMap::new());
    /// How many times a submenu window was opened anew on this thread.
    static OPENS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times a submenu window was opened anew on this thread, for the
/// tests: a submenu that stays open must count once, not once per pass.
#[cfg(test)]
pub fn opens() -> usize {
    OPENS.get()
}

/// Whether the window in front belongs to another app.
fn another_app_in_front() -> bool {
    let front = unsafe { GetForegroundWindow() };
    if front.is_null() {
        return false;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(front, &mut pid) };
    pid != unsafe { GetCurrentProcessId() }
}

struct Flyout {
    side: Side,
    menu: Rect,
    /// The menu without its frame.
    inner: Rect,
    screen: Screen,
    /// The room of the items, in the menu's own points.
    content: Vec2,
    size: Vec2,
    factor: f32,
    /// The frame's margin above the first item.
    margin_top: f32,
}

impl Flyout {
    /// egui's `SubMenu::show` (0.36.1), with the submenu in a window of its
    /// own: hover opens it, a click, Enter or the Right arrow opens it too,
    /// Enter again closes it, a pick closes the menu, and it stays open
    /// while the pointer moves towards it.
    fn show<R>(
        self,
        ui: &mut Ui,
        title: &str,
        add: &mut impl FnMut(&mut Ui) -> Option<R>,
    ) -> (Option<R>, Response) {
        let my_id = ui.next_auto_id();
        let sub_id = SubMenu::id_from_widget_id(my_id);
        let (open_item, menu_id) =
            MenuState::from_ui(ui, |state, stack| (state.open_item, stack.id));
        let open = open_item == Some(sub_id);
        let arrow = if self.side == Side::Left {
            OPEN_LEFT
        } else {
            OPEN_RIGHT
        };
        let inactive = ui.style().visuals.widgets.inactive;
        if open {
            ui.style_mut().visuals.widgets.inactive = ui.style().visuals.widgets.open;
        }
        let row = ui.add(egui::Button::new(title).right_text(arrow));
        ui.style_mut().visuals.widgets.inactive = inactive;
        debug_assert_eq!(SubMenu::id_from_widget_id(row.id), sub_id);

        let hover_pos = ui.ctx().pointer_hover_pos();
        let menu_layer = ui.ctx().read_response(menu_id).map(|menu| menu.layer_id);
        let is_hovering_menu = hover_pos.is_some_and(|pos| {
            menu_layer.is_some()
                && ui.ctx().layer_id_at(pos) == menu_layer
                && self.inner.contains(pos)
        });

        let was_open = open;
        let mut is_open = open;
        let mut set_open = None;
        let row_rect = row.rect.expand2(ui.style().spacing.item_spacing / 2.0);
        let row_rect = scale::in_window(ui, row_rect);
        let row_at = scale::in_window(ui, row.rect);
        let is_hovered = hover_pos.is_some_and(|pos| row_rect.contains(pos));

        let clicked = row.clicked();
        let by_pointer = row.clicked_by(PointerButton::Primary);
        let right_key = row.has_focus() && ui.input(|i| i.key_pressed(Key::ArrowRight));
        let by_key = (clicked && !by_pointer) || right_key;
        if ui.is_enabled() && is_open && clicked && !by_pointer {
            set_open = Some(false);
            is_open = false;
        }
        let should_open = ui.is_enabled()
            && ((!was_open && clicked) || right_key || (is_hovered && open_item.is_none()));
        if should_open {
            set_open = Some(true);
            is_open = true;
        }

        let viewport = ViewportId::from_hash_of(sub_id);
        let pass = ui.ctx().cumulative_pass_nr();
        let picked = if is_open {
            // egui forgets an open submenu that was not marked shown in the
            // pass before; its popup does this, the window must do it too.
            MenuState::mark_shown(ui.ctx(), sub_id);
            WINDOWS.with_borrow_mut(|windows| {
                forget_closed(windows, pass);
                let window = windows.entry(sub_id).or_default();
                if should_open && !was_open {
                    OPENS.set(OPENS.get() + 1);
                    *window = Window {
                        by_key,
                        focus_first: by_key,
                        since: Some(Instant::now()),
                        ..Window::default()
                    };
                    let how = if by_key { "the keyboard" } else { "the mouse" };
                    log::info!(
                        "Fleet: submenu window opens by {how}: {:?} of the menu, at {:?}, \
                         size {:?}, work area {:?}",
                        self.side,
                        self.place(row_at),
                        self.size,
                        self.screen.work
                    );
                } else if right_key && !window.focus_first {
                    // Opened by the mouse: the Right arrow moves the
                    // keyboard into it.
                    window.focus_first = true;
                    ui.ctx()
                        .send_viewport_cmd_to(viewport, ViewportCommand::Focus);
                }
                self.window(ui, row_at, sub_id, viewport, window, add)
            })
        } else {
            if WINDOWS
                .with_borrow_mut(|windows| windows.remove(&sub_id))
                .is_some()
            {
                log::info!("Fleet: submenu window closes: a click or Enter on its row");
            }
            None
        };

        let (picked, close) = match picked {
            Some(Shown::Picked(pick)) => (Some(pick), false),
            Some(Shown::Close) => (None, true),
            Some(Shown::Open { towards }) => {
                let moving_towards = ui.input(|i| i.pointer.is_moving_towards_rect(&towards));
                if moving_towards {
                    ui.ctx().request_repaint();
                }
                let hovering_other_row = !is_hovered && !moving_towards && is_hovering_menu;
                let away = !ui.input(|i| i.focused) && another_app_in_front();
                if hovering_other_row || away {
                    set_open = Some(false);
                    let why = if away {
                        "another app is in front"
                    } else {
                        "the mouse rests on another row"
                    };
                    log::info!("Fleet: submenu window closes: {why}");
                }
                (None, false)
            }
            None => (None, false),
        };
        // A click or a key in the submenu's window took the keyboard from
        // Fleet: it gets it back when the submenu goes.
        if close || picked.is_some() {
            ui.ctx()
                .send_viewport_cmd_to(ui.ctx().viewport_id(), ViewportCommand::Focus);
            ui.ctx().request_repaint();
        }
        if picked.is_some() {
            log::info!("Fleet: submenu window closes: an item was picked");
        }
        if close {
            log::info!("Fleet: submenu window closes: Esc or the Left arrow");
            set_open = Some(false);
            row.request_focus();
        }
        if ui.will_parent_close() {
            ui.data_mut(|data| data.remove_by_type::<MenuState>());
        }
        if let Some(set_open) = set_open {
            MenuState::from_id(ui.ctx(), menu_id, |state| {
                state.open_item = set_open.then_some(sub_id);
            });
        }
        (picked, row)
    }

    /// The window's top-left corner on the screen, in points.
    fn place(&self, row: Rect) -> Pos2 {
        let menu = self.menu.translate(self.screen.origin.to_vec2()).x_range();
        // The first item lines up with the row.
        let top = row.top() + self.screen.origin.y - self.margin_top;
        place(self.side, menu, top, self.size, self.screen.work)
    }

    /// Shows the submenu's window for this pass.
    fn window<R>(
        &self,
        ui: &Ui,
        row: Rect,
        sub_id: Id,
        viewport: ViewportId,
        window: &mut Window,
        add: &mut impl FnMut(&mut Ui) -> Option<R>,
    ) -> Option<Shown<R>> {
        let ctx = ui.ctx();
        let at = self.place(row);
        window.pass = ctx.cumulative_pass_nr();
        let title = format!("{} submenu {:016x}", app().list_name, sub_id.value());
        let builder = egui::ViewportBuilder::default()
            .with_title(title.clone())
            .with_decorations(false)
            .with_visible(false)
            .with_taskbar(false)
            .with_active(window.by_key)
            .with_resizable(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(at)
            .with_inner_size(self.size);
        let style = ui.style().clone();
        let focus_first = std::mem::take(&mut window.focus_first);
        let (content, factor) = (self.content, self.factor);
        let name = title.clone();
        let (picked, close) = scale::with_pixels(ctx, scale::natural(ctx), || {
            ctx.show_viewport_immediate(viewport, builder, |ui, _class| {
                let picked = scale::window(ui, &name, factor, |ui| {
                    ui.set_style(style.clone());
                    let shown = window_frame(&style).show(ui, |ui| {
                        ui.set_width(content.x);
                        ui.set_min_height(content.y);
                        ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                            // The first item is the first widget `add` makes.
                            let first = ui.next_auto_id();
                            let picked = add(ui);
                            if focus_first {
                                ui.memory_mut(|memory| memory.request_focus(first));
                            }
                            picked
                        })
                        .inner
                    });
                    shown.inner
                });
                let close =
                    ui.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::ArrowLeft));
                (picked, close)
            })
        });
        let how = if window.by_key { SW_SHOW } else { SW_SHOWNA };
        window.reveal.after_call(ctx, viewport, &title, how);
        let late = window
            .since
            .is_some_and(|since| since.elapsed() >= SHOW_LONGEST);
        if late && !window.reveal.is_shown() && !window.warned {
            window.warned = true;
            log::warn!(
                "Fleet: the submenu window is not on screen {} ms after it opened",
                SHOW_LONGEST.as_millis()
            );
        }
        Some(match picked {
            Some(pick) => Shown::Picked(pick),
            None if close => Shown::Close,
            None => Shown::Open {
                towards: Rect::from_min_size(at - self.screen.origin.to_vec2(), self.size),
            },
        })
    }
}

/// What the submenu's window did in a pass.
enum Shown<R> {
    Picked(R),
    /// Esc or the Left arrow closed it.
    Close,
    /// Still open; `towards` is where it is, in the parent's points.
    Open {
        towards: Rect,
    },
}

#[cfg(test)]
mod tests;
