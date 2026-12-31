//! A tab that was not used for a day closes by itself, unless it is pinned,
//! shows now or has a note that was begun. It is looked for while the right
//! part is drawn, so a hidden window is never woken for it. The first time
//! it happens a line under the tabs says so, and never again.

use egui::{pos2, Color32, Id, Popup, Rect, Ui};
use serde_json::Value;

use super::super::page::buttons::{Button, Kind};
use super::super::rows::Look;
use super::super::window::DeckUi;
use super::face;
use super::list::{CLOSED, KEYS};
use crate::core::theme;
use crate::ui::widgets::text;

pub const KEY: &str = "close_tabs_after";
pub const LABEL: &str = "Close unused tabs after";
pub const HELP: &str = "A tab you did not look at for this long closes by itself. It waits under Closed lately, in the list at the right end of the tabs. The tab that shows, a pinned tab and one with a note you began stay open.";
pub const HOURS: &str = "4 hours";
pub const DAY: &str = "A day";
pub const WEEK: &str = "A week";
pub const NEVER: &str = "Never";

pub const SEEN: &str = "OK";

const HOUR_MS: u64 = 60 * 60 * 1000;
const PAD: f32 = 10.0;
const SIZE: f32 = 13.0;
const LINE: f32 = 18.0;

/// The setting "Close unused tabs after".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum After {
    Hours,
    #[default]
    Day,
    Week,
    Never,
}

impl After {
    const ALL: [After; 4] = [After::Hours, After::Day, After::Week, After::Never];

    pub fn label(self) -> &'static str {
        match self {
            After::Hours => HOURS,
            After::Day => DAY,
            After::Week => WEEK,
            After::Never => NEVER,
        }
    }

    pub fn ms(self) -> Option<u64> {
        match self {
            After::Hours => Some(4 * HOUR_MS),
            After::Day => Some(24 * HOUR_MS),
            After::Week => Some(7 * 24 * HOUR_MS),
            After::Never => None,
        }
    }

    /// The saved setting; the default for a missing or unknown value.
    pub fn read(settings: &Value) -> After {
        let saved = settings.get(KEY).and_then(Value::as_str);
        let saved = saved.unwrap_or_default().trim();
        let is = |after: &After| after.label().eq_ignore_ascii_case(saved);
        After::ALL.into_iter().find(is).unwrap_or_default()
    }
}

/// Notes that the picked tab is used, and closes the tabs that were not.
pub(super) fn frame(ui: &Ui, look: &Look, state: &mut DeckUi) {
    let focused = ui.input(|i| i.focused);
    let tabs = &mut state.chat_tabs;
    tabs.row.now_ms = look.now;
    if focused {
        tabs.row.touch();
    }
    let after = look.settings.close_tabs;
    let Some(limit) = after.ms() else {
        return;
    };
    if tabs.holds_keys() || Popup::is_any_open(ui.ctx()) {
        return;
    }
    let drafts = &state.page.walk.drafts;
    let has_note = |tab: &super::rules::Tab| {
        let place = tab.place.walk.as_ref();
        place.is_some_and(|place| place.has_draft(drafts))
    };
    let idle = tabs.row.idle(limit, has_note);
    let Some(first) = idle.first() else {
        return;
    };
    let first = state.chat_tabs.row.get(*first);
    let name = first.and_then(|tab| face::of(state, tab));
    let name = name.map_or_else(String::new, |face| face.name);
    let tabs = &mut state.chat_tabs;
    for slot in &idle {
        tabs.row.close(*slot);
    }
    if !std::mem::replace(&mut tabs.told, true) {
        tabs.notice = Some(words(&name, idle.len(), after));
    }
    ui.ctx().request_repaint();
}

fn words(name: &str, count: usize, after: After) -> String {
    let (what, it) = match count {
        1 => (
            format!("The tab \"{name}\" closed. You did not use it for "),
            "it",
        ),
        count => (
            format!("{count} tabs closed. You did not use them for "),
            "them",
        ),
    };
    let limit = after.label().to_lowercase();
    format!("{what}{limit}. Find {it} under {CLOSED}, in the list at the right end of the tabs ({KEYS}).")
}

/// The line under the tabs, at the top of `rect`. How high it is; 0 without
/// one.
pub(super) fn notice(ui: &Ui, rect: Rect, look: &Look, state: &mut DeckUi) -> f32 {
    let Some(words) = &state.chat_tabs.notice else {
        return 0.0;
    };
    let tokens = look.tokens;
    let button = Button::new(SEEN, "", Kind::Plain);
    let size = button.size(ui.painter());
    let mut job = text::job(words, theme::regular(SIZE), tokens.text_primary, Some(LINE));
    job.wrap.max_width = (rect.width() - 3.0 * PAD - size.x).max(1.0);
    let words = ui.painter().layout_job(job);
    let high = words.size().y.max(size.y) + 2.0 * PAD;
    let whole = rect.with_max_y(rect.top() + high);
    let line = theme::line(ui.ctx(), tokens.border);
    ui.painter().rect_filled(whole, 0.0, tokens.panel_bg);
    ui.painter()
        .hline(whole.x_range(), whole.bottom() - 0.5, line);
    let middle = whole.center().y;
    let at = pos2(whole.left() + PAD, middle - words.size().y / 2.0);
    ui.painter().galley(at, words, Color32::PLACEHOLDER);
    let at = pos2(whole.right() - PAD - size.x, middle - size.y / 2.0);
    let id = Id::new("fleet-tabs-closed-notice");
    if button.put(ui, at, id, tokens).clicked() {
        state.chat_tabs.notice = None;
        ui.ctx().request_repaint();
    }
    high
}
