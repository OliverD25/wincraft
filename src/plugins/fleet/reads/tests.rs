//! What agents read, from the window's own state.

use std::time::Instant;

use deck_engine::agent::tokens::{ChatUse, Progress, Snapshot, Span, Tokens};
use deck_engine::chats::ChatId;
use deck_engine::list::folded::Folds;
use deck_engine::view::news::collect::{Item, News};
use serde_json::{json, Value};

use super::super::model::{Chat, Mark};
use super::super::servers;
use super::super::tests::deck::{sample, Deck};
use super::super::Settings;
use super::{answer, cut, fit, Read};
use crate::core::agent_door::MAX_BYTES;

/// The time the deck of the tests is drawn at.
const NOW: u64 = 100 * 24 * 60 * 60 * 1000;

fn deck(chats: Vec<Chat>) -> Deck {
    let mut deck = Deck::new(chats, Settings::default());
    deck.state.built = Some(Instant::now());
    deck
}

fn read(deck: &Deck, read: Read) -> Value {
    answer(&deck.state, &read, NOW).unwrap()
}

fn ids(rows: &Value) -> Vec<&str> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| row["id"].as_str().unwrap()).collect()
}

fn used(session: &str, output: u64, weight: f64) -> ChatUse {
    ChatUse {
        session: session.into(),
        folder: "E--a--Alpha".into(),
        tokens: Tokens {
            output,
            ..Tokens::default()
        },
        weight,
        ..ChatUse::default()
    }
}

#[test]
fn before_the_first_read_it_says_so() {
    let deck = Deck::new(sample(), Settings::default());
    let (message, _) = answer(&deck.state, &Read::Waits, NOW).unwrap_err();
    assert!(message.contains("not read"), "{message}");
}

#[test]
fn the_chats_come_in_the_order_of_the_list_with_the_hidden_ones_last() {
    let mut deck = deck(sample());
    deck.state.saved.hidden.insert("h".into());
    deck.state.saved.kept.insert("b1".into(), String::new());
    deck.state.favorites.list = vec!["a2".into()];
    let folds = Folds {
        list: true,
        right: false,
    };
    folds.save(&mut deck.state.saved, "a1");
    deck.build();
    let data = read(&deck, Read::Chats(None));
    let listed = ids(&data["chats"]);
    assert_eq!(listed.len(), sample().len(), "each once: {listed:?}");
    assert_eq!((listed[0], *listed.last().unwrap()), ("a2", "h"));
    assert_eq!((&data["all"], &data["more"]), (&json!(8), &json!(0)));

    let row = |id: &str| {
        let rows = data["chats"].as_array().unwrap();
        rows.iter().find(|row| row["id"] == id).unwrap()
    };
    let asks = row("a2");
    assert_eq!(asks["status"], "asks you");
    assert_eq!(asks["project"], "Alpha");
    assert_eq!(asks["group"], "Alpha", "a favorite keeps its own group");
    assert_eq!(
        (&asks["favorite"], &asks["waits"]),
        (&json!(true), &json!(true))
    );
    let works = row("b1");
    assert_eq!(
        (&works["open_window"], &works["kept"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(row("f")["forked_from"], "a1");
    let folded = json!({"in_list": true, "at_right": false});
    assert_eq!(row("a1")["subs_folded"], folded);
    assert!(works["subs_folded"].is_null(), "it has no sub-sessions");
    assert!(row("old").get("cold").is_none(), "there are no cold chats");
    assert!(row("n")["group"].is_null(), "in All chats, so in no group");
    assert_eq!(
        (&row("h")["hidden"], &row("h")["in_list"]),
        (&json!(true), &json!(false))
    );
    assert!(works["tokens_today"].is_null(), "nothing is counted yet");
}

#[test]
fn a_chat_of_codex_has_the_same_fields() {
    let mut chats = sample();
    chats[1].id = ChatId::new("codex", "c1");
    let deck = deck(chats);
    let data = read(&deck, Read::Chats(None));
    let keys = |row: &Value| -> Vec<String> { row.as_object().unwrap().keys().cloned().collect() };
    let rows = data["chats"].as_array().unwrap();
    assert!(rows
        .iter()
        .any(|row| row["id"] != "a1" && row["name"] == "Chat a1"));
    assert!(rows.iter().all(|row| keys(row) == keys(&rows[0])));
}

#[test]
fn a_limit_and_a_very_long_list_say_how_many_are_left_out() {
    let deck = deck(sample());
    let data = read(&deck, Read::Chats(Some(3)));
    assert_eq!(ids(&data["chats"]).len(), 3);
    assert_eq!((&data["all"], &data["more"]), (&json!(8), &json!(5)));

    let one = &sample()[1];
    let many = (0..5_000).map(|at| Chat {
        id: format!("local_{at}").as_str().into(),
        title: "A name of a usual length".into(),
        ..one.clone()
    });
    let mut many: Vec<Value> = many
        .map(|chat| super::chats::row(&deck.state, &chat, None, NOW))
        .collect();
    let (rows, more) = fit(many.clone(), None, super::MOST_BYTES);
    assert!(more > 0 && rows.len() > 1_000, "{} rows", rows.len());
    assert!(json!(rows).to_string().len() < MAX_BYTES);
    many.truncate(200);
    assert_eq!(fit(many, None, super::MOST_BYTES).1, 0, "200 chats fit");
}

#[test]
fn one_chat_says_what_its_page_says() {
    let mut deck = deck(sample());
    let data = read(&deck, Read::Chat("chat B1".into()));
    assert_eq!(data["id"], "b1");
    assert_eq!(data["text"], "Reading the files, then the tests.");
    assert_eq!(data["jobs"], 2);
    assert!(data["session"].is_null() && data["session_hint"].is_string());
    let nobody = answer(&deck.state, &Read::Chat("nobody".into()), NOW).unwrap_err();
    assert!(nobody.1.contains("chats list"), "{}", nobody.1);

    let away = Chat {
        id: "s1".into(),
        title: "Away".into(),
        ..sample()[1].clone()
    };
    deck.state.servers = servers::Deck::answered("home9", vec![away]);
    let data = read(&deck, Read::Chat("away".into()));
    assert_eq!(
        (&data["id"], &data["server"]),
        (&json!("s1"), &json!("home9"))
    );
}

#[test]
fn what_waits_names_its_kind_and_only_the_words_of_the_row() {
    let mut chats = sample();
    chats[1].mark = Mark::NeedsApproval;
    chats[1].text = Some("Run it?\nThe second line".into());
    chats[7].mark = Mark::DoneNotSeen;
    let deck = deck(chats);
    let data = read(&deck, Read::Waits);
    let rows = data["waits"].as_array().unwrap();
    let kinds: Vec<&str> = rows
        .iter()
        .map(|row| row["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["approval", "question", "reply"]);
    assert_eq!(rows[0]["text"], "Run it? The second line");
    assert_eq!((&data["count"], &rows[1]["id"]), (&json!(3), &json!("a2")));
}

#[test]
fn the_tokens_go_to_their_chats_and_a_first_count_says_how_far_it_is() {
    let mut deck = deck(sample());
    assert!(answer(&deck.state, &Read::Usage, NOW).is_err());
    let week = Span {
        chats: vec![used("s-a1", 900, 3.0), used("s-none", 100, 1.0)],
        weight: 4.0,
        ..Span::default()
    };
    deck.state.stats.chat_of.insert("s-a1".into(), "a1".into());
    deck.state.stats.set_latest(Snapshot {
        week,
        ..Snapshot::default()
    });
    let data = read(&deck, Read::Usage);
    let top = data["last_7_days"]["top_chats"].as_array().unwrap();
    assert_eq!(
        (&top[0]["chat"], &top[0]["share"]),
        (&json!("a1"), &json!("75%"))
    );
    assert_eq!(top[0]["tokens"]["output"], 900);
    assert_eq!(top[1]["name"], "Alpha (not listed)");
    let chat = read(&deck, Read::Chat("a1".into()));
    assert_eq!(
        (&chat["tokens_7_days"], &chat["tokens_today"]),
        (&json!(900), &json!(0))
    );

    deck.state.stats.set_latest(Snapshot {
        counting: Some(Progress { done: 2, total: 9 }),
        ..Snapshot::default()
    });
    let data = read(&deck, Read::Usage);
    assert_eq!(data["counting"], json!({"files_done": 2, "files": 9}));
    assert!(data["today"].is_null());
}

#[test]
fn the_news_give_the_first_words_of_each_reply() {
    let mut deck = deck(sample());
    let item = |at: u64| Item {
        key: format!("a1@{at}"),
        chat: "a1".into(),
        title: "Chat a1".into(),
        project: Some("Alpha".into()),
        server: None,
        folder: None,
        window: None,
        at,
        text: "word ".repeat(900),
        unseen: true,
        mark: None,
        status: Mark::DoneNotSeen,
    };
    deck.state.news.take(News {
        recent: vec![item(NOW - 60_000), item(NOW - 120_000)],
        ..News::default()
    });
    let data = read(&deck, Read::News(Some(1)));
    let row = &data["news"][0];
    assert_eq!(
        (&row["part"], &row["ago"]),
        (&json!("last-24-hours"), &json!("1 min"))
    );
    assert_eq!(
        row["text"].as_str().unwrap().chars().count(),
        super::LINE + 1
    );
    assert_eq!((&data["unseen"], &data["more"]), (&json!(2), &json!(1)));
}

#[test]
fn the_inbox_gives_each_chat_once_with_the_count_of_the_tab() {
    let mut chats = sample();
    chats[7].mark = Mark::DoneNotSeen;
    let mut deck = deck(chats);
    let item = |chat: &str, at: u64, unseen: bool| Item {
        key: format!("{chat}@{at}"),
        chat: chat.into(),
        title: format!("Chat {chat}"),
        project: None,
        server: None,
        folder: None,
        window: None,
        at,
        text: "The page is ready.".into(),
        unseen,
        mark: None,
        status: Mark::DoneNotSeen,
    };
    deck.state.news.take(News {
        recent: vec![
            item("f", NOW - 1_000, true),
            item("f", NOW - 2_000, true),
            item("n", NOW - 3_000, false),
        ],
        ..News::default()
    });
    deck.build();
    let data = read(&deck, Read::Inbox(None));
    let rows = data["inbox"].as_array().unwrap();
    let shown: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (row["part"].as_str().unwrap(), row["id"].as_str().unwrap()))
        .collect();
    let wanted = [
        ("asks", "a2"),
        ("new-replies", "f"),
        ("new-replies", "h"),
        ("older", "n"),
    ];
    assert_eq!(shown, wanted);
    assert_eq!(data["count"], json!(3));
    assert_eq!(crate::plugins::fleet::inbox::count(&deck.state), 3);
    let fork = &rows[1];
    assert_eq!(fork["shown_name"], "Chat a1 \u{203a} Side work");
    assert_eq!(
        (&fork["main_chat"], &fork["new_replies"], &fork["text"]),
        (&json!("Chat a1"), &json!(2), &json!("The page is ready."))
    );
    assert_eq!(rows[0]["kind"], "question");
    let cut = read(&deck, Read::Inbox(Some(1)));
    assert_eq!((&cut["count"], &cut["more"]), (&json!(3), &json!(3)));
}

#[test]
fn a_server_gives_its_load_and_no_command_line() {
    let mut deck = deck(sample());
    let none = read(&deck, Read::Servers);
    assert_eq!(none["servers"], json!([]));
    assert!(none["hint"].is_string());
    deck.state.servers = servers::Deck::answered("home9", vec![sample()[1].clone()]);
    deck.state.servers.jobs = vec![servers::jobs::Job {
        server: "home9".into(),
        name: "build".into(),
        command: "build --token=SECRET".into(),
        ..servers::jobs::Job::default()
    }];
    let data = read(&deck, Read::Servers);
    let card = &data["servers"][0];
    assert_eq!(
        (&card["state"], &card["cpu_percent"]),
        (&json!("online"), &json!(34))
    );
    assert_eq!(card["chats"][0]["server"], "home9");
    assert_eq!(card["work_from_this_pc"][0]["name"], "build");
    assert!(!data.to_string().contains("SECRET"));
}

#[test]
fn a_text_is_cut_between_letters() {
    assert_eq!(
        cut("\u{457}\u{436}\u{430}\u{43a}", 2),
        "\u{457}\u{436}\u{2026}"
    );
    assert_eq!(cut("ab", 2), "ab");
}
