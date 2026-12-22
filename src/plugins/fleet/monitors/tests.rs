use super::*;

/// Two monitors side by side, each with a 48 px taskbar at the bottom.
const LEFT_WORK: Rect = [0, 0, 1920, 1032];
const RIGHT_WORK: Rect = [1920, 0, 4480, 1392];

#[test]
fn the_first_time_on_a_monitor_keeps_the_distance_to_the_same_edges() {
    // 20 px from the right and 40 px from the bottom of the left monitor.
    let from = [1920 - 20 - 400, 1032 - 40 - 600, 1920 - 20, 1032 - 40];
    let rect = choose(LEFT_WORK, from, RIGHT_WORK, None, (400, 600));
    assert_eq!(
        rect,
        [4480 - 20 - 400, 1392 - 40 - 600, 4480 - 20, 1392 - 40]
    );
    // 30 px from the left and 50 px from the top.
    let from = [30, 50, 430, 650];
    let rect = choose(LEFT_WORK, from, RIGHT_WORK, None, (400, 600));
    assert_eq!(rect, [1920 + 30, 50, 1920 + 430, 650]);
}

#[test]
fn the_last_spot_on_the_monitor_wins_over_the_edges() {
    let from = [30, 50, 430, 650];
    let spot = Spot { x: 3000, y: 200 };
    let rect = choose(LEFT_WORK, from, RIGHT_WORK, Some(spot), (400, 600));
    assert_eq!(rect, [3000, 200, 3400, 800]);
}

#[test]
fn a_size_too_big_shrinks_to_the_work_area_and_never_grows() {
    let small: Rect = [0, 0, 1280, 680];
    let from = [2000, 100, 2000 + 1500, 100 + 900];
    let rect = choose(RIGHT_WORK, from, small, None, (1500, 900));
    assert_eq!(rect, [0, 0, 1280, 680], "shrunk to fit");
    let from = [100, 100, 500, 700];
    let rect = choose(small, from, RIGHT_WORK, None, (400, 600));
    assert_eq!(rect[2] - rect[0], 400, "the same width on a bigger monitor");
    assert_eq!(
        rect[3] - rect[1],
        600,
        "the same height on a bigger monitor"
    );
}

#[test]
fn a_remembered_spot_now_off_the_screen_is_moved_inside() {
    let from = [30, 50, 430, 650];
    let gone = Spot { x: 9000, y: -500 };
    let rect = choose(LEFT_WORK, from, RIGHT_WORK, Some(gone), (400, 600));
    assert_eq!(rect, [4480 - 400, 0, 4480, 600]);
}

#[test]
fn the_monitor_order_goes_round_at_the_ends() {
    assert_eq!(step_screen(0, 1, 3), 1);
    assert_eq!(step_screen(2, 1, 3), 0, "right of the last is the first");
    assert_eq!(step_screen(0, -1, 3), 2, "left of the first is the last");
    assert_eq!(step_screen(0, 1, 1), 0, "one monitor stays");
    assert_eq!(step_screen(0, 1, 0), 0, "none found");
}

#[test]
fn spots_are_kept_per_monitor_and_survive_a_restart() {
    let folder =
        std::env::temp_dir().join(format!("wincraft-deck-monitors-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("claude_deck.monitors.json");
    let _ = std::fs::remove_file(&file);
    assert!(load(&file).is_empty(), "no file yet");
    let left = [0, 0, 1920, 1080];
    let right = [1920, 0, 4480, 1440];
    remember_on(&file, left, Spot { x: 10, y: 20 });
    remember_on(&file, right, Spot { x: 2000, y: 30 });
    remember_on(&file, left, Spot { x: 11, y: 21 });
    let spots = load(&file);
    assert_eq!(spots.len(), 2);
    assert_eq!(spots.get(&key(left)), Some(&Spot { x: 11, y: 21 }));
    assert_eq!(spots.get(&key(right)), Some(&Spot { x: 2000, y: 30 }));
    std::fs::write(&file, "not json").unwrap();
    assert!(load(&file).is_empty(), "a broken file counts as none");
    let _ = std::fs::remove_dir_all(&folder);
}
