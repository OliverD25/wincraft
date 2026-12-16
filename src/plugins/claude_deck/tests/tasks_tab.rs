//! The Tasks tab, drawn from projects set by hand: the tests never read
//! the user's task lists.

use std::path::PathBuf;
use std::sync::Arc;

use egui::Key;

use super::deck::{sample, Deck};
use crate::plugins::claude_deck::news::Tab;
use crate::plugins::claude_deck::tasks::parse::tasks;
use crate::plugins::claude_deck::tasks::read::Project;
use crate::plugins::claude_deck::tasks::{self, Pick};
use crate::plugins::claude_deck::Settings;

const LIST: &str = "### 1. Run the tests\n- **State:** Ready to test\n- **Kind:** test\n\
                    - **Why:** the release waits.\n\n**Steps**\n\n1. Open the terminal.\n\n\
                    ### 2. Pick a name\n- **State:** Wait: task 1\n- **Kind:** decision\n";

fn project(name: &str, text: &str) -> Project {
    Project {
        name: name.to_string(),
        path: PathBuf::from(format!("E:\\{name}")),
        file: PathBuf::from(format!("E:\\{name}\\docs\\my-tasks.md")),
        modified: std::time::SystemTime::now(),
        tasks: Arc::new(tasks(text)),
        chat: None,
        chat_at: 0,
    }
}

fn deck() -> Deck {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state
        .tasks
        .set_projects(vec![project("alpha", LIST), project("quiet", "")]);
    deck
}

#[test]
fn the_tab_counts_ready_tasks_and_lists_projects_with_open_tasks() {
    let mut deck = deck();
    let painted = deck.settle();
    assert!(painted.has(tasks::TAB));
    deck.click(painted.at(tasks::TAB));
    assert_eq!(deck.state.news.tab, Tab::Tasks);
    let painted = deck.settle();
    assert!(painted.has("alpha"), "{:?}", painted.texts);
    assert!(painted.has("1 ready \u{b7} 1 waiting"));
    assert!(!painted.has("quiet"), "no open task: not listed");
    assert!(!painted.has("1. Run the tests"), "folded at first");
}

#[test]
fn the_keyboard_unfolds_a_project_and_a_task() {
    let mut deck = deck();
    deck.state.news.tab = Tab::Tasks;
    deck.settle();
    deck.key(Key::ArrowDown);
    let alpha = PathBuf::from("E:\\alpha");
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::Project(alpha.clone()))
    );
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(painted.has("1. Run the tests"), "{:?}", painted.texts);
    assert!(painted.has("2. Pick a name"));
    deck.key(Key::ArrowDown);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::ProjectButton(alpha.clone())),
        "Hide project comes right after the project"
    );
    deck.key(Key::ArrowDown);
    deck.key(Key::Space);
    let painted = deck.settle();
    assert!(
        painted
            .texts
            .iter()
            .any(|t| t.contains("Why: the release waits.")),
        "{:?}",
        painted.texts
    );
    assert!(painted.has(tasks::OPEN_FILE));
    assert!(painted.has(tasks::OPEN_CHAT));
    deck.key(Key::ArrowDown);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::OpenFile(alpha.clone(), 1))
    );
    deck.key(Key::ArrowDown);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::HideTask(alpha.clone(), 1)),
        "no chat: Open the project's chat is not a stop"
    );
    deck.key(Key::ArrowDown);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::Task(alpha.clone(), 2))
    );
    deck.key(Key::ArrowUp);
    deck.key(Key::ArrowLeft);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::Task(alpha.clone(), 1))
    );
    deck.key(Key::ArrowDown);
    deck.key(Key::ArrowDown);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::HideTask(alpha.clone(), 1))
    );
    deck.key(Key::Enter);
    let painted = deck.settle();
    assert!(!painted.has("1. Run the tests"), "hidden: not listed");
    assert!(
        painted.has("0 ready \u{b7} 1 waiting \u{b7} 1 hidden"),
        "{:?}",
        painted.texts
    );
    assert!(deck
        .state
        .tasks
        .hidden
        .tasks_text()
        .starts_with("e:\\alpha#1#"));
}

#[test]
fn with_nothing_open_the_tab_says_so() {
    let mut deck = Deck::new(sample(), Settings::default());
    deck.state.tasks.set_projects(vec![project("quiet", "")]);
    deck.state.news.tab = Tab::Tasks;
    let painted = deck.settle();
    assert!(painted.has(tasks::EMPTY), "{:?}", painted.texts);
}

#[test]
fn the_sort_row_shows_the_current_order_and_follows_the_setting() {
    let mut deck = deck();
    deck.state.news.tab = Tab::Tasks;
    let painted = deck.settle();
    assert!(painted.has(tasks::sort::PREFIX), "{:?}", painted.texts);
    assert!(painted.has(tasks::sort::LATEST));
    deck.settings.tasks_sort = tasks::sort::Sort::Name;
    let painted = deck.settle();
    assert!(painted.has(tasks::sort::NAME), "{:?}", painted.texts);
}
