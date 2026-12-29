//! What each exe is made of. Its `main` gives `run` its own `Parts`, and
//! nothing else in the code names them, so the linker leaves out of fleet.exe
//! every plugin and tool that only WinCraft has.
//!
//! So shared code never calls into one of WinCraft's plugins: that one call
//! brings the plugin back into fleet.exe. It asks `parts()` instead.
//! `tools/fleet-parts.ps1` looks into the built fleet.exe for what came back.

use std::sync::{Arc, OnceLock};

use windows_sys::Win32::Foundation::HWND;

use crate::core::traits::WinCraftPlugin;
use crate::core::ui_bridge::HostChannel;
use crate::search::{Action, SearchProvider};
use crate::ui::arrange_strip::ArrangeStrip;
use crate::{plugins, search, store, ui};

/// Makes the strip, from the way to the host and the palette's window.
type MakeStrip = fn(Arc<HostChannel>, isize) -> Box<dyn ArrangeStrip>;

pub struct Parts {
    pub(crate) plugins: fn() -> Vec<Box<dyn WinCraftPlugin>>,
    /// The command palette's rows; None in an app without a palette.
    pub(crate) palette: Option<PaletteParts>,
    /// The Arrange strip, which shows and moves the windows of other programs.
    pub(crate) arrange: Option<MakeStrip>,
    /// The plugins.json this exe was built with, for the Plugin Store.
    pub(crate) plugin_index: Option<&'static str>,
    /// `--ddc-test=`: the exit code for its value.
    pub(crate) ddc_test: Option<fn(&str) -> i32>,
}

pub(crate) struct PaletteParts {
    /// The sources of its rows; the plugins add their own.
    pub(crate) sources: fn() -> Vec<Box<dyn SearchProvider>>,
    /// Does what a row stands for, for the host window given.
    pub(crate) perform: fn(&Action, HWND),
}

pub static WINCRAFT_PARTS: Parts = Parts {
    plugins: plugins::wincraft,
    palette: Some(PaletteParts {
        sources: search::providers::built_in,
        perform: search::actions::perform,
    }),
    arrange: Some(ui::arrange::strip_part),
    plugin_index: Some(store::index::COMMITTED),
    ddc_test: Some(plugins::screen_dimmer::run_ddc_test),
};

pub static FLEET_PARTS: Parts = Parts {
    plugins: plugins::fleet_alone,
    palette: None,
    arrange: None,
    plugin_index: None,
    ddc_test: None,
};

static PARTS: OnceLock<&'static Parts> = OnceLock::new();

/// Says what this exe is made of, once, right after `app::set`.
pub(crate) fn set(parts: &'static Parts) {
    let _ = PARTS.set(parts);
}

/// The parts of this exe. A test needs no `set`: it has those of the app it
/// pretends to be.
pub(crate) fn parts() -> &'static Parts {
    #[cfg(test)]
    return if crate::core::app::app().id == crate::FLEET.id {
        &FLEET_PARTS
    } else {
        &WINCRAFT_PARTS
    };
    #[cfg(not(test))]
    PARTS
        .get()
        .expect("run sets the parts before anything else")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::app::App;

    fn ids(parts: &Parts) -> Vec<&'static str> {
        (parts.plugins)()
            .iter()
            .map(|plugin| plugin.metadata().id)
            .collect()
    }

    #[test]
    fn each_app_is_made_of_what_it_says_it_has() {
        for (app, parts) in [
            (&crate::WINCRAFT, &WINCRAFT_PARTS),
            (&crate::FLEET, &FLEET_PARTS),
        ] {
            let app: &App = app;
            let made = ids(parts);
            match app.plugins {
                Some(said) => assert_eq!(made, said, "{}", app.name),
                None => assert_eq!(made, ids(&WINCRAFT_PARTS), "{}", app.name),
            }
            assert_eq!(app.has_palette, parts.palette.is_some(), "{}", app.name);
            assert_eq!(app.has_store, parts.plugin_index.is_some(), "{}", app.name);
            let has_strip = made.contains(&"window_deck");
            assert_eq!(has_strip, parts.arrange.is_some(), "{}", app.name);
        }
    }

    #[test]
    fn each_main_gives_run_the_parts_of_its_own_app() {
        let wincraft = include_str!("main.rs");
        assert!(wincraft.contains("run(&wincraft::WINCRAFT, &wincraft::WINCRAFT_PARTS)"));
        let fleet = include_str!("bin/fleet.rs");
        assert!(fleet.contains("run(&wincraft::FLEET, &wincraft::FLEET_PARTS)"));
        assert!(!fleet.contains("WINCRAFT"));
    }
}
