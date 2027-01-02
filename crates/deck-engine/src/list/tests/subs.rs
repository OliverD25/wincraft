//! The sub-sessions: the user's choice, their thin lines, what brings a main
//! chat in, the families for the list at the right, and the short names.

use std::sync::Arc;

use super::*;
use crate::chats::ChatRecord;
use crate::list::keep;
use crate::list::order::{times, Times};
use crate::list::outside::Attic;
use crate::list::subs::{
    automatic, block_of, choice, hide, rows, short_name, under, Block, Choice, Eye, Marks,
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

/// What the user picks for one whose main chat has a row.
fn choose(saved: &mut Saved, id: &str, wanted: Choice) {
    Marks::of(saved, id).chosen(wanted, true).save(saved, id);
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
fn something_goes_on_in_one_that_works_asks_needs_approval_or_has_a_new_reply() {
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
        [
            "G All chats 1",
            "C shop 0",
            "C design 1",
            "C feed 1",
            "C texts 1",
            "C icons 1"
        ],
        "quiet ones and one of a sub-session too"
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
    assert_eq!(thin, ["C design 1", "C feed 1", "C texts 1", "C icons 1"]);
    assert_eq!(rows, ["design", "feed", "texts", "icons"]);
    saved.messages.insert("icons".into(), NOW);
    assert_eq!(order(&saved, &before), (thin, rows), "they rest");
    let (thin, rows) = order(&saved, &Arc::new(times(&family(), &saved)));
    assert_eq!(thin, ["C icons 1", "C design 1", "C feed 1", "C texts 1"]);
    assert_eq!(rows, ["icons", "design", "feed", "texts"], "both alike");
}

#[test]
fn only_the_user_hides_one_and_the_line_says_how_many() {
    let mut saved = Saved::default();
    hide(&mut saved, "texts");
    hide(&mut saved, "feed");
    let listed = |saved: &Saved| shown(&family(), &of(saved.clone()))[2..].to_vec();
    let two = ["C design 1", "C icons 1", "> shop 2"];
    assert_eq!(listed(&saved), two, "also one that works");
    let text = text(&saved).expect("written");
    let read: Saved = serde_json::from_str(&text).expect("read");
    assert_eq!(listed(&read), two, "after a restart");
    choose(&mut saved, "texts", Choice::Show);
    assert_eq!(
        listed(&saved),
        ["C design 1", "C texts 1", "C icons 1", "> shop 1"]
    );
    choose(&mut saved, "feed", Choice::Show);
    assert_eq!(saved, Saved::default(), "nothing of it is left");
    assert_eq!(listed(&saved).len(), 4);
}

#[test]
fn the_words_of_the_command_and_the_old_one() {
    for wanted in Choice::ALL {
        assert_eq!(Choice::of_word(wanted.word()), Some(wanted));
    }
    assert_eq!(Choice::of_word("auto"), Some(Choice::Show));
    assert_eq!(Choice::of_word("never"), None);
}

#[test]
fn the_keep_mark_stays_while_one_is_hidden() {
    let mut saved = Saved::default();
    hide(&mut saved, "design");
    keep::set(&mut saved, "design", "Shop design", true);
    assert_eq!(
        choice(&saved, "design"),
        Choice::Show,
        "Always keep shows it"
    );
    hide(&mut saved, "design");
    assert!(!shown(&family(), &of(saved.clone())).contains(&"C design 1".to_string()));
    choose(&mut saved, "design", Choice::Show);
    assert!(saved.shown_subs.is_empty());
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
        ["G All chats 1", "C shop 0", "C texts 1", "> shop 3", "H 1"]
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
fn a_block_has_every_sub_session_of_its_chat_and_none_of_another() {
    let mut chats = family();
    chats.push(chat("law", None, 5));
    chats.push(fork("codes", "law", 6));
    let view = View::default();
    let shop = block(&chats, &view, "shop");
    assert_eq!(shop.rows, ["design", "feed", "texts", "icons"]);
    assert!(shop.listed && shop.name == "Chat shop");
    for id in ["design", "icons"] {
        assert_eq!(block(&chats, &view, id), shop, "of its main chat");
    }
    assert_eq!(block(&chats, &view, "law").rows, ["codes"]);
    assert_eq!(block(&chats[..1], &view, "shop"), Block::default());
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
    let lines = shown(&chats, &view);
    assert_eq!(lines[2..], ["C one 1", "C two 1"]);
    // With all of them hidden its row stays, for the way back is under it.
    let mut view = view;
    hide(&mut view.saved, "one");
    hide(&mut view.saved, "two");
    let hidden = shown(&chats, &view);
    assert_eq!(hidden[..2], lines[..2]);
    assert_eq!(hidden[2..], ["> gone 2"]);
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
fn the_rows_at_the_right_say_who_is_listed_and_who_is_hidden() {
    let chats = family();
    let mut saved = Saved::default();
    hide(&mut saved, "design");
    let eyes = |block: &Block| -> Vec<Eye> {
        let rows = rows(&block.rows, block, &chats, &saved);
        assert!(rows.iter().all(|row| row.is_sub() && row.depth == 0));
        rows.iter().filter_map(|row| row.subs.eye).collect()
    };
    let eye = |open, hidden| Eye { open, hidden };
    let mut block = block(&chats, &of(saved.clone()), "shop");
    let shown = eye(true, false);
    assert_eq!(eyes(&block), [eye(false, true), shown, shown, shown]);
    block.listed = false;
    let none = eye(false, false);
    assert_eq!(eyes(&block), [eye(false, true), none, none, none]);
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
