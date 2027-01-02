//! How many sub-sessions this PC has, by hand with
//! `cargo test --lib real_sub_sessions -- --ignored --nocapture`.

use std::sync::Arc;

use deck_engine::list::outside::is_sub;

use super::*;
use crate::core::claude_windows;

/// How many sub-sessions this PC has, in numbers only. It reads the real
/// session files and the open windows, and writes nothing. `FLEET_LIST` is
/// Fleet's saved list; without it nothing counts as kept or marked.
#[test]
#[ignore = "reads this PC's own session files"]
fn real_sub_sessions_in_numbers() {
    use crate::core::{agents, claude_waits, clock::now_ms, windows_list};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

    let engine = agents::engine();
    engine.read_now();
    let now = now_ms();
    let hwnds: Vec<isize> = windows_list::app_window_records(&|_| true)
        .into_iter()
        .filter(|(hwnd, _)| {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(*hwnd, &mut pid) };
            claude_waits::is_claude_app(&windows_list::exe_path(pid))
        })
        .map(|(hwnd, _)| hwnd as isize)
        .collect();
    let windows: Vec<ChatWindow> = claude_windows::chats_of(&hwnds)
        .into_iter()
        .map(|(hwnd, session_id)| ChatWindow {
            hwnd,
            session_id,
            waiting_since: None,
            approval: false,
        })
        .collect();
    let saved: Saved = std::env::var_os("FLEET_LIST")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let mut servers = crate::plugins::fleet::servers::Deck::default();
    let snapshot = engine.snapshot(
        Given {
            shown: &shown(&windows, &[]),
            seen: &Seen::default(),
            saved: &saved,
            times: (now, 2 * DAY_MS),
        },
        &mut crate::plugins::fleet::data::Own::new(&mut servers, (now, 2 * DAY_MS)),
    );
    let chats = &snapshot.chats;
    let open = |id: &str| chats.iter().any(|chat| chat.id == *id);
    let subs: Vec<&Chat> = chats.iter().filter(|chat| is_sub(chat)).collect();
    let with_parent = subs
        .iter()
        .filter(|chat| chat.parent.as_ref().is_some_and(|id| open(id.key())))
        .count();
    let view = View {
        only_open: true,
        attic: Arc::new(snapshot.attic),
        saved: snapshot.saved,
        ..View::default()
    };
    let listed = crate::plugins::fleet::listed::in_list(chats, &view);
    let in_list = subs.iter().filter(|chat| listed.contains(chat.id.key()));
    println!(
        "open chats: {}, with a window: {}",
        chats.len(),
        windows.len()
    );
    println!(
        "open sub-sessions: {}, with an open parent: {with_parent}",
        subs.len()
    );
    println!("sub-sessions in the list: {}", in_list.count());
    let lines = crate::plugins::fleet::model::lines(chats, &snapshot.archived, &view, now);
    let (mut under, mut mains, mut forgotten) = (0, 0, 0);
    for line in &lines {
        match line {
            Line::HiddenSubs(line) => {
                under += line.chats;
                mains += 1;
            }
            Line::Forgotten(line) => forgotten = line.chats,
            _ => {}
        }
    }
    println!("hidden by the user, under a main chat: {under} in {mains} lines");
    println!("forgotten: {forgotten}");
}
