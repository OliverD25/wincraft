//! Places in the texts of a page: which letter is at a point, what lies
//! between two letters, and a word or a paragraph around one. A place is
//! the number of a text, in the order they are read, and of a letter in it.

use std::sync::Arc;

use egui::layers::ShapeIdx;
use egui::text::LayoutJob;
use egui::{Galley, Pos2, Rect};

/// After the last letter, also of a text whose end is cut.
pub const END: usize = usize::MAX;
/// A point this far over or under a line still belongs to it.
const NEAR: f32 = 4.0;
/// Between two texts of one line.
const BESIDE: &str = "  ";

pub type Place = (usize, usize);

/// A text as it was drawn in this frame.
#[derive(Clone)]
pub struct Text {
    pub rect: Rect,
    pub galley: Arc<Galley>,
    pub shape: ShapeIdx,
}

/// A letter, by the text it is in: the texts of the next frame can be
/// others.
#[derive(Clone)]
pub struct Spot {
    pub nth: usize,
    pub job: Arc<LayoutJob>,
    pub letter: usize,
}

impl Spot {
    pub fn new(texts: &[Text], (nth, letter): Place) -> Self {
        let job = Arc::clone(&texts[nth].galley.job);
        Self { nth, job, letter }
    }
}

impl Text {
    pub fn words(&self) -> &str {
        self.galley.text()
    }

    /// The place between two letters that is nearest to `at`.
    fn between(&self, at: Pos2) -> usize {
        let place = self.galley.cursor_from_pos(at - self.rect.min).index;
        if place >= self.galley.end().index {
            END
        } else {
            place.0
        }
    }

    /// The letter under `at`.
    fn letter(&self, at: Pos2) -> Option<usize> {
        if !self.rect.contains(at) {
            return None;
        }
        let at = at - self.rect.min;
        let mut rows = self.galley.rows.iter();
        rows.find(|row| row.rect().contains(at.to_pos2()))?;
        let place = self.galley.cursor_from_pos(at);
        let left = self.galley.pos_from_cursor(place).left();
        let before = usize::from(left > at.x);
        Some(place.index.0.saturating_sub(before))
    }
}

/// The letter under `at`, when there is one.
pub fn over(texts: &[Text], at: Pos2) -> Option<Place> {
    let mut all = texts.iter().enumerate();
    all.find_map(|(nth, text)| Some((nth, text.letter(at)?)))
}

/// The place nearest to `at`, also beside the texts and between two lines.
pub fn nearest(texts: &[Text], at: Pos2) -> Option<Place> {
    let on_line = |text: &Text| text.rect.y_range().expand(NEAR).contains(at.y);
    let far = |text: &Text| {
        let beside = (text.rect.left() - at.x).max(at.x - text.rect.right());
        let above = (text.rect.top() - at.y).max(at.y - text.rect.bottom());
        above.max(0.0) * 1000.0 + beside.max(0.0)
    };
    let lines = texts.iter().enumerate().filter(|(_, text)| on_line(text));
    let near = lines.min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)));
    if let Some((nth, text)) = near {
        return Some((nth, text.between(at)));
    }
    match texts.iter().rposition(|text| text.rect.bottom() < at.y) {
        Some(above) => Some((above, END)),
        None => (!texts.is_empty()).then_some((0, 0)),
    }
}

/// Where the text of `spot` is now. A step that comes into the frame can
/// show less of its text, so a longer or a shorter one will do.
pub fn find(texts: &[Text], spot: &Spot) -> Option<usize> {
    let words = spot.job.text.as_str();
    if texts
        .get(spot.nth)
        .is_some_and(|text| text.words() == words)
    {
        return Some(spot.nth);
    }
    let close = |is: &dyn Fn(&str) -> bool| {
        let all = texts
            .iter()
            .enumerate()
            .filter(|(_, text)| is(text.words()));
        all.map(|(nth, _)| nth)
            .min_by_key(|nth| nth.abs_diff(spot.nth))
    };
    close(&|other| other == words)
        .or_else(|| close(&|other| other.starts_with(words) || words.starts_with(other)))
}

/// Each text between two places, with its part from and to a letter.
pub fn parts(from: Place, to: Place) -> impl Iterator<Item = (usize, usize, usize)> {
    (from.0..=to.0).map(move |nth| {
        let start = if nth == from.0 { from.1 } else { 0 };
        let end = if nth == to.0 { to.1 } else { END };
        (nth, start, end)
    })
}

/// The words between two places: a line for each line of the page.
pub fn copied(texts: &[Text], from: Place, to: Place) -> String {
    let mut all = String::new();
    let mut last: Option<Rect> = None;
    for (nth, start, end) in parts(from, to) {
        let text = &texts[nth];
        let letters = text.words().chars();
        let words: String = letters
            .skip(start)
            .take(end.saturating_sub(start))
            .collect();
        if words.trim().is_empty() {
            continue;
        }
        if let Some(last) = last {
            let beside =
                text.rect.left() >= last.right() && last.y_range().contains(text.rect.center().y);
            all.push_str(if beside { BESIDE } else { "\n" });
        }
        all.push_str(words.trim_end_matches('\n'));
        last = Some(text.rect);
    }
    all
}

/// The word with this letter; a space gives the spaces around it, and any
/// other sign only itself.
pub fn word(words: &str, letter: usize) -> (usize, usize) {
    let all: Vec<char> = words.chars().collect();
    let Some(last) = all.len().checked_sub(1) else {
        return (0, 0);
    };
    let at = letter.min(last);
    let plain = |at: usize| {
        all.get(at)
            .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    };
    // The sign in "don't" and in "п'ять" is a part of the word.
    let inside = |at: usize| {
        plain(at)
            || matches!(all.get(at), Some('\'' | '\u{2019}' | '\u{2bc}'))
                && at > 0
                && plain(at - 1)
                && plain(at + 1)
    };
    if inside(at) {
        around(all.len(), at, inside)
    } else if all[at].is_whitespace() {
        around(all.len(), at, |at| all[at].is_whitespace())
    } else {
        (at, at + 1)
    }
}

/// The paragraph with this letter, without its line break.
pub fn paragraph(words: &str, letter: usize) -> (usize, usize) {
    let all: Vec<char> = words.chars().collect();
    let at = letter.min(all.len().saturating_sub(1));
    if all.get(at).is_none_or(|c| *c == '\n') {
        return (at, at);
    }
    around(all.len(), at, |at| all[at] != '\n')
}

/// The letters next to `at` that are like it.
fn around(letters: usize, at: usize, like: impl Fn(usize) -> bool) -> (usize, usize) {
    let start = (0..at).rev().take_while(|at| like(*at)).last();
    let end = (at..letters).take_while(|at| like(*at)).last();
    (start.unwrap_or(at), end.map_or(at + 1, |end| end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(words: &str, (from, to): (usize, usize)) -> String {
        words.chars().skip(from).take(to - from).collect()
    }

    #[test]
    fn a_word_is_letters_digits_and_the_sign_inside_it() {
        let words = "5. Don't run `cargo_test`  \u{43f}'\u{44f}\u{442}\u{44c} 'now'";
        let at = |part: &str| {
            let byte = words.find(part).expect("the part");
            word(words, words[..byte].chars().count())
        };
        for (part, whole) in [
            ("5", "5"),
            (".", "."),
            ("n't", "Don't"),
            ("test`", "cargo_test"),
            ("`cargo", "`"),
            ("  ", "  "),
            ("\u{44f}", "\u{43f}'\u{44f}\u{442}\u{44c}"),
            ("'now", "'"),
            ("ow'", "now"),
        ] {
            assert_eq!(cut(words, at(part)), whole, "{part}");
        }
        assert_eq!(word("", 3), (0, 0));
        assert_eq!(word("end", 99), (0, 3));
    }

    #[test]
    fn a_paragraph_ends_at_the_line_break() {
        let words = "one two\nthree\n\nfour";
        assert_eq!(cut(words, paragraph(words, 2)), "one two");
        assert_eq!(cut(words, paragraph(words, 9)), "three");
        assert_eq!(cut(words, paragraph(words, 99)), "four");
        assert_eq!(paragraph(words, 14), (14, 14));
        assert_eq!(paragraph("", 0), (0, 0));
    }

    #[test]
    fn the_first_and_the_last_text_are_only_partly_between() {
        let all: Vec<_> = parts((2, 5), (4, 1)).collect();
        assert_eq!(all, [(2, 5, END), (3, 0, END), (4, 0, 1)]);
        let one: Vec<_> = parts((2, 5), (2, 9)).collect();
        assert_eq!(one, [(2, 5, 9)]);
    }
}
