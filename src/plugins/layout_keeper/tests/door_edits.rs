//! What the agent door changes in the saved layout, and that each Undo
//! brings back what was there.

use super::*;
use crate::core::saved_layout::{LayoutEdit, LayoutKept};

fn put_back(keeper: &mut LayoutKeeper, kept: LayoutKept) -> Result<LayoutKept, String> {
    keeper.edit_layout(&LayoutEdit::PutBack(kept))
}

#[test]
fn a_forgotten_window_comes_back_in_its_place() {
    let (mut keeper, path) = keeper_with(layout_file(), "door-forget");
    for title in ["Inbox - Google Chrome", "Viber"] {
        let entry = entry_of(&mut keeper, title);
        let kept = keeper.edit_layout(&LayoutEdit::Forget(entry)).unwrap();
        assert_ne!(keeper.writer.last(), Some(&layout_file()), "{title}");
        put_back(&mut keeper, kept.clone()).unwrap();
        assert_eq!(keeper.writer.last(), Some(&layout_file()), "{title}");
        assert_eq!(read_file(&path).programs, layout_file());
        let twice = put_back(&mut keeper, kept).unwrap_err();
        assert!(twice.contains("saved again"), "{twice}");
    }
    let mut stale = entry_of(&mut keeper, "Viber");
    stale.title = "Another".to_string();
    assert!(keeper.edit_layout(&LayoutEdit::Forget(stale)).is_err());
    assert_eq!(keeper.writer.last(), Some(&layout_file()));
    clean_up(&path);
}

#[test]
fn a_new_desktop_of_a_closed_window_goes_back_to_the_old_one() {
    let (mut keeper, path) = keeper_with(layout_file(), "door-desktop");
    let edit = LayoutEdit::SetDesktop {
        entry: entry_of(&mut keeper, "Docs - Google Chrome"),
        desktop: DESKTOP_A.to_string(),
    };
    let kept = keeper.edit_layout(&edit).unwrap();
    let docs = &read_file(&path).programs["chrome.exe"].windows[1];
    assert_eq!(docs.desktop.as_deref(), Some(DESKTOP_A));
    put_back(&mut keeper, kept).unwrap();
    assert_eq!(read_file(&path).programs, layout_file());
    clean_up(&path);
}

#[test]
fn a_save_for_an_agent_can_be_taken_back_whole() {
    let (mut keeper, path) = watching_nothing("door-save");
    let before = keeper.writer.last().cloned();
    let ask = LayoutEdit::Save { only_ask: true };
    assert_eq!(keeper.edit_layout(&ask), Ok(LayoutKept::default()));
    assert!(!path.exists() && keeper.last_saved.is_none(), "only asked");
    keeper.released.insert(2);
    let save = LayoutEdit::Save { only_ask: false };
    let kept = keeper.edit_layout(&save).unwrap();
    assert!(read_file(&path).programs.is_empty(), "nothing is watched");
    assert!(keeper.last_saved.is_some() && keeper.released.is_empty());
    put_back(&mut keeper, kept).unwrap();
    assert_eq!(keeper.writer.last(), before.as_ref());
    assert_eq!(Some(read_file(&path).programs), before);
    assert_eq!(keeper.released, BTreeSet::from([2]));
    clean_up(&path);
}

/// The layout from before a restart is what the notice's button puts back,
/// so no agent may save over it.
#[test]
fn no_save_while_the_earlier_layout_is_held() {
    let (mut keeper, path) = offer_keeper("door-held");
    restart(&mut keeper, 5);
    let before = keeper.writer.last().cloned();
    for only_ask in [true, false] {
        let why = keeper
            .edit_layout(&LayoutEdit::Save { only_ask })
            .unwrap_err();
        assert!(why.contains("before an app closed"), "{why}");
    }
    assert_eq!(keeper.writer.last(), before.as_ref());
    assert_eq!(keeper.offers.offered(), ["Chrome"], "the notice stays");

    let (mut restoring, other) = watching_nothing("door-restoring");
    restoring.finishing = Some(finish(Vec::new(), std::ptr::null_mut()));
    let save = LayoutEdit::Save { only_ask: false };
    let why = restoring.edit_layout(&save).unwrap_err();
    assert!(why.contains("restore"), "{why}");
    clean_up(&path);
    clean_up(&other);
}
