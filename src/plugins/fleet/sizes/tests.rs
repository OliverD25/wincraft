use serde_json::json;

use super::*;

#[test]
fn a_size_is_read_with_care() {
    let list = |value: Value| read(&json!({ LIST_KEY: value }), Part::List);
    assert_eq!(list(json!(130)), 130);
    assert_eq!(list(json!(124.6)), 125, "an agent may set any percent");
    assert_eq!((list(json!(20)), list(json!(900))), (LEAST, MOST));
    assert_eq!((list(json!("big")), list(json!(null))), (100, 100));
    assert_eq!(read(&json!({}), Part::Page), 115);
}

#[test]
fn the_steps_reach_the_round_sizes_and_the_start_of_the_page() {
    let mut up = vec![LEAST];
    while up.last() != Some(&MOST) {
        up.push(next(up[up.len() - 1], true));
    }
    assert_eq!(up, STOPS);
    let mut down = vec![MOST];
    while down.last() != Some(&LEAST) {
        down.push(next(down[down.len() - 1], false));
    }
    down.reverse();
    assert_eq!(down, STOPS);
    assert_eq!((next(MOST, true), next(LEAST, false)), (MOST, LEAST));
    assert_eq!((next(137, true), next(137, false)), (140, 130));
}

#[test]
fn a_step_wins_until_the_setting_changes_elsewhere() {
    let mut size = Size::new(100);
    let step = |size: &mut Size, to| {
        size.now = to;
        size.ahead = true;
    };
    step(&mut size, 110);
    size.agree(100);
    assert_eq!(size.now, 110, "the setting is not saved yet");
    size.sent = Some(110);
    step(&mut size, 120);
    size.agree(110);
    assert_eq!(size.now, 120, "a step while the first one was saved");
    size.sent = Some(120);
    size.agree(120);
    assert_eq!((size.now, size.ahead), (120, false));
    size.agree(150);
    assert_eq!(size.now, 150, "an agent set it");
}
