//! Chats of two agents in one list: the agent's name on the rows, the search
//! by it, and the filter in the quick settings menu. With one agent nothing
//! of it shows.

use egui::{Event, Key};

use super::deck::{sample, Deck};
use super::screen::{Painted, Screen};
use super::*;
use crate::core::config::ThemeChoice;
use crate::plugins::claude_deck::by_agent::{ALL, TITLE};
use crate::plugins::claude_deck::window::DeckUi;
use crate::plugins::claude_deck::{open_app, quick, Settings};

const CODEX: &str = "agent:codex:0f3a";

fn both() -> Vec<Chat> {
    let mut chats = sample();
    let mut codex = chat(CODEX, Some(r"E:\b\Beta"), 8);
    codex.title = "Write the tests".into();
    codex.window = Some(77.into());
    chats.push(codex);
    chats
}

fn deck(chats: Vec<Chat>, only_open: bool) -> Deck {
    let settings = Settings {
        only_open,
        ..Settings::default()
    };
    let mut deck = Deck::new(chats, settings);
    deck.settle();
    deck
}

fn listed(deck: &Deck) -> Vec<String> {
    shape(&deck.lines())
}

#[test]
fn the_name_shows_only_with_more_than_one_agent() {
    let alone = deck(sample(), false).settle();
    assert!(!alone.has("Claude Code"), "{:?}", alone.texts);
    let mut deck = deck(both(), false);
    let painted = deck.settle();
    assert!(painted.has("Codex") && painted.has("Claude Code"));

    // Only the Claude Code chats are listed: nothing to tell apart.
    deck.state.chats.last_mut().unwrap().window = None;
    deck.settings.only_open = true;
    let painted = deck.settle();
    assert!(!painted.has("Claude Code"), "{:?}", painted.texts);
}

#[test]
fn an_agents_name_finds_its_chats() {
    let mut deck = deck(both(), false);
    deck.frame(vec![Event::Text("c".into())]);
    deck.settle();
    let mut typed = |more: &str| {
        deck.frame(vec![Event::Text(more.into())]);
        deck.settle();
        shape(&crate::plugins::claude_deck::find::lines(
            &mut deck.state,
            &deck.settings,
            NOW,
        ))
    };
    typed("o");
    let one = ["G Beta 1".to_string(), format!("C {CODEX} 0")];
    assert_eq!(typed("dex"), one);

    let mut alone = super::deck::Deck::new(sample(), Settings::default());
    alone.settle();
    for more in ["c", "laude"] {
        alone.frame(vec![Event::Text(more.into())]);
        alone.settle();
    }
    assert_eq!(alone.state.find.text, "claude");
    assert_eq!(alone.state.find.counts().0, 0, "one agent has no name");
}

#[test]
fn the_filter_shows_one_agent_and_a_line_that_ends_it() {
    let mut deck = deck(both(), false);
    let all = listed(&deck);
    let counts = deck.state.cache.counts.clone();
    let choices: Vec<_> = deck.state.agents.choices();
    assert_eq!(
        choices,
        [(ALL, true), ("Claude Code", false), ("Codex", false)]
    );
    deck.state.agents.choose(2);
    let painted = deck.settle();
    assert_eq!(
        listed(&deck),
        ["G Beta 1".to_string(), format!("C {CODEX} 0")]
    );
    assert!(painted.has("Only Codex chats"));
    assert_eq!(deck.state.cache.counts, counts, "the header counts all");

    // Mini mode has no room for the line, so it shows every chat.
    deck.settings.mini = true;
    deck.settle();
    assert_eq!(listed(&deck), all);
    deck.settings.mini = false;
    let painted = deck.settle();

    let (_, line) = painted
        .rects
        .iter()
        .find(|(text, _)| text == "Show all")
        .expect("the way back");
    deck.click(line.center());
    deck.settle();
    assert_eq!(listed(&deck), all);

    // The agent's last chat left: the filter goes with it.
    deck.state.agents.choose(2);
    deck.settle();
    deck.state.chats.pop();
    deck.state.built = Some(std::time::Instant::now());
    deck.settle();
    deck.settle();
    assert_eq!(deck.state.agents.only(false), None);
    assert!(deck.state.agents.choices().is_empty());
}

#[test]
fn the_keys_reach_the_filter_in_the_menu() {
    let mut state = DeckUi::default();
    let settings = Settings::default();
    let mut screen = Screen::sized(ThemeChoice::Dark, egui::vec2(900.0, 700.0));
    let tokens = screen.tokens();
    let mut picked = None;
    let mut frame = |state: &mut DeckUi, key: Option<Key>| -> Painted {
        let event = |key, pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let events = key.map(|key| vec![event(key, true), event(key, false)]);
        screen.frame(events.unwrap_or_default(), |ui| {
            picked = quick::show(ui, state, &settings, &tokens).or(picked);
        })
    };
    state.quick.by_key = true;
    frame(&mut state, None);
    assert!(!frame(&mut state, None).has(TITLE), "one agent: no filter");

    state.agents.look(both().iter());
    assert!(frame(&mut state, None).has(TITLE));
    // Six toggles, then All agents, Claude Code, Codex.
    for _ in 0..8 {
        frame(&mut state, Some(Key::ArrowDown));
        frame(&mut state, None);
    }
    frame(&mut state, Some(Key::Enter));
    assert_eq!(picked, Some(quick::Pick::Agent(2)));
}

/// A Codex chat no terminal is known for: the app cannot show it, and says
/// so with the way to go on.
#[test]
fn a_chat_nothing_can_show_says_what_to_do() {
    assert_eq!(
        open_app::no_terminal_notice("Write the tests", "codex resume 0f3a"),
        "Fleet knows no open terminal with \"Write the tests\". If the chat is closed, go on with it in a terminal: codex resume 0f3a"
    );
    assert_eq!(open_app::open_way(None, CODEX), open_app::OpenWay::NoLink);
}
