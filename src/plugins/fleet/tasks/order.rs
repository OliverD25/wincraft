//! The order of the tasks inside a project: as in the file, the oldest
//! first or the newest first. One switch for the Tasks tab and the Tasks
//! page, saved as the Fleet setting "Order of the tasks". Ready tasks stay
//! above the waiting ones in the two orders by age. Pure.

use serde_json::Value;

use super::parse::Task;
use super::sort::added_day;

pub const KEY: &str = "tasks_order";
pub const LABEL: &str = "Order of the tasks";
pub const HELP: &str = "The order of the tasks inside a project, on the Tasks tab and the Tasks page. You can also change it with the button at the top of the Tasks page.";
pub const HEADING: &str = "Tasks in a project";
pub const AS_FILE: &str = "As in the file";
pub const OLDEST: &str = "Oldest first";
pub const NEWEST: &str = "Newest first";
/// The key of the button on the Tasks page.
pub const SWITCH_KEY: &str = "S";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    AsFile,
    Oldest,
    Newest,
}

impl Order {
    pub const ALL: [Order; 3] = [Order::AsFile, Order::Oldest, Order::Newest];

    /// The label on the button and in the setting.
    pub fn label(self) -> &'static str {
        match self {
            Order::AsFile => AS_FILE,
            Order::Oldest => OLDEST,
            Order::Newest => NEWEST,
        }
    }

    pub fn explain(self) -> &'static str {
        match self {
            Order::AsFile => "Tasks in the order of the project's task list.",
            Order::Oldest => "Tasks that have waited longest come first.",
            Order::Newest => "Tasks that were added last come first.",
        }
    }

    /// The word of `wincraft tasks list --order`.
    pub fn word(self) -> &'static str {
        match self {
            Order::AsFile => "file",
            Order::Oldest => "oldest",
            Order::Newest => "newest",
        }
    }

    pub fn from_word(word: &str) -> Option<Order> {
        let is = |order: &Order| order.word().eq_ignore_ascii_case(word.trim());
        Order::ALL.into_iter().find(is)
    }

    /// The saved setting; the default for a missing or unknown value.
    pub fn read(settings: &Value) -> Order {
        let saved = settings.get(KEY).and_then(Value::as_str);
        let saved = saved.unwrap_or_default().trim();
        let is = |order: &Order| order.label().eq_ignore_ascii_case(saved);
        Order::ALL.into_iter().find(is).unwrap_or_default()
    }

    /// What a click on the button turns to.
    pub fn next(self) -> Order {
        match self {
            Order::AsFile => Order::Oldest,
            Order::Oldest => Order::Newest,
            Order::Newest => Order::AsFile,
        }
    }

    /// Puts the tasks in this order. A task without a date stands where its
    /// number puts it: right after the dated one numbered before it.
    pub fn apply<T>(self, tasks: &mut [T], task: impl Fn(&T) -> &Task) {
        if self == Order::AsFile {
            return;
        }
        let day = |one: &Task| one.added.as_deref().and_then(added_day);
        let mut days: Vec<_> = tasks
            .iter()
            .map(|t| (task(t).number, day(task(t))))
            .collect();
        days.sort_by_key(|(number, _)| *number);
        let mut last = None;
        for (_, day) in &mut days {
            last = day.or(last);
            *day = last;
        }
        let age = |number: u32| {
            let at = days.partition_point(|(one, _)| *one < number);
            (days.get(at).and_then(|(_, day)| *day), number)
        };
        tasks.sort_by_key(|t| age(task(t).number));
        if self == Order::Newest {
            tasks.reverse();
        }
        tasks.sort_by_key(|t| !task(t).ready);
    }
}

#[cfg(test)]
mod tests {
    use super::super::parse;
    use super::*;

    fn numbers(order: Order, tasks: &[Task]) -> Vec<u32> {
        let mut tasks: Vec<&Task> = tasks.iter().collect();
        order.apply(&mut tasks, |task| task);
        tasks.iter().map(|task| task.number).collect()
    }

    /// In the file: 9 and 4 are ready, 7 waits, 6 and 2 have no date.
    fn tasks() -> Vec<Task> {
        let one = |number: u32, added: &str, ready: bool| Task {
            number,
            added: Some(added.to_string()).filter(|added| !added.is_empty()),
            ready,
            ..parse::tasks("### 1. A\n- **State:** Ready\n")[0].clone()
        };
        vec![
            one(9, "2026-12-20", true),
            one(6, "", true),
            one(7, "2026-12-01", false),
            one(4, "2026-12-22 (PC)", true),
            one(2, "", true),
        ]
    }

    #[test]
    fn the_tasks_go_by_age_with_the_ready_ones_on_top() {
        let tasks = tasks();
        assert_eq!(numbers(Order::AsFile, &tasks), [9, 6, 7, 4, 2]);
        assert_eq!(numbers(Order::Oldest, &tasks), [2, 9, 4, 6, 7]);
        assert_eq!(numbers(Order::Newest, &tasks), [6, 4, 9, 2, 7]);
    }

    #[test]
    fn a_click_goes_through_all_orders_and_back() {
        let mut order = Order::default();
        assert_eq!(order, Order::AsFile);
        for expected in [Order::Oldest, Order::Newest, Order::AsFile] {
            order = order.next();
            assert_eq!(order, expected);
        }
    }

    #[test]
    fn the_setting_and_the_word_name_an_order() {
        for order in Order::ALL {
            assert_eq!(
                Order::read(&serde_json::json!({ KEY: order.label() })),
                order
            );
            assert_eq!(Order::from_word(order.word()), Some(order));
        }
        assert_eq!(
            Order::read(&serde_json::json!({ KEY: "else" })),
            Order::AsFile
        );
        assert_eq!(Order::from_word("age"), None);
    }
}
