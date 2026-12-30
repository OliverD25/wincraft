//! Drawing the Inbox: its three parts below each other in one scrolled list.
//! The rows are the Chats tab's rows, PC and server chats, with their click,
//! menu and keys. Under a row stand the answer controls of its held question
//! (`answer::tab`) and, unfolded, its replies.

use deck_engine::view::news::lines::{fold, short_text};
use egui::{pos2, vec2, CursorIcon, Rect, Sense, Ui};

use crate::core::theme::{self, Tokens};
use crate::core::ui_bridge::HostChannel;
use crate::ui::widgets::text;

use super::super::answer::tab::Panels;
use super::super::handled_rows::{cross, server_chat, server_row};
use super::super::keep;
use super::super::list::{hold, rows_of};
use super::super::model::{Chat, InboxRow, Line};
use super::super::news::collect::Item;
use super::super::rows::{self, put, Look};
use super::super::servers::draw::draw_rows;
use super::super::servers::view::ServerLine;
use super::super::servers::{self, HostView};
use super::super::sizes;
use super::super::window::{empty_words, DeckUi, Pick};
use super::super::Settings;
use super::replies::{self, Shown};
use super::{head, main_of, At, Open, Part, EMPTY};

/// The line over the last part when no chat waits.
pub const NOTHING: &str = "Nothing waits for you.";
const NOTHING_SIZE: f32 = 13.0;
const NOTHING_LINE: f32 = 30.0;
const PAD: f32 = 12.0;
const BOTTOM: f32 = 6.0;
/// So many letters of a reply are more than a row has room for.
const MOST_LETTERS: usize = 300;

/// What a frame asks for, done after drawing.
enum Act {
    Turn(Part),
    MarkAll,
    Unfold(String),
    ShowAll(String),
    Remove(String),
    Reply(String, String, replies::Asked),
}

/// A row, by who draws it.
enum Row {
    Pc(Line),
    Server(ServerLine),
}

/// One frame of the tab.
pub(in crate::plugins::fleet) fn show(
    ui: &mut Ui,
    look: &Look,
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    // The question or the reply is the point here, so it keeps its own line.
    let settings = Settings {
        one_line: false,
        text: true,
        ..look.settings.clone()
    };
    let look = &Look {
        settings: &settings,
        ..*look
    };
    let before = std::mem::take(&mut state.inbox.rows);
    let panels = Panels::begin(ui, &before, state, to_host);
    state.servers.keyed.clear();
    state.inbox.picks.clear();
    state.inbox.server_rows.clear();
    let shown = &state.inbox.shown;
    if !panels.any() && Part::ALL.iter().all(|part| shown.of(*part).is_empty()) {
        panels.end(state);
        empty_words(ui, look.tokens, EMPTY);
        return;
    }
    let mut views = Vec::new();
    if state.servers.is_on() {
        views = state.servers.views();
    }
    // The keyboard is on a part or a reply: then no row shows as picked.
    let inner = state.inbox.inner(state.selected.as_ref()).cloned();
    let held = state.selected.take_if(|_| inner.is_some());
    let mut tab = Tab {
        look,
        to_host,
        before,
        views,
        inner,
        panels,
        acts: Vec::new(),
        menu_found: false,
    };
    let out = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let top = ui.max_rect().top();
            tab.parts(ui, state);
            top
        });
    hold::put_back(ui, &out, state);
    sizes::scrolled(ui, out);
    let Tab {
        panels,
        acts,
        menu_found,
        ..
    } = tab;
    if !menu_found {
        state.menu_for = None;
    }
    panels.end(state);
    if state.selected.is_some() && held.is_some() {
        state.inbox.inner = None;
    } else if held.is_some() {
        state.selected = held;
    }
    for act in acts {
        apply(act, state, look.now, to_host);
    }
}

struct Tab<'a> {
    look: &'a Look<'a>,
    to_host: &'a HostChannel,
    /// The PC rows of the last frame.
    before: Vec<Line>,
    views: Vec<(String, HostView)>,
    /// The part or the reply the keyboard is on.
    inner: Option<At>,
    panels: Panels,
    acts: Vec<Act>,
    menu_found: bool,
}

impl Tab<'_> {
    fn parts(&mut self, ui: &mut Ui, state: &mut DeckUi) {
        let spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
        let parts = state.inbox.shown.clone();
        let (look, to_host) = (self.look, self.to_host);
        self.panels.loose(ui, &self.before, look, to_host, |held| {
            parts.asks.iter().any(|id| held.shows(id))
        });
        if parts.asks.is_empty() && parts.replies.is_empty() && !self.panels.any() {
            nothing(ui, look.tokens);
        }
        let mut first = true;
        for part in Part::ALL {
            let ids = parts.of(part);
            if ids.is_empty() {
                continue;
            }
            let folded = super::is_folded(state, part);
            let new = |id: &String| state.inbox.replies.unseen(id) > 0;
            let line = head::Head {
                part,
                chats: ids.len(),
                folded,
                selected: self.inner == Some(At::Part(part)),
                dot: folded && ids.iter().any(new),
                first: std::mem::take(&mut first),
            };
            match head::line(ui, &line, look.tokens, &mut state.inbox.scroll) {
                Some(head::Asked::Turn) => self.acts.push(Act::Turn(part)),
                Some(head::Asked::MarkAll) => self.acts.push(Act::MarkAll),
                None => {}
            }
            state.inbox.picks.push(At::Part(part));
            if !folded {
                self.rows(ui, state, part, ids);
            }
        }
        ui.allocate_exact_size(vec2(ui.available_width(), BOTTOM), Sense::hover());
        ui.spacing_mut().item_spacing.y = spacing;
    }

    /// The rows of a part. Rows next to each other are drawn in one call.
    fn rows(&mut self, ui: &mut Ui, state: &mut DeckUi, part: Part, ids: &[String]) {
        let mut pc: Vec<(String, Line)> = Vec::new();
        let mut server: Vec<(String, ServerLine)> = Vec::new();
        for id in ids {
            let ends = self.panels.has(id) || state.inbox.open.contains_key(id);
            match self.row(state, id, part) {
                Some(Row::Pc(line)) => {
                    self.server_rows(ui, state, part, &mut server);
                    pc.push((id.clone(), line));
                }
                Some(Row::Server(line)) => {
                    self.pc_rows(ui, state, part, &mut pc);
                    server.push((id.clone(), line));
                }
                None => continue,
            }
            state.inbox.picks.push(At::Chat(id.clone()));
            if ends {
                self.pc_rows(ui, state, part, &mut pc);
                self.server_rows(ui, state, part, &mut server);
                let (look, to_host) = (self.look, self.to_host);
                self.panels.under(ui, id, &self.before, look, to_host);
                self.replies(ui, state, id);
            }
        }
        self.pc_rows(ui, state, part, &mut pc);
        self.server_rows(ui, state, part, &mut server);
    }

    fn pc_rows(
        &mut self,
        ui: &mut Ui,
        state: &mut DeckUi,
        part: Part,
        rows: &mut Vec<(String, Line)>,
    ) {
        if rows.is_empty() {
            return;
        }
        let (ids, lines): (Vec<String>, Vec<Line>) = rows.drain(..).unzip();
        let (found, rects) = rows_of(ui, &lines, self.look, state, self.to_host, (0.0, 0.0));
        self.menu_found |= found;
        state.inbox.rows.extend(lines);
        self.over(ui, state, part, ids.iter().zip(rects));
    }

    fn server_rows(
        &mut self,
        ui: &mut Ui,
        state: &mut DeckUi,
        part: Part,
        rows: &mut Vec<(String, ServerLine)>,
    ) {
        if rows.is_empty() {
            return;
        }
        let (ids, lines): (Vec<String>, Vec<ServerLine>) = rows.drain(..).unzip();
        let rects = draw_rows(ui, self.look, state, &lines, 0.0);
        self.over(ui, state, part, ids.iter().zip(rects));
    }

    /// What can be clicked on a row besides the row: the arrow of its
    /// replies, and the × in the last part.
    fn over<'b>(
        &mut self,
        ui: &mut Ui,
        state: &DeckUi,
        part: Part,
        rows: impl Iterator<Item = (&'b String, Rect)>,
    ) {
        for (id, row) in rows {
            if !ui.is_rect_visible(row) {
                continue;
            }
            if state.inbox.replies.has(id) {
                let hit = ui.id().with(("cd-inbox-more", id));
                let more = ui
                    .interact(rows::more_rect(row), hit, Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                if more.clicked() {
                    self.acts.push(Act::Unfold(id.clone()));
                }
            }
            if part == Part::Older && ui.rect_contains_pointer(row) {
                let picked = state.selected.as_ref() == Some(&Pick::Chat(id.clone()));
                if cross(ui, row, id, self.look.tokens, picked) {
                    self.acts.push(Act::Remove(id.clone()));
                }
            }
        }
    }

    /// The replies of an unfolded chat.
    fn replies(&mut self, ui: &mut Ui, state: &mut DeckUi, id: &str) {
        let Some(Open { all, mut kept }) = state.inbox.open.get(id).cloned() else {
            return;
        };
        let open = state.news.open.clone();
        let own = |key: &str| At::Reply {
            chat: id.to_string(),
            key: key.to_string(),
        };
        let items = state.inbox.replies.of(id);
        let (items, rest) = fold(&items, all, |key| {
            open.as_deref() == Some(key) || kept.contains(key) || self.inner == Some(own(key))
        });
        let mut scroll = state.inbox.scroll;
        for item in items {
            if item.unseen {
                kept.insert(item.key.clone());
            }
            let at = own(&item.key);
            let shown = Shown {
                open: open.as_ref() == Some(&item.key),
                whole: state.news.whole.contains(&item.key),
                selected: self.inner.as_ref() == Some(&at),
            };
            let asked = replies::show(ui, item, shown, self.look, &mut scroll);
            if let Some(asked) = asked {
                let (id, key) = (id.to_string(), item.key.clone());
                self.acts.push(Act::Reply(id, key, asked));
            }
            state.inbox.picks.push(at);
        }
        state.inbox.scroll = scroll;
        if rest > 0 && replies::earlier(ui, id, rest, self.look.tokens) {
            self.acts.push(Act::ShowAll(id.to_string()));
        }
        if let Some(open) = state.inbox.open.get_mut(id) {
            open.kept = kept;
        }
    }

    /// The chat's row. Among the replies it says the newest one, and since
    /// when it is there.
    fn row(&self, state: &mut DeckUi, id: &str, part: Part) -> Option<Row> {
        let replies = &state.inbox.replies;
        let more = |main| InboxRow {
            main,
            new: replies.unseen(id),
            open: replies.has(id).then(|| state.inbox.open.contains_key(id)),
        };
        let newest = replies.newest(id).filter(|_| part != Part::Asks);
        if let Some(line) = state.waits.row(id) {
            let mut line = super::super::waits::flat(line);
            let known = |id: &str| state.waits.row(id).map(|line| &line.chat);
            line.inbox = Some(Box::new(more(main_of(&line.chat, known))));
            says(&mut line.chat, newest);
            return Some(Row::Pc(Line::Chat(Box::new(line))));
        }
        let mut line = server_row(&self.views, id, state)?;
        if let ServerLine::Chat { chat, .. } = &mut line {
            let known = |id: &str| server_chat(&self.views, id).map(|(_, _, chat)| chat);
            let more = more(main_of(chat, known));
            says(chat, newest);
            state.inbox.server_rows.insert(id.to_string(), more);
        }
        Some(Row::Server(line))
    }
}

fn says(chat: &mut Chat, newest: Option<&Item>) {
    // The part says it already.
    chat.news = false;
    if let Some(item) = newest {
        let start = item.text.char_indices().nth(MOST_LETTERS);
        let start = start.map_or(item.text.as_str(), |(end, _)| &item.text[..end]);
        chat.text = Some(short_text(start));
        chat.since = Some(item.at);
    }
}

fn nothing(ui: &mut Ui, tokens: &Tokens) {
    let size = vec2(ui.available_width(), NOTHING_LINE);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let font = theme::regular(NOTHING_SIZE);
    let painter = ui.painter_at(rect);
    let words = painter.layout_job(text::job(NOTHING, font, tokens.text_secondary, None));
    let at = pos2(rect.left() + PAD, rect.center().y);
    put(&painter, at.x, at.y, words);
}

fn apply(act: Act, state: &mut DeckUi, now: u64, to_host: &HostChannel) {
    match act {
        Act::Turn(part) => {
            super::turn(state, part);
            super::go(state, At::Part(part));
        }
        Act::MarkAll => super::mark_all(state, now),
        Act::Unfold(id) => {
            super::go(state, At::Chat(id.clone()));
            super::unfold(state, &id, now);
        }
        Act::ShowAll(id) => super::show_all(state, &id),
        Act::Remove(id) => super::remove(state, &id),
        Act::Reply(chat, key, asked) => match asked {
            replies::Asked::Toggle => {
                state.news.toggle(&key, now);
                super::go(state, At::Reply { chat, key });
            }
            replies::Asked::Whole => {
                state.news.whole.insert(key);
            }
            replies::Asked::OpenChat => open(state, &chat, to_host),
        },
    }
}

/// Opens the chat as its row does: its window, its app, or a terminal on its
/// server.
fn open(state: &mut DeckUi, id: &str, to_host: &HostChannel) {
    if let Some(line) = state.waits.row(id) {
        keep::open(&line.chat, to_host);
    } else {
        let views = state.servers.views();
        let Some((server, _, chat)) = server_chat(&views, id) else {
            return;
        };
        servers::open_terminal(server, chat.folder.as_deref());
    }
    super::opened(state, id);
}

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_act: Act {
        Act::Turn(_) | Act::Unfold(_) | Act::ShowAll(_) => to::no(to::LOOKS),
        Act::MarkAll => to::row("news.mark-seen"),
        Act::Remove(_) => to::row("waits.remove-handled"),
        Act::Reply(..) => to::row("news.read"),
    }
}
