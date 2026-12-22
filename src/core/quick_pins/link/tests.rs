use std::cell::RefCell;

use super::*;
use crate::core::app::tests::as_app;
use crate::core::quick_pins::Favorite;

fn held(slot: usize, session: Option<&str>) -> Held {
    Held {
        slot,
        name: format!("pin {slot}"),
        session: session.map(str::to_string),
        window: Some(0x1A2B),
    }
}

fn list(held: Vec<Held>) -> List {
    List {
        held: Some(held),
        jump_keys: "Win+`".to_string(),
    }
}

fn put(session: &str, name: &str, at: Option<usize>) -> Ask {
    Ask::Put {
        session: session.to_string(),
        name: name.to_string(),
        window: None,
        at,
    }
}

fn read_ask(ask: &Ask) -> Result<Word, String> {
    read_word(WORD_CODE, &encode(&Word::Ask(ask.clone())))
}

#[test]
fn the_list_and_every_ask_go_there_and_back_unchanged() {
    let full = list(vec![held(0, Some("local_a")), held(35, None)]);
    for list in [full, List::default()] {
        assert_eq!(read_list(LIST_CODE, &encode(&list)), Ok(list));
    }
    let favorite = Favorite {
        session: "local_a".into(),
        name: "Chat a".into(),
        window: Some(7),
    };
    let asks = [
        put("local_a", "Chat a", None),
        put("local_a", "Chat a", Some(35)),
        Ask::Remove {
            session: "local_a".into(),
        },
        Ask::Move { from: 0, to: 9 },
        Ask::Window { window: 7, to: 3 },
        Ask::Clear { at: 2 },
        Ask::Favorites {
            chats: vec![favorite],
            dropped: vec!["local_b".into()],
        },
    ];
    for ask in asks {
        assert_eq!(read_ask(&ask), Ok(Word::Ask(ask)));
    }
    assert_eq!(read_word(WORD_CODE, &encode(&Word::Tell)), Ok(Word::Tell));
}

#[test]
fn bad_input_is_refused() {
    for bytes in [
        &b""[..],
        b"not json",
        br#"{"Dance":{}}"#,
        br#"{"Ask":{"Quit":{}}}"#,
        br#"{"Ask":{"Clear":{"at":-1}}}"#,
    ] {
        assert!(read_word(WORD_CODE, bytes).is_err(), "{bytes:?}");
        assert!(read_list(LIST_CODE, bytes).is_err(), "{bytes:?}");
    }
    let spaces = vec![b' '; MOST_BYTES + 1];
    assert!(read_list(LIST_CODE, &spaces).unwrap_err().contains("bytes"));
    let long = "x".repeat(MOST_TEXT + 1);
    let many = vec!["local_a".to_string(); MOST_CHATS + 1];
    let bad = [
        put("local_a", "A", Some(PLACES)),
        put(" ", "A", None),
        put(&long, "A", None),
        put("local_a", &long, None),
        Ask::Remove {
            session: long.clone(),
        },
        Ask::Move {
            from: 0,
            to: PLACES,
        },
        Ask::Window {
            window: 1,
            to: PLACES,
        },
        Ask::Clear { at: PLACES },
        Ask::Favorites {
            chats: Vec::new(),
            dropped: many,
        },
    ];
    for ask in bad {
        assert!(read_ask(&ask).is_err(), "{ask:?}");
    }
    for list in [
        list(vec![held(PLACES, None)]),
        list(vec![held(0, Some(""))]),
        list(vec![held(0, None); PLACES + 1]),
    ] {
        assert!(read_list(LIST_CODE, &encode(&list)).is_err());
    }
}

#[test]
fn a_code_for_the_other_side_is_refused() {
    assert!(read_word(LIST_CODE, &encode(&Word::Tell)).is_err());
    assert!(read_list(WORD_CODE, &encode(&List::default())).is_err());
    assert!(is_ours(LIST_CODE) && is_ours(WORD_CODE));
    assert!(!is_ours(crate::core::agent_door::AGENT_CODE));
}

#[test]
fn a_long_name_is_cut_before_it_is_sent() {
    let long = "\u{e9}".repeat(MOST_TEXT * 2);
    let ask = put("local_a", &long, None);
    assert!(read_ask(&ask).is_err());
    assert!(read_ask(&ask.cut()).is_ok());
    let mut pins = list(vec![held(0, None)]);
    pins.held.as_mut().unwrap()[0].name = long.clone();
    assert!(!pins.fits() && pins.cut().fits());
    let chat = Favorite {
        session: "local_a".into(),
        name: long,
        window: None,
    };
    let all = Ask::Favorites {
        chats: vec![chat; MOST_CHATS + 1],
        dropped: Vec::new(),
    };
    let bytes = encode(&Word::Ask(all.cut()));
    assert!(bytes.len() < MOST_BYTES);
    assert!(read_word(WORD_CODE, &bytes).is_ok());
}

#[test]
fn only_a_window_of_the_other_app_may_send() {
    assert!(is_from(7, 7));
    assert!(!is_from(8, 7), "another program");
    assert!(!is_from(0, 0), "no window, and the other app does not run");
    // In a test the other app never runs, so nobody is let in.
    let word = encode(&Word::Tell);
    let data = COPYDATASTRUCT {
        dwData: WORD_CODE,
        cbData: word.len() as u32,
        lpData: word.as_ptr() as *mut std::ffi::c_void,
    };
    assert_eq!(take(0, &data), 0);
}

#[test]
fn an_older_version_answers_0_which_is_not_taken() {
    let answer = crate::core::claude_waits::decode_ask(LIST_CODE, b"{}");
    assert_eq!(answer, None, "its host answers 0 for such a copy");
    assert_ne!(TAKEN, 0);
}

#[test]
fn each_app_knows_its_partner() {
    assert_eq!(partner().map(|app| app.id), Some("fleet"));
    as_app(&crate::FLEET, || {
        assert_eq!(partner().map(|app| app.id), Some("wincraft"));
    });
}

#[test]
fn the_list_is_sent_when_it_changed_or_the_process_is_a_new_one() {
    let mut told = Told::default();
    assert!(told.needs(7, b"a", false));
    assert!(!told.needs(7, b"a", false), "it has this one");
    assert!(told.needs(7, b"b", false));
    assert!(told.needs(8, b"b", false), "Fleet started again");
    assert!(told.needs(8, b"b", true), "Fleet asked");
}

/// The list goes with its process, and an old process never takes the list
/// of a new one away, whichever of the two is seen first.
#[test]
fn the_list_goes_with_its_process_in_both_orders() {
    let from = Mutex::new(0);
    let shown = RefCell::new(None);
    let holds = |process: u32| hold(&from, process, || *shown.borrow_mut() = Some(process));
    let ends = |process: u32| let_go(&from, process, || *shown.borrow_mut() = None);
    assert!(!ends(7), "nothing came yet");
    assert!(holds(7), "new: its end is waited for");
    assert!(!holds(7), "the same one again");
    assert!(ends(7));
    assert_eq!(*shown.borrow(), None);
    assert!(holds(7), "waited for again");
    assert!(holds(8), "a new WinCraft sent its list first");
    assert!(!ends(7), "then the end of the old one is seen");
    assert_eq!(*shown.borrow(), Some(8));
}
