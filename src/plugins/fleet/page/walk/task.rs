//! One task on the page: its links, name and state, the bar, its steps with
//! the one the user is on in a frame, the end card, and what stands under
//! them.

use std::sync::Arc;

use egui::{pos2, vec2, Rect, Sense, Ui};

use crate::core::app::app;
use crate::core::theme::{self, Tokens};

use super::super::super::tasks::files::Files;
use super::super::super::tasks::progress::{self, Counts, Stand, Walk};
use super::super::super::tasks::steps::{Block, Body, Piece};
use super::super::super::tasks::tick::Ticked;
use super::super::super::tasks::{parse, HIDE_TASK, OPEN_CHAT, OPEN_FILE};
use super::super::buttons::{self, Button, Kind};
use super::super::view::Task;
use super::super::{lines, rows, select};
use super::act::Act;
use super::end::{self, End};
use super::step::{self, paragraph, quiet_face, INDENT, SIDE};
use super::{mark, mark_on_top, remark, small, words, DeckUi, Face, Shown, Stop, WalkUi};

const LINK_LINE: f32 = 20.0;
/// Between the parts of the row over a task.
const GAP: f32 = 16.0;
const TITLE: f32 = 18.0;
const TITLE_LINE: f32 = 26.0;
const BAR: f32 = 4.0;
const BAR_LEAST: f32 = 120.0;

/// The open task, as the file and the user's memory have it.
struct Opened<'a> {
    task: &'a parse::Task,
    row: &'a Task,
    body: Arc<Body>,
    walk: Option<Walk>,
    counts: Counts,
    /// Every step was gone through.
    through: bool,
    /// The step in the frame, by its key.
    framed: Option<String>,
    /// There is a task after it.
    next: bool,
}

impl Opened<'_> {
    fn no_steps(&self) -> bool {
        self.body.steps().next().is_none()
    }

    /// The option the user picked, when the file still has it.
    fn picked(&self) -> Option<&str> {
        let picked = self.walk.as_ref()?.choice.as_deref()?;
        let mut all = self.body.choices();
        all.any(|choice| choice.name == picked).then_some(picked)
    }

    fn reported(&self) -> Option<u64> {
        self.walk.as_ref()?.reported
    }

    /// The heading of the end card; None while there is something to do.
    fn ended(&self, marked: bool) -> Option<&'static str> {
        let only_text = self.no_steps() && self.body.choices().next().is_none();
        if self.picked().is_some() {
            Some(words::PICKED)
        } else if self.through {
            Some(words::THROUGH)
        } else if only_text && (marked || self.reported().is_some()) {
            Some(words::MARKED)
        } else {
            None
        }
    }
}

fn opened<'a>(shown: &'a Shown, number: u32, state: &mut DeckUi) -> Option<Opened<'a>> {
    let project = &shown.project;
    let task = project.tasks.iter().find(|task| task.number == number)?;
    let place = shown.rows.iter().position(|row| row.number == number)?;
    let body = state.tasks.body(project, number).unwrap_or_default();
    let walk = state.tasks.walk(&project.path, number).cloned();
    let counts = progress::counts(&body, walk.as_ref());
    let through = counts.total > 0 && counts.done + counts.wrong >= counts.total;
    let has = |key: &str| body.steps().any(|step| step.key == key);
    let framed = match &state.page.walk.at {
        // At the end a step is only looked at: the memory keeps no place.
        Some(Stop::Step(key)) if through && has(key) => Some(key.clone()),
        _ if through => None,
        _ => progress::current(&body, walk.as_ref()).map(|step| step.key.clone()),
    };
    Some(Opened {
        task,
        row: &shown.rows[place],
        body,
        walk,
        counts,
        through,
        framed,
        next: place + 1 < shown.rows.len(),
    })
}

/// The key of the step in the frame.
pub(super) fn framed(shown: &Shown, state: &mut DeckUi) -> Option<String> {
    opened(shown, shown.number?, state)?.framed
}

/// Whether the end card shows, and not "Mark as done".
pub(super) fn ended(shown: &Shown, state: &mut DeckUi) -> bool {
    let open = shown.number.and_then(|number| opened(shown, number, state));
    open.is_some_and(|open| open.ended(state.page.walk.marked).is_some())
}

pub(super) fn show(
    ui: &mut Ui,
    shown: &Shown,
    number: u32,
    face: &Face,
    state: &mut DeckUi,
) -> Option<Act> {
    let open = opened(shown, number, state)?;
    let last_box = state.tasks.walks.last_box;
    let walk = &mut state.page.walk;
    let ended = open.ended(walk.marked);
    settle_keys(&open, ended.is_some(), shown.chat, walk);
    if let Some(framed) = &open.framed {
        walk.bring_note(framed, |key| open.body.steps().any(|step| step.key == key));
    }
    let tokens = face.tokens;
    let font = theme::semibold(TITLE);
    let line = (TITLE_LINE, 3);
    let (width, top) = (ui.available_width(), ui.cursor().top());
    let right = ui.cursor().left() + width;
    ui.scope(|ui| {
        ui.set_max_width(width - remark::ROOM);
        lines::wrapped(ui, &open.row.words, font, tokens.text_primary, line);
    });
    let at = (right, top + TITLE_LINE / 2.0);
    let mut act = remark::icon(ui, at, (number, None), walk, tokens);
    ui.add_space(2.0);
    small(ui, &state_line(&open, face.look.now), tokens);
    if open.counts.total > 0 {
        ui.add_space(8.0);
        bar(ui, &open, tokens);
    }
    ui.add_space(8.0);
    let part = (shown.chat, last_box, &*shown.project.gone);
    act = blocks(ui, &open, face, part, walk).or(act);
    let only_text = open.no_steps() && open.body.choices().next().is_none();
    if let Some(heading) = ended {
        let end = End {
            heading,
            report: progress::report(number, &open.body, open.walk.as_ref()),
            chat: shown.chat,
            next: open.next,
            after: match open.reported() {
                Some(at) => words::was_reported(at, face.look.now),
                None => words::AFTER.to_string(),
            },
        };
        act = end::card(ui, &end, face, walk).or(act);
    } else if only_text {
        act = end::mark_done(ui, face, walk).or(act);
    }
    foot(ui, &open, face, walk).or(act)
}

/// The stops of the arrow keys, and where the keys are when the last place
/// is gone or was never picked. No place means the framed step.
fn settle_keys(open: &Opened, ended: bool, chat: bool, walk: &mut WalkUi) {
    let mut stops = vec![Stop::File];
    if chat {
        stops.push(Stop::Chat);
    }
    for block in &open.body.blocks {
        match block {
            Block::Step(step) => stops.push(Stop::Step(step.key.clone())),
            Block::Choice(choice) => stops.push(Stop::Choice(choice.name.clone())),
            _ => {}
        }
    }
    let choices = open.body.choices().next().is_some();
    if ended || open.no_steps() && !choices {
        stops.push(Stop::End);
    }
    if !open.body.why.is_empty() {
        stops.push(Stop::Why);
    }
    stops.push(Stop::Hide);
    walk.stops = stops;
    if !open.through && matches!(walk.at, Some(Stop::Step(_))) {
        // The memory has it as the step the user is on.
        walk.at = None;
    }
    if walk.at.as_ref().is_some_and(|at| walk.stops.contains(at)) {
        return;
    }
    walk.at = if ended {
        Some(Stop::End)
    } else if open.framed.is_some() {
        None
    } else if choices {
        let recommended = open.body.choices().find(|choice| choice.recommended);
        let first = recommended.or_else(|| open.body.choices().next());
        first.map(|choice| Stop::Choice(choice.name.clone()))
    } else {
        Some(Stop::End)
    };
}

/// The row over a task, which stays while the task scrolls: the way back
/// at the left, the next task at the right, and the links to the file and
/// the chat between them, or under them where there is no room.
pub(super) fn head(
    ui: &mut Ui,
    shown: &Shown,
    number: u32,
    face: &Face,
    state: &mut DeckUi,
) -> Option<Act> {
    let open = opened(shown, number, state)?;
    let walk = &mut state.page.walk;
    let tokens = face.tokens;
    let width = ui.available_width();
    let line = |ui: &mut Ui, height: f32| {
        let size = vec2(width, height);
        ui.allocate_exact_size(size, Sense::hover()).0
    };
    let base = ui.id();
    let id = |name: &str| base.with(("fleet-walk-link", name));
    let first = line(ui, buttons::LARGE_HEIGHT);
    let back = Button::large(words::ALL, words::ALL_KEY, Kind::Accent);
    let mut left = first.left() + back.size(ui.painter()).x + GAP;
    let pressed = back.put(ui, first.min, id(words::ALL), tokens);
    let mut act = pressed.clicked().then_some(Act::All);

    let mut right = first.right();
    let mut under = None;
    if open.next {
        let next = Button::large(words::NEXT_LINK, words::NEXT_KEY, Kind::Plain);
        let wide = next.size(ui.painter()).x;
        let at = if left + wide <= right {
            right -= wide + GAP;
            pos2(right + GAP, first.top())
        } else {
            ui.add_space(6.0);
            let second = line(ui, buttons::LARGE_HEIGHT);
            left = second.left() + wide + GAP;
            under = Some(second);
            second.min
        };
        let pressed = next.put(ui, at, id(words::NEXT_LINK), tokens);
        act = pressed.clicked().then_some(Act::Next(true)).or(act);
    }

    let mut links = vec![(OPEN_FILE, Stop::File)];
    if shown.chat {
        links.push((OPEN_CHAT, Stop::Chat));
    }
    let wide = |words: &str| buttons::link_width(ui.painter(), words);
    let widths: Vec<f32> = links.iter().map(|(words, _)| wide(words)).collect();
    let all = widths.iter().sum::<f32>() + GAP * (widths.len() - 1) as f32;
    let beside = under.unwrap_or(first);
    let (mut x, mut y) = if left + all <= right {
        (right - all, beside.center().y)
    } else {
        ui.add_space(6.0);
        let own = line(ui, LINK_LINE);
        (own.left(), own.center().y)
    };
    for ((words, stop), wide) in links.into_iter().zip(widths) {
        if x + wide > first.right() + 0.5 && x > first.left() {
            // Not even a line of their own has room for both.
            let own = line(ui, LINK_LINE);
            (x, y) = (own.left(), own.center().y);
        }
        let link = buttons::link(
            ui,
            (pos2(x, y), false),
            words,
            tokens.text_secondary,
            id(words),
        );
        mark_on_top(ui, link.rect, &stop, face, walk);
        if link.clicked() {
            act = Some(match stop {
                Stop::File => Act::File,
                _ => Act::Chat,
            });
        }
        x += wide + GAP;
    }
    act
}

/// "Reported 21:52 · Ready to test · you do: open the app".
fn state_line(open: &Opened, now: u64) -> String {
    let parts = [
        open.reported().map(|at| words::reported(at, now)),
        open.task.state.clone(),
        open.body
            .you_do
            .as_ref()
            .map(|what| format!("you do: {what}")),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(" \u{b7} ")
}

fn bar(ui: &mut Ui, open: &Opened, tokens: &Tokens) {
    let size = vec2(ui.available_width(), 17.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let font = theme::regular(lines::SMALL);
    let room = rect.width() - BAR_LEAST - SIDE;
    let lay = |minutes, room| {
        let words = words::progress(open.counts, minutes);
        let color = tokens.text_secondary;
        lines::cut(ui.painter(), &words, font.clone(), color, room)
    };
    let mut words = lay(open.row.minutes, f32::INFINITY);
    if words.size().x > room {
        // No room for the time: the count alone says more than half a time.
        words = lay(None, room);
    }
    let x = rect.right() - words.size().x;
    let at = pos2(x, rect.center().y - words.size().y / 2.0);
    select::text(ui.painter(), at, words);
    let bar = Rect::from_min_max(
        pos2(rect.left(), rect.center().y - BAR / 2.0),
        pos2(x - SIDE, rect.center().y + BAR / 2.0),
    );
    rows::through(ui.painter(), bar, open.counts, tokens);
}

fn blocks(
    ui: &mut Ui,
    open: &Opened,
    face: &Face,
    (chat, last_box, missing): (bool, Option<Ticked>, &Files),
    walk: &mut WalkUi,
) -> Option<Act> {
    let tokens = face.tokens;
    let number = open.task.number;
    let mut act = None;
    for (at, block) in open.body.blocks.iter().enumerate() {
        let asked = match block {
            Block::Heading(words) => {
                ui.add_space(if at == 0 { 4.0 } else { 14.0 });
                let words = [Piece::Text(words.clone())];
                text(ui, (at, &words), true, (tokens, walk));
                ui.add_space(4.0);
                None
            }
            Block::Text(words) => {
                ui.add_space(4.0);
                let link = text(ui, (at, words), false, (tokens, walk));
                ui.add_space(4.0);
                link
            }
            Block::Choice(choice) => {
                let picked = open.picked() == Some(choice.name.as_str());
                end::option(ui, choice, picked, face, walk)
            }
            Block::Step(step) => {
                let stand = progress::stand(step, open.walk.as_ref());
                // A step that was done may name a file that was removed since.
                let none = Files::new();
                let ticked = matches!(stand, Stand::Yours(_) | Stand::Agent);
                let gone = if ticked { &none } else { missing };
                let asked = if open.framed.as_ref() == Some(&step.key) {
                    step::framed(ui, step, &stand, (face, chat, number), walk, gone)
                } else if stand == Stand::Open {
                    step::open(ui, step, tokens, (number, walk), gone)
                } else {
                    step::through(
                        ui,
                        step,
                        &stand,
                        (tokens, face.look.now),
                        (number, walk),
                        gone,
                    )
                };
                if walk.ticked.as_ref() == Some(&step.key) {
                    box_line(ui, last_box, tokens);
                }
                asked
            }
        };
        act = asked.or(act);
    }
    if open.body.blocks.is_empty() {
        act = text(ui, (0, &rest(&open.task.text)), false, (tokens, walk));
    }
    act
}

/// Text in line with the steps' boxes, with the code in it in boxes under
/// it.
fn text(
    ui: &mut Ui,
    (at, words): (usize, &[Piece]),
    heading: bool,
    (tokens, walk): (&Tokens, &WalkUi),
) -> Option<Act> {
    let id = ui.id().with(("fleet-walk-text", at));
    let face = if heading {
        super::pieces::Face {
            size: lines::SIZE,
            line: 18.0,
            colour: tokens.text_primary,
            strong: tokens.text_primary,
        }
    } else {
        quiet_face(tokens)
    };
    let mut act = None;
    let sides = egui::Margin::symmetric(SIDE as i8, 0);
    egui::Frame::NONE.inner_margin(sides).show(ui, |ui| {
        act = match words {
            [Piece::Text(all)] if heading => paragraph(ui, (all, true), &[], face, (tokens, id)),
            _ => paragraph(ui, ("", false), words, face, (tokens, id)),
        };
        act = step::fences(ui, words, tokens, walk).or(act.take());
    });
    act
}

/// Why the last tick is not in the file.
fn box_line(ui: &mut Ui, last: Option<Ticked>, tokens: &Tokens) {
    let words = match last {
        Some(Ticked::NoBox) => words::NO_BOX,
        Some(Ticked::Moved) => words::MOVED,
        Some(Ticked::Failed) => words::FAILED,
        Some(Ticked::Written | Ticked::Same) | None => return,
    };
    let sides = egui::Margin {
        left: INDENT as i8,
        right: SIDE as i8,
        top: 0,
        bottom: 4,
    };
    let frame = egui::Frame::NONE.inner_margin(sides);
    frame.show(ui, |ui| small(ui, app().list_label(words), tokens));
}

/// The text of a task with no steps and no options, without the lines the
/// page shows in their own places.
fn rest(text: &str) -> Vec<Piece> {
    const SHOWN: [&str; 7] = [
        "state:",
        "you do:",
        "kind:",
        "added:",
        "wait:",
        "done when:",
        "why:",
    ];
    let own = |line: &&str| {
        let line = line.trim_start_matches(['-', '*', ' ']).to_lowercase();
        !SHOWN.iter().any(|label| line.starts_with(label))
    };
    let lines: Vec<&str> = text.lines().filter(own).collect();
    vec![Piece::Text(lines.join("\n").trim().to_string())]
}

/// Done when, the fold with why and history, and the quiet way to hide it.
fn foot(ui: &mut Ui, open: &Opened, face: &Face, walk: &mut WalkUi) -> Option<Act> {
    let tokens = face.tokens;
    let mut act = None;
    let small_face = super::pieces::Face {
        size: lines::SMALL,
        line: 17.0,
        ..quiet_face(tokens)
    };
    let sides = egui::Margin::symmetric(SIDE as i8, 0);
    ui.add_space(14.0);
    egui::Frame::NONE.inner_margin(sides).show(ui, |ui| {
        let base = ui.id();
        if !open.body.done_when.is_empty() {
            let id = (tokens, base.with("fleet-done-when"));
            let lead = (words::DONE_WHEN, false);
            act = paragraph(ui, lead, &open.body.done_when, small_face, id);
            ui.add_space(4.0);
        }
        let link = |ui: &mut Ui, words: &str, colour, stop: Stop, walk: &mut WalkUi| {
            let size = vec2(ui.available_width(), LINK_LINE);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let id = base.with(("fleet-walk-foot", format!("{stop:?}")));
            let response = buttons::link(ui, (rect.left_center(), false), words, colour, id);
            mark(ui, response.rect, &stop, face, walk);
            response.clicked()
        };
        if !open.body.why.is_empty() {
            let sign = if walk.why { "\u{2304}" } else { "\u{203a}" };
            let title = format!("{sign} {}", words::WHY);
            if link(ui, &title, tokens.accent, Stop::Why, walk) {
                act = Some(Act::Why);
            }
            if walk.why {
                for (at, words) in open.body.why.iter().enumerate() {
                    ui.add_space(4.0);
                    let id = (tokens, base.with(("fleet-why", at)));
                    act = paragraph(ui, ("", false), words, small_face, id).or(act.take());
                    act = step::fences(ui, words, tokens, walk).or(act.take());
                }
                ui.add_space(8.0);
            }
        }
        if link(ui, HIDE_TASK, tokens.text_secondary, Stop::Hide, walk) {
            act = Some(Act::Hide);
        }
    });
    act
}
