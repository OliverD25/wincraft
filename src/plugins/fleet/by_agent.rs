//! Which agent tool a chat belongs to: its name in small grey text after the
//! chat's name, the search by it, and the filter "Chats of". All of it is
//! there only while the list has chats of more than one agent.
//!
//! The filter is in the quick settings menu (`Ctrl+,`) and is not saved: a
//! list that hides chats after a restart would surprise. While it is on, a
//! line over the list says so, and a click on it shows all chats again. The
//! header's counts, Waits for you and mini mode show the chats of every
//! agent all the time, so a chat that needs the user is never missed.

use std::sync::Arc;

use egui::{pos2, vec2, Rect, Sense, Ui};

use crate::core::agents::engine;
use crate::core::theme::{self, Tokens};
use crate::ui::widgets::text;

use super::model::{Chat, ChatLine};
use super::scale::Tips;

/// The heading of the filter in the quick settings menu.
pub const TITLE: &str = "Chats of";
pub const ALL: &str = "All agents";
const SHOW_ALL: &str = "Show all";

const HEIGHT: f32 = 24.0;
const PAD: f32 = 10.0;
const TEXT_SIZE: f32 = 12.0;
/// A shorter text finds no agent: "co" is in many names.
const SHORTEST: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Known {
    /// Its short name, as in a chat's id.
    key: String,
    /// The name the user knows, and in small letters.
    name: String,
    lower: String,
}

/// The agents that have chats in the list. With one agent, or none, there is
/// nothing to tell apart and no name shows.
#[derive(Clone, Debug, Default)]
pub struct Names(Arc<Vec<Known>>);

impl Names {
    fn several(&self) -> bool {
        self.0.len() > 1
    }

    fn of(&self, chat: &Chat) -> Option<&Known> {
        let key = chat.id.agent();
        let known = self.0.iter().find(|known| known.key == key);
        known.filter(|_| self.several())
    }

    /// The name after the chat's name.
    pub fn name_of(&self, chat: &Chat) -> Option<&str> {
        self.of(chat).map(|known| known.name.as_str())
    }

    /// The typed text is the start of the name of the chat's agent.
    pub fn hits(&self, line: &ChatLine, needle: &str) -> bool {
        !line.stand_in
            && needle.chars().count() >= SHORTEST
            && self
                .of(&line.chat)
                .is_some_and(|known| known.lower.starts_with(needle))
    }
}

/// The agents, and the one picked in the filter.
#[derive(Debug, Default)]
pub struct Agents {
    pub names: Names,
    only: Option<String>,
}

impl Agents {
    /// Looks which agents `chats` have. A filter for an agent with no chat
    /// left goes off.
    pub fn look<'a>(&mut self, chats: impl Iterator<Item = &'a Chat>) {
        let mut keys: Vec<&str> = Vec::new();
        for chat in chats {
            if !keys.contains(&chat.id.agent()) {
                keys.push(chat.id.agent());
            }
        }
        let place = |key: &str| {
            let agents = engine().agents();
            agents.iter().position(|agent| agent.name() == key)
        };
        keys.sort_by_key(|key| (place(key).unwrap_or(usize::MAX), *key));
        let known: Vec<Known> = keys
            .into_iter()
            .map(|key| {
                let name = engine().named(key).map_or(key, |agent| agent.shown_name());
                Known {
                    key: key.to_string(),
                    name: name.to_string(),
                    lower: name.to_lowercase(),
                }
            })
            .collect();
        let gone = |only: &String| !known.iter().any(|known| known.key == *only);
        if known.len() < 2 || self.only.as_ref().is_some_and(gone) {
            self.only = None;
        }
        self.names = Names(Arc::new(known));
    }

    /// The filter lets the chat through.
    pub fn shows(&self, chat: &Chat) -> bool {
        self.only
            .as_deref()
            .is_none_or(|only| only == chat.id.agent())
    }

    /// The short name of the agent the filter lets through. Mini mode has no
    /// room for the line that says so, so it shows every agent's chats.
    pub fn only(&self, mini: bool) -> Option<&str> {
        self.only.as_deref().filter(|_| !mini)
    }

    /// The rows of the menu, each with whether it is picked; none for one
    /// agent.
    pub fn choices(&self) -> Vec<(&str, bool)> {
        if !self.names.several() {
            return Vec::new();
        }
        let agents = self.names.0.iter().map(|known| {
            let picked = self.only.as_deref() == Some(known.key.as_str());
            (known.name.as_str(), picked)
        });
        std::iter::once((ALL, self.only.is_none()))
            .chain(agents)
            .collect()
    }

    /// The row `at` of `choices` was picked.
    pub fn choose(&mut self, at: usize) {
        let known = at.checked_sub(1).and_then(|at| self.names.0.get(at));
        self.only = known.map(|known| known.key.clone());
    }

    /// "Only Codex chats", while the filter is on.
    pub fn words(&self) -> Option<String> {
        let only = self.only.as_deref()?;
        let known = self.names.0.iter().find(|known| known.key == only)?;
        Some(format!("Only {} chats", known.name))
    }
}

/// The filter's line at the top of `rect`. Gives back the room under it.
pub fn line(ui: &Ui, rect: Rect, agents: &mut Agents, tokens: &Tokens) -> Rect {
    let Some(words) = agents.words() else {
        return rect;
    };
    let strip = Rect::from_min_size(rect.min, vec2(rect.width(), HEIGHT));
    let response = ui
        .interact(strip, ui.id().with("cd-only-agent"), Sense::click())
        .tip(format!("{SHOW_ALL} (Ctrl+,)"));
    let painter = ui.painter_at(strip);
    painter.rect_filled(strip, 0.0, tokens.panel_bg);
    painter.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        theme::line(ui.ctx(), tokens.border),
    );
    let link = if response.hovered() {
        tokens.text_primary
    } else {
        tokens.info
    };
    let galley = |words: &str, colour| {
        painter.layout_job(text::job(words, theme::regular(TEXT_SIZE), colour, None))
    };
    let show_all = galley(SHOW_ALL, link);
    let at = |x: f32, height: f32| pos2(x, strip.center().y - height / 2.0);
    let left = galley(&words, tokens.text_secondary);
    painter.galley(at(strip.left() + PAD, left.size().y), left, link);
    let x = strip.right() - PAD - show_all.size().x;
    painter.galley(at(x, show_all.size().y), show_all, link);
    if response.clicked() {
        agents.choose(0);
    }
    Rect::from_min_max(pos2(rect.left(), strip.bottom()), rect.max)
}
