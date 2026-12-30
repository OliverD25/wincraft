//! The Tasks tab, drawn from projects set by hand: the tests never read
//! the user's task lists.

use std::path::PathBuf;
use std::sync::Arc;

use egui::Key;

use super::deck::{sample, Deck};
use crate::plugins::fleet::news::Tab;
use crate::plugins::fleet::tasks::parse::tasks;
use crate::plugins::fleet::tasks::read::Project;
use crate::plugins::fleet::tasks::{self, Pick};
use crate::plugins::fleet::Settings;

const LIST: &str = "### 1. Run the tests\n- **State:** Ready to test\n- **Kind:** test\n\
                    - **Why:** the release waits.\n\n**Steps**\n\n1. Open the terminal.\n\n\
                    ### 2. Pick a name\n- **State:** Wait: task 1\n- **Kind:** decision\n";

fn project(name: &str, text: &str) -> Project {
    Project {
        checked: None,
        name: name.to_string(),
        path: PathBuf::from(format!("E:\\{name}")),
        file: PathBuf::from(format!("E:\\{name}\\docs\\my-tasks.md")),
        modified: std::time::SystemTime::now(),
        tasks: Arc::new(tasks(text)),
        chat: None,
        chat_at: 0,
        files: std::sync::Arc::default(),
        gone: std::sync::Arc::default(),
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
fn the_keyboard_unfolds_a_project_and_goes_over_its_tasks() {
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
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::Task(alpha.clone(), 1))
    );
    deck.key(Key::ArrowLeft);
    assert_eq!(
        deck.state.tasks.selected,
        Some(Pick::Project(alpha.clone())),
        "Left goes up to the project"
    );
}

#[test]
fn a_hidden_task_leaves_the_list_and_the_count() {
    let mut deck = deck();
    deck.state.news.tab = Tab::Tasks;
    let alpha = PathBuf::from("E:\\alpha");
    deck.state.tasks.unfolded.insert(alpha);
    let painted = deck.settle();
    deck.click(painted.at("1. Run the tests"));
    let painted = deck.settle();
    assert!(painted.has(tasks::OPEN_FILE), "{:?}", painted.texts);
    assert!(!painted.has(tasks::OPEN_CHAT), "the project has no chat");
    deck.click(painted.at(tasks::HIDE_TASK));
    let painted = deck.settle();
    assert!(!painted.has("1. Run the tests"), "hidden: not listed");
    assert!(
        painted.has("0 ready \u{b7} 1 waiting \u{b7} 1 hidden"),
        "{:?}",
        painted.texts
    );
    let hidden = deck.state.tasks.hidden.tasks_text();
    assert!(hidden.starts_with("e:\\alpha#1#"));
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
