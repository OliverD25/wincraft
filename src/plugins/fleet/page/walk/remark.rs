//! The remark icon, a speech bubble at a task and at each of its steps.
//! One click copies a short line that names it and opens the project's
//! chat; the user pastes it there and writes on. Fleet sends nothing, and
//! nothing changes at the task.

use egui::{pos2, vec2, Color32, CursorIcon, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use crate::core::theme::{self, Tokens};

use super::super::super::scale::{self, Tips};
use super::super::super::tasks::progress;
use super::super::super::tasks::steps::Step;
use super::super::super::window::DeckUi;
use super::super::{buttons, lines, select};
use super::act::Act;
use super::step::still_copied;
use super::{pieces, words, Shown, WalkUi};

/// The number of a task, and the key of the step in it that is meant.
pub(super) type Of = (u32, Option<String>);

pub(super) const SIDE: f32 = buttons::SMALL_HEIGHT;
/// The icon with the space beside it.
pub(super) const ROOM: f32 = SIDE + 8.0;
/// The bubble in the icon.
const BUBBLE: Vec2 = vec2(13.0, 9.0);
/// The text of a step is cut at about this many letters.
const LONGEST: usize = 80;

/// Draws the icon with its right end at `right` and its middle at `middle`.
pub(super) fn icon(
    ui: &Ui,
    (right, middle): (f32, f32),
    of: Of,
    walk: &WalkUi,
    tokens: &Tokens,
) -> Option<Act> {
    let at = pos2(right - SIDE, middle - SIDE / 2.0);
    let rect = Rect::from_min_size(at, Vec2::splat(SIDE));
    let id = ui.id().with(("fleet-remark", &of));
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    select::control(&response);
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, tokens.radius_row, tokens.hover_bg);
    }
    let copied = walk.remarked.as_ref().filter(|(done, _)| *done == of);
    let clicked = response.clicked();
    if still_copied(ui, copied.map(|(_, at)| *at), ui.input(|i| i.time)) {
        let from = rect.center() - vec2(7.0, 7.0);
        let tick = [(3.0, 7.4), (5.6, 10.0), (11.0, 4.4)].map(|(x, y)| from + vec2(x, y));
        painter.add(Shape::line(tick.to_vec(), Stroke::new(1.7, tokens.success)));
        said(ui, rect, words::COPIED, tokens);
    } else {
        let colour = if response.hovered() {
            tokens.text_primary
        } else {
            tokens.text_secondary
        };
        bubble(painter, rect.center(), colour);
        response.tip(match of.1 {
            Some(_) => words::REMARK_STEP,
            None => words::REMARK_TASK,
        });
    }
    clicked.then_some(Act::Remark(of))
}

fn bubble(painter: &Painter, middle: Pos2, colour: Color32) {
    let stroke = Stroke::new(1.2, colour);
    let rect = Rect::from_center_size(middle - vec2(0.0, 1.0), BUBBLE);
    const ROUND: f32 = 2.5;
    let mut around = Vec::new();
    let corners = [
        (rect.left_top(), vec2(1.0, 1.0), 180.0_f32),
        (rect.right_top(), vec2(-1.0, 1.0), 270.0),
        (rect.right_bottom(), vec2(-1.0, -1.0), 0.0),
    ];
    let corner = |around: &mut Vec<Pos2>, (at, inside, from): (Pos2, Vec2, f32)| {
        let centre = at + inside * ROUND;
        for turn in [0.0, 30.0, 60.0, 90.0] {
            let turn = (from + turn).to_radians();
            around.push(centre + vec2(turn.cos(), turn.sin()) * ROUND);
        }
    };
    for one in corners {
        corner(&mut around, one);
    }
    // The tail, at the left under the bubble.
    let under = rect.left_bottom();
    around.push(under + vec2(6.0, 0.0));
    around.push(under + vec2(3.0, 3.0));
    around.push(under + vec2(3.0, 0.0));
    corner(&mut around, (under, vec2(1.0, -1.0), 90.0));
    painter.add(Shape::closed_line(around, stroke));
    for x in [-3.0, 0.0, 3.0] {
        painter.circle_filled(rect.center() + vec2(x, 0.0), 0.9, colour);
    }
}

/// "Copied" under the icon or the button that did it, over what is there, as
/// a tooltip is.
pub fn said(ui: &Ui, icon: Rect, words: &str, tokens: &Tokens) {
    let painter = scale::over(ui, "fleet-remark-copied");
    let font = theme::regular(lines::SMALL);
    let view = ui.clip_rect();
    let room = view.width() - 20.0;
    let words = lines::cut(&painter, words, font, tokens.text_primary, room);
    let size = words.size() + vec2(12.0, 6.0);
    let left = (icon.right() - size.x).max(view.left() + 4.0);
    let mut at = pos2(left, icon.bottom() + 4.0);
    // R can be about a step that is scrolled out of view.
    if at.y + size.y > view.bottom() {
        at.y = icon.top() - 4.0 - size.y;
    }
    at.y = at.y.min(view.bottom() - 4.0 - size.y).max(view.top() + 4.0);
    let pill = Rect::from_min_size(at, size);
    painter.rect(
        pill,
        4.0,
        tokens.panel_bg,
        theme::line(ui.ctx(), tokens.border),
        egui::StrokeKind::Inside,
    );
    let at = pill.center() - words.size() / 2.0;
    painter.galley(at, words, Color32::PLACEHOLDER);
}

/// The line for a task of the page, or for one of its steps.
pub(super) fn words_of(state: &mut DeckUi, shown: &Shown, of: &Of) -> Option<String> {
    let (number, key) = of;
    let row = shown.rows.iter().find(|row| row.number == *number)?;
    // The page's words of a task are "2. Title", without the time.
    let title = row.words.split_once(". ").map_or("", |(_, title)| title);
    let project = &shown.project.name;
    let Some(key) = key else {
        return Some(line(project, *number, title, None));
    };
    let body = state.tasks.body(&shown.project, *number)?;
    let steps = progress::in_parts(&body);
    let (part, step) = steps.iter().find(|(_, step)| step.key == *key)?;
    Some(line(project, *number, title, Some((part, step))))
}

/// `WinCraft, task 107 "Try a real chat", step 20 "Delete the file": `.
/// The user writes on after it, so it ends with a space.
fn line(project: &str, number: u32, title: &str, step: Option<(&str, &Step)>) -> String {
    let named = |name: String, text: String| match text.is_empty() {
        true => name,
        false => format!("{name} \"{text}\""),
    };
    let mut line = named(format!("{}, task {number}", clean(project)), clean(title));
    if let Some((part, step)) = step {
        let name = if step.label.is_empty() {
            "step".to_string()
        } else {
            progress::step_name(part, step)
        };
        line.push_str(", ");
        line.push_str(&named(name, short(&clean(&pieces::plain(&step.words)))));
    }
    line.push_str(": ");
    line
}

/// On one line, without the marks of a task file and without the quotes
/// the line itself has around it.
fn clean(text: &str) -> String {
    let words = text.replace("**", "");
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let mark = |letter: char| {
        letter.is_control() || matches!(letter, '`' | '"' | '\u{201c}' | '\u{201d}' | '\u{201e}')
    };
    words.replace(mark, "").trim().to_string()
}

/// Cut at a word, and without the full stop at its end.
fn short(text: &str) -> String {
    let Some((end, _)) = text.char_indices().nth(LONGEST) else {
        return text.strip_suffix('.').unwrap_or(text).to_string();
    };
    // A word that ends right at the limit stays whole.
    let end = match text[end..].starts_with(' ') {
        true => end,
        false => text[..end].rfind(' ').unwrap_or(end),
    };
    let cut = text[..end].trim_end_matches([' ', ',', '.', ';', ':']);
    format!("{cut}\u{2026}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::fleet::tasks::steps::Piece;

    fn step(label: &str, words: Vec<Piece>) -> Step {
        Step {
            key: "key".to_string(),
            label: label.to_string(),
            ticked: None,
            line: 1,
            first_line: String::new(),
            words,
            see: Vec::new(),
            proof: None,
        }
    }

    fn text(words: &str) -> Vec<Piece> {
        vec![Piece::Text(words.to_string())]
    }

    #[test]
    fn a_task_and_its_steps_are_named() {
        let title = "Try a real Codex chat and approval in Fleet";
        let task = "WinCraft, task 107 \"Try a real Codex chat and approval in Fleet\"";
        assert_eq!(line("WinCraft", 107, title, None), format!("{task}: "));
        let delete = step(
            "20",
            vec![
                Piece::Text("Delete the file ".to_string()),
                Piece::Code("C:\\Users\\Public\\fleet-test.txt".to_string()),
                Piece::Text(".".to_string()),
            ],
        );
        assert_eq!(
            line("WinCraft", 107, title, Some(("", &delete))),
            format!("{task}, step 20 \"Delete the file C:\\Users\\Public\\fleet-test.txt\": ")
        );
        let more = step("1-3", text("Open the app."));
        let named = line("WinCraft", 107, title, Some(("", &more)));
        assert!(named.ends_with(", steps 1-3 \"Open the app\": "), "{named}");
        let named = line("WinCraft", 107, title, Some(("Part B", &more)));
        assert!(named.contains(", Part B steps 1-3 \""), "{named}");
        let bare = step("", text("Look"));
        let named = line("WinCraft", 107, title, Some(("", &bare)));
        assert!(named.ends_with(", step \"Look\": "), "{named}");
    }

    #[test]
    fn marks_quotes_and_line_breaks_are_taken_out() {
        assert_eq!(
            line(
                "a \"b\"",
                1,
                "**Press** `Win+C`\r\nand \u{201c}wait\u{201d}",
                None
            ),
            "a b, task 1 \"Press Win+C and wait\": "
        );
        assert_eq!(line("a", 1, "**", None), "a, task 1: ");
    }

    #[test]
    fn a_long_step_is_cut_at_a_word() {
        let long = "word ".repeat(30);
        let cut = short(long.trim());
        assert!(cut.ends_with("word\u{2026}"), "{cut}");
        assert!((70..=81).contains(&cut.chars().count()), "{cut}");
        let one = "\u{457}".repeat(200);
        assert_eq!(short(&one).chars().count(), 81, "a word with no end");
        let whole = "x".repeat(80);
        assert_eq!(short(&whole), whole);
        assert_eq!(short(&format!("{whole} more")), format!("{whole}\u{2026}"));
    }
}
