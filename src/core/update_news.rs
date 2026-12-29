//! The notice that a new version is there, when WinCraft and Fleet are both
//! on this PC: one notice, WinCraft's, for both. Fleet tells WinCraft what
//! it found instead of showing a notice of its own, and WinCraft asks for
//! Fleet's newest version when it finds one of its own. What the notice says
//! is decided here; `core::host::update_news` says it.

use crate::core::app::app;
use crate::core::update_notice::plain_version;
use crate::store::github::is_newer;

/// The first WinCraft that speaks for Fleet too. A Fleet beside an older one
/// shows its own notice, as it always did.
const WINCRAFT_SPEAKS: &str = "0.36.0";
/// The first Fleet that leaves its notice to such a WinCraft. An older one
/// shows its own always, so WinCraft never speaks about it alone.
const FLEET_IS_QUIET: &str = "0.17.1";

/// Whether the WinCraft of this version, which runs now, speaks for Fleet.
pub fn wincraft_speaks(version: &str) -> bool {
    is_newer(version, "0.0.0") && !is_newer(WINCRAFT_SPEAKS, version)
}

/// Whether the Fleet of this version shows its own notice whatever
/// WinCraft does.
pub fn fleet_speaks(version: &str) -> bool {
    is_newer(FLEET_IS_QUIET, version)
}

/// A new version of one app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct New<'a> {
    /// "v0.36.0".
    pub tag: &'a str,
    /// A notice named it before.
    pub announced: bool,
    /// Ctrl+Del in the palette hid it.
    pub hidden: bool,
}

/// What a click on the notice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Opens About, for a WinCraft that cannot update itself.
    Read,
    WinCraft,
    Fleet,
    Both,
}

#[derive(Clone, Debug, PartialEq)]
pub struct News {
    pub text: String,
    pub click: Click,
    pub names_fleet: bool,
}

/// "Fleet 0.18.0 is available. Click here to update."
pub fn one(name: &str, tag: &str, can_update: bool) -> String {
    format!(
        "{name} {} is available. Click here to {}.",
        plain_version(tag),
        if can_update {
            "update"
        } else {
            "read about it"
        }
    )
}

/// The notice for what is new; None for nothing to say. `can_update` is
/// about this WinCraft. With `fleet_speaks` Fleet said its part itself, so
/// only something new of WinCraft is a reason for a notice.
pub fn news(
    own: Option<New>,
    can_update: bool,
    fleet: Option<New>,
    fleet_speaks: bool,
) -> Option<News> {
    let own = own.filter(|new| !new.hidden);
    let fleet = fleet.filter(|new| !new.hidden);
    let reason = own.is_some_and(|new| !new.announced)
        || (!fleet_speaks && fleet.is_some_and(|new| !new.announced));
    if !reason {
        return None;
    }
    let (text, click) = match (own, fleet) {
        (Some(own), Some(fleet)) => (
            format!(
                "WinCraft {} and Fleet {} are available. Click here to {}.",
                plain_version(own.tag),
                plain_version(fleet.tag),
                if can_update {
                    "update both"
                } else {
                    "read about them"
                }
            ),
            if can_update { Click::Both } else { Click::Read },
        ),
        (Some(own), None) => (
            one(app().name, own.tag, can_update),
            if can_update {
                Click::WinCraft
            } else {
                Click::Read
            },
        ),
        (None, Some(fleet)) => (one("Fleet", fleet.tag, true), Click::Fleet),
        (None, None) => return None,
    };
    Some(News {
        text,
        click,
        names_fleet: fleet.is_some(),
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
crate::core::agent_coverage::enums::covered! {
    covered_click: Click {
        Click::Read => to::no(to::LOOKS),
        Click::WinCraft => to::At::Commands(&["wincraft.update"]),
        Click::Fleet => to::At::Commands(&["wincraft.update-fleet"]),
        Click::Both => to::At::Commands(&["wincraft.update-all"]),
    }
}
