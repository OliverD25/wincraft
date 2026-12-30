//! The sub-sessions: the rule, the user's choice, their thin lines, the
//! families for the list at the right, and the short names.

use std::collections::HashSet;
use std::sync::Arc;

use super::*;
use crate::chats::ChatRecord;
use crate::list::keep;
use crate::list::order::{times, Times};
use crate::list::outside::Attic;
use crate::list::subs::{
    automatic, block_of, choice, choose, rows, short_name, under, wants_line, Block, Choice, Eye,
};

fn with(mark: Mark, chat: Chat) -> Chat {
    Chat { mark, ..chat }
}

/// A main chat with two quiet sub-sessions, one that works, and one started
/// by a sub-session that asks.
fn family() -> Vec<Chat> {
    vec![
        chat("shop", None, 1),
        fork("texts", "shop", 40),
        with(Mark::Working, fork("feed", "shop", 30)),
        fork("design", "shop", 20),
        with(Mark::AsksYou, fork("icons", "design", 50)),
    ]
}

fn shown(chats: &[Chat], view: &View) -> Vec<String> {
    shape(&lines(chats, &Archived::new(), view, NOW))
}

fn of(saved: Saved) -> View {
    View {
        saved,
        ..View::default()
    }
}

fn block(chats: &[Chat], view: &View, id: &str) -> Block {
    let built = build(chats, &Archived::new(), view, NOW);
    block_of(&built.blocks, id).cloned().unwrap_or_default()
}

#[test]
fn the_rule_lists_one_that_works_asks_needs_approval_or_has_a_new_reply() {
    let works = [
        Mark::Working,
        Mark::WaitsOnServer,
        Mark::ServerJob(true),
        Mark::Background,
        Mark::AsksYou,
        Mark::NeedsApproval,
        Mark::DoneNotSeen,
    ];
    for mark in works {
        assert!(automatic(mark, false), "{mark:?}");
    }
    for mark in [
        Mark::Idle(Age::Fresh),
        Mark::Idle(Age::Cold),
        Mark::Stopped,
        Mark::Failed,
        Mark::Unknown,
    ] {
        assert!(!automatic(mark, false), "{mark:?}");
        assert!(automatic(mark, true), "{mark:?} with a reply nobody saw");
    }
}

#[test]
fn the_listed_ones_stand_as_thin_lines_under_their_main_chat() {
    let got = shown(&family(), &View::default());
    assert_eq!(
        got,
        ["G All chats 1", "C shop 0", "C feed 1", "C icons 1"],
        "one of a sub-session too, and no message is newer than another"
    );
    let all = lines(&family(), &Archived::new(), &View::default(), NOW);
    assert_eq!(chat_line(&all, "shop").subs.count, 4);
    let feed = chat_line(&all, "feed");
    assert_eq!(feed.subs.short.as_deref(), Some("Feed"), "Chat feed");
    assert_eq!((feed.subs.count, feed.subs.eye), (0, None));
}

#[test]
fn a_new_message_puts_a_sub_session_on_top_once_the_rows_may_move() {
    let mut saved = Saved::default();
    let order = |saved: &Saved, times: &Arc<Times>| {
        let view = View {
            times: Some(Arc::clone(times)),
            ..of(saved.clone())
        };
        let thin = shown(&family(), &view)[2..].to_vec();
        (thin, block(&family(), &view, "shop").rows)
    };
    let before = Arc::new(times(&family(), &saved));
    let (thin, rows) = order(&saved, &before);
    assert_eq!(thin, ["C feed 1", "C icons 1"]);
    assert_eq!(rows, ["design", "feed", "texts", "icons"]);
    saved.messages.insert("icons".into(), NOW);
    assert_eq!(order(&saved, &before), (thin, rows), "they rest");
    let (thin, rows) = order(&saved, &Arc::new(times(&family(), &saved)));
    assert_eq!(thin, ["C icons 1", "C feed 1"]);
    assert_eq!(rows, ["icons", "design", "feed", "texts"], "both alike");
}

#[test]
fn the_choice_of_the_user_is_stronger_than_the_rule_until_it_is_taken_back() {
    let mut saved = Saved::default();
    choose(&mut saved, "texts", Choice::Show);
    choose(&mut saved, "feed", Choice::Hide);
    let listed = |saved: &Saved| shown(&family(), &of(saved.clone()))[2..].to_vec();
    assert_eq!(listed(&saved), ["C texts 1", "C icons 1"]);
    for wanted in Choice::ALL {
        choose(&mut saved, "icons", wanted);
        assert_eq!(choice(&saved, "icons"), wanted, "each ends the one before");
        assert_eq!(Choice::of_word(wanted.word()), Some(wanted));
    }
    let text = text(&saved).expect("written");
    let read: Saved = serde_json::from_str(&text).expect("read");
    assert_eq!(listed(&read), ["C texts 1", "C icons 1"], "after a restart");
    choose(&mut saved, "texts", Choice::Auto);
    choose(&mut saved, "feed", Choice::Auto);
    assert_eq!(listed(&saved), ["C feed 1", "C icons 1"], "the rule again");
}

#[test]
fn always_keep_shows_it_and_only_automatic_ends_the_keeping() {
    let mut saved = Saved::default();
    choose(&mut saved, "texts", Choice::Hide);
    keep::set(&mut saved, "texts", "Chat texts", true);
    assert_eq!(choice(&saved, "texts"), Choice::Show);
    choose(&mut saved, "texts", Choice::Auto);
    assert_eq!(choice(&saved, "texts"), Choice::Auto);
    assert!(saved.kept.is_empty());
}

#[test]
fn hiding_a_kept_one_wins_and_showing_it_again_has_the_mark() {
    let mut saved = Saved::default();
    keep::set(&mut saved, "design", "Shop design", true);
    choose(&mut saved, "design", Choice::Hide);
    assert_eq!(choice(&saved, "design"), Choice::Hide);
    assert!(!shown(&family(), &of(saved.clone())).contains(&"C design 1".to_string()));
    choose(&mut saved, "design", Choice::Show);
    assert!(saved.shown_subs.is_empty(), "one mark, so one key ends it");
    assert_eq!(
        saved.kept.get("design").map(String::as_str),
        Some("Shop design")
    );
}

#[test]
fn a_kept_one_below_an_old_hidden_one_keeps_its_mark() {
    let old = r#"{"version":1,"hidden":["design"],"kept":{"icons":"Shop icons"}}"#;
    let saved: Saved = serde_json::from_str(old).expect("an old file loads");
    let now = arrange(&saved, &family(), NOW);
    assert_eq!(choice(&now, "icons"), Choice::Hide);
    assert!(now.kept.contains_key("icons"));
}

#[test]
fn what_the_user_hid_before_stays_hidden() {
    // "Not needed", and "Hide this chat" on a sub-session and those below it.
    let old = r#"{"version":1,"not_needed":["feed"],"hidden":["design","shed"]}"#;
    let saved: Saved = serde_json::from_str(old).expect("an old file loads");
    let mut chats = family();
    chats.push(chat("shed", None, 2));
    assert_eq!(
        shown(&chats, &of(saved.clone())),
        ["G All chats 1", "C shop 0", "H 1"]
    );
    let now = arrange(&saved, &chats, NOW);
    assert_eq!(now.hidden, BTreeSet::from(["shed".to_string()]), "a chat");
    for id in ["feed", "design", "icons"] {
        assert_eq!(choice(&now, id), Choice::Hide, "{id}");
    }
    let block = block(&chats, &of(now), "shop");
    assert_eq!(block.rows.len(), 4, "each can be shown again at the right");
}

#[test]
fn a_line_stays_for_a_moment_but_not_one_the_user_hides() {
    let held = |saved: Saved| View {
        held: Arc::new(["design".to_string()].into()),
        ..of(saved)
    };
    let mut saved = Saved::default();
    assert!(shown(&family(), &held(saved.clone())).contains(&"C design 1".to_string()));
    choose(&mut saved, "design", Choice::Hide);
    assert!(!shown(&family(), &held(saved)).contains(&"C design 1".to_string()));
}

#[test]
fn a_block_has_every_sub_session_of_its_chat_and_none_of_another() {
    let mut chats = family();
    chats.push(chat("law", None, 5));
    chats.push(fork("codes", "law", 6));
    let view = View::default();
    let shop = block(&chats, &view, "shop");
    assert_eq!(shop.rows, ["design", "feed", "texts", "icons"]);
    assert!(shop.more.is_empty() && shop.name == "Chat shop");
    for id in ["design", "icons"] {
        assert_eq!(block(&chats, &view, id), shop, "of its main chat");
    }
    assert_eq!(block(&chats, &view, "law").rows, ["codes"]);
    assert_eq!(block(&chats[..1], &view, "shop"), Block::default());
}

#[test]
fn those_not_in_fleet_come_last_the_newest_first() {
    let mut chats = family();
    chats[3].window = Some(7.into());
    let texts = Chat {
        since: Some(NOW - 9 * DAY_MS),
        ..fork("old", "shop", 60)
    };
    chats.push(texts);
    let mut view = View {
        only_open: true,
        ..View::default()
    };
    let got = block(&chats, &view, "shop");
    assert_eq!(got.rows, ["design", "feed", "icons"]);
    assert_eq!(got.more, ["texts", "old"]);
    // One the user chose something for stays among the rows.
    choose(&mut view.saved, "old", Choice::Hide);
    let got = block(&chats, &view, "shop");
    assert_eq!(got.rows, ["design", "feed", "icons", "old"]);
    assert_eq!(got.more, ["texts"]);
}

#[test]
fn a_family_whose_main_chat_is_archived_or_gone_stays_together() {
    let record = ChatRecord {
        id: "gone".into(),
        title: "Old shop".into(),
        archived: true,
        ..ChatRecord::default()
    };
    let view = View {
        attic: Arc::new(Attic::from([("gone".to_string(), record)])),
        ..View::default()
    };
    let chats = vec![fork("one", "gone", 1), fork("two", "gone", 2)];
    let got = block(&chats, &view, "one");
    assert_eq!((got.main.as_str(), got.name.as_str()), ("gone", "Old shop"));
    assert_eq!(got.rows, ["one", "two"]);
    assert_eq!(shown(&chats, &view).len(), 2, "its row, with no thin line");
    // With all of them hidden the row of the missing chat goes too.
    let mut view = view;
    choose(&mut view.saved, "one", Choice::Hide);
    assert_eq!(shown(&chats, &view).len(), 2);
    choose(&mut view.saved, "two", Choice::Hide);
    assert!(shown(&chats, &view).is_empty());
}

#[test]
fn a_loop_of_parents_ends_and_shows_each_once() {
    let mut chats = vec![fork("a", "b", 2), fork("b", "a", 3), fork("c", "c", 4)];
    chats.iter_mut().for_each(|chat| chat.mark = Mark::Working);
    assert_eq!(
        shown(&chats, &View::default()),
        ["G All chats 2", "C a 0", "C b 1", "C c 0"]
    );
}

#[test]
fn the_rows_at_the_right_say_who_is_listed_and_whose_choice_it_is() {
    let chats = family();
    let mut saved = Saved::default();
    choose(&mut saved, "design", Choice::Show);
    let block = block(&chats, &of(saved.clone()), "shop");
    let listed = HashSet::from(["design", "feed"]);
    let rows = rows(&block.rows, &block, &chats, &saved, &listed);
    let eyes: Vec<Eye> = rows.iter().filter_map(|row| row.subs.eye).collect();
    let eye = |open, own| Eye { open, own };
    assert_eq!(
        eyes,
        [
            eye(true, true),
            eye(true, false),
            eye(false, false),
            eye(false, false)
        ]
    );
    assert!(rows.iter().all(|row| row.is_sub() && row.depth == 0));
    assert!(!wants_line(&chats[1], &saved));
}

#[test]
fn a_short_name_leaves_out_the_name_of_the_main_chat() {
    let main = "Photo tagger: roadmap and stage 1";
    for (sub, wanted) in [
        ("Photo tagger Lab", "Lab"),
        ("Photo tagger: Tasks&Design", "Tasks&Design"),
        ("Photo Tagger \u{2014} night run (fork)", "Night run"),
        ("Lab (Photo tagger)", "Lab"),
        ("Try a new search", "Try a new search"),
        ("The map and the photo", "The map and the photo"),
        ("Photo tagger (fork)", "Photo tagger (fork)"),
        (
            "Photo tagger: roadmap and stage 1",
            "Photo tagger: roadmap and stage 1",
        ),
        (
            "Fork of Photo tagger: roadmap and stage 1",
            "Fork of Photo tagger: roadmap and stage 1",
        ),
        ("\u{2014}", "\u{2014}"),
        ("", ""),
    ] {
        assert_eq!(short_name(main, sub), wanted, "{sub}");
    }
    assert_eq!(short_name("", "Lab (fork)"), "Lab");
    assert_eq!(
        short_name("Number theory", "Search by number"),
        "Search by number",
        "one word of it alone belongs to the name"
    );
    assert_eq!(
        short_name("\u{130}ki", "\u{130}ki (fork)"),
        "\u{130}ki (fork)"
    );
    assert_eq!(short_name("\u{130}ki", "\u{130}ki lab (FORK)"), "Lab");
}

#[test]
fn after_the_main_chat_a_name_starts_with_a_capital() {
    assert_eq!(
        under("Garden shop", "Garden shop the design"),
        " \u{203a} The design"
    );
    assert_eq!(under("Garden shop", "Cart page"), " \u{203a} Cart page");
    assert_eq!(short_name("Garden shop", "iPhone photos"), "iPhone photos");
}
