//! Status marks that move (design section 22, option A). Asks you and
//! Needs approval breathe (a little bigger and lighter, and back, in
//! 1.2 s), the Working ring turns once in 2 s, and the Background mark
//! turns once in 4 s; the server job keeps its own slow pulse. The setting
//! "Animate status marks" decides whether they move: Follow Windows (only
//! with Windows' animation effects on), Always or Never. While they move,
//! the window paints 20 times a second, but only while a moving mark was
//! drawn in view in the last frame: a hidden or minimised window, or a list
//! with every moving chat folded or scrolled away, paints no extra frames.
//! Nor does a PC nobody uses: after a minute with no key or mouse input the
//! marks stand still, so a night of working chats costs no CPU; the next
//! input and the next fresh data set them moving again.

use std::time::{Duration, Instant};

use egui::{Context, Id, Painter, Rect};
use serde_json::Value;

use super::model::Mark;

#[cfg(test)]
mod tests;

pub const KEY: &str = "animate_marks";
pub const LABEL: &str = "Animate status marks";
pub const HELP: &str = "The marks of chats that work or wait for you move. Follow Windows: only when Windows animation effects are on.";
pub const FOLLOW: &str = "Follow Windows";
pub const ALWAYS: &str = "Always";
pub const NEVER: &str = "Never";

/// One frame while a mark moves: 20 a second.
pub const STEP: Duration = Duration::from_millis(50);
/// After this long with no key or mouse input, the marks stand still.
pub const WATCHED_MS: u64 = crate::core::clock::WATCHED_MS;
/// The breathing of Asks you and Needs approval.
pub const BREATHE_S: f32 = 1.2;
/// One turn of the Working ring.
pub const TURN_S: f32 = 2.0;
/// One turn of the Background mark.
pub const SLOW_S: f32 = 4.0;
/// The clock goes round in a time every period divides, so it stays small.
const ROUND_S: f32 = 12.0;
const BREATHE_SCALE: f32 = 0.15;
const BREATHE_FADE: f32 = 0.4;

/// The "Animate status marks" setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Animate {
    #[default]
    Follow,
    Always,
    Never,
}

pub fn read(settings: &Value) -> Animate {
    match settings.get(KEY).and_then(Value::as_str) {
        Some(ALWAYS) => Animate::Always,
        Some(NEVER) => Animate::Never,
        _ => Animate::Follow,
    }
}

/// Whether the marks move, given Windows' "Animation effects".
pub fn moving(animate: Animate, windows_on: bool) -> bool {
    match animate {
        Animate::Follow => windows_on,
        Animate::Always => true,
        Animate::Never => false,
    }
}

/// The seconds since `started`, going round every 12 s; None while the
/// marks stand still.
pub fn clock(started: Option<Instant>, moving: bool) -> Option<f32> {
    started
        .filter(|_| moving)
        .map(|at| at.elapsed().as_secs_f32() % ROUND_S)
}

/// The marks that move. A busy server job pulses.
pub fn moves(mark: Mark) -> bool {
    matches!(
        mark,
        Mark::NeedsApproval
            | Mark::AsksYou
            | Mark::Working
            | Mark::Background
            | Mark::ServerJob(true)
    )
}

pub fn breathes(mark: Mark) -> bool {
    matches!(mark, Mark::NeedsApproval | Mark::AsksYou)
}

/// Where a turn of `period_s` seconds has got to at `t`, 0 to 1.
pub fn turn(t: f32, period_s: f32) -> f32 {
    (t % period_s) / period_s
}

/// The breathing's scale and opacity at `t`: 1 and 1 at the start, 1.15
/// and 0.6 half way, eased in and out.
pub fn breathe(t: f32) -> (f32, f32) {
    let k = (1.0 - (turn(t, BREATHE_S) * std::f32::consts::TAU).cos()) / 2.0;
    (1.0 + BREATHE_SCALE * k, 1.0 - BREATHE_FADE * k)
}

fn drawn_id() -> Id {
    Id::new("cd-moving-mark-drawn")
}

/// Notes that a moving mark was drawn where it can be seen.
pub fn note_drawn(painter: &Painter, rect: Rect, mark: Mark, clock: Option<f32>) {
    if clock.is_some() && moves(mark) && painter.clip_rect().intersects(rect) {
        painter
            .ctx()
            .data_mut(|data| data.insert_temp(drawn_id(), true));
    }
}

/// Whether a moving mark was drawn since the last call; it starts over.
pub fn take_drawn(ctx: &Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(drawn_id()))
        .unwrap_or(false)
}

/// When to paint next for the moving marks: a frame step while one was
/// drawn in view in a shown window and the user touched the PC in the last
/// minute (`idle_ms` since the last input), else nothing extra.
pub fn next_step(drawn: bool, shown: bool, idle_ms: u64) -> Option<Duration> {
    (drawn && shown && idle_ms < WATCHED_MS).then_some(STEP)
}
