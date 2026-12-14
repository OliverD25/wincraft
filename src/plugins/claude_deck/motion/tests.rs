//! The tests of the moving status marks: the setting, which marks move,
//! the motion at given times, and when extra frames are asked for.

use egui::{pos2, vec2, Context, LayerId, Painter, Rect};

use crate::core::claude_sessions::Age;
use crate::core::theme::Tokens;
use crate::plugins::claude_deck::marks;

use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_setting_decides_whether_marks_move() {
    assert_eq!(read(&serde_json::json!({})), Animate::Follow);
    assert_eq!(read(&serde_json::json!({ KEY: ALWAYS })), Animate::Always);
    assert_eq!(read(&serde_json::json!({ KEY: NEVER })), Animate::Never);
    assert_eq!(read(&serde_json::json!({ KEY: FOLLOW })), Animate::Follow);
    assert!(moving(Animate::Follow, true));
    assert!(!moving(Animate::Follow, false));
    assert!(moving(Animate::Always, false));
    assert!(!moving(Animate::Never, true));
    let started = Some(Instant::now());
    assert!(clock(started, false).is_none(), "still draws as today");
    assert!(clock(started, true).is_some());
    assert!(clock(None, true).is_none(), "before the first read");
}

#[test]
fn only_the_busy_and_waiting_marks_move() {
    for mark in [
        Mark::NeedsApproval,
        Mark::AsksYou,
        Mark::Working,
        Mark::Background,
        Mark::ServerJob(true),
    ] {
        assert!(moves(mark), "{mark:?}");
    }
    for mark in [
        Mark::DoneNotSeen,
        Mark::WaitsOnServer,
        Mark::ServerJob(false),
        Mark::Idle(Age::Fresh),
        Mark::Idle(Age::Frozen),
        Mark::Stopped,
        Mark::Failed,
        Mark::Unknown,
    ] {
        assert!(!moves(mark), "{mark:?}");
    }
    assert!(breathes(Mark::AsksYou) && breathes(Mark::NeedsApproval));
    assert!(!breathes(Mark::Working));
}

#[test]
fn breathing_grows_and_fades_half_way_and_comes_back() {
    let (scale, opacity) = breathe(0.0);
    assert!(close(scale, 1.0) && close(opacity, 1.0));
    let (scale, opacity) = breathe(0.6);
    assert!(
        close(scale, 1.15) && close(opacity, 0.6),
        "{scale} {opacity}"
    );
    let (scale, opacity) = breathe(1.2);
    assert!(
        close(scale, 1.0) && close(opacity, 1.0),
        "{scale} {opacity}"
    );
    let (eased, _) = breathe(0.15);
    assert!(eased < 1.0 + 0.15 / 4.0, "eased in: slow at the start");
}

#[test]
fn working_turns_in_2_seconds_and_background_in_4() {
    assert!(close(turn(0.5, TURN_S), 0.25));
    assert!(close(turn(2.0, TURN_S), 0.0));
    assert!(close(turn(3.0, TURN_S), 0.5));
    assert!(close(turn(1.0, SLOW_S), 0.25));
    assert!(close(turn(4.0, SLOW_S), 0.0));
    assert!(close(turn(11.0, SLOW_S), 0.75));
}

#[test]
fn frames_are_asked_only_while_a_moving_mark_shows_in_a_shown_window() {
    assert_eq!(next_step(true, true, 0), Some(Duration::from_millis(50)));
    assert_eq!(next_step(false, true, 0), None, "folded or scrolled away");
    assert_eq!(next_step(true, false, 0), None, "hidden in the tray");
    assert_eq!(next_step(false, false, 0), None);
}

#[test]
fn the_marks_stand_still_while_nobody_uses_the_pc() {
    assert_eq!(next_step(true, true, WATCHED_MS - 1), Some(STEP));
    assert_eq!(
        next_step(true, true, WATCHED_MS),
        None,
        "a minute with no input: no frames for the marks"
    );
    assert_eq!(next_step(true, true, 8 * 3_600_000), None, "a night away");
}

fn painter(ctx: &Context, clip: Rect) -> Painter {
    Painter::new(ctx.clone(), LayerId::background(), clip)
}

#[test]
fn a_moving_mark_counts_only_when_drawn_in_view_and_moving() {
    let ctx = Context::default();
    let tokens = Tokens::get(&ctx);
    let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
    let inside = Rect::from_min_size(pos2(10.0, 10.0), vec2(14.0, 14.0));
    let away = Rect::from_min_size(pos2(10.0, 300.0), vec2(14.0, 14.0));
    let p = painter(&ctx, view);
    marks::shape(&p, away, Mark::AsksYou, &tokens, Some(0.3));
    assert!(!take_drawn(&ctx), "scrolled away");
    marks::shape(&p, inside, Mark::Idle(Age::Fresh), &tokens, Some(0.3));
    assert!(!take_drawn(&ctx), "a still mark");
    marks::shape(&p, inside, Mark::Working, &tokens, None);
    assert!(!take_drawn(&ctx), "the marks stand still");
    marks::shape(&p, inside, Mark::Background, &tokens, Some(0.3));
    assert!(take_drawn(&ctx));
    assert!(!take_drawn(&ctx), "it starts over");
    marks::shape(&p, inside, Mark::NeedsApproval, &tokens, Some(0.6));
    assert!(
        take_drawn(&ctx),
        "a breathing mark counts once, at its own size"
    );
}
