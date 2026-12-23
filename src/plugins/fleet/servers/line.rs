//! The line all servers share at the end of the Chats tab (design section
//! 31): "server 1 · 9 jobs   server 2 · 3", each with its round status dot.
//! They go on in a second line where one has no room for all. Everything
//! else about a server is in its hover panel. A click, or Enter on the
//! picked one, opens the Servers tab at its card.

use std::sync::Arc;

use egui::{pos2, vec2, Color32, CursorIcon, Galley, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::core::theme::{self, Tokens};
use crate::plugins::fleet::labels::jobs_label;
use crate::plugins::fleet::marks;
use crate::plugins::fleet::model::Mark;
use crate::plugins::fleet::rows::{cut, put, Look};
use crate::plugins::fleet::sections::END_LINE;
use crate::plugins::fleet::window::DeckUi;
use crate::ui::widgets::text;

use super::super::scale::Tips;
use super::super::sizes;
use super::draw::{colours, open_card, server_hover, with_job_lines, DOT, PAD, SMALL};
use super::jobs::text as job_text;
use super::{group_name, server_pick, view, HostView, Target};

/// Between the dot and the name.
const DOT_GAP: f32 = 7.0;
/// Between two servers, with the room around each for its hover ground.
const BETWEEN: f32 = 21.0;
const AROUND: f32 = 6.0;

/// What a server says on the line. `jobs` is how many jobs PC chats run on
/// it; only the first number says what it counts.
pub fn words(server: &str, host: &HostView, jobs: usize, first: bool) -> String {
    let name = group_name(server);
    let more = match (host.checked, host.online) {
        (None, _) => "checking\u{2026}".to_string(),
        (Some(_), false) => "offline".to_string(),
        (Some(_), true) if jobs == 0 => return name,
        (Some(_), true) if first => jobs_label(jobs),
        (Some(_), true) => jobs.to_string(),
    };
    format!("{name} \u{b7} {more}")
}

/// The hover words: what the server said on its own line before, under the
/// first line of its hover panel.
fn hover(words: String, today: &str) -> String {
    let (first, rest) = words.split_once('\n').unwrap_or((&words, ""));
    format!("{first}\n{today}\n{rest}").trim_end().to_string()
}

fn colour(host: &HostView, waiting: usize, tokens: &Tokens) -> Color32 {
    if !host.online {
        tokens.text_disabled
    } else if waiting > 0 {
        marks::colour(Mark::WaitsOnServer, tokens)
    } else if view::counts(host).0 > 0 {
        marks::colour(Mark::AsksYou, tokens)
    } else {
        tokens.text_secondary
    }
}

/// Where each server's words go: their left end and their row, for words so
/// `wide`, in `room`.
pub fn places(wide: &[f32], room: f32) -> Vec<(f32, usize)> {
    let (mut x, mut row) = (0.0, 0);
    let mut places = Vec::with_capacity(wide.len());
    for wide in wide {
        if x > 0.0 && x + wide > room {
            (x, row) = (0.0, row + 1);
        }
        places.push((x, row));
        x += wide + BETWEEN;
    }
    places
}

/// Draws the line below what the list drew so far, and keeps the servers'
/// picks for the keys.
pub fn show(ui: &mut Ui, look: &Look, state: &mut DeckUi, views: &[(String, HostView)]) {
    let tokens = look.tokens;
    let width = ui.available_width();
    let room = width - 2.0 * PAD;
    let mut counted = false;
    let laid: Vec<Arc<Galley>> = views
        .iter()
        .map(|(server, host)| {
            let waiting = view::waiting_on(server, &state.servers.waits);
            let jobs = job_text::on_server(server, &state.servers.jobs).len();
            let words = words(server, host, jobs, !counted);
            counted |= jobs > 0 && host.online;
            let colour = colour(host, waiting, tokens);
            let job = text::job(&words, theme::regular(SMALL), colour, None);
            cut(ui.painter(), job, room - DOT - DOT_GAP)
        })
        .collect();
    let wide = laid.iter().map(|words| DOT + DOT_GAP + words.size().x);
    let wide: Vec<f32> = wide.collect();
    let places = places(&wide, room);
    let rows = places.last().map_or(0, |(_, row)| row + 1);
    let size = vec2(width, rows as f32 * END_LINE);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(area);
    let rule = theme::line(ui.ctx(), tokens.border);
    painter.hline(area.x_range(), area.top() + rule.width / 2.0, rule);
    for (((server, host), words), ((x, row), wide)) in
        views.iter().zip(laid).zip(places.into_iter().zip(wide))
    {
        let at = area.min + vec2(PAD + x, row as f32 * END_LINE);
        let rect = Rect::from_min_size(at, vec2(wide, END_LINE)).expand2(vec2(AROUND, 0.0));
        let pick = server_pick(server);
        let selected = state.selected.as_ref() == Some(&pick);
        let target = Target {
            server: server.clone(),
            folder: None,
            title: server.clone(),
        };
        state.servers.keyed.push((pick.clone(), target));
        sizes::picked(ui, rect, selected, &mut state.scroll_to_selected);
        let response = ui
            .interact(rect, ui.id().with(("cd-server", server)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if selected {
            painter.rect_filled(rect, 0.0, tokens.selection_bg);
            let frame = Stroke::new(1.0, tokens.accent);
            painter.rect_stroke(rect, 0.0, frame, StrokeKind::Inside);
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, tokens.hover_bg);
        }
        let middle = rect.center().y;
        let dot = pos2(at.x + DOT / 2.0, middle);
        painter.circle_filled(dot, DOT / 2.0, colours(host.online, tokens).1);
        put(&painter, at.x + DOT + DOT_GAP, middle, words);
        if response.clicked() {
            state.selected = Some(pick);
            open_card(state, server);
        }
        if response.hovered() {
            let jobs = job_text::on_server(server, &state.servers.jobs);
            let waiting = view::waiting_on(server, &state.servers.waits);
            let line = view::line_text(host, waiting, look.now);
            let today = job_text::with_jobs(line, host.online, &jobs);
            let words = view::hover_text(server, host, &state.servers.waits, look.now);
            // Not online, the first line says all of it, and the counts of
            // the chats say it when none of them does anything.
            let quiet = today == view::NONE_WORKING || today == view::NO_CHATS;
            let words = if host.online && !quiet {
                hover(words, &today)
            } else {
                words
            };
            let words = with_job_lines(words, &jobs, look.now);
            response.tip_ui(|ui| server_hover(ui, host, &words));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn online() -> HostView {
        HostView {
            checked: Some(1),
            online: true,
            ..HostView::default()
        }
    }

    #[test]
    fn only_the_first_number_says_what_it_counts() {
        let host = online();
        assert_eq!(words("rdehome1", &host, 9, true), "home1 \u{b7} 9 jobs");
        assert_eq!(words("rdehome1", &host, 1, true), "home1 \u{b7} 1 job");
        assert_eq!(words("rdehome2", &host, 3, false), "home2 \u{b7} 3");
        assert_eq!(words("rdehome2", &host, 0, true), "home2");
        let gone = HostView {
            online: false,
            ..online()
        };
        assert_eq!(words("rdehome2", &gone, 3, true), "home2 \u{b7} offline");
        let new = HostView::default();
        let checking = "home2 \u{b7} checking\u{2026}";
        assert_eq!(words("rdehome2", &new, 0, true), checking);
    }

    #[test]
    fn a_server_with_no_room_goes_to_the_next_line() {
        assert_eq!(places(&[90.0, 60.0], 171.0), [(0.0, 0), (111.0, 0)]);
        assert_eq!(places(&[90.0, 60.0], 170.0), [(0.0, 0), (0.0, 1)]);
        assert_eq!(places(&[300.0, 60.0], 170.0), [(0.0, 0), (0.0, 1)]);
    }

    #[test]
    fn the_hover_panel_says_what_the_line_said_before() {
        let words = "home2 \u{b7} online\n3 Claude chats.".to_string();
        let all = "home2 \u{b7} online\n1 waits for you\n3 Claude chats.";
        assert_eq!(hover(words, "1 waits for you"), all);
    }
}
