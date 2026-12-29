//! `covered!`: which row of the table each action of an enum belongs to. It
//! stands beside the enum. A new action does not compile in the tests until
//! it has a row, or a reason why it is not an action of a person.

/// Where an action of an enum went.
pub(crate) enum At {
    Row(&'static str),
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
        match at {
            At::Row(name) => assert!(
                super::areas().any(|area| area.rows.iter().any(|row| row.name == *name)),
                "{enum_name} {pattern}: no row \"{name}\" in core/agent_coverage"
            ),
            At::No(why) => assert!(!why.is_empty(), "{enum_name} {pattern}: say why"),
        }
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
