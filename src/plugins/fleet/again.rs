//! A key or a click shows its effect in the frame it came with. The keys
//! are read after the list was drawn, and a click changes the pick while
//! the rows are drawn, so what was drawn by then is the old picture. egui
//! then lays the same frame out once more, without the key or the click,
//! and paints only that one. Without this the new picture came a frame
//! later, and that frame waits for the monitor.

use egui::Context;

use super::news::Tab;
use super::page;
use super::subs;
use super::tasks;
use super::window::{self, DeckUi, Pick};

/// What the picture stands on and a key or a click can change. The text
/// size and the height of the rows are not here: they have a second layout
/// of their own in the next frame (`sizes`, `list::hold`), and egui makes
/// only two for each frame.
#[derive(Debug, PartialEq, Eq)]
pub struct Stands {
    picked: Option<Pick>,
    tab: Tab,
    /// The search box is open, and what is typed in it.
    search: (bool, String),
    task: Option<tasks::Pick>,
    inbox: super::inbox::Stands,
    page: page::Stands,
    /// The list of sub-sessions has the keyboard.
    subs: bool,
    tabs: (u64, Option<(usize, bool)>),
    /// A box is open over the window.
    over: bool,
}

impl Stands {
    /// Taken right before the window draws.
    pub fn of(state: &DeckUi) -> Self {
        Self {
            picked: state.selected.clone(),
            tab: state.news.tab,
            search: (state.find.open, state.find.text.clone()),
            task: state.tasks.selected.clone(),
            inbox: state.inbox.stands(),
            page: page::Stands::of(state),
            subs: subs::has_keys(state),
            tabs: state.chat_tabs.stands(),
            over: state.over.is_open(),
        }
    }

    /// After the window drew and its keys were read: has the frame laid out
    /// once more when it was drawn from something else than what is so now.
    /// egui ignores it in the second layout.
    pub fn draw_again(self, ctx: &Context, state: &DeckUi) {
        if window::lines_are_old(state) || self != Self::of(state) {
            ctx.request_discard("a key or a click changed what is drawn");
        }
    }
}
