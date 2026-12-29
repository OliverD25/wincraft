//! One step of a task: a line when it is through, its words while it is
//! open, and in a frame, with its copies and buttons, when it is the one
//! the user is on.

use egui::{
    pos2, vec2, Color32, CursorIcon, Id, Margin, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui,
};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::super::scale::{self, Tips};
use super::super::super::sizes;
use super::super::super::tasks::files::Files;
use super::super::super::tasks::progress::Stand;
use super::super::super::tasks::steps::{Piece, Step};
use super::super::buttons::{Button, Kind};
use super::super::{lines, select};
use super::act::Act;
use super::pieces::{self, lay, To};
use super::{note, remark, words, Face, Stop, WalkUi};

/// The room at both sides of a step, as the frame has it.
pub(super) const SIDE: f32 = 12.0;
const BOX: f32 = 16.0;
const BOX_GAP: f32 = 10.0;
/// The words of a step start here.
pub(super) const INDENT: f32 = SIDE + BOX + BOX_GAP;
const SIZE: f32 = 14.0;
const LINE: f32 = 20.0;
const OPEN_PAD: f32 = 6.0;
const DONE_PAD: f32 = 3.0;
const BIG: f32 = 15.0;
const BIG_LINE: f32 = 22.0;
const CODE_PAD: egui::Vec2 = vec2(10.0, 6.0);
/// "Copied" shows this long, in seconds.
const COPIED_S: f64 = 1.5;

fn plain_face(tokens: &Tokens) -> pieces::Face {
    pieces::Face {
        size: SIZE,
        line: LINE,
        colour: tokens.text_primary,
        strong: tokens.text_primary,
    }
}

/// What the user sees when the step worked, and other quiet text.
pub(super) fn quiet_face(tokens: &Tokens) -> pieces::Face {
    pieces::Face {
        colour: tokens.text_secondary,
        ..plain_face(tokens)
    }
}

/// "5. ", or nothing for a step with no number.
fn lead(step: &Step) -> String {
    if step.label.is_empty() {
        String::new()
    } else {
        format!("{}. ", step.label)
    }
}

/// Text over the width of `ui`; a link that was clicked.
pub(super) fn paragraph(
    ui: &mut Ui,
    lead: (&str, bool),
    words: &[Piece],
    face: pieces::Face,
    part: (&Tokens, Id),
) -> Option<Act> {
    paragraph_of(ui, lead, words, face, part, &Files::new())
}

/// `paragraph` of a step, whose names in `gone` are not there.
fn paragraph_of(
    ui: &mut Ui,
    lead: (&str, bool),
    words: &[Piece],
    face: pieces::Face,
    (tokens, id): (&Tokens, Id),
    gone: &Files,
) -> Option<Act> {
    let laid = lay(
        ui.painter(),
        lead,
        words,
        face,
        tokens,
        ui.available_width(),
        gone,
    );
    if laid.galley.job.text.is_empty() {
        // Only a command, which has its box below.
        return None;
    }
    let size = vec2(ui.available_width(), laid.galley.size().y);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    laid.paint(ui, rect.min, id)
}

/// The box of a step, to be clicked.
fn tick_box(ui: &Ui, at: Pos2, stand: &Stand, id: Id, tokens: &Tokens) -> Response {
    let rect = Rect::from_min_size(at, vec2(BOX, BOX));
    let response = ui
        .interact(rect.expand(4.0), id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    select::control(&response);
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 3.0, tokens.hover_bg);
    }
    let colour = match stand {
        Stand::Open => tokens.text_secondary,
        Stand::Yours(_) | Stand::Agent => tokens.success,
        Stand::Wrong(..) => tokens.warning,
    };
    let stroke = Stroke::new(1.3, colour);
    painter.rect_stroke(rect, 3.0, stroke, StrokeKind::Inside);
    match stand {
        Stand::Open => {}
        Stand::Yours(_) | Stand::Agent => {
            let point = |x: f32, y: f32| rect.min + vec2(x, y);
            let tick = vec![point(4.0, 8.4), point(6.9, 11.2), point(12.0, 5.2)];
            painter.add(Shape::line(tick, Stroke::new(1.6, colour)));
        }
        Stand::Wrong(..) => {
            let font = theme::semibold(lines::SMALL);
            let sign = lines::cut(painter, "!", font, colour, BOX);
            let at = rect.center() - sign.size() / 2.0;
            painter.galley(at, sign, Color32::PLACEHOLDER);
        }
    }
    response
}

/// What a click on the box does.
fn box_act(step: &Step, stand: &Stand) -> Act {
    let key = step.key.clone();
    match stand {
        Stand::Open => Act::Done(key),
        _ => Act::Undo(key),
    }
}

fn id(ui: &Ui, step: &Step, part: &str) -> Id {
    ui.id().with(("fleet-step", &step.key, part))
}

/// A step that is through: one line, with who ticked it and when. What the
/// user wrote about a wrong one shows whole.
pub(super) fn through(
    ui: &mut Ui,
    step: &Step,
    stand: &Stand,
    (tokens, now): (&Tokens, u64),
    (number, walk): (u32, &WalkUi),
    gone: &Files,
) -> Option<Act> {
    let painter = ui.painter().clone();
    let width = ui.available_width();
    // The remark icon shows under the mouse. A title on one line makes room
    // for it only then; one that may wrap always has the room.
    let line = vec2(width, LINE + 2.0 * DONE_PAD);
    let line = Rect::from_min_size(ui.cursor().min, line);
    let wraps = matches!(stand, Stand::Wrong(_, wrote) if !wrote.is_empty());
    let spare = if wraps || ui.rect_contains_pointer(line) {
        remark::ROOM
    } else {
        0.0
    };
    let when = match stand {
        Stand::Yours(at) => format!("you, {}", words::moment(*at, now)),
        Stand::Wrong(at, _) => format!("looks wrong, {}", words::moment(*at, now)),
        _ => words::by_agent(step.proof.as_deref()),
    };
    let grey = tokens.text_secondary;
    let font = theme::regular(lines::SMALL);
    let when = lines::cut(&painter, &when, font, grey, width * 0.4);
    let room = width - INDENT - SIDE - when.size().x - 12.0 - spare;
    let (line, files) = pieces::marked_line(&lead(step), &step.words, gone);
    let title = match stand {
        Stand::Wrong(_, wrote) if !wrote.is_empty() => {
            let mut job = pieces::line_job(&line, &files, grey, Some(LINE), SIZE);
            let format = text::format(theme::regular(SIZE), tokens.warning, Some(LINE));
            job.append(&format!("  {}{wrote}", words::YOU_WROTE), 0.0, format);
            job.wrap = egui::text::TextWrapping {
                max_width: room.max(1.0),
                ..Default::default()
            };
            painter.layout_job(job)
        }
        _ => {
            let mut job = pieces::line_job(&line, &files, grey, None, SIZE);
            job.wrap = lines::one_row(room);
            painter.layout_job(job)
        }
    };
    let height = title.size().y.max(LINE) + 2.0 * DONE_PAD;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    hover(ui, rect, &response, tokens);
    let first = rect.top() + DONE_PAD + LINE / 2.0;
    let at = pos2(rect.left() + SIDE, first - BOX / 2.0);
    let ticked = tick_box(ui, at, stand, id(ui, step, "box"), tokens);
    let top = if title.rows.len() > 1 {
        rect.top() + DONE_PAD
    } else {
        first - title.size().y / 2.0
    };
    let elided = title.elided;
    let left = rect.left() + INDENT;
    let from = pos2(left, top);
    let on_title = right_click(ui, Rect::from_min_size(from, title.size())).map(|at| {
        let letter = title.cursor_from_pos(at - from).index.0;
        (at, letter)
    });
    let menu = on_title.and_then(|(at, letter)| {
        let to = pieces::file_at(&line, &step.words, letter)?;
        let by_key = false;
        Some(Act::Menu { to, at, by_key })
    });
    let on_web = on_title.is_some_and(|(_, letter)| pieces::web_at(&line, &step.words, letter));
    let menu = menu.or_else(|| any_menu(ui, &response, step, gone).filter(|_| !on_web));
    select::text(&painter, from, title);
    let at = pos2(
        rect.right() - SIDE - when.size().x,
        first - when.size().y / 2.0,
    );
    select::text(&painter, at, when);
    let asked = remark_over(ui, rect, (at.x - 8.0, first), step, (number, walk), tokens);
    let clicked = response.clicked();
    match &step.proof {
        // On the box or the icon, which say what they do themselves.
        _ if !response.hovered() => {}
        Some(proof) if *stand == Stand::Agent => {
            response.tip(proof);
        }
        _ if elided => {
            response.tip(pieces::plain(&step.words));
        }
        _ => {}
    }
    if ticked.clicked() {
        return Some(box_act(step, stand));
    }
    if asked.is_some() || menu.is_some() {
        return asked.or(menu);
    }
    clicked.then(|| Act::On(Stop::Step(step.key.clone())))
}

/// The remark icon of a step that is not in the frame: only under the mouse.
fn remark_over(
    ui: &Ui,
    rect: Rect,
    at: (f32, f32),
    step: &Step,
    (number, walk): (u32, &WalkUi),
    tokens: &Tokens,
) -> Option<Act> {
    let of = (number, Some(step.key.clone()));
    let over = ui.rect_contains_pointer(rect);
    over.then(|| remark::icon(ui, at, of, walk, tokens))?
}

fn hover(ui: &Ui, rect: Rect, response: &Response, tokens: &Tokens) {
    if response.contains_pointer() {
        ui.painter().rect_filled(rect, 4.0, tokens.hover_bg);
    }
}

/// A step still to do that the user is not on yet.
pub(super) fn open(
    ui: &mut Ui,
    step: &Step,
    tokens: &Tokens,
    remark: (u32, &WalkUi),
    gone: &Files,
) -> Option<Act> {
    let painter = ui.painter().clone();
    let width = ui.available_width();
    let room = width - INDENT - SIDE;
    let face = plain_face(tokens);
    let title = lay(
        &painter,
        (&lead(step), false),
        &step.words,
        face,
        tokens,
        room - remark::ROOM,
        gone,
    );
    let boxes: Vec<Code> = pieces::fences(&step.words)
        .map(|words| Code::lay(ui, words, room, 0.0, tokens, false))
        .collect();
    let see = (!step.see.is_empty()).then(|| {
        let face = quiet_face(tokens);
        lay(
            &painter,
            (words::YOU_SEE, false),
            &step.see,
            face,
            tokens,
            room,
            gone,
        )
    });
    let mut height = 2.0 * OPEN_PAD + title.galley.size().y;
    height += boxes.iter().map(|code| code.height + 8.0).sum::<f32>();
    height += see.as_ref().map_or(0.0, |see| 4.0 + see.galley.size().y);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    hover(ui, rect, &response, tokens);
    let mut y = rect.top() + OPEN_PAD;
    let left = rect.left() + INDENT;
    let at = pos2(rect.left() + SIDE, y + (LINE - BOX) / 2.0);
    let ticked = tick_box(ui, at, &Stand::Open, id(ui, step, "box"), tokens);
    let at = (rect.right() - SIDE, y + LINE / 2.0);
    let asked = remark_over(ui, rect, at, step, remark, tokens);
    let after = title.galley.size().y;
    let mut link = title.paint(ui, pos2(left, y), id(ui, step, "words"));
    y += after;
    for code in boxes {
        let height = code.height;
        code.paint(
            ui,
            Rect::from_min_size(pos2(left, y + 8.0), vec2(room, height)),
        );
        y += height + 8.0;
    }
    if let Some(see) = see {
        link = link.or(see.paint(ui, pos2(left, y + 4.0), id(ui, step, "see")));
    }
    if ticked.clicked() {
        return Some(box_act(step, &Stand::Open));
    }
    if asked.is_some() {
        return asked;
    }
    if link.is_some() {
        return link;
    }
    let on = || Act::On(Stop::Step(step.key.clone()));
    any_menu(ui, &response, step, gone).or_else(|| response.clicked().then(on))
}

/// A right-click beside the names, anywhere on a step: the menu of its file,
/// when it names just one that is there. A button, a box or a link under the
/// mouse has the click itself.
fn any_menu(ui: &Ui, on: &Response, step: &Step, gone: &Files) -> Option<Act> {
    if !on.secondary_clicked() {
        return None;
    }
    let at = ui.input(|i| i.pointer.interact_pos())?;
    let mut tos = pieces::opens(step);
    tos.retain(|to| match to {
        To::File(words) => !gone.contains(words),
        To::Address(url) => !to.is_web() && !gone.contains(url),
    });
    let at = scale::from_window(ui, at);
    (!tos.is_empty()).then_some(Act::MenuAny { tos, at })
}

/// The fenced blocks of a text, each in its box with a button Copy. The key
/// C belongs to the step the user is on, so these have none.
pub(super) fn fences(ui: &mut Ui, words: &[Piece], tokens: &Tokens, walk: &WalkUi) -> Option<Act> {
    let mut act = None;
    let at = ui.input(|i| i.time);
    for (place, words) in pieces::fences(words).enumerate() {
        ui.add_space(8.0);
        let copied = walk.copied_text.as_ref();
        let since = copied.and_then(|(copied, since)| (copied == words).then_some(*since));
        let fresh = still_copied(ui, since, at);
        let label = if fresh {
            super::words::COPIED
        } else {
            super::words::COPY
        };
        let id = ui.id().with(("fleet-walk-fence", place, words));
        if boxed(
            ui,
            (words, false),
            (&Button::small(label, ""), None),
            id,
            tokens,
        ) == Some(Pressed::Copy)
        {
            act = Some(Act::CopyText(words.to_string()));
        }
    }
    act
}

/// Whether "Copied" still shows; it asks for the frame that takes it away.
pub fn still_copied(ui: &Ui, since: Option<f64>, at: f64) -> bool {
    let left = since.map_or(0.0, |since| since + COPIED_S - at);
    if left > 0.0 {
        let left = std::time::Duration::from_secs_f64(left);
        ui.ctx().request_repaint_after(left);
    }
    left > 0.0
}

#[derive(PartialEq)]
enum Pressed {
    Copy,
    Open,
    /// A right-click, and where.
    Menu(Pos2),
}

/// Where the right-click of this frame was, when it was on `rect`.
fn right_click(ui: &Ui, rect: Rect) -> Option<Pos2> {
    let on_it = ui.input(|i| i.pointer.secondary_clicked()) && ui.rect_contains_pointer(rect);
    let at = ui.input(|i| i.pointer.interact_pos())?;
    on_it.then(|| scale::from_window(ui, at))
}

/// A command or a text in its box with a button; a file has a button Open
/// too, a click on its words opens it, and a right-click opens its menu.
fn boxed(
    ui: &mut Ui,
    (words, gone): (&str, bool),
    (copy, open): (&Button, Option<&Button>),
    id: Id,
    tokens: &Tokens,
) -> Option<Pressed> {
    let size = copy.size(ui.painter());
    let open = open.map(|open| (open, open.size(ui.painter()).x + 6.0));
    let side = size.x + open.map_or(0.0, |(_, width)| width) + 8.0;
    let width = ui.available_width();
    let code = Code::lay(ui, words, width, side, tokens, gone);
    let (rect, _) = ui.allocate_exact_size(vec2(width, code.height), Sense::hover());
    let shown = code.paint(ui, rect);
    let at = pos2(rect.right() - 8.0 - size.x, rect.top() + CODE_PAD.y);
    let mut pressed = copy
        .put(ui, at, id, tokens)
        .clicked()
        .then_some(Pressed::Copy);
    if let Some((open, width)) = open {
        let at = at - vec2(width, 0.0);
        let button = open.put(ui, at, id.with("open"), tokens);
        let words = ui
            .interact(shown, id.with("words"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if button.clicked() || words.clicked() {
            pressed = Some(Pressed::Open);
        }
        pressed = right_click(ui, rect).map(Pressed::Menu).or(pressed);
    }
    pressed
}

/// A command or a text in its box, laid out.
struct Code {
    words: std::sync::Arc<egui::Galley>,
    height: f32,
    tokens: Tokens,
}

impl Code {
    /// `side`: the room a button at the right needs. `gone`: the words name
    /// a file that is not there.
    fn lay(ui: &Ui, words: &str, width: f32, side: f32, tokens: &Tokens, gone: bool) -> Self {
        let font = theme::mono(lines::SIZE);
        let colour = if gone {
            tokens.text_secondary
        } else {
            tokens.text_primary
        };
        let mut job = text::job(words, font, colour, Some(18.0));
        if gone {
            let font = theme::regular(lines::SIZE);
            let format = text::format(font, colour, Some(18.0));
            job.append(pieces::GONE, 0.0, format);
        }
        job.wrap = egui::text::TextWrapping {
            max_width: (width - 2.0 * CODE_PAD.x - side).max(1.0),
            ..Default::default()
        };
        let words = ui.painter().layout_job(job);
        let height = words.size().y.max(22.0) + 2.0 * CODE_PAD.y;
        Self {
            words,
            height,
            tokens: *tokens,
        }
    }

    /// Draws it; where its words are.
    fn paint(self, ui: &Ui, rect: Rect) -> Rect {
        let painter = ui.painter();
        painter.rect_filled(rect, 4.0, self.tokens.sunken_bg());
        let line = theme::line(ui.ctx(), self.tokens.border);
        painter.rect_stroke(rect, 4.0, line, StrokeKind::Inside);
        let size = self.words.size();
        let at = pos2(rect.left() + CODE_PAD.x, rect.center().y - size.y / 2.0);
        select::text(painter, at, self.words);
        Rect::from_min_size(at, size)
    }
}

/// The buttons Copy of the step the user is on: one for each command or
/// text, and Open for a file. The key C is on the one it copies next, and O
/// on the one it opens next.
fn copies(
    ui: &mut Ui,
    step: &Step,
    (tokens, gone): (&Tokens, &Files),
    walk: &mut WalkUi,
) -> Option<Act> {
    let all = pieces::copies(step);
    if walk.next_copy >= all.len() {
        walk.next_copy = 0;
    }
    let at = ui.input(|i| i.time);
    let copied = walk
        .copied
        .filter(|(_, since)| still_copied(ui, Some(*since), at));
    let opens = pieces::opens(step);
    if walk.next_open >= opens.len() {
        walk.next_open = 0;
    }
    let mut act = None;
    for (place, words) in all.into_iter().enumerate() {
        ui.add_space(8.0);
        let button = match copied {
            Some((done, _)) if done == place => Button::small(super::words::COPIED, ""),
            _ if place == walk.next_copy => {
                Button::small(super::words::COPY, super::words::COPY_KEY)
            }
            _ => Button::small(super::words::COPY, ""),
        };
        let id = id(ui, step, "copy").with(place);
        let to = To::File(words.to_string());
        let open = opens.iter().position(|one| *one == to).map(|place| {
            let next = place == walk.next_open;
            let key = if next { super::words::OPEN_KEY } else { "" };
            Button::small(super::words::OPEN, key)
        });
        let named = (words, gone.contains(words));
        match boxed(ui, named, (&button, open.as_ref()), id, tokens) {
            Some(Pressed::Copy) => act = Some(Act::Copy(place, words.to_string())),
            Some(Pressed::Open) => act = Some(Act::Link(to)),
            Some(Pressed::Menu(at)) => {
                let by_key = false;
                act = Some(Act::Menu { to, at, by_key });
            }
            None if walk.menu_for.as_ref() == Some(&to) => act = walk.menu_at(under(ui)),
            None => {}
        }
        ui.add_space(2.0);
    }
    act
}

/// Where a menu goes that the keyboard asked for: under what was drawn last.
fn under(ui: &Ui) -> Pos2 {
    ui.cursor().left_top()
}

/// The step the user is on. `chat`: there is a chat for the report.
/// `number`: its task's.
pub(super) fn framed(
    ui: &mut Ui,
    step: &Step,
    stand: &Stand,
    (face, chat, number): (&Face, bool, u32),
    walk: &mut WalkUi,
    gone: &Files,
) -> Option<Act> {
    let tokens = face.tokens;
    let noting = walk.note.as_ref().is_some_and(|note| note.step == step.key);
    let wrong = Stand::Wrong(0, String::new());
    let (colour, boxed) = if noting {
        (tokens.warning, &wrong)
    } else if matches!(stand, Stand::Wrong(..)) {
        (tokens.warning, stand)
    } else {
        (tokens.accent, stand)
    };
    ui.add_space(6.0);
    let mut act = None;
    let frame = egui::Frame::NONE
        .fill(tokens.panel_bg)
        .stroke(theme::stroke(ui.ctx(), 1.5, colour))
        .corner_radius(6.0)
        .inner_margin(Margin {
            left: (INDENT - 1.0) as i8,
            right: 11,
            top: 11,
            bottom: 11,
        });
    // Behind everything in the frame, for the clicks nothing else takes.
    let back = egui::UiBuilder::new()
        .id_salt(id(ui, step, "back"))
        .sense(Sense::click());
    let back = ui.scope_builder(back, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let big = pieces::Face {
                size: BIG,
                line: BIG_LINE,
                ..plain_face(tokens)
            };
            let title = pieces::before_box(step);
            let part = (tokens, id(ui, step, "words"));
            let (width, top) = (ui.available_width(), ui.cursor().top());
            act = ui
                .scope(|ui| {
                    ui.set_max_width(width - remark::ROOM);
                    paragraph_of(ui, (&lead(step), false), title, big, part, gone)
                })
                .inner;
            if ui.cursor().top() <= top {
                // Only a command, in a box: the remark icon has its own line.
                ui.add_space(BIG_LINE);
            }
            let under_title = under(ui);
            act = copies(ui, step, (tokens, gone), walk).or(act.take());
            if !step.see.is_empty() {
                ui.add_space(4.0);
                let part = (tokens, id(ui, step, "see"));
                let see = paragraph_of(
                    ui,
                    (words::YOU_SEE, true),
                    &step.see,
                    quiet_face(tokens),
                    part,
                    gone,
                );
                act = see.or(act.take());
                let menu_for = |piece: &Piece| {
                    walk.menu_for.is_some() && pieces::opened_by(piece) == walk.menu_for
                };
                if step.see.iter().any(menu_for) {
                    act = walk.menu_at(under(ui)).or(act.take());
                }
                act = fences(ui, &step.see, tokens, walk).or(act.take());
            }
            // A link in the title, or a file whose box has no button.
            act = walk.menu_at(under_title).or(act.take());
            if noting {
                act = note::show(ui, face, chat, walk).or(act.take());
                return;
            }
            if let Stand::Wrong(_, wrote) = stand {
                if !wrote.is_empty() {
                    ui.add_space(4.0);
                    let words = format!("{}{wrote}", words::YOU_WROTE);
                    let font = theme::regular(SIZE);
                    lines::wrapped(ui, &words, font, tokens.warning, (LINE, 6));
                }
            }
            ui.add_space(12.0);
            act = buttons(ui, step, stand, tokens).or(act.take());
        })
    });
    act = act.or_else(|| any_menu(ui, &back.response, step, gone));
    let rect = back.inner.response.rect;
    let at = rect.min + vec2(SIDE, 12.0 + (BIG_LINE - BOX) / 2.0);
    if tick_box(ui, at, boxed, id(ui, step, "box"), tokens).clicked() && !noting {
        act = Some(box_act(step, stand));
    }
    let at = (rect.right() - SIDE, rect.top() + 12.0 + BIG_LINE / 2.0);
    let of = (number, Some(step.key.clone()));
    act = remark::icon(ui, at, of, walk, tokens).or(act);
    sizes::framed(ui, rect);
    if walk.arrives(&Stop::Step(step.key.clone())) {
        ui.scroll_to_rect(rect.expand(8.0), None);
    }
    ui.add_space(6.0);
    act
}

fn buttons(ui: &mut Ui, step: &Step, stand: &Stand, tokens: &Tokens) -> Option<Act> {
    let mut act = None;
    let key = || step.key.clone();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        let ticked = matches!(stand, Stand::Yours(_) | Stand::Agent);
        let (words, kind) = if ticked {
            (words::UNDO, Kind::Plain)
        } else {
            (words::DONE, Kind::Main)
        };
        if Button::new(words, words::ENTER, kind)
            .add(ui, tokens)
            .clicked()
        {
            act = Some(if ticked {
                Act::Undo(key())
            } else {
                Act::Done(key())
            });
        }
        let wrong = Button::new(super::words::WRONG, super::words::WRONG_KEY, Kind::Plain);
        if wrong.add(ui, tokens).clicked() {
            act = Some(Act::Wrong(key()));
        }
    });
    act
}
