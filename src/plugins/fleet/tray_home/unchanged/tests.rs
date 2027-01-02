use super::*;

fn made() -> Made {
    Made {
        changes: Some(vec![4, 9]),
        ..Made::default()
    }
}

/// Whether one more look builds the list again.
fn builds(state: &mut DeckUi, made: Made, all_told: bool) -> bool {
    let mut built = false;
    build_from(state, made, all_told, |_| built = true);
    built
}

#[test]
fn the_same_chats_and_windows_are_not_built_again() {
    let mut state = DeckUi::default();
    assert!(builds(&mut state, made(), true), "the first look");
    assert!(!builds(&mut state, made(), true));
    assert!(!builds(&mut state, made(), true));
}

#[test]
fn anything_new_is_built_at_the_next_look() {
    let window = |hwnd, waiting_since| ChatWindow {
        hwnd,
        session_id: "local_a".into(),
        waiting_since,
        approval: false,
    };
    type Change = fn(&mut Made, ChatWindow);
    let changes: [(&str, Change); 10] = [
        ("Claude has another main window", |made, _| {
            made.open = Some(Open {
                windows: Vec::new(),
                main: Some(9),
            })
        }),
        ("the windows were read and none is open", |made, _| {
            made.open = Some(Open::default())
        }),
        ("a chat was read", |made, _| {
            made.changes = Some(vec![4, 10])
        }),
        ("a window opened", |made, chat| {
            made.open = Some(Open {
                windows: vec![chat],
                main: None,
            })
        }),
        ("a chat with no window waits", |made, chat| {
            made.waits.push(chat);
        }),
        ("a chat came to the front", |made, _| {
            made.front = Some("local_a".into());
        }),
        ("a server answered", |made, _| made.servers += 1),
        ("a setting", |made, _| made.settings.cold_hours += 1),
        ("the projects", |made, _| {
            made.projects = Some(Arc::new(Spaces::Found(Vec::new())));
        }),
        ("an agent that does not say", |made, _| made.changes = None),
    ];
    for (what, change) in changes {
        let mut state = DeckUi::default();
        assert!(builds(&mut state, made(), true));
        let mut next = made();
        change(&mut next, window(7, None));
        assert!(builds(&mut state, next, true), "{what}");
    }
    // The window was there; now its chat asks.
    let mut state = DeckUi::default();
    let asks = |since| Made {
        open: Some(Open {
            windows: vec![window(7, since)],
            main: None,
        }),
        ..made()
    };
    assert!(builds(&mut state, asks(None), true));
    assert!(builds(&mut state, asks(Some(5)), true));
    assert!(!builds(&mut state, asks(Some(5)), true));
}

#[test]
fn the_users_own_change_and_the_clock_build_too() {
    let mut state = DeckUi::default();
    assert!(builds(&mut state, made(), true));
    state.saved.hidden.insert("local_a".into());
    assert!(builds(&mut state, made(), true), "a chat was hidden");

    let mut state = DeckUi::default();
    assert!(builds(&mut state, made(), true));
    state.hidden_built.as_mut().unwrap().at -= AT_LEAST_EVERY - READ_EVERY;
    assert!(builds(&mut state, made(), true), "marks follow the clock");
}

#[test]
fn a_fork_in_a_terminal_is_looked_at_each_time() {
    let mut state = DeckUi::default();
    assert!(builds(&mut state, made(), false));
    assert!(builds(&mut state, made(), false));
}
