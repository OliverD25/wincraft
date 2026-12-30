//! The door's reads of the chat list's window, on the fake target.

use serde_json::json;

use super::super::tests::{ask, fake};
use crate::core::agent_door::{exit_of, Exit};

#[test]
fn each_read_asks_the_list_for_its_own_part_and_changes_nothing() {
    let mut target = fake();
    for (action, who, value, asked) in [
        ("chats.list", "", None, "Chats(None)"),
        ("chats.list", "", Some(json!(3)), "Chats(Some(3))"),
        ("chats.show", "local_a", None, "Chat(\"local_a\")"),
        ("waits.list", "", None, "Waits"),
        ("inbox.list", "", Some(json!(2)), "Inbox(Some(2))"),
        ("usage.show", "", None, "Usage"),
        ("servers.list", "", None, "Servers"),
        ("news.list", "", Some(json!(1)), "News(Some(1))"),
    ] {
        let outcome = ask(&mut target, action, who, value, false);
        assert!(outcome.done.is_none(), "{action} tells no change");
        assert_eq!(outcome.reply["data"]["asked"], asked, "{action}");
    }
    let nobody = ask(&mut target, "chats.show", "nobody", None, false);
    assert_eq!(exit_of(&nobody.reply), Exit::Failed);
}

#[test]
fn with_the_list_off_each_read_names_the_other_app() {
    let mut target = fake();
    target.list_off = Some(&crate::FLEET);
    target
        .plugins
        .push(("fleet".into(), "WinCraft Chats".into(), true));
    for action in ["chats.list", "chats.show", "waits.list", "usage.show"] {
        let reply = ask(&mut target, action, "local_a", None, false).reply;
        assert_eq!(exit_of(&reply), Exit::Failed, "{action}");
        let hint = reply["error"]["hint"].as_str().unwrap();
        assert!(hint.contains("type fleet in place of wincraft"), "{hint}");
    }
}
