use super::*;

const AGENT_APP: Seen = Seen {
    is_chat: false,
    own: false,
    agent_app: true,
    shows_chat: false,
};

fn shows_a_chat(seen: Seen) -> Seen {
    Seen {
        shows_chat: true,
        ..seen
    }
}

fn is_the_chat(seen: Seen, is_chat: bool) -> Seen {
    Seen { is_chat, ..seen }
}

#[test]
fn it_holds_only_when_on_away_from_the_chat_and_with_room() {
    assert_eq!(agree(120, Front::Other, false, true, false), 120);
    assert_eq!(agree(120, Front::Own, false, true, false), 120);
    for (hold, front, quiet, fits, why) in [
        (0, Front::Other, false, true, Refusal::Off),
        (120, Front::Chat, false, true, Refusal::ChatInFront),
        (120, Front::AgentApp, false, true, Refusal::AgentAppInFront),
        (120, Front::Other, true, true, Refusal::Quiet),
        (120, Front::Other, false, false, Refusal::HookTooShort),
    ] {
        assert_eq!(refusal(hold, front, quiet, fits, false), Some(why));
        assert_eq!(agree(hold, front, quiet, fits, false), 0, "{why:?}");
    }
}

#[test]
fn the_window_in_front_is_sorted_and_only_the_agents_app_releases() {
    let chat = is_the_chat(AGENT_APP, true);
    assert_eq!(front_kind(chat), Front::Chat);
    assert_eq!(front_kind(shows_a_chat(chat)), Front::Chat);
    assert_eq!(front_kind(AGENT_APP), Front::AgentApp);
    assert_eq!(front_kind(shows_a_chat(AGENT_APP)), Front::OtherChat);
    let own = Seen {
        own: true,
        ..Seen::default()
    };
    assert_eq!(front_kind(own), Front::Own);
    assert_eq!(front_kind(Seen::default()), Front::Other);
    assert_eq!(releases(Front::AgentApp, None, true), Release::All);
    assert_eq!(
        releases(Front::OtherChat, Some("b".into()), true),
        Release::Chat("b".into())
    );
    assert_eq!(releases(Front::OtherChat, None, true), Release::All);
    assert_eq!(
        releases(Front::Own, None, true),
        Release::Nothing,
        "the card taking the keyboard"
    );
    assert_eq!(releases(Front::Other, None, true), Release::Nothing);
    assert_eq!(
        releases(Front::Chat, None, true),
        Release::Nothing,
        "a terminal chat's own window"
    );
}

/// 2026-12-16: chat A asked while the user had chat B in front in the
/// agent's app. The hold was refused ("the app in front"), so only "needs
/// you" showed and no answer card came up.
#[test]
fn a_question_waits_on_the_card_while_the_agents_app_shows_another_chat() {
    let other_chat = front_kind(shows_a_chat(AGENT_APP));
    assert_eq!(agree(120, other_chat, false, true, false), 120);
    assert_eq!(refusal(120, other_chat, false, true, false), None);
    assert_eq!(
        agree(120, front_kind(AGENT_APP), false, true, false),
        0,
        "a window whose chat cannot be told may show the asking chat"
    );
}

/// 2026-12-16: the user answered in chat A, which kept the keyboard, and
/// read another chat with the mouse. A's next question was refused ("the
/// chat in front") and the card never came. The keyboard alone is no
/// longer enough; the mouse pointer must be on the chat's window too.
#[test]
fn a_chat_with_the_keyboard_but_not_the_mouse_gets_its_question_held() {
    let a = shows_a_chat(AGENT_APP);
    // The keyboard is on chat A's window, the mouse over another window.
    let away = front_kind(is_the_chat(a, at_chat(true, false)));
    assert_eq!(away, Front::OtherChat);
    assert_eq!(
        agree(120, away, false, true, false),
        120,
        "held on the card"
    );
    assert_eq!(
        releases(away, Some("a".into()), false),
        Release::Nothing,
        "the card does not close within a second"
    );
    // Keyboard and mouse both on chat A: the user is there.
    let there = front_kind(is_the_chat(a, at_chat(true, true)));
    assert_eq!(there, Front::Chat);
    assert_eq!(agree(120, there, false, true, false), 0);
    assert_eq!(
        releases(Front::OtherChat, Some("a".into()), true),
        Release::Chat("a".into()),
        "a held question goes to the app once the user is at its chat"
    );
    assert!(!at_chat(false, true), "the mouse alone is not enough");
}

/// 2026-12-17: 15 of 19 early card ends came when a window of the agent's
/// app came to the front by Alt+Tab; one that cannot be named needs the
/// mouse too.
#[test]
fn an_agents_window_in_front_without_the_mouse_keeps_the_questions_held() {
    assert_eq!(releases(Front::AgentApp, None, false), Release::Nothing);
    assert_eq!(releases(Front::OtherChat, None, false), Release::Nothing);
    assert_eq!(with_mouse(Front::AgentApp, false), Front::Other);
    assert_eq!(with_mouse(Front::AgentApp, true), Front::AgentApp);
    assert_eq!(with_mouse(Front::OtherChat, false), Front::OtherChat);
    assert_eq!(
        agree(120, with_mouse(Front::AgentApp, false), false, true, false),
        120,
        "a new question is held too"
    );
}

/// 2026-12-18: a question held while the user was away on the phone never
/// reached the agent's app, and the chat looked stuck.
#[test]
fn nothing_is_held_while_the_user_is_away_and_held_questions_go() {
    assert_eq!(agree(120, Front::Other, false, true, true), 0);
    assert_eq!(
        refusal(120, Front::Other, false, true, true),
        Some(Refusal::Away)
    );
    assert_eq!(agree(120, Front::Other, false, true, false), 120);
    assert_eq!(away_releases(true), Release::All);
    assert_eq!(away_releases(false), Release::Nothing);
}
