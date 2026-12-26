//! Marking text of a page with the mouse, to copy it.
//!
//! The page draws its texts with `text`, inside an `area` (what scrolls as
//! one). At the end of the frame the area knows where every text is, so a
//! drag finds the letters under the mouse, also over several texts.
//! `places` does the counting of letters.
//!
//! egui marks the text of its own labels, but there a mark starts when the
//! button goes down, and here a click on a text picks a step or opens a
//! task. So a mark starts only with a drag that egui itself no longer takes
//! for a click, and nothing else happens on such a drag. egui draws the
//! marked letters.
//!
//! Esc and Ctrl+C belong to a mark while there is one (`keys`, before all
//! other keys).

mod places;

use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

use egui::style::ScrollAnimation;
use egui::text::{CCursor, CharIndex};
use egui::text_selection::{visuals::paint_text_selection, CCursorRange};
use egui::{
    vec2, Color32, Context, CursorIcon, Event, Galley, Id, Key, Modifiers, Painter, PointerButton,
    Popup, Pos2, Rect, Response, Sense, SetOpenCommand, Shape, Ui,
};

use crate::core::theme::Tokens;

use super::super::scale;
use super::super::window::DeckUi;
use places::{Place, Spot, Text};

/// The entry of the menu of a marked text.
const COPY: &str = "Copy";
const COPY_KEY: &str = "Ctrl+C";
/// A drag this near to the upper or lower edge scrolls the page.
const EDGE: f32 = 24.0;
/// Points a second for each point further out, and at most.
const EDGE_SPEED: f32 = 16.0;
const EDGE_MOST: f32 = 1400.0;
/// The scroll bar, in the empty side of the page.
const BAR: f32 = 12.0;
/// How strong the accent is behind a marked text.
const FILL: f32 = 0.4;

/// The button went down at `at`, a place in the window.
#[derive(Clone)]
struct Press {
    area: Id,
    at: Pos2,
    spot: Spot,
    /// It is a drag, so it marks.
    drags: bool,
}

#[derive(Clone)]
struct Mark {
    area: Id,
    /// Where it began, and where the mouse is.
    ends: (Spot, Spot),
    words: String,
    /// Drawn last in this pass; one not drawn any more is gone.
    pass: u64,
}

#[derive(Clone, Default)]
struct Selecting {
    /// The area that is drawn now, and its texts so far.
    area: Option<Id>,
    texts: Vec<Text>,
    /// The button is down on a control of the page.
    held: bool,
    press: Option<Press>,
    /// The letters under the last three presses. The first click of a
    /// double-click can move the text away from under the mouse.
    clicks: [Option<(Id, Spot)>; 3],
    mark: Option<Mark>,
    /// Where the menu of the mark is open.
    menu: Option<Pos2>,
    /// The menu asked to copy this.
    asked: Option<String>,
}

/// egui waits for ever when `with` asks the context for anything.
fn change<R>(ctx: &Context, with: impl FnOnce(&mut Selecting) -> R) -> R {
    ctx.data_mut(|data| with(data.get_temp_mut_or_default(Id::NULL)))
}

/// Whether the menu of a marked text shows.
pub fn has_menu(ctx: &Context) -> bool {
    change(ctx, |now| now.menu.is_some())
}

/// Draws a text that can be marked, in the order the texts are read.
pub fn text(painter: &Painter, at: Pos2, galley: Arc<Galley>) {
    if galley.is_empty() {
        return;
    }
    let rect = Rect::from_min_size(at, galley.size());
    let shape = Shape::galley(at, Arc::clone(&galley), Color32::PLACEHOLDER);
    let shape = painter.add(shape);
    change(painter.ctx(), |now| {
        if now.area.is_some() {
            now.texts.push(Text {
                rect,
                galley,
                shape,
            });
        }
    });
}

/// A button, a box or a link of the page: a drag from it marks nothing.
pub fn control(response: &Response) {
    if response.is_pointer_button_down_on() {
        change(&response.ctx, |now| now.held = true);
    }
}

/// Draws an area whose texts can be marked. `name` says what it shows: with
/// another name the mark is gone. What `add` asks for is left out when it
/// comes from the second click of a double-click on a text.
pub fn area<R>(
    ui: &mut Ui,
    name: impl Hash + Debug,
    add: impl FnOnce(&mut Ui) -> Option<R>,
) -> Option<R> {
    let ctx = ui.ctx().clone();
    let id = Id::new(("fleet-select", name));
    change(&ctx, |now| {
        now.area = Some(id);
        now.held = false;
        now.texts.clear();
    });
    let act = add(ui);
    let mut now = change(&ctx, std::mem::take);
    now.area = None;
    let again = now.finish(ui, id);
    change(&ctx, |kept| *kept = now);
    act.filter(|_| !again)
}

/// The mouse in one frame.
struct Mouse {
    /// In the window, and in the points of the page.
    at: Option<Pos2>,
    here: Option<Pos2>,
    pressed: bool,
    down: bool,
    touch: bool,
    /// 2 for a double-click, 3 for a triple one.
    clicks: usize,
    right_click: bool,
    /// Further from its press it is no click any more.
    click: f32,
}

impl Mouse {
    fn read(ui: &Ui) -> Self {
        let click = ui.ctx().options(|o| o.input_options.max_click_dist);
        let mouse = ui.input(|i| Self {
            at: i.pointer.interact_pos(),
            here: None,
            pressed: i.pointer.button_pressed(PointerButton::Primary),
            down: i.pointer.primary_down(),
            touch: i.any_touches(),
            clicks: if i.pointer.button_triple_clicked(PointerButton::Primary) {
                3
            } else if i.pointer.button_double_clicked(PointerButton::Primary) {
                2
            } else {
                0
            },
            right_click: i.pointer.secondary_clicked(),
            click,
        });
        Self {
            here: mouse.at.map(|at| scale::from_window(ui, at)),
            ..mouse
        }
    }
}

impl Selecting {
    /// The page is drawn: what the mouse does with its texts. Whether a
    /// text was clicked for the second or third time.
    fn finish(&mut self, ui: &Ui, area: Id) -> bool {
        let ctx = ui.ctx();
        let pass = ctx.cumulative_pass_nr();
        let mine = |mark: &Mark| mark.area == area;
        if self.mark.as_ref().is_some_and(|m| m.pass + 1 < pass) {
            self.mark = None;
        }
        let mouse = Mouse::read(ui);
        let view = ui.clip_rect();
        let layer = mouse.at.and_then(|at| ctx.layer_id_at(at));
        let on_page = layer == Some(ui.layer_id());
        let inside = mouse.here.filter(|here| on_page && view.contains(*here));
        let on_bar = on_page
            && mouse
                .here
                .is_some_and(|here| (here.x - view.right()).abs() < BAR);
        // A menu lies over the page, and its Copy needs the mark.
        let on_menu = layer.is_some_and(|layer| layer.order > ui.layer_id().order);
        if mouse.pressed && !on_menu {
            if self.press.as_ref().is_some_and(|press| press.area == area) {
                self.press = None;
            }
            if !on_bar && (inside.is_some() || self.mark.as_ref().is_some_and(mine)) {
                self.mark = None;
            }
            if let (Some(at), Some(here), false) = (mouse.at, inside, on_bar) {
                self.pressed(area, at, here);
            }
        }
        self.drag(ui, area, &mouse, pass);
        let again = mouse.clicks > 0 && inside.is_some() && self.clicked(area, mouse.clicks, pass);
        self.show(ui, area, pass);
        if self.press.as_ref().is_some_and(|press| press.drags) {
            ctx.set_cursor_icon(CursorIcon::Text);
        } else if let Some(here) = inside {
            // Links, buttons and what a click opens have the hand already.
            let free = ctx.output(|output| output.cursor_icon) == CursorIcon::Default;
            if free && places::over(&self.texts, here).is_some() {
                ctx.set_cursor_icon(CursorIcon::Text);
            }
        }
        let opens = inside.filter(|here| mouse.right_click && self.marked_at(area, *here));
        self.menu(ui, area, opens);
        again
    }

    fn pressed(&mut self, area: Id, at: Pos2, here: Pos2) {
        self.clicks.rotate_left(1);
        self.clicks[2] = None;
        if self.held {
            return;
        }
        let spot = |place| Spot::new(&self.texts, place);
        self.clicks[2] = places::over(&self.texts, here).map(|place| (area, spot(place)));
        self.press = places::nearest(&self.texts, here).map(|place| Press {
            area,
            at,
            spot: spot(place),
            drags: false,
        });
    }

    fn drag(&mut self, ui: &Ui, area: Id, mouse: &Mouse, pass: u64) {
        let Some(mut press) = self.press.take_if(|press| press.area == area) else {
            return;
        };
        if let (Some(at), Some(here)) = (mouse.at, mouse.here) {
            // A finger scrolls the page.
            press.drags |= at.distance(press.at) > mouse.click && !mouse.touch;
            if press.drags {
                if let Some(place) = places::nearest(&self.texts, here) {
                    self.mark = Some(Mark {
                        area,
                        ends: (press.spot.clone(), Spot::new(&self.texts, place)),
                        words: String::new(),
                        pass,
                    });
                }
                if mouse.down {
                    scroll(ui, here.y, at.y - press.at.y);
                }
            }
        }
        if mouse.down {
            self.press = Some(press);
        }
    }

    /// A double-click marks the word under its first click, a triple-click
    /// the paragraph. False when the first click was on no text.
    fn clicked(&mut self, area: Id, clicks: usize, pass: u64) -> bool {
        let Some(first) = self.clicks[3 - clicks].clone() else {
            return false;
        };
        self.clicks = std::array::from_fn(|_| Some(first.clone()));
        let (of, spot) = first;
        let nth = places::find(&self.texts, &spot).filter(|_| of == area);
        if let Some(nth) = nth {
            let words = self.texts[nth].words();
            let (from, to) = if clicks == 2 {
                places::word(words, spot.letter)
            } else {
                places::paragraph(words, spot.letter)
            };
            let end = |letter| Spot::new(&self.texts, (nth, letter));
            self.mark = Some(Mark {
                area,
                ends: (end(from), end(to)),
                words: String::new(),
                pass,
            });
        }
        true
    }

    /// Where the mark begins and ends now, in the order of the page.
    fn range(&self, area: Id) -> Option<(Place, Place)> {
        let mark = self.mark.as_ref().filter(|mark| mark.area == area)?;
        let place = |spot: &Spot| Some((places::find(&self.texts, spot)?, spot.letter));
        let (a, b) = (place(&mark.ends.0)?, place(&mark.ends.1)?);
        Some((a.min(b), a.max(b)))
    }

    /// Paints the mark over the texts of this frame, and takes its words.
    fn show(&mut self, ui: &Ui, area: Id, pass: u64) {
        let range = self.range(area);
        let Some(mark) = self.mark.as_mut().filter(|mark| mark.area == area) else {
            return;
        };
        let Some((from, to)) = range else {
            // An agent changed the task, or the fold was closed.
            self.mark = None;
            return;
        };
        mark.pass = pass;
        mark.words = places::copied(&self.texts, from, to);
        let mut visuals = ui.visuals().clone();
        let (fill, letters) = colours(&Tokens::get(ui.ctx()));
        visuals.selection.bg_fill = fill;
        visuals.selection.stroke.color = letters;
        let view = ui.clip_rect();
        for (nth, start, end) in places::parts(from, to) {
            let text = &self.texts[nth];
            if start >= end || !text.rect.intersects(view) {
                continue;
            }
            let last = text.galley.end().index;
            let cursor = |letter: usize, prefer_next_row| CCursor {
                index: CharIndex(letter).min(last),
                prefer_next_row,
            };
            let range = CCursorRange::two(cursor(start, true), cursor(end, false));
            let mut galley = Arc::clone(&text.galley);
            paint_text_selection(&mut galley, &visuals, &range, None);
            ui.ctx().graphics_mut(|graphics| {
                let Some(list) = graphics.get_mut(ui.layer_id()) else {
                    return;
                };
                list.mutate_shape(text.shape, |clipped| {
                    if let Shape::Text(text) = &mut clipped.shape {
                        text.galley = galley;
                    }
                });
            });
        }
    }

    fn marked_at(&self, area: Id, here: Pos2) -> bool {
        let over = places::over(&self.texts, here);
        let inside = |(from, to), at| from <= at && at < to;
        matches!((self.range(area), over), (Some(range), Some(at)) if inside(range, at))
    }

    /// The menu of a marked text; `opens` with a right-click on it.
    fn menu(&mut self, ui: &Ui, area: Id, opens: Option<Pos2>) {
        let Some(mark) = self.mark.as_ref().filter(|mark| mark.area == area) else {
            return;
        };
        self.menu = opens.or(self.menu);
        let Some(at) = self.menu else {
            return;
        };
        let at = Rect::from_pos(at);
        let place = ui.interact(at, area.with("menu"), Sense::hover());
        let popup = Popup::menu(&place)
            .open_memory(opens.map(|_| SetOpenCommand::Bool(true)))
            .at_position(at.min);
        let mut copy = false;
        let shown = scale::menu(popup, ui.layer_id(), at, |ui| {
            let button = egui::Button::new(COPY).shortcut_text(COPY_KEY);
            if ui.add(button).clicked() {
                copy = true;
                ui.close();
            }
        });
        if copy {
            self.asked = Some(mark.words.clone());
            ui.ctx().request_repaint();
        }
        if shown.is_none() {
            self.menu = None;
        }
    }
}

/// Behind a marked text, and its letters. They have one colour, whatever
/// they had before, so grey words and links are easy to read on it too.
fn colours(tokens: &Tokens) -> (Color32, Color32) {
    (tokens.accent.gamma_multiply(FILL), tokens.text_primary)
}

/// How fast the page scrolls down with the mouse at `y`, in points a second.
fn speed(view: Rect, y: f32) -> f32 {
    let under = y - (view.bottom() - EDGE);
    let over = view.top() + EDGE - y;
    let out = if under > 0.0 { under } else { -over.max(0.0) };
    (out * EDGE_SPEED).clamp(-EDGE_MOST, EDGE_MOST)
}

/// A drag at an edge of the page goes on into what is not in view.
/// `moved`: how far down the mouse is from where it went down, so a drag
/// along the first line does not scroll.
fn scroll(ui: &Ui, y: f32, moved: f32) {
    let view = ui.clip_rect();
    let speed = speed(view, y);
    let more = if speed > 0.0 {
        ui.min_rect().bottom() > view.bottom() + 1.0
    } else {
        ui.min_rect().top() < view.top() - 1.0
    };
    if speed * moved <= 0.0 || !more {
        return;
    }
    let step = ui.input(|i| i.stable_dt).min(0.1);
    ui.scroll_with_delta_animation(vec2(0.0, -speed * step), ScrollAnimation::none());
    ui.ctx().request_repaint();
}

/// Ctrl+C and Esc while a text is marked, before anything else of the
/// window looks at them, and what the menu asked to copy.
pub fn keys(ui: &Ui, state: &mut DeckUi) {
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    let menu = Popup::is_any_open(ctx);
    let (marked, asked) = change(ctx, |now| {
        let mark = now.mark.as_ref();
        let marked = mark.is_some_and(|mark| mark.pass + 1 >= pass && !mark.words.is_empty());
        (marked, now.asked.take())
    });
    let mut copied = asked;
    if marked {
        let copy = ui.input_mut(|i| {
            let before = i.events.len();
            i.events.retain(|event| !matches!(event, Event::Copy));
            i.events.len() < before
        });
        // An open menu closes with Esc, and the mark stays.
        let esc = !menu && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        change(ctx, |now| {
            if copy {
                copied = now.mark.as_ref().map(|mark| mark.words.clone());
            }
            if esc {
                now.mark = None;
                now.press = None;
            }
        });
    }
    if let Some(words) = copied {
        super::walk::copy(state, &words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::{ThemeChoice, ThemeName};
    use crate::core::theme;

    /// How well two colours can be told apart, 1 to 21 (WCAG).
    fn contrast(a: Color32, b: Color32) -> f32 {
        let light = |colour: Color32| {
            let [red, green, blue, _] = egui::Rgba::from(colour).to_array();
            0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn a_marked_text_is_easy_to_read_in_every_theme() {
        let ctx = Context::default();
        for name in ThemeName::ALL {
            for mode in [ThemeChoice::Dark, ThemeChoice::Light] {
                theme::apply(&ctx, name, mode);
                let tokens = Tokens::get(&ctx);
                let (fill, letters) = colours(&tokens);
                for back in [tokens.window_bg, tokens.panel_bg, tokens.sunken_bg()] {
                    let under = back.blend(fill);
                    let read = contrast(under, letters);
                    assert!(read >= 4.5, "{name:?} {mode:?}: the letters {read}");
                    let seen = contrast(under, back);
                    assert!(seen >= 1.4, "{name:?} {mode:?}: the mark {seen}");
                }
            }
        }
    }

    #[test]
    fn the_page_scrolls_faster_further_out() {
        let view = Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(50.0, 900.0));
        assert_eq!(speed(view, 500.0), 0.0);
        assert!(speed(view, 890.0) > 0.0 && speed(view, 890.0) < speed(view, 930.0));
        assert!(speed(view, 110.0) < 0.0);
        assert_eq!(speed(view, 5000.0), EDGE_MOST);
        assert_eq!(speed(view, -5000.0), -EDGE_MOST);
    }
}
