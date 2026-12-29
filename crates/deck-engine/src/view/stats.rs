//! The statistics: how many tokens each chat used today and in the last 7
//! days, weighed by each model's API price, and the token mark on each row.
//! Only chats an agent on this machine counts are in them.
//!
//! The reader runs while the deck reads its chats and either the statistics
//! are open or the token mark is on.

pub mod bars;
pub mod split;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::agent::tokens::{Snapshot, TokenCount};
use crate::engine::Engine;

use bars::Share;

/// Each listed chat's token mark, for both spans. The window hands it to
/// the rows each frame.
#[derive(Clone, Debug, Default)]
pub struct RowShares {
    week: HashMap<String, Share>,
    today: HashMap<String, Share>,
}

impl RowShares {
    /// The same marks for both spans, for a scene with made-up chats.
    pub fn from_marks(marks: &[(String, Share)]) -> Self {
        let map: HashMap<String, Share> = marks.iter().cloned().collect();
        Self {
            week: map.clone(),
            today: map,
        }
    }

    /// A chat's mark; None when it used nothing in that time.
    pub fn get(&self, chat_id: &str, span: Spans) -> Option<Share> {
        let map = match span {
            Spans::Today => &self.today,
            Spans::Week => &self.week,
        };
        map.get(chat_id).copied()
    }
}

/// Which time is counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spans {
    Today,
    #[default]
    Week,
}

/// While the deck is hidden the tokens are counted this often. The first look
/// at an open deck counts them again.
const HIDDEN_EVERY: Duration = Duration::from_secs(10 * 60);

/// What the deck shows of the tokens, and the reader that counts them.
#[derive(Default)]
pub struct Stats {
    reader: Option<Arc<dyn TokenCount>>,
    /// The newest summary read.
    pub latest: Option<Arc<Snapshot>>,
    pub span: Spans,
    /// The rows show a token mark, so the reader runs also with no
    /// statistics open.
    pub bar_on: bool,
    /// The tab was open at the last tick.
    tab_was_open: bool,
    /// When the numbers were asked for last.
    asked: Option<Instant>,
    /// The chat of each session id the summary counts.
    pub chat_of: HashMap<String, String>,
    /// Each chat's token mark, for the rows.
    pub rows: Arc<RowShares>,
}

impl Stats {
    /// Called with each read of the chats. Starts, feeds or stops the reader
    /// and takes its newest summary.
    pub fn tick(&mut self, engine: &Engine, tab_open: bool) {
        self.asked = Some(Instant::now());
        let wanted = tab_open || self.bar_on;
        if !wanted {
            self.reader = None;
            self.tab_was_open = false;
            return;
        }
        if self.reader.is_none() {
            self.reader = start_reader(engine);
        }
        if let Some(reader) = &self.reader {
            if tab_open && !self.tab_was_open {
                reader.now_please();
            } else {
                reader.want();
            }
            if let Some(latest) = reader.latest() {
                self.latest = Some(latest);
            }
        }
        self.tab_was_open = tab_open;
        self.name_chats(engine);
        self.share_again();
    }

    /// The same while nobody looks at the deck: it asks for the numbers only
    /// every `HIDDEN_EVERY`.
    pub fn tick_hidden(&mut self, engine: &Engine) {
        if self.asked.is_none_or(|at| at.elapsed() >= HIDDEN_EVERY) {
            self.tick(engine, false);
        }
    }

    /// Finds the chat of each session the summary counts.
    fn name_chats(&mut self, engine: &Engine) {
        let Some(latest) = &self.latest else {
            return;
        };
        // The week holds today.
        self.chat_of = latest
            .week
            .chats
            .iter()
            .filter_map(|used| {
                let chat = engine.chat_of(&used.session)?;
                Some((used.session.clone(), chat.to_string()))
            })
            .collect();
    }

    /// Shows this summary, whoever counted it.
    pub fn set_latest(&mut self, snapshot: Snapshot) {
        self.latest = Some(Arc::new(snapshot));
        self.share_again();
    }

    /// How long ago the numbers were asked for last.
    pub fn asked_ago(&self) -> Option<Duration> {
        self.asked.map(|at| at.elapsed())
    }

    /// Whether the tokens are counted now.
    pub fn is_reading(&self) -> bool {
        self.reader.is_some()
    }

    /// About a hundred chats: cheap enough for every read of the chats.
    fn share_again(&mut self) {
        if let Some(latest) = &self.latest {
            self.rows = Arc::new(RowShares {
                week: bars::shares(&latest.week, &self.chat_of),
                today: bars::shares(&latest.today_span, &self.chat_of),
            });
        }
    }
}

/// The first agent that counts tokens: one summary is shown.
fn start_reader(engine: &Engine) -> Option<Arc<dyn TokenCount>> {
    engine.agents().iter().find_map(|agent| agent.tokens())
}
