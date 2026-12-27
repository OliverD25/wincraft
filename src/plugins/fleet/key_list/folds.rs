//! The groups that can be folded, and the marked one. Each opening of the box
//! starts with all of them folded.

use super::super::keys::step;
use super::table::Place;

#[derive(Default)]
pub struct Folds {
    /// In the order they stand in, column by column.
    lines: Vec<Place>,
    unfolded: Vec<Place>,
    marked: Option<Place>,
    /// This group is to come into view.
    reveal: Option<Place>,
    /// The column of each group, for so many columns. It is chosen once, so
    /// no group changes its column when another one unfolds.
    columns: Option<(usize, Vec<(Place, usize)>)>,
}

impl Folds {
    pub fn new(lines: impl Iterator<Item = Place>) -> Self {
        Folds {
            // The hotkeys fold only where they have no room.
            lines: lines.filter(|place| *place != Place::Outside).collect(),
            ..Folds::default()
        }
    }

    pub fn can_fold(&self, place: Place) -> bool {
        self.lines.contains(&place)
    }

    pub fn is_folded(&self, place: Place) -> bool {
        self.can_fold(place) && !self.unfolded.contains(&place)
    }

    pub fn is_marked(&self, place: Place) -> bool {
        self.marked == Some(place)
    }

    pub fn take_reveal(&mut self) -> Option<Place> {
        self.reveal.take()
    }

    pub fn has_columns(&self, count: usize) -> bool {
        self.columns.as_ref().is_some_and(|(of, _)| *of == count)
    }

    /// Keeps the column of each group; `outside_folds`: the hotkeys have no
    /// room below the others.
    pub fn set_columns(&mut self, count: usize, all: Vec<(Place, usize)>, outside_folds: bool) {
        self.lines.retain(|place| *place != Place::Outside);
        if outside_folds {
            self.lines.push(Place::Outside);
        }
        let column = |place: &Place| all.iter().find(|(one, _)| one == place).map(|(_, at)| *at);
        self.lines.sort_by_key(column);
        self.columns = Some((count, all));
    }

    pub fn column(&self, place: Place) -> usize {
        let all = self.columns.iter().flat_map(|(_, all)| all);
        let mut all = all.filter(|(one, _)| *one == place);
        all.next().map_or(0, |(_, at)| *at)
    }

    /// Marks the line above or below. False when there is none.
    pub fn step(&mut self, up: bool) -> bool {
        let next = step(&self.lines, self.marked.as_ref(), up);
        if next == self.marked {
            return false;
        }
        self.marked = next;
        self.reveal = next;
        true
    }

    /// Folds or unfolds the marked group, or with None turns it round.
    pub fn fold_marked(&mut self, fold: Option<bool>) {
        let Some(place) = self.marked else {
            return;
        };
        let fold = fold.unwrap_or(!self.is_folded(place));
        self.unfolded.retain(|one| *one != place);
        if !fold {
            self.unfolded.push(place);
        }
        self.reveal = Some(place);
    }

    pub fn click(&mut self, place: Place) {
        self.marked = Some(place);
        self.fold_marked(None);
    }
}
