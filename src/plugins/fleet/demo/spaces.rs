//! The invented projects of the Claude app. They show only in a scene or a
//! test that turns the setting on, so the other pictures stay as they are.

use deck_engine::spaces::{doing_of, Doing, Space, Spaces, Thread};

const MIN: u64 = 60_000;

fn thread(id: &str, name: &str, doing: Doing, since: u64) -> Thread {
    Thread {
        id: id.to_string(),
        name: name.to_string(),
        doing,
        since: Some(since),
        link: format!("claude://code/project/garden?thread={id}"),
    }
}

/// A project with two threads and one with none, as the app's copy says it
/// at `now`.
pub fn spaces(now: u64) -> Spaces {
    let ago = |minutes: u64| now.saturating_sub(minutes * MIN);
    let threads = vec![
        thread("photo", "Choose the photo style", Doing::Asks, ago(21)),
        thread("plants", "Write the plant pages", Doing::Works, ago(9)),
    ];
    Spaces::Found(vec![
        Space {
            id: "garden".to_string(),
            name: "Garden shop website".to_string(),
            doing: doing_of(Doing::Works, &threads),
            as_of: ago(8),
            newest: Some(ago(9)),
            threads,
            link: "claude://code/project/garden".to_string(),
        },
        Space {
            id: "bakery".to_string(),
            name: "Bakery newsletter".to_string(),
            doing: Doing::Idle,
            as_of: ago(26),
            newest: Some(ago(95)),
            threads: Vec::new(),
            link: "claude://code/project/bakery".to_string(),
        },
    ])
}
