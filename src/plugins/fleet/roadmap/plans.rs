//! Which of the project's goal plans the page is about: the active one, or
//! with none the one that rests and says most about what comes next. Made
//! of the plans' files and of the roadmap's own list. Pure.

use std::sync::Arc;

use super::goal::{of_line, Goal, State};
use super::read::Part;
use super::stages::{GoalLine, Roadmap};

/// One file of `docs/goal-plans`.
pub struct Plan {
    pub file: String,
    /// None: it cannot be read.
    pub goal: Option<Arc<Goal>>,
}

impl Plan {
    fn state(&self) -> Option<State> {
        self.goal.as_ref()?.state
    }

    fn is_of(&self, line: &GoalLine) -> bool {
        let id = self.goal.as_ref().map_or("", |goal| &goal.id);
        line.file.as_ref() == Some(&self.file) || id == line.id
    }

    /// A plan whose state nobody knows: it may be the active one.
    fn is_odd(&self) -> bool {
        match &self.goal {
            Some(goal) => goal.state.is_none() && !goal.id.is_empty(),
            None => true,
        }
    }
}

/// The active plan of `plans`, which stand with the newest first. Missing:
/// no plan is active.
pub fn active(roadmap: Option<&Roadmap>, plans: &[Plan]) -> Part<Goal> {
    let line = roadmap.and_then(|roadmap| roadmap.goal.as_ref());
    let is_named = |plan: &Plan| line.is_some_and(|line| line.file.as_ref() == Some(&plan.file));
    let all = || {
        let active = |plan: &&Plan| plan.state() == Some(State::Active);
        plans.iter().filter(active)
    };
    let found = all().find(|plan| is_named(plan)).or_else(|| all().next());
    if let Some(goal) = found.and_then(|plan| plan.goal.as_ref()) {
        return Part::Is(Goal::clone(goal));
    }
    let known = |plan: &Plan| plan.state().is_some();
    if let Some(line) = line {
        // The plan's own file says that it rests: the list is behind.
        let rests = plans.iter().any(|plan| is_named(plan) && known(plan));
        return if rests {
            Part::Missing
        } else {
            Part::Is(of_line(line))
        };
    }
    let rests = roadmap.map_or(&[][..], |roadmap| &roadmap.rests);
    let listed = |plan: &Plan| rests.iter().any(|line| plan.is_of(line));
    let newest = plans.iter().take_while(|plan| !known(plan));
    let odd = newest.filter(|plan| plan.is_odd());
    let says = plans.iter().any(known) || plans.iter().all(listed);
    if says && odd.into_iter().all(listed) {
        Part::Missing
    } else {
        Part::Unread
    }
}

/// With no active plan: the waiting one that goes on first, else a paused
/// one, else the one that was finished last.
pub fn resting(roadmap: Option<&Roadmap>, plans: &[Plan]) -> Option<Goal> {
    let read = plans.iter().filter(|plan| plan.state().is_some());
    let mut all: Vec<Goal> = read
        .filter_map(|plan| plan.goal.as_deref().cloned())
        .collect();
    let lines = roadmap.map_or(&[][..], |roadmap| &roadmap.rests);
    for line in lines {
        let own = of_line(line);
        match all.iter_mut().find(|goal| goal.id == own.id) {
            Some(goal) => dated(goal, own.state),
            None => all.push(own),
        }
    }
    let named = |goal: &Goal| !(goal.name.is_empty() && goal.id.is_empty());
    let ranked = |goal: Goal| Some((rank(&goal)?, goal));
    let all = all.into_iter().filter(named).filter_map(ranked);
    all.max_by_key(|(rank, _)| *rank).map(|(_, goal)| goal)
}

/// A day that only the list says.
fn dated(goal: &mut Goal, line: Option<State>) {
    match (&mut goal.state, line) {
        (Some(State::Waiting(day @ None)), Some(State::Waiting(own))) => *day = own,
        (
            Some(State::Finished(day @ None) | State::Closed(day @ None)),
            Some(State::Finished(own) | State::Closed(own)),
        ) => *day = own,
        _ => {}
    }
}

/// The higher one is told: by its state, by its day (the next one of those
/// that wait, the last one of those that ended), and by its number.
fn rank(goal: &Goal) -> Option<(u8, i32, u32)> {
    let number = goal.id.trim_start_matches('G').parse().unwrap_or(0);
    match goal.state? {
        State::Waiting(day) => Some((2, day.map_or(i32::MIN, |day| -day), number)),
        State::Paused => Some((1, 0, number)),
        State::Finished(day) | State::Closed(day) => Some((0, day.unwrap_or(i32::MIN), number)),
        State::Active | State::Dropped => None,
    }
}
