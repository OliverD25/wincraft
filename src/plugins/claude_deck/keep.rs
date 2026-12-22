//! The "Always keep" mark (design section 21). A kept chat never goes
//! cold, and nothing ClaudeDeck saved about it (note, group, pin, hidden)
//! is dropped by the 30-day clean-up. When the Claude app archives it, it
//! stays listed with an "archived" tag; when the app no longer has it at
//! all, its row stays with a "not found" tag until the user stops keeping
//! it. A kept server chat is read from its server however old it is, and
//! never folds into the server's cold chats. The row shows a small grey
//! bookmark after the name; mini mode shows none.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use egui::{pos2, vec2, Color32, Galley, Id, Painter, Rect, Response, Shape, Stroke, StrokeKind};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::model::{Chat, ChatLine};
use super::open_app;

pub use super::model::Away;
pub use deck_engine::list::keep::*;

#[cfg(test)]
mod tests;

pub const KEEP: &str = "Always keep";
pub const STOP: &str = "Stop keeping";
/// The bookmark's tooltip.
pub const KEPT_TIP: &str = "Always kept";
pub const ARCHIVED_TAG: &str = "archived";
pub const NOT_FOUND_TAG: &str = "not found";
pub const ARCHIVED_LINE: &str = "Always kept \u{b7} archived in the Claude app";
pub const NOT_FOUND_LINE: &str = "Always kept \u{b7} not found in the Claude app";

/// The small grey tag after the bookmark.
pub fn tag(away: Away) -> &'static str {
    match away {
        Away::Archived => ARCHIVED_TAG,
        Away::NotFound => NOT_FOUND_TAG,
    }
}

/// The hover panel's line after the project line.
pub fn hover_line(away: Away) -> &'static str {
    match away {
        Away::Archived => ARCHIVED_LINE,
        Away::NotFound => NOT_FOUND_LINE,
    }
}

/// The balloon when the app could not open an archived kept chat.
pub fn archived_notice(title: &str) -> String {
    format!("Fleet could not open \"{title}\": the Claude app archived it. Open it from the app's archive.")
}

/// The balloon when a kept chat is gone from the Claude app.
pub fn not_found_notice(title: &str) -> String {
    format!("Fleet cannot find \"{title}\" in the Claude app.")
}

/// A chat row that can be kept: not a grey stand-in and not a fork in a
/// terminal, which live only while their forks or their window are there.
pub fn can_keep(line: &ChatLine) -> bool {
    !line.stand_in && line.chat.terminal.is_none()
}

/// Opens a chat as a click on its row does. A kept chat the app archived
/// opens through the app's link; one the app no longer has only says so.
pub(super) fn open(chat: &Chat, to_host: &HostChannel) {
    open_by(
        chat.away,
        chat.window.map(isize::from),
        &chat.id,
        &chat.title,
        to_host,
    );
}

/// `open`, from the parts a menu pick keeps.
pub(super) fn open_by(
    away: Option<Away>,
    window: Option<isize>,
    id: &str,
    title: &str,
    to_host: &HostChannel,
) {
    match away {
        None => open_app::open_chat(window, id, title, to_host),
        Some(away) => open_app::open_away(away, id, title),
    }
}

/// The kept chat ids the server readers see; the window sets them.
static SHARED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Tells the server readers which chats are kept.
pub fn share(kept: &BTreeMap<String, String>) {
    if let Ok(mut shared) = SHARED.lock() {
        if shared.len() != kept.len() || !kept.keys().all(|id| shared.contains(id)) {
            *shared = kept.keys().cloned().collect();
        }
    }
}

/// The transcript folders of the kept chats of one server (a server
/// chat's id is `<server>/<folder>`).
pub fn server_dirs(server: &str) -> Vec<String> {
    let prefix = format!("{server}/");
    SHARED
        .lock()
        .map(|shared| {
            shared
                .iter()
                .filter_map(|id| id.strip_prefix(&prefix).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

const BOOK: f32 = 12.0;
const GAP: f32 = 6.0;
const TAG_SIZE: f32 = 12.0;
const TAG_PAD: f32 = 4.0;
const TAG_HEIGHT: f32 = 16.0;

/// What the row draws after the name: the bookmark and the tag.
pub struct Marks {
    tag: Option<Arc<Galley>>,
    /// Their width with the gaps after them; 0 for a chat not kept.
    pub width: f32,
}

/// Lays out the marks of a row.
pub fn marks(painter: &Painter, line: &ChatLine, tokens: &Tokens) -> Marks {
    if !line.kept {
        return Marks {
            tag: None,
            width: 0.0,
        };
    }
    let tag = line.chat.away.map(|away| {
        painter.layout_job(text::job(
            tag(away),
            theme::regular(TAG_SIZE),
            tokens.text_secondary,
            None,
        ))
    });
    let tag_width = tag
        .as_ref()
        .map_or(0.0, |g| g.size().x + 2.0 * TAG_PAD + GAP);
    Marks {
        tag,
        width: BOOK + GAP + tag_width,
    }
}

/// Paints the bookmark at `left` and the tag after it, on the text's
/// `middle`, and notes the bookmark's place for its tooltip. Returns the
/// width used.
pub fn paint(
    painter: &Painter,
    (left, middle): (f32, f32),
    id: &str,
    marks: Marks,
    tokens: &Tokens,
) -> f32 {
    if marks.width == 0.0 {
        return 0.0;
    }
    let book = Rect::from_min_size(pos2(left, middle - BOOK / 2.0), vec2(BOOK, BOOK));
    let at = |x: f32, y: f32| pos2(book.left() + x, book.top() + y);
    let points = vec![
        at(3.0, 1.5),
        at(9.0, 1.5),
        at(9.0, 10.7),
        at(6.0, 8.6),
        at(3.0, 10.7),
    ];
    painter.add(Shape::closed_line(
        points,
        Stroke::new(1.3, tokens.text_secondary),
    ));
    painter
        .ctx()
        .data_mut(|data| data.insert_temp(tip_id(id), book));
    if let Some(tag) = marks.tag {
        let x = book.right() + GAP;
        let size = vec2(tag.size().x + 2.0 * TAG_PAD, TAG_HEIGHT);
        let frame = Rect::from_min_size(pos2(x, middle - size.y / 2.0), size);
        painter.rect_stroke(
            frame,
            3.0,
            Stroke::new(1.0, tokens.border),
            StrokeKind::Inside,
        );
        let top = middle - tag.size().y / 2.0;
        painter.galley(pos2(x + TAG_PAD, top), tag, Color32::PLACEHOLDER);
    }
    marks.width
}

fn tip_id(id: &str) -> Id {
    Id::new(("cd-kept", id))
}

/// "Always kept" while the mouse is on the row's bookmark.
pub fn tip(response: &Response, line: &ChatLine) {
    if !line.kept {
        return;
    }
    let book = response
        .ctx
        .data(|data| data.get_temp::<Rect>(tip_id(&line.chat.id)));
    let on = book
        .zip(response.hover_pos())
        .is_some_and(|(rect, at)| rect.contains(at));
    if on {
        response.clone().on_hover_text(KEPT_TIP);
    }
}
