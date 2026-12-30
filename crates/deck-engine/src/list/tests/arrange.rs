//! How the saved arrangement and the chats listed now come together.

use super::*;

const WC: &str = r"E:\code\WinCraft";
const NEWS: &str = r"E:\NewsHQ";

fn names(saved: &Saved) -> Vec<String> {
    saved
        .groups
        .iter()
        .map(|g| format!("{}: {}", g.name, g.chats.join(" ")))
        .collect()
}

#[test]
fn a_new_chat_goes_into_no_group() {
    let chats = vec![chat("w1", Some(WC), 1), chat("n1", Some(NEWS), 2)];
    let saved = grouped(&chats);
    let more = vec![
        chats[0].clone(),
        chats[1].clone(),
        chat("w2", Some(WC), 3),
        chat("x", None, 4),
    ];
    let again = arrange(&saved, &more, NOW);
    assert_eq!(names(&again), ["NewsHQ: n1", "WinCraft: w1"]);
    assert!(arrange(&Saved::default(), &more, NOW).groups.is_empty());
}

#[test]
fn a_chat_that_is_gone_keeps_its_place_for_30_days() {
    let chats = vec![chat("a", Some(WC), 1), chat("b", Some(WC), 2)];
    let mut saved = grouped(&chats);
    saved.pinned.insert("a".into());
    saved.hidden.insert("a".into());
    let only_b = vec![chat("b", Some(WC), 2)];
    let later = arrange(&saved, &only_b, NOW);
    assert_eq!(names(&later), ["WinCraft: a b"]);
    assert_eq!(later.gone.get("a"), Some(&NOW));
    // Back after 29 days: the same place, and no longer counted as gone.
    let day29 = NOW + 29 * DAY_MS;
    let still = arrange(&later, &only_b, day29);
    assert_eq!(still.gone.get("a"), Some(&NOW));
    let back = arrange(&still, &chats, day29);
    assert_eq!(names(&back), ["WinCraft: a b"]);
    assert!(back.gone.is_empty());
    // Gone for 30 days: dropped everywhere.
    let dropped = arrange(&later, &only_b, NOW + 30 * DAY_MS);
    assert_eq!(names(&dropped), ["WinCraft: b"]);
    assert!(dropped.gone.is_empty() && dropped.pinned.is_empty() && dropped.hidden.is_empty());
}

#[test]
fn an_empty_group_shows_always_and_one_whose_chats_do_not_show_only_with_all() {
    let chats = vec![chat("a", Some(WC), 1)];
    let mut saved = grouped(&chats);
    saved.groups[0].chats.clear();
    let mut view = View {
        saved: arrange(&saved, &chats, NOW),
        ..View::default()
    };
    let shown = |view: &View| shape(&lines(&chats, &Archived::new(), view, NOW));
    assert_eq!(shown(&view)[0], "G WinCraft 0");
    view.only_open = true;
    assert_eq!(shown(&view), ["G WinCraft 0", "+ 1"]);
    view.saved.groups[0].chats.push("a".into());
    assert_eq!(shown(&view), ["+ 1"]);
}

#[test]
fn an_old_pin_no_longer_moves_a_chat_to_the_top() {
    // Pinned chats became favorites; what is left in `pinned` is a
    // server chat's, so it never reorders a group.
    let chats = vec![
        chat("a", Some(WC), 1),
        chat("b", Some(WC), 2),
        chat("c", Some(WC), 3),
    ];
    let mut saved = grouped(&chats);
    saved.pinned.insert("c".into());
    let saved = arrange(&saved, &chats, NOW);
    assert_eq!(names(&saved), ["WinCraft: a b c"]);
    let lines = lines(
        &chats,
        &Archived::new(),
        &View {
            saved,
            ..View::default()
        },
        NOW,
    );
    assert!(!chat_line(&lines, "c").favorite);
}

#[test]
fn a_hidden_chat_and_its_forks_leave_the_list_for_the_hidden_line() {
    let chats = vec![
        chat("a", Some(WC), 1),
        fork("af", "a", 2),
        chat("b", Some(WC), 3),
    ];
    let hidden = BTreeSet::from(["a".to_string()]);
    let gone: Vec<usize> = {
        let mut set: Vec<usize> = hidden_chats(&chats, &hidden).into_iter().collect();
        set.sort();
        set
    };
    assert_eq!(gone, [0, 1]);
    assert_eq!(hidden_roots(&chats, &hidden), ["a"]);
    let mut view = View {
        saved: Saved {
            hidden,
            ..Saved::default()
        },
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G All chats 1", "C b 0", "H 1"]);
    view.hidden_open = true;
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(shape(&got), ["G All chats 1", "C b 0", "H 1", "C a 0"]);
    assert!(chat_line(&got, "a").hidden);
    // A hidden chat that is no longer there does not count.
    assert!(hidden_roots(&chats[2..], &BTreeSet::from(["a".to_string()])).is_empty());
}

#[test]
fn groups_show_in_the_saved_order_with_their_colour() {
    let chats = vec![
        chat("a", Some(WC), 1),
        chat("b", Some(WC), 2),
        chat("n", Some(NEWS), 3),
    ];
    let mut saved = grouped(&chats);
    saved.groups.reverse();
    saved.groups[0].colour = Some(Colour::Red);
    let view = View {
        saved,
        ..View::default()
    };
    let got = lines(&chats, &Archived::new(), &view, NOW);
    assert_eq!(
        shape(&got),
        ["G WinCraft 2", "C a 0", "C b 0", "G NewsHQ 1", "C n 0"]
    );
    let Line::Group(group) = &got[0] else {
        panic!("a group");
    };
    assert_eq!(group.colour, Some(Colour::Red));
}
