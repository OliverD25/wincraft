//! Text with bold words, code and links in it, and what of a step can be
//! copied.

use std::ops::Range;
use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, CursorIcon, Galley, Id, Painter, Pos2, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::super::scale::{self, Tips};
use super::super::super::tasks::steps::{self, Piece, Step};

/// How a text is drawn: its size, the height of its lines, its colour and
/// that of its bold words.
#[derive(Clone, Copy)]
pub struct Face {
    pub size: f32,
    pub line: f32,
    pub colour: Color32,
    pub strong: Color32,
}

/// A text laid out, with its links by the characters they cover.
pub struct Laid {
    pub galley: Arc<Galley>,
    links: Vec<(Range<usize>, String)>,
}

const CODE_DROP: f32 = 2.0;

/// Lays `pieces` out after a `lead`: its words, and whether they are bold.
/// A fenced block is left out, it has a box of its own.
pub fn lay(
    painter: &Painter,
    (lead, bold_lead): (&str, bool),
    pieces: &[Piece],
    face: Face,
    tokens: &Tokens,
    width: f32,
) -> Laid {
    let line = Some(face.line);
    let plain = text::format(theme::regular(face.size), face.colour, line);
    let bold = text::format(theme::semibold(face.size), face.strong, line);
    let mut job = LayoutJob::default();
    let mut links = Vec::new();
    job.append(lead, 0.0, if bold_lead { &bold } else { &plain }.clone());
    let mut at = lead.chars().count();
    for (index, piece) in pieces.iter().enumerate() {
        let (words, format) = match piece {
            Piece::Text(words) => (words, plain.clone()),
            Piece::Bold(words) => (words, bold.clone()),
            Piece::Code(words) => {
                let mono = theme::mono(face.size - 1.0);
                // The code font sits higher in its line than the text beside it.
                let line = Some(face.line - CODE_DROP);
                let mut format = text::format(mono, face.strong, line);
                format.background = tokens.sunken_bg();
                (words, format)
            }
            Piece::Link { words, url } => {
                let mut format = plain.clone();
                format.color = tokens.accent;
                format.underline = Stroke::new(1.0, tokens.accent);
                links.push((at..at + words.chars().count(), url.clone()));
                (words, format)
            }
            Piece::Fence(_) => continue,
        };
        let last = index + 1 == pieces.len();
        let words = if last { words.trim_end() } else { words };
        at += words.chars().count();
        job.append(words, 0.0, format);
    }
    job.wrap = TextWrapping {
        max_width: width.max(1.0),
        ..TextWrapping::default()
    };
    Laid {
        galley: painter.layout_job(job),
        links,
    }
}

impl Laid {
    /// Draws the text; the address of a link that was clicked.
    pub fn paint(self, ui: &Ui, at: Pos2, id: Id) -> Option<String> {
        let rect = Rect::from_min_size(at, self.galley.size());
        ui.painter()
            .galley(at, Arc::clone(&self.galley), Color32::PLACEHOLDER);
        if self.links.is_empty() {
            return None;
        }
        // Only the links take clicks: a click beside them picks the step.
        let over = ui.input(|i| i.pointer.latest_pos())?;
        let over = scale::from_window(ui, over);
        let url = self.link_at(over, rect)?;
        let response = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .tip(&url);
        response.clicked().then_some(url)
    }

    fn link_at(&self, over: Pos2, rect: Rect) -> Option<String> {
        if !rect.contains(over) {
            return None;
        }
        let at = self.galley.cursor_from_pos(over - rect.min);
        let mut links = self.links.iter();
        let (_, url) = links.find(|(letters, _)| letters.contains(&at.index.0))?;
        Some(url.clone())
    }
}

/// The words with no marks, on one line.
pub fn plain(pieces: &[Piece]) -> String {
    let words = steps::plain(pieces);
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn fences(pieces: &[Piece]) -> impl Iterator<Item = &str> {
    pieces.iter().filter_map(|piece| match piece {
        Piece::Fence(words) => Some(words.as_str()),
        _ => None,
    })
}

/// What of a step gets a button Copy, each once: the commands and texts in
/// what to do. A key such as `Ctrl+V` is pressed, not copied, and what the
/// user should see is not typed anywhere.
pub fn copies(step: &Step) -> Vec<&str> {
    let typed = |words: &str| {
        step.words
            .iter()
            .any(|piece| matches!(piece, Piece::Code(code) | Piece::Fence(code) if code == words))
    };
    let mut found: Vec<&str> = Vec::new();
    for words in steps::copies(step) {
        if typed(words) && !found.contains(&words) {
            found.push(words);
        }
    }
    found
}

/// What to do, without a text that stands in its own box right below it:
/// "Paste this: `x`" says "Paste this:" over the box with x.
pub fn before_box(step: &Step) -> &[Piece] {
    let words = step.words.as_slice();
    let end = match words.last() {
        Some(Piece::Text(last)) if last.trim().trim_matches('.').is_empty() => words.len() - 1,
        _ => words.len(),
    };
    match &words[..end] {
        [before @ .., Piece::Text(lead), Piece::Code(code)]
            if lead.trim_end().ends_with(':') && copies(step).contains(&code.as_str()) =>
        {
            &words[..before.len() + 1]
        }
        _ => words,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(words: &str) -> Piece {
        Piece::Text(words.into())
    }

    fn code(words: &str) -> Piece {
        Piece::Code(words.into())
    }

    fn step(words: Vec<Piece>) -> Step {
        Step {
            key: String::new(),
            label: "1".into(),
            ticked: None,
            line: 1,
            first_line: String::new(),
            words,
            see: vec![code("ok")],
            proof: None,
        }
    }

    #[test]
    fn a_step_gives_its_commands_once_and_no_keys() {
        let step = step(vec![
            text("Press "),
            code("Win+R"),
            text(", type "),
            code("cmd"),
            text(" and run: "),
            Piece::Fence("cargo test".into()),
            code("cmd"),
        ]);
        assert_eq!(copies(&step), ["cmd", "cargo test"]);
        assert_eq!(
            plain(&step.words),
            "Press Win+R, type cmd and run: cargo test cmd"
        );
    }

    #[test]
    fn a_text_in_its_own_box_is_not_said_twice() {
        let boxed = step(vec![text("Search for: "), code("Kyiv"), text(".")]);
        assert_eq!(before_box(&boxed), &boxed.words[..1]);
        for words in [
            vec![text("Open "), code("main"), text(" and look.")],
            vec![text("Press: "), code("Enter")],
            Vec::new(),
        ] {
            let whole = step(words);
            assert_eq!(before_box(&whole), whole.words);
        }
    }
}
