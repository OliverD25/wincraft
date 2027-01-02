//! Mini mode (design section 8): the window shrinks to a narrow column of
//! status marks, one per chat in list order, with a thin line between
//! groups. A click on a mark brings the chat's window to the front; resting
//! the mouse on one shows the hover panel beside the column, in a small
//! window of its own that never takes the mouse or the keyboard. The
//! button at the top brings the full list back; the app's icon stands over it. When chats have emoji
//! (`icons`), the column grows from 30 to 52 px and each mark has its
//! chat's emoji beside it; a chat with none leaves that place empty, so
//! the marks stay in one line.

use std::time::Duration;

use egui::{pos2, vec2, CursorIcon, Painter, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::core::app::Name;
use crate::core::theme::Tokens;
use crate::core::ui_bridge::HostChannel;
use crate::ui::reveal::Immediate;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNA;

use super::brand::{self, Brand};
use super::hover;
use super::icons::draw as icon_draw;
use super::icons::Slot;
use super::inbox;
use super::marks;
use super::model::{ChatLine, Line, Mark};
use super::news;
use super::no_windows;
use super::old_mark;
use super::open_app::open_chat;
use super::parts;
use super::rows::Look;
use super::scale::{self, Tips};
use super::sizes::{self, Part};
use super::subs;
use super::window::{DeckUi, Pick};
use super::MarkStyle;

/// The column's width, as on the design page.
pub const WIDTH: f32 = 30.0;
/// Its width when chats have emoji: the mark, a 4 px gap, the emoji.
pub const WIDE: f32 = 52.0;
const ICON_GAP: f32 = 4.0;
const WIDE_SEP: f32 = 30.0;
/// The strip at the top: the app's icon, and under it the button back to
/// the full list.
pub const TOP: f32 = BRAND + BACK;
const BRAND: f32 = 20.0;
const BACK: f32 = 24.0;
const PAD: f32 = 6.0;
const GAP: f32 = 6.0;
const SEP_WIDTH: f32 = 16.0;
const BUTTON: egui::Vec2 = egui::Vec2::new(22.0, 20.0);
/// The column never grows taller than this; more marks scroll.
const TALLEST: f32 = 720.0;
pub const FULL_TIP: &str = "Full list";

/// One place in the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    /// A chat, by its place in the list's lines.
    Chat(usize),
    /// A folded group, by its place in the lines: its most urgent mark.
    Group(usize),
    /// The thin line between two groups.
    Gap,
}

/// The column's items in list order: each group's chats (or one mark for a
/// folded group), a line between groups. The hidden chats at the
/// end are left out, as on the design page.
pub fn items(lines: &[Line]) -> Vec<Item> {
    let mut items = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        match line {
            Line::Group(group) => {
                if !items.is_empty() && items.last() != Some(&Item::Gap) {
                    items.push(Item::Gap);
                }
                if group.folded && group.chats > 0 {
                    items.push(Item::Group(at));
                }
            }
            // A stand-in has a mark only while it holds folded sub-sessions:
            // nothing else would stand for them.
            Line::Chat(chat) if !chat.hidden && (!chat.stand_in || chat.subs.folded.is_some()) => {
                items.push(Item::Chat(at));
            }
            Line::Chat(_) | Line::Space(_) | Line::HiddenSubs(_) | Line::Sub(_) => {}
            Line::Hidden(_) | Line::Add(_) | Line::Forgotten(_) => break,
        }
    }
    if items.last() == Some(&Item::Gap) {
        items.pop();
    }
    items
}

fn item_height(item: &Item) -> f32 {
    match item {
        Item::Gap => 1.0,
        _ => marks::SIZE,
    }
}

/// The tops of the items, from the top of the column under the strip.
pub fn tops(items: &[Item]) -> Vec<f32> {
    let mut y = PAD;
    items
        .iter()
        .map(|item| {
            let top = y;
            y += item_height(item) + GAP;
            top
        })
        .collect()
}

/// Whether the column shows emoji: some chat in it has one, or a folded
/// group in it.
pub fn wide(lines: &[Line], items: &[Item]) -> bool {
    items.iter().any(|item| match item {
        Item::Chat(at) => matches!(&lines[*at], Line::Chat(row) if row.icon.emoji().is_some()),
        Item::Group(at) => matches!(&lines[*at], Line::Group(group) if group.icon.is_some()),
        Item::Gap => false,
    })
}

/// The column's width.
pub fn width(wide: bool) -> f32 {
    if wide {
        WIDE
    } else {
        WIDTH
    }
}

/// The size the window takes in mini mode, in points.
pub fn size(items: &[Item], wide: bool) -> egui::Vec2 {
    let marks: f32 =
        items.iter().map(item_height).sum::<f32>() + GAP * items.len().saturating_sub(1) as f32;
    vec2(width(wide), (TOP + 2.0 * PAD + marks).min(TALLEST))
}

/// The window's size for a column of `size`, drawn `factor` times its
/// design size. It never grows taller than the largest column.
pub fn window(size: egui::Vec2, factor: f32) -> egui::Vec2 {
    let tall = (size.y * factor).min(TALLEST.max(size.y));
    vec2((size.x * factor).ceil(), tall.ceil())
}

/// Where a mark's top-left corner is in its cell: in the middle, or at the
/// left of the mark and its emoji, which sit together in the middle.
pub fn mark_at(cell: Rect, wide: bool) -> egui::Pos2 {
    let mark = vec2(marks::SIZE / 2.0, marks::SIZE / 2.0);
    if !wide {
        return cell.center() - mark;
    }
    let both = marks::SIZE + ICON_GAP + icon_draw::EM;
    pos2(cell.center().x - both / 2.0, cell.center().y - mark.y)
}

/// Where the emoji's place starts in a wide cell.
pub fn icon_at(cell: Rect) -> egui::Pos2 {
    let mark = mark_at(cell, true);
    pos2(
        mark.x + marks::SIZE + ICON_GAP,
        cell.center().y - icon_draw::EM / 2.0,
    )
}

/// One frame of the column, at the list's text size. True when the button
/// asks for the full list.
pub(super) fn show(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) -> bool {
    let parts = [(Part::List, ui.max_rect())];
    state.sizes.agree(look.settings);
    sizes::input(ui, state, &parts, &|_| parts[0].1.top());
    let factor = state.sizes.factor(Part::List);
    let full = scale::show(ui, Part::List.name(), parts[0].1, factor, |ui| {
        column(ui, lines, look, state, to_host)
    });
    sizes::after(ui, state, &parts, look.tokens, to_host);
    full
}

fn column(
    ui: &mut Ui,
    lines: &[Line],
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) -> bool {
    let tokens = look.tokens;
    let full = ui.max_rect();
    let strip = Rect::from_min_size(full.min, vec2(full.width(), TOP));
    let drag = ui.interact(strip, ui.id().with("cd-mini-strip"), Sense::drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    let middle = strip.center().x;
    let button = Rect::from_center_size(pos2(middle, strip.bottom() - BACK / 2.0), BUTTON);
    let back = ui
        .interact(button, ui.id().with("cd-mini-full"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .tip(FULL_TIP);
    let painter = ui.painter_at(full);
    let icon = pos2(
        middle - brand::ICON / 2.0,
        strip.top() + 4.0 + brand::ICON / 2.0,
    );
    Brand::icon_only().show(ui, &painter, icon);
    if back.hovered() {
        painter.rect_filled(button, 4.0, tokens.hover_bg);
    }
    paint_full_icon(&painter, button, tokens);
    let mut below = strip.bottom();
    let old = Rect::from_min_size(
        pos2(full.left(), below),
        vec2(full.width(), old_mark::mini_room()),
    );
    let old_clicked = old_mark::mini(ui, old);
    below = old.bottom();
    if let Some(says) = state.cache.says {
        let info = Rect::from_min_size(
            pos2(full.left(), below),
            vec2(full.width(), no_windows::MINI),
        );
        no_windows::mini_icon(ui, info, says, tokens);
        below = info.bottom();
    }
    let count = inbox::count(state);
    let colour = inbox::colour(state, tokens);
    let badge = Rect::from_min_size(pos2(full.left(), below), vec2(full.width(), counted(count)));
    let inbox_clicked = news::draw::mini_count(ui, badge, (count, colour), tokens);
    if inbox_clicked {
        news::turn_to(state, news::Tab::Inbox);
    }

    let items = items(lines);
    let tops = tops(&items);
    let wide = wide(lines, &items);
    let column_width = width(wide);
    let column = Rect::from_min_max(pos2(full.left(), badge.bottom()), full.max);
    let mut resting: Option<(Rect, &ChatLine)> = None;
    let mut column_ui = ui.new_child(egui::UiBuilder::new().max_rect(column));
    let shown = egui::ScrollArea::vertical()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink(false)
        .show(&mut column_ui, |ui| {
            let height = (size(&items, wide).y - TOP).max(column.height());
            let (area, _) = ui.allocate_exact_size(vec2(column_width, height), Sense::hover());
            let painter = ui.painter_at(area);
            for (item, top) in items.iter().zip(&tops) {
                let y = area.top() + top;
                match item {
                    Item::Gap => {
                        let sep = if wide { WIDE_SEP } else { SEP_WIDTH };
                        let x = area.center().x - sep / 2.0;
                        painter.hline(x..=x + sep, y + 0.5, Stroke::new(1.0, tokens.border));
                    }
                    Item::Chat(at) => {
                        let Line::Chat(line) = &lines[*at] else {
                            continue;
                        };
                        let cell = cell(area, y, column_width);
                        let pick = Pick::Chat(line.chat.id.to_string());
                        let id = ui.id().with(("cd-mini", &line.chat.id));
                        let response = ui.interact(cell, id, Sense::click());
                        let selected = state.selected.as_ref() == Some(&pick);
                        paint_cell(&painter, cell, selected, response.hovered(), tokens);
                        let place = mark_at(cell, wide);
                        if line.stand_in {
                            let size = vec2(marks::SIZE, marks::SIZE);
                            marks::stand_in(&painter, Rect::from_min_size(place, size), tokens);
                        } else {
                            mark(&painter, place, line.chat.mark, look);
                        }
                        if wide {
                            icon_draw::at(&painter, icon_at(cell), &line.icon, tokens);
                        }
                        sizes::picked(ui, cell, selected, &mut state.scroll_to_selected);
                        if response.clicked() {
                            state.selected = Some(pick);
                        }
                        if parts::click_opens(ui, &response, look.settings) && !line.stand_in {
                            open_chat(
                                line.chat.window.map(isize::from),
                                &line.chat.id,
                                &line.chat.title,
                                to_host,
                            );
                        }
                        if response.hovered() {
                            resting = Some((cell, line));
                        }
                    }
                    Item::Group(at) => {
                        let Line::Group(group) = &lines[*at] else {
                            continue;
                        };
                        let cell = cell(area, y, column_width);
                        let id = ui.id().with(("cd-mini-g", &group.key));
                        let response = ui
                            .interact(cell, id, Sense::hover())
                            .tip(format!("{} \u{b7} {} chats", group.name, group.chats));
                        paint_cell(&painter, cell, false, response.hovered(), tokens);
                        mark(&painter, mark_at(cell, wide), group.roll, look);
                        if let Some(emoji) = group.icon.as_deref().filter(|_| wide) {
                            let slot = Slot::Own(emoji.to_string());
                            icon_draw::at(&painter, icon_at(cell), &slot, tokens);
                        }
                    }
                }
            }
        });
    sizes::scrolled(&column_ui, shown);
    let resting = resting.filter(|_| ui.ctx().input(|i| i.pointer.has_pointer()));
    if let Some((cell, line)) = resting {
        let still = ui.ctx().input(|i| i.pointer.time_since_last_movement());
        if still >= hover::DELAY {
            panel(ui, cell, line, look, &mut state.mini_hover);
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(hover::DELAY - still));
        }
    }
    back.clicked() || inbox_clicked || old_clicked
}

/// The room the count of the Inbox takes under the Full list button: none
/// when it is empty.
pub fn counted(count: usize) -> f32 {
    if count > 0 {
        news::draw::MINI_COUNT
    } else {
        0.0
    }
}

/// The place of one mark: the column's width, a little taller than the
/// mark.
fn cell(area: Rect, top: f32, width: f32) -> Rect {
    Rect::from_min_size(
        pos2(area.left() + 2.0, top - GAP / 2.0),
        vec2(width - 4.0, marks::SIZE + GAP),
    )
}

fn paint_cell(painter: &Painter, cell: Rect, selected: bool, hovered: bool, tokens: &Tokens) {
    if selected {
        painter.rect_filled(cell, 4.0, tokens.selection_bg);
        painter.rect_stroke(
            cell,
            4.0,
            Stroke::new(1.0, tokens.accent),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(cell, 4.0, tokens.hover_bg);
    }
}

fn mark(painter: &Painter, at: egui::Pos2, mark: Mark, look: &Look) {
    marks::paint(
        painter,
        at,
        mark,
        MarkStyle::Shapes,
        look.tokens,
        look.clock,
    );
}

/// The button's icon: the mini mode arrow turned round, pointing out.
fn paint_full_icon(painter: &Painter, rect: Rect, tokens: &Tokens) {
    let origin = rect.center() - vec2(6.0, 6.0);
    let at = |x: f32, y: f32| origin + vec2(x, y);
    let stroke = Stroke::new(1.2, tokens.text_secondary);
    painter.line_segment([at(4.5, 2.0), at(4.5, 10.0)], stroke);
    painter.line_segment([at(7.5, 4.0), at(9.5, 6.0)], stroke);
    painter.line_segment([at(9.5, 6.0), at(7.5, 8.0)], stroke);
}

static HOVER_TITLE: Name = Name::new(|app| app.list_words("Fleet chat"));

/// What the panel holds: the chat, its emoji, and which of its sub-sessions
/// have no mark in the column: those the user folded, and those the user hid.
pub(super) fn laid(painter: &Painter, line: &ChatLine, look: &Look) -> hover::Panel {
    let panel = hover::layout(painter, &line.chat, look, hover::OWN_WIDTH, None)
        .with_icon(painter, &line.icon);
    let hidden = Some(line.subs.hidden).filter(|hidden| *hidden > 0);
    let hidden = hidden.map(subs::words::hidden_below);
    match subs::words::below(line).or(hidden) {
        None => panel,
        Some(words) => panel.with_hidden(painter, &words, look.tokens),
    }
}

/// The hover panel beside the column, in a small window of its own: the
/// column is too narrow to hold it. It never takes the mouse or the
/// keyboard, and it goes when the mouse leaves the mark. It is made hidden
/// and shown once it has drawn (`reveal`), so it never shows white first.
fn panel(ui: &Ui, cell: Rect, line: &ChatLine, look: &Look, reveal: &mut Immediate) {
    let ctx = ui.ctx();
    let factor = scale::factor(ui);
    let Some(outer) = ctx.input(|i| i.viewport().outer_rect) else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::background());
    let size = (laid(&painter, line, look).size * factor).ceil();
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    let right_room = monitor.is_none_or(|m| outer.right() + GAP + size.x <= m.x);
    let left = if right_room {
        outer.right() + GAP
    } else {
        outer.left() - GAP - size.x
    };
    let builder = egui::ViewportBuilder::default()
        .with_title(&*HOVER_TITLE)
        .with_decorations(false)
        .with_visible(false)
        .with_taskbar(false)
        .with_active(false)
        .with_resizable(false)
        .with_mouse_passthrough(true)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(pos2(left, outer.top() + scale::in_window(ui, cell).top()))
        .with_inner_size(size);
    let tokens = *look.tokens;
    let settings = look.settings.clone();
    let (now, clock) = (look.now, look.clock);
    let id = egui::ViewportId::from_hash_of("wincraft-fleet-mini-hover");
    scale::with_pixels(ctx, scale::natural(ctx), || {
        ctx.show_viewport_immediate(id, builder, |ui, _class| {
            let look = Look {
                tokens: &tokens,
                settings: &settings,
                now,
                clock,
                shares: &Default::default(),
                find: "",
                agents: &Default::default(),
            };
            scale::window(ui, "fleet-mini-hover", factor, |ui| {
                let painter = ui.painter().clone();
                let laid = laid(&painter, line, &look);
                hover::paint(&painter, ui.max_rect(), 0, laid, &line.chat, &look);
            });
        })
    });
    reveal.after_call(ctx, id, &HOVER_TITLE, SW_SHOWNA);
}
