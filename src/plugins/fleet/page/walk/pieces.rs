//! Text with bold words, code and links in it, and what of a step can be
//! copied.

use std::ops::Range;
use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, CursorIcon, Galley, Id, Painter, Pos2, Rect, Sense, Stroke, Ui};

use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::super::super::scale::{self, Tips};
use super::super::super::tasks::files::Files;
use super::super::super::tasks::steps::{self, Piece, Step};
use super::super::select;
use super::act::Act;

/// How a text is drawn: its size, the height of its lines, its colour and
/// that of its bold words.
#[derive(Clone, Copy)]
pub struct Face {
    pub size: f32,
    pub line: f32,
    pub colour: Color32,
    pub strong: Color32,
}

/// What a click on a link opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    /// A web page, or a file from the folder of the task list.
    Address(String),
    /// A file or a folder that is named as code.
    File(String),
}

impl To {
    /// A web page. A task file can name anything, so no other address opens
    /// as one.
    pub fn is_web(&self) -> bool {
        let To::Address(url) = self else {
            return false;
        };
        let address = url.to_ascii_lowercase();
        address.starts_with("https://") || address.starts_with("http://")
    }
}

/// A text laid out, with its links by the characters they cover.
pub struct Laid {
    pub galley: Arc<Galley>,
    links: Vec<(Range<usize>, To)>,
}

const CODE_DROP: f32 = 2.0;
/// Stands after the name of a file that is not there.
pub const GONE: &str = " (file not found)";

/// Lays `pieces` out after a `lead`: its words, and whether they are bold.
/// A fenced block is left out, it has a box of its own. A name in `gone` is
/// grey and opens nothing.
pub fn lay(
    painter: &Painter,
    (lead, bold_lead): (&str, bool),
    pieces: &[Piece],
    face: Face,
    tokens: &Tokens,
    width: f32,
    gone: &Files,
) -> Laid {
    let line = Some(face.line);
    let plain = text::format(theme::regular(face.size), face.colour, line);
    let bold = text::format(theme::semibold(face.size), face.strong, line);
    let mut job = LayoutJob::default();
    let mut links = Vec::new();
    job.append(lead, 0.0, if bold_lead { &bold } else { &plain }.clone());
    let mut at = lead.chars().count();
    for (index, piece) in pieces.iter().enumerate() {
        let missing = is_gone(piece, gone);
        let (words, format) = match piece {
            Piece::Text(words) => (words, plain.clone()),
            Piece::Bold(words) => (words, bold.clone()),
            Piece::Code(words) | Piece::File(words) => {
                let mono = theme::mono(face.size - 1.0);
                // The code font sits higher in its line than the text beside it.
                let line = Some(face.line - CODE_DROP);
                let mut format = text::format(mono, face.strong, line);
                format.background = tokens.sunken_bg();
                if missing {
                    format.color = tokens.text_secondary;
                } else if matches!(piece, Piece::File(_)) {
                    format.color = tokens.accent;
                    format.underline = Stroke::new(1.0, tokens.accent);
                    links.push((at..at + words.chars().count(), To::File(words.clone())));
                }
                (words, format)
            }
            Piece::Link { words, .. } if missing => {
                let mut format = plain.clone();
                format.color = tokens.text_secondary;
                (words, format)
            }
            Piece::Link { words, url } => {
                let mut format = plain.clone();
                format.color = tokens.accent;
                format.underline = Stroke::new(1.0, tokens.accent);
                links.push((at..at + words.chars().count(), To::Address(url.clone())));
                (words, format)
            }
            Piece::Fence(_) => continue,
        };
        let last = index + 1 == pieces.len();
        let words = if last { words.trim_end() } else { words };
        at += words.chars().count();
        job.append(words, 0.0, format);
        if missing {
            let mut quiet = plain.clone();
            quiet.color = tokens.text_secondary;
            job.append(GONE, 0.0, quiet);
            at += GONE.chars().count();
        }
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
    /// Draws the text; what a click or a right-click on a link does.
    pub(super) fn paint(self, ui: &Ui, at: Pos2, id: Id) -> Option<Act> {
        let rect = Rect::from_min_size(at, self.galley.size());
        select::text(ui.painter(), at, Arc::clone(&self.galley));
        if self.links.is_empty() {
            return None;
        }
        // Only the links take clicks: a click beside them picks the step.
        let over = ui.input(|i| i.pointer.latest_pos())?;
        let over = scale::from_window(ui, over);
        let to = self.link_at(over, rect)?;
        let (To::Address(words) | To::File(words)) = &to;
        let response = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .tip(words);
        if response.clicked() {
            return Some(Act::Link(to));
        }
        let by_key = false;
        let menu = || Act::Menu {
            to,
            at: over,
            by_key,
        };
        response.secondary_clicked().then(menu)
    }

    fn link_at(&self, over: Pos2, rect: Rect) -> Option<To> {
        if !rect.contains(over) {
            return None;
        }
        let at = self.galley.cursor_from_pos(over - rect.min);
        let mut links = self.links.iter();
        let (_, to) = links.find(|(letters, _)| letters.contains(&at.index.0))?;
        Some(to.clone())
    }
}

/// The piece names a file that is in `gone`.
pub fn is_gone(piece: &Piece, gone: &Files) -> bool {
    match piece {
        Piece::Code(words) => gone.contains(words),
        Piece::Link { url, .. } => gone.contains(url),
        _ => false,
    }
}

/// The one line of a step that is through, with "(file not found)" after the
/// names in `gone`, and the bytes of the names of files that are there.
pub fn marked_line(lead: &str, words: &[Piece], gone: &Files) -> (String, Vec<Range<usize>>) {
    let mut line = format!("{lead}{}", plain(words));
    let (mut after, mut files) = (lead.len(), Vec::new());
    for piece in words {
        let name = plain(std::slice::from_ref(piece));
        let Some(found) = line.get(after..).and_then(|rest| rest.find(&name)) else {
            continue;
        };
        let at = after + found;
        after = at + name.len();
        if is_gone(piece, gone) {
            line.insert_str(after, GONE);
            after += GONE.len();
        } else if opened_by(piece).is_some_and(|to| !to.is_web()) {
            files.push(at..after);
        }
    }
    (line, files)
}

/// The line of a step that is through, the names of its files underlined in
/// its own quiet colour: the step is over, so they do not stand out.
pub fn line_job(
    line: &str,
    files: &[Range<usize>],
    colour: Color32,
    height: Option<f32>,
    size: f32,
) -> LayoutJob {
    let plain = text::format(theme::regular(size), colour, height);
    let mut named = plain.clone();
    named.underline = Stroke::new(1.0, colour);
    let mut job = LayoutJob::default();
    let mut done = 0;
    for file in files {
        job.append(&line[done..file.start], 0.0, plain.clone());
        job.append(&line[file.clone()], 0.0, named.clone());
        done = file.end;
    }
    job.append(&line[done..], 0.0, plain);
    job
}

/// A web link's words are at this letter of `line`.
pub fn web_at(line: &str, words: &[Piece], letter: usize) -> bool {
    link_at(line, words, letter).is_some_and(|to| to.is_web())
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
            .any(|piece| matches!(piece, Piece::Code(code) | Piece::Fence(code) | Piece::File(code) if code == words))
    };
    let mut found: Vec<&str> = Vec::new();
    for words in steps::copies(step) {
        if typed(words) && !found.contains(&words) {
            found.push(words);
        }
    }
    found
}

/// What the key O opens in a step, each once: its files and links.
pub fn opens(step: &Step) -> Vec<To> {
    let mut found: Vec<To> = Vec::new();
    for piece in step.words.iter().chain(&step.see) {
        if let Some(to) = opened_by(piece).filter(|to| !found.contains(to)) {
            found.push(to);
        }
    }
    found
}

/// What a click on the piece opens.
pub fn opened_by(piece: &Piece) -> Option<To> {
    match piece {
        Piece::File(words) => Some(To::File(words.clone())),
        Piece::Link { url, .. } => Some(To::Address(url.clone())),
        _ => None,
    }
}

/// The file whose name is at this letter of `line`, the words on one line
/// as a step that is through shows them. None for a web page.
pub fn file_at(line: &str, words: &[Piece], letter: usize) -> Option<To> {
    link_at(line, words, letter).filter(|to| !to.is_web())
}

/// What the piece at this letter of `line` opens.
fn link_at(line: &str, words: &[Piece], letter: usize) -> Option<To> {
    let mut after = 0;
    for piece in words {
        let name = plain(std::slice::from_ref(piece));
        let at = after + line.get(after..)?.find(&name)?;
        after = at + name.len();
        let first = line[..at].chars().count();
        if (first..first + name.chars().count()).contains(&letter) {
            return opened_by(piece);
        }
    }
    None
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
    fn only_web_pages_open() {
        let is_web = |url: &str| To::Address(url.to_string()).is_web();
        assert!(is_web("https://example.com/a?b=c") && is_web("HTTP://localhost:8080"));
        for other in [
            "file:///C:/x.exe",
            "C:\\x.exe",
            "claude://chat",
            "",
            "https",
        ] {
            assert!(!is_web(other), "{other}");
        }
    }

    #[test]
    fn a_file_is_found_by_the_letter_under_the_mouse() {
        let words = [
            text("Cut "),
            Piece::File("a/\u{444}.mp4".into()),
            text(" and "),
            Piece::Link {
                words: "read".into(),
                url: "https://example.com".into(),
            },
        ];
        let line = format!("1. {}", plain(&words));
        assert_eq!(line, "1. Cut a/\u{444}.mp4 and read");
        let file = Some(To::File("a/\u{444}.mp4".into()));
        for (letter, found) in [
            (4, &None),
            (7, &file),
            (13, &file),
            (14, &None),
            (21, &None),
        ] {
            assert_eq!(&file_at(&line, &words, letter), found, "{letter}");
        }
    }

    #[test]
    fn a_line_underlines_the_files_that_are_there_and_says_which_are_gone() {
        let words = [
            text("Cut "),
            Piece::File("clips/first.mp4".into()),
            text(" and "),
            code("clips/gone.mp4"),
        ];
        let gone = Files::from(["clips/gone.mp4".to_string()]);
        let (line, named) = marked_line("1. ", &words, &gone);
        assert_eq!(
            line,
            format!("1. Cut clips/first.mp4 and clips/gone.mp4{GONE}")
        );
        let named: Vec<&str> = named.into_iter().map(|at| &line[at]).collect();
        assert_eq!(named, ["clips/first.mp4"]);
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
