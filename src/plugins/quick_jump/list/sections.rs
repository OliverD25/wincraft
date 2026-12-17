//! Where Quick access draws its cards: the numbers first, as they always
//! were, then the letters in a section of their own under a thin "Letters"
//! heading, six cards in a row each. Only used places have a card, and
//! while no letter is used there are no headings at all, so the window
//! looks as it did before the letters.

use egui::{pos2, vec2, Pos2, Rect};

use super::super::pins::is_letter;
use super::fit::{self, Room, Shape, COLUMNS};

pub const NUMBERS: &str = "Numbers";
pub const LETTERS: &str = "Letters";

/// How many cards each section has, and how they look.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sections {
    pub numbers: usize,
    pub letters: usize,
    pub shape: Shape,
}

impl Sections {
    pub fn new(numbers: usize, letters: usize) -> Self {
        Self {
            numbers,
            letters,
            shape: Shape::default(),
        }
    }

    /// The same cards in the shape that fits them on `room`.
    pub fn fitted(self, room: Room) -> Self {
        self.with_shape(fit::fit(room, self.numbers, self.letters))
    }

    pub fn with_shape(self, shape: Shape) -> Self {
        Self { shape, ..self }
    }

    /// The sections of cards at these places, in place order.
    pub fn of(places: impl IntoIterator<Item = usize>) -> Self {
        let mut sections = Self::default();
        for place in places {
            if is_letter(place) {
                sections.letters += 1;
            } else {
                sections.numbers += 1;
            }
        }
        sections
    }

    pub fn count(&self) -> usize {
        self.numbers + self.letters
    }

    /// The sections have headings only while a letter is used.
    pub fn headed(&self) -> bool {
        self.letters > 0
    }

    fn number_rows(&self) -> usize {
        self.numbers.div_ceil(COLUMNS)
    }

    /// The row and column of card `index`, the letters starting a row of
    /// their own.
    pub fn cell(&self, index: usize) -> (usize, usize) {
        if index < self.numbers {
            (index / COLUMNS, index % COLUMNS)
        } else {
            let letter = index - self.numbers;
            (self.number_rows() + letter / COLUMNS, letter % COLUMNS)
        }
    }

    /// The cards in row `row`, in order.
    pub fn row(&self, row: usize) -> Vec<usize> {
        (0..self.count())
            .filter(|&index| self.cell(index).0 == row)
            .collect()
    }

    fn block(&self, rows: usize) -> f32 {
        if rows == 0 {
            0.0
        } else {
            rows as f32 * self.shape.row_height() + (rows - 1) as f32 * self.shape.row_gap()
        }
    }

    /// The top left of the first number card.
    pub fn numbers_origin(&self, origin: Pos2) -> Pos2 {
        if self.headed() && self.numbers > 0 {
            origin + vec2(0.0, self.shape.heading())
        } else {
            origin
        }
    }

    /// Where the letters' heading starts.
    fn letters_heading(&self, origin: Pos2) -> Pos2 {
        let rows = self.number_rows();
        if rows == 0 {
            return origin;
        }
        self.numbers_origin(origin) + vec2(0.0, self.block(rows) + self.shape.row_gap())
    }

    /// The top left of the first letter card.
    pub fn letters_origin(&self, origin: Pos2) -> Pos2 {
        self.letters_heading(origin) + vec2(0.0, self.shape.heading())
    }

    /// Where card `index` sits.
    pub fn card_rect(&self, origin: Pos2, index: usize) -> Rect {
        if index < self.numbers {
            self.shape.card_rect(self.numbers_origin(origin), index)
        } else {
            self.shape
                .card_rect(self.letters_origin(origin), index - self.numbers)
        }
    }

    /// The headings to draw, each with its top left; none without letters.
    pub fn headings(&self, origin: Pos2) -> Vec<(Pos2, &'static str)> {
        let mut headings = Vec::new();
        if !self.headed() {
            return headings;
        }
        if self.numbers > 0 {
            headings.push((origin, NUMBERS));
        }
        headings.push((self.letters_heading(origin), LETTERS));
        headings
    }

    /// The height of all the cards and headings.
    pub fn height(&self) -> f32 {
        let letter_rows = self.letters.div_ceil(COLUMNS);
        if letter_rows == 0 {
            return self.block(self.number_rows().max(1));
        }
        let origin = pos2(0.0, 0.0);
        self.letters_origin(origin).y + self.block(letter_rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_letters_there_are_no_headings_and_the_cards_stand_as_before() {
        let sections = Sections::new(6, 0);
        let origin = pos2(10.0, 20.0);
        assert!(sections.headings(origin).is_empty());
        for index in 0..6 {
            assert_eq!(
                sections.card_rect(origin, index),
                sections.shape.card_rect(origin, index)
            );
        }
        assert_eq!(Sections::of([0, 3, 9]), Sections::new(3, 0));
    }

    #[test]
    fn the_letters_start_a_row_of_their_own_under_their_heading() {
        let sections = Sections::of([0, 1, 2, 3, 4, 5, 6, 11, 12]);
        assert_eq!(sections, Sections::new(7, 2));
        let origin = pos2(0.0, 0.0);
        let headings = sections.headings(origin);
        assert_eq!(
            headings.iter().map(|(_, text)| *text).collect::<Vec<_>>(),
            [NUMBERS, LETTERS]
        );
        assert_eq!(sections.cell(5), (0, 5), "six in a row");
        assert_eq!(sections.cell(6), (1, 0));
        assert_eq!(sections.cell(7), (2, 0), "B starts a new row");
        assert_eq!(sections.row(2), [7, 8]);
        let last_number = sections.card_rect(origin, 6);
        let letters_heading = headings[1].0;
        let first_letter = sections.card_rect(origin, 7);
        assert!(letters_heading.y > last_number.bottom());
        assert_eq!(
            first_letter.top(),
            letters_heading.y + sections.shape.heading()
        );
        assert_eq!(first_letter.left(), 0.0);
        assert!(sections.height() >= first_letter.top() + sections.shape.card_h());
    }

    #[test]
    fn letters_alone_have_only_their_own_heading() {
        let sections = Sections::new(0, 3);
        let origin = pos2(0.0, 0.0);
        assert_eq!(sections.headings(origin), [(origin, LETTERS)]);
        assert_eq!(
            sections.card_rect(origin, 0).top(),
            sections.shape.heading()
        );
    }
}
