//! `covered!`: which row of the table each action of an enum belongs to. It
//! stands beside the enum. A new action does not compile in the tests until
//! it has a row, or a reason why it is not an action of a person.

use super::Door;
use crate::core::host::agent::command_refusal;
use crate::core::registry;
use crate::plugins::load_active_plugins;

/// Where an action went.
#[derive(Clone, Copy)]
pub(crate) enum At {
    Row(&'static str),
    /// `cmd run` of these commands does it: `check` looks each one up.
    Commands(&'static [&'static str]),
    /// `setting set` or `setting press` of these does it.
    Settings(&'static [&'static str]),
    /// It carries any action of a kind, so the row of the whole kind fits.
    AnyOf(&'static str),
    /// Not an action, or one that only looks or moves around.
    No(&'static str),
}

pub(crate) fn row(name: &'static str) -> At {
    At::Row(name)
}

pub(crate) fn no(why: &'static str) -> At {
    At::No(why)
}

/// It changes only what the window shows now.
pub(crate) const LOOKS: &str = "only looks or moves around";
/// The answer to a dialog that its own action opened.
pub(crate) const DIALOG: &str = "part of the action that opened it";
/// The app's own work, which no person asks for.
pub(crate) const INSIDE: &str = "the app asks this itself";
/// The text on the clipboard comes from a list an agent reads.
pub(crate) const COPIES: &str = "copies a text of a list that has its own row";

pub(crate) fn check(enum_name: &str, arms: &[(&str, At)]) {
    for (pattern, at) in arms {
        assert!(
            *pattern != "_",
            "{enum_name}: a wildcard hides new actions; name each one"
        );
        check_at(&format!("{enum_name} {pattern}"), *at);
    }
}

/// Whether the door really does what `at` says for the action `who`.
pub(super) fn check_at(who: &str, at: At) {
    let door = |name: &str| {
        super::areas()
            .flat_map(|area| area.rows)
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{who}: no row \"{name}\" in core/agent_coverage"))
            .door
    };
    let plugins = load_active_plugins();
    match at {
        // "Some command does it" is how a missing one stays hidden.
        At::Row(name) => assert!(
            !matches!(door(name), Door::Registry(_)),
            "{who}: \"{name}\" stands for a whole kind; name the command or the setting"
        ),
        At::AnyOf(name) => assert!(matches!(door(name), Door::Registry(_)), "{who}: {name}"),
        At::Commands(names) => {
            let commands = registry::commands(&plugins);
            for name in names {
                let found = commands.iter().find(|entry| entry.full_name == *name);
                let entry = found.unwrap_or_else(|| panic!("{who}: no command {name}"));
                assert!(
                    command_refusal(entry).is_none(),
                    "{who}: the door refuses {name}"
                );
            }
        }
        At::Settings(names) => {
            let mut settings = registry::host_settings();
            settings.extend(registry::settings(&plugins));
            for name in names {
                assert!(
                    settings.iter().any(|entry| entry.full_name == *name),
                    "{who}: no setting {name}"
                );
            }
        }
        At::No(why) => assert!(!why.is_empty(), "{who}: say why"),
    }
}

macro_rules! covered {
    ($module:ident: $action:ty { $($pattern:pat => $at:expr),+ $(,)? }) => {
        mod $module {
            use super::*;
            use $crate::core::agent_coverage::enums as to;

            const _: fn(&$action) -> to::At = |action| match action {
                $($pattern => $at,)+
            };

            #[test]
            fn every_action_has_a_row_or_a_reason() {
                to::check(stringify!($action), &[$((stringify!($pattern), $at)),+]);
            }
        }
    };
}
pub(crate) use covered;
