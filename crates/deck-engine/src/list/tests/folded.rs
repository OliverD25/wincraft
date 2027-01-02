//! The sub-sessions the user folded: their lines are gone from the list and
//! from nothing else, and the chat's row knows what goes on in them.

use super::*;
use crate::list::favorites::GROUP_ID;
use crate::list::folded::{fold, FoldedSub, Folds, Inside};
use crate::list::subs::hide;
use crate::view::find::{filter_where, unfolded};
use crate::view::waits;

const LIST: Folds = Folds {
    list: true,
    right: false,
};

/// Two chats with sub-sessions: in the shop one asks, one needs approval, one
/// has a reply nobody saw and one works.
fn chats() -> Vec<Chat> {
    let sub = |id: &str, parent: &str, mark: Mark| Chat {
        mark,
        ..fork(id, parent, 2)
    };
    vec![
        chat("shop", None, 1),
        sub("ask", "shop", Mark::AsksYou),
        sub("approve", "shop", Mark::NeedsApproval),
        Chat {
            news: true,
            ..sub("reply", "shop", Mark::Idle(Age::Fresh))
        },
        sub("work", "ask", Mark::Working),
        chat("law", None, 1),
        sub("codes", "law", Mark::DoneNotSeen),
    ]
}

fn folding(ids: &[&str]) -> Saved {
    let mut saved = Saved::default();
    ids.iter().for_each(|id| LIST.save(&mut saved, id));
    saved
}

fn shown(chats: &[Chat], saved: Saved) -> Vec<Line> {
    lines(chats, &Archived::new(), &view_of(false, saved), NOW)
}

fn subs_of(lines: &[Line]) -> usize {
    let is_sub = |line: &&Line| matches!(line, Line::Chat(row) if row.depth > 0);
    lines.iter().filter(is_sub).count()
}

#[test]
fn a_folded_chat_stands_alone_and_knows_what_goes_on_inside() {
    let mut saved = folding(&["shop"]);
    for id in ["approve", "work"] {
        hide(&mut saved, id);
    }
    let got = shown(&chats(), saved);
    assert!(!got.iter().any(|line| matches!(line, Line::HiddenSubs(_))));
    assert_eq!(subs_of(&got), 1, "the other chat is open");
    let shop = &chat_line(&got, "shop").subs;
    assert_eq!((shop.count, shop.hidden), (4, 2));
    let inside = Inside {
        approvals: 1,
        asks: 1,
        new: 1,
    };
    assert_eq!(shop.inside, inside, "a hidden one counts too");
    let ids: Vec<&str> = (shop.folded.iter().flatten())
        .map(|sub| sub.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert!(ids.contains(&"ask") && ids.contains(&"reply"), "{ids:?}");
    let law = &chat_line(&got, "law").subs;
    assert_eq!((law.folded.as_ref(), law.inside.new), (None, 1));
    assert!(!law.inside.waits() && shop.inside.waits());
}

#[test]
fn one_that_asks_is_not_counted_as_new_too() {
    let asks = Chat {
        mark: Mark::AsksYou,
        news: true,
        ..chat("a", None, 1)
    };
    let inside = Inside::of([&asks].into_iter());
    assert_eq!((inside.asks, inside.new), (1, 0));
}

/// The order, the groups and their counts are those of the open list, in
/// Favorites too.
#[test]
fn nothing_but_the_lines_of_its_sub_sessions_goes() {
    let without = |lines: Vec<Line>| -> Vec<String> {
        let kept = lines
            .into_iter()
            .filter(|line| !matches!(line, Line::Chat(row) if row.depth > 0));
        shape(&kept.collect::<Vec<_>>())
    };
    let group = Group {
        id: "g1".into(),
        name: "Mine".into(),
        keep: true,
        chats: vec!["shop".into()],
        ..Group::default()
    };
    for favorites in [vec![], vec!["shop".to_string()]] {
        let of = |folded: &[&str]| {
            let view = View {
                favorites: favorites.clone(),
                ..view_of(
                    false,
                    Saved {
                        groups: vec![group.clone()],
                        ..folding(folded)
                    },
                )
            };
            lines(&chats(), &Archived::new(), &view, NOW)
        };
        let (open, folded) = (of(&[]), of(&["shop", "law"]));
        assert_eq!((subs_of(&open), subs_of(&folded)), (5, 0));
        assert_eq!(without(open), without(folded.clone()));
        let in_favorites = matches!(&folded[0], Line::Group(g) if g.key == GROUP_ID);
        assert_eq!(in_favorites, !favorites.is_empty());
    }
}

#[test]
fn a_stand_in_folds_too_and_keeps_its_fold() {
    let chats = vec![fork("one", "gone", 1), fork("two", "gone", 2)];
    let got = shown(&chats, folding(&["gone"]));
    assert_eq!(subs_of(&got), 0);
    let row = got.iter().find_map(|line| match line {
        Line::Chat(row) if row.stand_in => Some(row),
        _ => None,
    });
    let row = row.expect("the stand-in");
    assert_eq!(row.subs.folded.as_ref().map(Vec::len), Some(2));
    let late = NOW + KEEP_GONE_MS;
    let kept = arrange(&arrange(&folding(&["gone"]), &chats, NOW), &chats, late);
    assert_eq!(Folds::of(&kept, "gone"), LIST);
}

/// The Inbox, its counts and the search come from the chats with nothing
/// folded.
#[test]
fn the_inbox_and_the_search_do_not_know_of_a_fold() {
    let of = |saved: Saved| waits::build(&chats(), &Archived::new(), &view_of(false, saved), NOW);
    let (open, folded) = (of(Saved::default()), of(folding(&["shop", "law"])));
    assert_eq!(shape(&open.lines), shape(&folded.lines));
    assert_eq!(shape(&open.open), shape(&folded.open));
    let saved = folding(&["shop"]);
    let all = shown(&chats(), unfolded(&saved));
    let one = filter_where(&all, &|_, row| row.chat.id == "ask", &saved, None);
    assert_eq!(shape(&one.lines)[1..], ["C ask 0"]);
    // The list of one agent folds again what it filtered.
    let all = filter_where(&all, &|_, _| true, &saved, None).lines;
    assert_eq!(subs_of(&all), 5);
    assert_eq!(subs_of(&fold(all, &saved)), 1);
}

#[test]
fn each_side_is_saved_on_its_own_and_an_old_file_opens_everything() {
    let mut saved = Saved::default();
    let none = text(&saved).expect("a file");
    assert!(!none.contains("folded_subs"), "{none}");
    LIST.save(&mut saved, "shop");
    let right = Folds {
        list: false,
        right: true,
    };
    right.save(&mut saved, "law");
    let read: Saved = serde_json::from_str(&text(&saved).expect("a file")).expect("read");
    assert_eq!(Folds::of(&read, "shop"), LIST);
    assert_eq!(Folds::of(&read, "law"), right);
    Folds::default().save(&mut saved, "shop");
    assert_eq!(Folds::of(&saved, "shop"), Folds::default());
    // The fields of older versions, two of them with names much like ours.
    let old = r#"{"version": 1, "outside_open": ["shop"], "subs_folded": true,
        "folded_chats": ["shop"], "not_needed": ["work"]}"#;
    let old: Saved = serde_json::from_str(old).expect("an old file");
    assert_eq!(Folds::of(&old, "shop"), Folds::default());
    assert_eq!(subs_of(&shown(&chats(), old)), 4, "but the hidden one");
}

#[test]
fn the_fold_of_a_chat_that_is_gone_for_thirty_days_is_dropped() {
    let both = Folds {
        list: true,
        right: true,
    };
    let mut saved = Saved::default();
    both.save(&mut saved, "shop");
    let others = [chat("law", None, 1)];
    let gone = arrange(&saved, &others, NOW);
    assert_eq!(Folds::of(&gone, "shop"), both);
    let back = arrange(&gone, &chats(), NOW + KEEP_GONE_MS);
    assert_eq!(Folds::of(&back, "shop"), both, "it came back");
    let late = arrange(&gone, &others, NOW + KEEP_GONE_MS);
    assert_eq!(Folds::of(&late, "shop"), Folds::default());
}

#[test]
fn what_is_folded_has_its_mark_and_its_time() {
    let got = shown(&chats(), folding(&["law"]));
    let folded = chat_line(&got, "law").subs.folded.clone();
    let codes = FoldedSub {
        id: "codes".into(),
        mark: Mark::DoneNotSeen,
        since: Some(NOW - MIN),
    };
    assert_eq!(folded, Some(vec![codes]));
}
